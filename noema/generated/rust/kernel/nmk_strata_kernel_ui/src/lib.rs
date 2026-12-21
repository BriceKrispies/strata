#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_ui_MAX_TEXT_d209a6bf(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_ui_NOTICE_KINDS_269dba88(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f();
}

fn k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tb9fdcb9292453770(); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t94f2839175c1121d(); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_t705564b09eaeacb4(); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = __nm_t92e820615df0b02c(); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f, k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f__nm_init)) }

pub fn k_strata_kernel_ui_action_problems_80625eac_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiAction, mut a3: Tstd_Map_2c3f6fe4, mut a4: Tstd_Map_194482bc, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_85c72a05;
let mut r_7: Arc<Vec<Arc<String>>>;
let mut x_8: Arc<Vec<Arc<String>>>;
let mut t_9: Tstd_Option_ac72a09a;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut x_15: Arc<String>;
let mut x_16: Tstd_Option_c8e7db2b;
let mut r_21: Arc<Vec<Arc<String>>>;
let mut x_22: Arc<Vec<Arc<String>>>;
let mut r_30: Tstd_Option_f0cc04c6;
let mut x_31: Tstd_Option_f0cc04c6;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut x_54: Tstd_Set_284063f7;
let mut t_55: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_56: Arc<Vec<Arc<String>>>;
let mut t_58: u64;
let mut t_59: u64;
let mut x_149: Arc<Vec<Arc<String>>>;
let mut r_156: Arc<Vec<Arc<String>>>;
let mut x_157: Arc<Vec<Arc<String>>>;
x_0 = __nm_cat(__nm_t275c2923bc9b7697(), &*{a1});
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_a572642f_u(t_1, a3.clone(), a2.f_0.clone());
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_3 = __nm_cat(x_0.clone(), &*{": is on "});
t_4 = __nm_cat(t_3, &*{a2.f_0.clone()});
t_5 = __nm_cat(t_4, &*{", which is not a screen of the tenant"});
r_7 = { let mut __t = a5; let __v = t_5; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
r_7 = a5;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = k_strata_kernel_ui_line_problem_49f582c0_u(a2.f_1.clone(), 0u8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_10 = __f0;
t_11 = __nm_cat(x_0.clone(), &*{": its label "});
t_12 = __nm_cat(t_11, &*{v_10});
r_13 = { let mut __t = x_8; let __v = t_12; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
x_15 = a2.f_2.f_0.clone();
x_16 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0.clone(), x_15.clone());
{ let __nm_s = x_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_17 = __nm_cat(x_0.clone(), &*{": invokes operation "});
t_18 = __nm_cat(t_17, &*{x_15.clone()});
t_19 = __nm_cat(t_18, &*{", which the tenant does not define"});
r_21 = { let mut __t = x_14; let __v = t_19; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
r_21 = x_14;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = a2.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_30 = __nm_cd01b460db30a5fa8();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_23: Arc<String>;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_25: Tstd_Option_f0cc04c6;
let mut r_29: Tstd_Option_f0cc04c6;
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = k_std_map_get_fc764b6f_u(t_24, a4.clone(), v_23);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_29 = __nm_cd01b460db30a5fa8();
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
let mut v_26: Tstrata_types_UiForm;
let mut t_27: u8;
let mut r_28: Tstd_Option_f0cc04c6;
v_26 = __f0;
t_27 = __nm_seq(&*{v_26.f_0.clone()}, &*{a2.f_0.clone()});
if (t_27) != 0 {
r_28 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C1(v_26)) };
} else {
r_28 = __nm_cd01b460db30a5fa8();
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
{ let __nm_s = a2.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = x_22;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_32: Arc<String>;
v_32 = __f0.clone();
r_45 = k_strata_kernel_ui_action_problems_80625eac_u_o0(a4, v_32, x_0.clone(), x_22, a2.clone());
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
r_53 = k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3();
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
let mut v_48: Tstrata_types_UiScreen;
let mut t_49: Tstrata_types_Result_e190b6db;
let mut r_52: Arc<Vec<Arc<String>>>;
v_48 = __f0.clone();
t_49 = k_strata_kernel_ui_route_params_e24cc4b6(v_48.f_0);
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_50: Arc<Vec<Arc<String>>>;
v_50 = __f0;
r_52 = k_std_array_concat_2da9cacc_u(v_50, v_48.f_5);
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
r_52 = v_48.f_5;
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
x_54 = k_std_set_of_array_7ceb5b19_u(t_47, r_53);
t_55 = k_std_map_entries_6e086e87(a2.f_5.clone());
t_56 = x_46;
t_58 = 0u64;
t_59 = (t_55.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ui.action_problems");
let mut t_57: Tstd_Tuple2_c93ae201;
let mut r_70: Arc<Vec<Arc<String>>>;
let mut x_71: Arc<Vec<Arc<String>>>;
let mut t_72: u8;
let mut r_148: Arc<Vec<Arc<String>>>;
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = t_55[__nm_ix(t_58)].clone();
{ let __nm_s = x_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_70 = t_56;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
let mut v_61: Tstd_Set_284063f7;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: u8;
let mut t_64: u8;
let mut r_69: Arc<Vec<Arc<String>>>;
v_61 = __f0.clone();
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_set_has_d3ea80de_u(t_62, v_61, t_57.f_0.clone());
t_64 = ((t_63) ^ (1u8));
if (t_64) != 0 {
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
t_65 = __nm_cat(x_0.clone(), &*{": fills "});
t_66 = __nm_cat(t_65, &*{t_57.f_0.clone()});
t_67 = __nm_cat(t_66, &*{", which is not an input of operation "});
t_68 = __nm_cat(t_67, &*{x_15.clone()});
r_69 = { let mut __t = t_56; let __v = t_68; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_69 = t_56;
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_std_str_starts_with_27c40306_u(t_57.f_1.clone(), __nm_t32fcd58128c29ae1());
if (t_72) != 0 {
r_148 = k_strata_kernel_ui_action_problems_80625eac_u_o1(t_57, x_31.clone(), x_71, x_0.clone());
} else {
r_148 = k_strata_kernel_ui_action_problems_80625eac_u_o2(t_57, x_54.clone(), x_71, x_0.clone(), a2.clone(), a0.clone(), x_2.clone());
}
t_56 = r_148;
t_58 = (t_58).wrapping_add(1u64);
}
x_149 = t_56;
{ let __nm_s = a2.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_156 = x_149;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_150: Arc<String>;
let mut t_151: Tstd_Option_ac72a09a;
let mut r_155: Arc<Vec<Arc<String>>>;
v_150 = __f0;
t_151 = k_strata_kernel_ui_line_problem_49f582c0_u(v_150, 0u8);
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_155 = x_149;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
v_152 = __f0;
t_153 = __nm_cat(x_0.clone(), &*{": its confirmation "});
t_154 = __nm_cat(t_153, &*{v_152});
r_155 = { let mut __t = x_149; let __v = t_154; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_155;
}
_ => {
__nm_trap();
}
}
}
x_157 = r_156;
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_0, a2.f_7, a3, x_157);
}

fn k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3, k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3__nm_init)) }

pub fn k_strata_kernel_ui_action_problems_80625eac_u_l_81(mut cp_82: Arc<String>, mut a0: Tstrata_types_UiField) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_82});
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_o0(mut a4: Tstd_Map_194482bc, mut v_32: Arc<String>, mut x_0: Arc<String>, mut x_22: Arc<Vec<Arc<String>>>, mut a2: Tstrata_types_UiAction) -> Arc<Vec<Arc<String>>> {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_f0cc04c6;
let mut r_44: Arc<Vec<Arc<String>>>;
let mut r_45: Arc<Vec<Arc<String>>>;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_fc764b6f_u(t_33, a4, v_32.clone());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f0cc04c6::C0 => {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
t_35 = __nm_cat(x_0, &*{": reads form "});
t_36 = __nm_cat(t_35, &*{v_32});
t_37 = __nm_cat(t_36, &*{", which is not a form of the tenant"});
r_44 = { let mut __t = x_22; let __v = t_37; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
let mut v_38: Tstrata_types_UiForm;
let mut t_39: u8;
let mut r_43: Arc<Vec<Arc<String>>>;
v_38 = __f0;
t_39 = __nm_seq(&*{v_38.f_0}, &*{a2.f_0});
if (t_39) != 0 {
r_43 = x_22;
} else {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_40 = __nm_cat(x_0, &*{": reads form "});
t_41 = __nm_cat(t_40, &*{v_32});
t_42 = __nm_cat(t_41, &*{", which is on another screen"});
r_43 = { let mut __t = x_22; let __v = t_42; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
return r_45;
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_o1(mut t_57: Tstd_Tuple2_c93ae201, mut x_31: Tstd_Option_f0cc04c6, mut x_71: Arc<Vec<Arc<String>>>, mut x_0: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: u64;
let mut x_79: Arc<String>;
let mut r_84: u8;
let mut r_90: Arc<Vec<Arc<String>>>;
let mut r_148: Arc<Vec<Arc<String>>>;
t_73 = Big::S(5i64);
t_74 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
t_75 = Big::S(5i64);
t_76 = __nm_bsub(t_74, t_75);
t_77 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), t_73.clone())) | (__nm_blt(__nm_bsub(t_77.clone(), t_73.clone()), t_76.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: range out of bounds"});
} else {
}
t_78 = (((__nm_btos(t_73.clone())) as u64)).wrapping_add(((__nm_btos(t_76.clone())) as u64));
if ((((((__nm_sbound(&*{t_57.f_1.clone()}, ((__nm_btos(t_73.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_57.f_1.clone()}, t_78)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: not on character boundaries"});
} else {
}
x_79 = __nm_sslice(&*{t_57.f_1.clone()}, ((__nm_btos(t_73)) as u64), ((__nm_btos(t_76)) as u64));
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
let mut v_80: Tstrata_types_UiForm;
let mut t_83: Arc<dyn Fn(Tstrata_types_UiField) -> u8>;
v_80 = __f0;
t_83 = { let __c0 = x_79; (Arc::new(move |_a0: Tstrata_types_UiField| -> u8 { k_strata_kernel_ui_action_problems_80625eac_u_l_81(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> u8>) };
r_84 = k_std_array_any_dd53b5a2_u(t_83, v_80.f_2);
}
_ => {
__nm_trap();
}
}
}
if (r_84) != 0 {
r_90 = x_71;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
t_85 = __nm_cat(x_0, &*{": fills "});
t_86 = __nm_cat(t_85, &*{t_57.f_0});
t_87 = __nm_cat(t_86, &*{" from "});
t_88 = __nm_cat(t_87, &*{t_57.f_1});
t_89 = __nm_cat(t_88, &*{", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>"});
r_90 = { let mut __t = x_71; let __v = t_89; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_148 = r_90;
return r_148;
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_o2(mut t_57: Tstd_Tuple2_c93ae201, mut x_54: Tstd_Set_284063f7, mut x_71: Arc<Vec<Arc<String>>>, mut x_0: Arc<String>, mut a2: Tstrata_types_UiAction, mut a0: Tstrata_types_TenantSchema, mut x_2: Tstd_Option_85c72a05) -> Arc<Vec<Arc<String>>> {
let mut t_91: u8;
let mut r_147: Arc<Vec<Arc<String>>>;
let mut r_148: Arc<Vec<Arc<String>>>;
t_91 = k_std_str_starts_with_27c40306_u(t_57.f_1.clone(), __nm_tbba5b4f85913a364());
if (t_91) != 0 {
let mut t_92: Big;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: Big;
let mut t_97: u64;
let mut x_98: Arc<String>;
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_100: u8;
let mut r_106: Arc<Vec<Arc<String>>>;
t_92 = Big::S(6i64);
t_93 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
t_94 = Big::S(6i64);
t_95 = __nm_bsub(t_93, t_94);
t_96 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
if (((__nm_blt(t_92.clone(), Big::S(0i64))) | (((__nm_blt(t_95.clone(), Big::S(0i64))) | (((__nm_blt(t_96.clone(), t_92.clone())) | (__nm_blt(__nm_bsub(t_96.clone(), t_92.clone()), t_95.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: range out of bounds"});
} else {
}
t_97 = (((__nm_btos(t_92.clone())) as u64)).wrapping_add(((__nm_btos(t_95.clone())) as u64));
if ((((((__nm_sbound(&*{t_57.f_1.clone()}, ((__nm_btos(t_92.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_57.f_1.clone()}, t_97)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: not on character boundaries"});
} else {
}
x_98 = __nm_sslice(&*{t_57.f_1.clone()}, ((__nm_btos(t_92)) as u64), ((__nm_btos(t_95)) as u64));
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_set_has_d3ea80de_u(t_99, x_54, x_98);
if (t_100) != 0 {
r_106 = x_71;
} else {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
t_101 = __nm_cat(x_0, &*{": fills "});
t_102 = __nm_cat(t_101, &*{t_57.f_0});
t_103 = __nm_cat(t_102, &*{" from "});
t_104 = __nm_cat(t_103, &*{t_57.f_1});
t_105 = __nm_cat(t_104, &*{", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>"});
r_106 = { let mut __t = x_71; let __v = t_105; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_147 = r_106;
} else {
let mut t_107: u8;
let mut r_146: Arc<Vec<Arc<String>>>;
t_107 = k_std_str_starts_with_27c40306_u(t_57.f_1.clone(), __nm_t74cb7eb7c1691907());
if (t_107) != 0 {
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u64;
let mut x_114: Arc<String>;
let mut r_140: Arc<Vec<Arc<String>>>;
t_108 = Big::S(4i64);
t_109 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
t_110 = Big::S(4i64);
t_111 = __nm_bsub(t_109, t_110);
t_112 = __nm_bofu(((__nm_sblen(&*{t_57.f_1.clone()})) as u128));
if (((__nm_blt(t_108.clone(), Big::S(0i64))) | (((__nm_blt(t_111.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), t_108.clone())) | (__nm_blt(__nm_bsub(t_112.clone(), t_108.clone()), t_111.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: range out of bounds"});
} else {
}
t_113 = (((__nm_btos(t_108.clone())) as u64)).wrapping_add(((__nm_btos(t_111.clone())) as u64));
if ((((((__nm_sbound(&*{t_57.f_1.clone()}, ((__nm_btos(t_108.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_57.f_1.clone()}, t_113)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{"str.slice: not on character boundaries"});
} else {
}
x_114 = __nm_sslice(&*{t_57.f_1.clone()}, ((__nm_btos(t_108)) as u64), ((__nm_btos(t_111)) as u64));
{ let __nm_s = a2.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
t_115 = __nm_cat(x_0, &*{": fills "});
t_116 = __nm_cat(t_115, &*{t_57.f_0});
t_117 = __nm_cat(t_116, &*{" from "});
t_118 = __nm_cat(t_117, &*{t_57.f_1});
t_119 = __nm_cat(t_118, &*{", but it is not a row action (set row to its list section)"});
r_140 = { let mut __t = x_71; let __v = t_119; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_120: Arc<String>;
let mut t_121: Tstd_Option_c8e7db2b;
let mut r_139: Arc<Vec<Arc<String>>>;
v_120 = __f0;
t_121 = k_strata_kernel_ui_row_fields_25a87092_u(a0, x_2, v_120.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8e7db2b::C0 => {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
t_122 = __nm_cat(x_0, &*{": its row "});
t_123 = __nm_cat(t_122, &*{v_120});
t_124 = __nm_cat(t_123, &*{" is not a section of its screen's view"});
r_139 = { let mut __t = x_71; let __v = t_124; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
let mut v_125: Tstd_Set_284063f7;
let mut t_126: u8;
let mut t_127: u8;
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: u8;
let mut t_130: u8;
let mut t_131: u8;
let mut r_138: Arc<Vec<Arc<String>>>;
v_125 = __f0;
t_126 = __nm_seq(&*{x_114.clone()}, &*{"id"});
t_127 = ((t_126) ^ (1u8));
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = k_std_set_has_d3ea80de_u(t_128, v_125, x_114);
t_130 = ((t_129) ^ (1u8));
t_131 = ((t_127) & (t_130));
if (t_131) != 0 {
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
t_132 = __nm_cat(x_0, &*{": fills "});
t_133 = __nm_cat(t_132, &*{t_57.f_0});
t_134 = __nm_cat(t_133, &*{" from "});
t_135 = __nm_cat(t_134, &*{t_57.f_1});
t_136 = __nm_cat(t_135, &*{", which is not a field of the object of "});
t_137 = __nm_cat(t_136, &*{v_120});
r_138 = { let mut __t = x_71; let __v = t_137; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_138 = x_71;
}
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
r_146 = r_140;
} else {
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
t_141 = __nm_cat(x_0, &*{": fills "});
t_142 = __nm_cat(t_141, &*{t_57.f_0});
t_143 = __nm_cat(t_142, &*{" from "});
t_144 = __nm_cat(t_143, &*{t_57.f_1});
t_145 = __nm_cat(t_144, &*{", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>"});
r_146 = { let mut __t = x_71; let __v = t_145; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_147 = r_146;
}
r_148 = r_147;
return r_148;
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut r_300: Tstd_Tuple2_19b4253f;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut v_253: Arc<String>;
let mut v_254: Tstrata_types_UiElement;
let mut r_256: Tstd_Map_074347ad;
let mut x_257: Tstd_Map_074347ad;
let mut t_258: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_259: Tstd_Map_074347ad;
let mut t_260: Arc<String>;
let mut t_261: Tstrata_types_Result_bf59562b;
let mut t_262: Tstd_Option_edc7e578;
let mut t_263: Tstrata_types_TenantSchema;
v_253 = __f0.clone();
v_254 = __f1.clone();
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_256 = k_std_map_empty_b421d5ee();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
let mut v_255: Tstd_Map_074347ad;
v_255 = __f0;
r_256 = v_255;
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
t_258 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_259 = k_std_map_insert_bf87ebe7_u(t_258, x_257, v_253.clone(), v_254);
t_260 = __nm_cat(__nm_tfdffe96f233aff75(), &*{v_253});
t_261 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_260)) };
t_262 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_259)) };
t_263 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: t_262, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_300 = Tstd_Tuple2_19b4253f { f_0: t_261, f_1: t_263 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut v_264: Arc<String>;
let mut r_267: u8;
let mut x_268: u8;
let mut r_276: Tstd_Option_edc7e578;
let mut x_277: Tstd_Option_edc7e578;
let mut r_283: Tstd_Tuple2_19b4253f;
v_264 = __f0.clone();
{ let __nm_s = a0.f_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_267 = 0u8;
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
let mut v_265: Tstd_Map_074347ad;
let mut t_266: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_265 = __f0.clone();
t_266 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_267 = k_std_map_has_31559845_u(t_266, v_265, v_264.clone());
}
_ => {
__nm_trap();
}
}
}
x_268 = r_267;
{ let __nm_s = a0.f_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_276 = __nm_c048e8696c1d96234();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
let mut v_269: Tstd_Map_074347ad;
let mut t_270: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_271: Tstd_Map_074347ad;
let mut t_272: Big;
let mut t_273: Big;
let mut t_274: u8;
let mut r_275: Tstd_Option_edc7e578;
v_269 = __f0.clone();
t_270 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_271 = k_std_map_remove_7860ebb6_u(t_270, v_269, v_264.clone());
t_272 = k_std_map_size_4db867b1(x_271.clone());
t_273 = Big::S(0i64);
t_274 = __nm_beq(t_272, t_273);
if (t_274) != 0 {
r_275 = __nm_c048e8696c1d96234();
} else {
r_275 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_271)) };
}
r_276 = r_275;
}
_ => {
__nm_trap();
}
}
}
x_277 = r_276;
if (x_268) != 0 {
let mut t_278: Arc<String>;
let mut t_279: Tstrata_types_Result_bf59562b;
let mut t_280: Tstrata_types_TenantSchema;
t_278 = __nm_cat(__nm_t41b8b298ca10a867(), &*{v_264});
t_279 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_278)) };
t_280 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: x_277, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_283 = Tstd_Tuple2_19b4253f { f_0: t_279, f_1: t_280 };
} else {
let mut t_281: Arc<String>;
let mut t_282: Tstrata_types_Result_bf59562b;
t_281 = __nm_cat(__nm_t03fcd3e3e43465e4(), &*{v_264});
t_282 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_281)) };
r_283 = Tstd_Tuple2_19b4253f { f_0: t_282, f_1: a0 };
}
r_300 = r_283;
}
_ => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_bf59562b;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(t_2, &*{" is not a change of an interface element"});
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_300 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
}
}
return r_300;
}

pub fn k_strata_kernel_ui_display_applies_8d387fe1_u(mut a0: Tstrata_types_UiDisplayType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut r_161: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiDisplayType::C2 => {
let mut r_20: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C3 => {
r_20 = 1u8;
}
_ => {
r_20 = 0u8;
}
}
}
r_161 = r_20;
}
__nm_Tstrata_types_UiDisplayType::C3 => {
let mut r_27: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 1u8;
}
_ => {
r_27 = 0u8;
}
}
}
r_161 = r_27;
}
__nm_Tstrata_types_UiDisplayType::C4 => {
let mut r_34: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_34 = 1u8;
}
_ => {
r_34 = 0u8;
}
}
}
r_161 = r_34;
}
__nm_Tstrata_types_UiDisplayType::C5 => {
let mut r_41: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_41 = 1u8;
}
_ => {
r_41 = 0u8;
}
}
}
r_161 = r_41;
}
__nm_Tstrata_types_UiDisplayType::C6 => {
let mut r_48: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_48 = 1u8;
}
_ => {
r_48 = 0u8;
}
}
}
r_161 = r_48;
}
__nm_Tstrata_types_UiDisplayType::C7 => {
let mut r_55: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_55 = 1u8;
}
_ => {
r_55 = 0u8;
}
}
}
r_161 = r_55;
}
__nm_Tstrata_types_UiDisplayType::C8 => {
let mut r_62: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_62 = 1u8;
}
_ => {
r_62 = 0u8;
}
}
}
r_161 = r_62;
}
__nm_Tstrata_types_UiDisplayType::C9 => {
let mut r_69: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C2 => {
r_69 = 1u8;
}
_ => {
r_69 = 0u8;
}
}
}
r_161 = r_69;
}
__nm_Tstrata_types_UiDisplayType::C13 => {
let mut r_97: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_97 = 1u8;
}
_ => {
r_97 = 0u8;
}
}
}
r_161 = r_97;
}
__nm_Tstrata_types_UiDisplayType::C14 => {
let mut r_111: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_100: Tstrata_types_FieldType;
let mut r_107: u8;
v_100 = __f0;
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_107 = 1u8;
}
_ => {
r_107 = 0u8;
}
}
}
r_111 = r_107;
}
_ => {
r_111 = 0u8;
}
}
}
r_161 = r_111;
}
__nm_Tstrata_types_UiDisplayType::C15 => {
let mut r_125: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_114: Tstrata_types_FieldType;
let mut r_121: u8;
v_114 = __f0;
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_121 = 1u8;
}
_ => {
r_121 = 0u8;
}
}
}
r_125 = r_121;
}
_ => {
r_125 = 0u8;
}
}
}
r_161 = r_125;
}
__nm_Tstrata_types_UiDisplayType::C16 => {
let mut r_132: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C7 => {
r_132 = 1u8;
}
_ => {
r_132 = 0u8;
}
}
}
r_161 = r_132;
}
__nm_Tstrata_types_UiDisplayType::C17 => {
let mut r_139: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_139 = 1u8;
}
_ => {
r_139 = 0u8;
}
}
}
r_161 = r_139;
}
__nm_Tstrata_types_UiDisplayType::C20 => {
let mut r_160: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_160 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_160 = 1u8;
}
_ => {
r_160 = 0u8;
}
}
}
r_161 = r_160;
}
_ => {
let mut r_6: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
r_161 = r_6;
}
}
}
return r_161;
}

pub fn k_strata_kernel_ui_element_745b5b04_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_1fb2d2eb {
let mut r_2: Tstd_Option_1fb2d2eb;
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_2 = __nm_c3dc184171d4d6159();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
let mut v_0: Tstd_Map_074347ad;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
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

pub fn k_strata_kernel_ui_elements_69a404f6(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut r_1: Arc<Vec<Tstd_Tuple2_8c469107>>;
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_1 = k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
let mut v_0: Tstd_Map_074347ad;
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

pub fn k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca() -> Arc<Vec<Tstd_Tuple2_8c469107>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca, k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca__nm_init)) }

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiForm, mut a3: Tstd_Map_2c3f6fe4, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Arc<String>;
let mut x_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: u8;
let mut t_4: u8;
let mut r_8: Arc<Vec<Arc<String>>>;
let mut x_9: Arc<Vec<Arc<String>>>;
let mut x_10: Tstd_Option_c8e7db2b;
let mut r_15: Arc<Vec<Arc<String>>>;
let mut x_16: Arc<Vec<Arc<String>>>;
let mut t_17: Tstd_Set_284063f7;
let mut t_18: Tstd_Tuple2_40db81b6;
let mut t_19: Tstd_Tuple2_40db81b6;
let mut t_21: u64;
let mut t_22: u64;
let mut x_88: Tstd_Tuple2_40db81b6;
let mut x_89: Arc<Vec<Arc<String>>>;
let mut t_90: Tstd_Option_ac72a09a;
let mut r_94: Arc<Vec<Arc<String>>>;
let mut x_95: Arc<Vec<Arc<String>>>;
x_0 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1.clone()});
x_1 = a2.f_1.f_0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_has_c9e11118_u(t_2, a3.clone(), a2.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_5 = __nm_cat(x_0.clone(), &*{": is on "});
t_6 = __nm_cat(t_5, &*{a2.f_0});
t_7 = __nm_cat(t_6, &*{", which is not a screen of the tenant"});
r_8 = { let mut __t = a4; let __v = t_7; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_8 = a4;
}
x_9 = r_8;
x_10 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0, x_1.clone());
{ let __nm_s = x_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_11 = __nm_cat(x_0.clone(), &*{": invokes operation "});
t_12 = __nm_cat(t_11, &*{x_1.clone()});
t_13 = __nm_cat(t_12, &*{", which the tenant does not define"});
r_15 = { let mut __t = x_9; let __v = t_13; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
r_15 = x_9;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = k_std_set_empty_f00da84b();
t_18 = Tstd_Tuple2_40db81b6 { f_0: t_17, f_1: x_16 };
t_19 = t_18;
t_21 = 0u64;
t_22 = (a2.f_2.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.ui.form_problems");
let mut t_20: Tstrata_types_UiField;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_25: u8;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_27: Tstd_Set_284063f7;
let mut t_28: u8;
let mut t_29: u8;
let mut r_34: Arc<Vec<Arc<String>>>;
let mut x_35: Arc<Vec<Arc<String>>>;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut x_41: Arc<Vec<Arc<String>>>;
let mut r_54: Arc<Vec<Arc<String>>>;
let mut x_55: Arc<Vec<Arc<String>>>;
let mut t_56: Tstd_Option_ac72a09a;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut r_65: u8;
let mut x_66: u8;
let mut r_86: Arc<Vec<Arc<String>>>;
let mut x_87: Arc<Vec<Arc<String>>>;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = a2.f_2[__nm_ix(t_21)].clone();
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_25 = k_std_set_has_d3ea80de_u(t_24, t_19.f_0.clone(), t_20.f_0.clone());
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_27 = k_std_set_insert_9d1a40e7_u(t_26, t_19.f_0, t_20.f_0.clone());
t_28 = k_strata_kernel_ui_is_name_a843a340(t_20.f_0.clone());
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_30 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1.clone()});
t_31 = __nm_cat(t_30, &*{", field "});
t_32 = __nm_cat(t_31, &*{t_20.f_0.clone()});
t_33 = __nm_cat(t_32, &*{": the name is not a name"});
r_34 = { let mut __t = t_19.f_1; let __v = t_33; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_34 = t_19.f_1;
}
x_35 = r_34;
if (x_25) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_36 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1.clone()});
t_37 = __nm_cat(t_36, &*{", field "});
t_38 = __nm_cat(t_37, &*{t_20.f_0.clone()});
t_39 = __nm_cat(t_38, &*{": two fields have this name"});
r_40 = { let mut __t = x_35; let __v = t_39; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_40 = x_35;
}
x_41 = r_40;
{ let __nm_s = x_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_54 = x_41;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
let mut v_42: Tstd_Set_284063f7;
v_42 = __f0.clone();
r_54 = k_strata_kernel_ui_form_problems_98cf43fe_u_o0(v_42, t_20.clone(), a1.clone(), x_1.clone(), x_41);
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = k_strata_kernel_ui_line_problem_49f582c0_u(t_20.f_2.clone(), 0u8);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_63 = x_55;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
v_57 = __f0;
t_58 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1.clone()});
t_59 = __nm_cat(t_58, &*{", field "});
t_60 = __nm_cat(t_59, &*{t_20.f_0.clone()});
t_61 = __nm_cat(t_60, &*{": its label "});
t_62 = __nm_cat(t_61, &*{v_57});
r_63 = { let mut __t = x_55; let __v = t_62; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
{ let __nm_s = t_20.f_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_UiControl::C4 => {
r_65 = 1u8;
}
__nm_Tstrata_types_UiControl::C5 => {
r_65 = 1u8;
}
_ => {
r_65 = 0u8;
}
}
}
x_66 = r_65;
{ let __nm_s = t_20.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
let mut r_71: Arc<Vec<Arc<String>>>;
if (x_66) != 0 {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
t_67 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1.clone()});
t_68 = __nm_cat(t_67, &*{", field "});
t_69 = __nm_cat(t_68, &*{t_20.f_0});
t_70 = __nm_cat(t_69, &*{": a select or radio has choices"});
r_71 = { let mut __t = x_64; let __v = t_70; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_71 = x_64;
}
r_86 = r_71;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
let mut v_72: Arc<Vec<Tstrata_types_UiOption>>;
v_72 = __f0.clone();
r_86 = k_strata_kernel_ui_form_problems_98cf43fe_u_o1(x_66, v_72, a1.clone(), t_20, x_64);
}
_ => {
__nm_trap();
}
}
}
x_87 = r_86;
t_19 = Tstd_Tuple2_40db81b6 { f_0: x_27, f_1: x_87 };
t_21 = (t_21).wrapping_add(1u64);
}
x_88 = t_19;
x_89 = x_88.f_1;
t_90 = k_strata_kernel_ui_line_problem_49f582c0_u(a2.f_3, 0u8);
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_94 = x_89;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
v_91 = __f0;
t_92 = __nm_cat(x_0.clone(), &*{": its button label "});
t_93 = __nm_cat(t_92, &*{v_91});
r_94 = { let mut __t = x_89; let __v = t_93; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_0, a2.f_4, a3, x_95);
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_o0(mut v_42: Tstd_Set_284063f7, mut t_20: Tstrata_types_UiField, mut a1: Arc<String>, mut x_1: Arc<String>, mut x_41: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: u8;
let mut t_45: u8;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut r_54: Arc<Vec<Arc<String>>>;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_set_has_d3ea80de_u(t_43, v_42, t_20.f_1.clone());
t_45 = ((t_44) ^ (1u8));
if (t_45) != 0 {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_46 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1});
t_47 = __nm_cat(t_46, &*{", field "});
t_48 = __nm_cat(t_47, &*{t_20.f_0});
t_49 = __nm_cat(t_48, &*{": fills "});
t_50 = __nm_cat(t_49, &*{t_20.f_1});
t_51 = __nm_cat(t_50, &*{", which is not an input of operation "});
t_52 = __nm_cat(t_51, &*{x_1});
r_53 = { let mut __t = x_41; let __v = t_52; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_53 = x_41;
}
r_54 = r_53;
return r_54;
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_o1(mut x_66: u8, mut v_72: Arc<Vec<Tstrata_types_UiOption>>, mut a1: Arc<String>, mut t_20: Tstrata_types_UiField, mut x_64: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_85: Arc<Vec<Arc<String>>>;
let mut r_86: Arc<Vec<Arc<String>>>;
if (x_66) != 0 {
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: u8;
let mut r_80: Arc<Vec<Arc<String>>>;
t_73 = __nm_bofu(((({v_72}.len() as u64)) as u128));
t_74 = Big::S(0i64);
t_75 = __nm_beq(t_73, t_74);
if (t_75) != 0 {
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
t_76 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1});
t_77 = __nm_cat(t_76, &*{", field "});
t_78 = __nm_cat(t_77, &*{t_20.f_0});
t_79 = __nm_cat(t_78, &*{": a select or radio has choices"});
r_80 = { let mut __t = x_64; let __v = t_79; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_80 = x_64;
}
r_85 = r_80;
} else {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
t_81 = __nm_cat(__nm_t725bc7d9adc09abf(), &*{a1});
t_82 = __nm_cat(t_81, &*{", field "});
t_83 = __nm_cat(t_82, &*{t_20.f_0});
t_84 = __nm_cat(t_83, &*{": only a select or radio has choices"});
r_85 = { let mut __t = x_64; let __v = t_84; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
r_86 = r_85;
return r_86;
}

pub fn k_strata_kernel_ui_forms_ec3a4667(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_194482bc {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_194482bc;
let mut t_2: Tstd_Map_194482bc;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_465ad479();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.forms");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_14: Tstd_Map_194482bc;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_8: Tstrata_types_UiForm;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_14 = k_std_map_insert_bdf083fa_u(t_9, t_2, t_3.f_0, v_8);
}
_ => {
r_14 = t_2;
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_is_name_a843a340(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_18: u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_18 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_17: u8;
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_17 = 0u8;
} else {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut t_9: u8;
let mut r_16: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
r_16 = 0u8;
} else {
let mut t_15: Arc<dyn Fn(u32) -> u8>;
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
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut t_14: u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_13 = (((a0) == (95u32)) as u8);
t_14 = ((t_12) | (t_13));
return ((t_11) | (t_14));
}

pub fn k_strata_kernel_ui_is_ui_change_cc0c8b0e(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut r_92: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
r_92 = 1u8;
}
_ => {
r_92 = 0u8;
}
}
}
return r_92;
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u(mut a0: Arc<String>, mut a1: u8) -> Tstd_Option_ac72a09a {
let mut t_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut t_5: u8;
let mut r_16: Tstd_Option_ac72a09a;
t_0 = ((a1) ^ (1u8));
t_1 = k_std_str_trim_f3b21b62(a0.clone());
t_2 = __nm_bofu(((__nm_sblen(&*{t_1})) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
t_5 = ((t_0) & (t_4));
if (t_5) != 0 {
r_16 = k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65();
} else {
let mut t_9: Arc<dyn Fn(u32) -> u8>;
let mut t_10: u8;
let mut r_15: Tstd_Option_ac72a09a;
t_9 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_line_problem_49f582c0_u_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_10 = k_std_str_any_chars_0109a723_u(a0.clone(), t_9);
if (t_10) != 0 {
r_15 = k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d();
} else {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_14: Tstd_Option_ac72a09a;
t_11 = k_strata_kernel_ui_MAX_TEXT_d209a6bf(0u8);
t_12 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_13 = __nm_blt(t_11, t_12);
if (t_13) != 0 {
r_14 = k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d();
} else {
r_14 = __nm_ce976b50b3a22bcf2();
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

fn k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t3da9cff22f0c449d())) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65, k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65__nm_init)) }

fn k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_te62ff13f4296eeff())) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d, k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d__nm_init)) }

fn k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t231a709046273357())) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d, k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d__nm_init)) }

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_l_6(mut a0: u32) -> u8 {
let mut t_7: u8;
let mut t_8: u8;
t_7 = (((a0) == (13u32)) as u8);
t_8 = (((a0) == (10u32)) as u8);
return ((t_7) | (t_8));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u(mut a0: Arc<String>, mut a1: Tstrata_types_UiLiveBinding, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_UiLiveEvent;
let mut x_3: Arc<Vec<Arc<String>>>;
let mut x_4: u8;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: u8;
let mut t_7: u8;
let mut r_11: Arc<Vec<Arc<String>>>;
let mut x_12: Arc<Vec<Arc<String>>>;
let mut r_43: Arc<Vec<Arc<String>>>;
x_0 = __nm_cat(__nm_t0a0f8f089d54d8fa(), &*{a0});
x_1 = a1.f_0;
x_2 = a1.f_1;
x_3 = a1.f_2;
x_4 = a1.f_3;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_std_map_has_c9e11118_u(t_5, a2, x_1.clone());
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_8 = __nm_cat(x_0.clone(), &*{": is on "});
t_9 = __nm_cat(t_8, &*{x_1});
t_10 = __nm_cat(t_9, &*{", which is not a screen of the tenant"});
r_11 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_11 = a3;
}
x_12 = r_11;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_15: u64;
let mut t_16: u64;
let mut x_28: Arc<Vec<Arc<String>>>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut r_35: Arc<Vec<Arc<String>>>;
t_13 = x_12;
t_15 = 0u64;
t_16 = (x_3.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ui.live_problems");
let mut t_14: Arc<String>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_21: Arc<Vec<Arc<String>>>;
let mut t_22: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_3[__nm_ix(t_15)].clone();
t_20 = { let __c0 = t_14.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_ui_live_problems_e534179e_u_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_21 = k_strata_kernel_ui_NOTICE_KINDS_269dba88(0u8);
t_22 = k_std_array_any_2cbde623_u(t_20, t_21);
if (t_22) != 0 {
r_27 = t_13;
} else {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_23 = __nm_cat(x_0.clone(), &*{": listens to the notice kind "});
t_24 = k_strata_kernel_debug_str_366768f8(t_14);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = __nm_cat(t_25, &*{", which the live protocol does not have"});
r_27 = { let mut __t = t_13; let __v = t_26; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
}
t_13 = r_27;
t_15 = (t_15).wrapping_add(1u64);
}
x_28 = t_13;
t_29 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_30 = Big::S(0i64);
t_31 = __nm_beq(t_29, t_30);
t_32 = ((x_4) ^ (1u8));
t_33 = ((t_31) & (t_32));
if (t_33) != 0 {
let mut t_34: Arc<String>;
t_34 = __nm_cat(x_0, &*{": listens to no notice"});
r_35 = { let mut __t = x_28; let __v = t_34; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_35 = x_28;
}
r_43 = r_35;
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: u8;
let mut r_42: Arc<Vec<Arc<String>>>;
t_36 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
t_39 = ((t_38) ^ (1u8));
t_40 = ((t_39) | (x_4));
if (t_40) != 0 {
let mut t_41: Arc<String>;
t_41 = __nm_cat(x_0, &*{": the end of a session is no notice, and names no notice kind or object"});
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

pub fn k_strata_kernel_ui_live_problems_e534179e_u_l_18(mut cp_19: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_19});
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiErrorMessage, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_6: Arc<Vec<Arc<String>>>;
let mut x_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_10: u64;
let mut t_11: u64;
let mut x_38: Arc<Vec<Arc<String>>>;
x_0 = __nm_cat(__nm_t766e66d8b8b33b76(), &*{a1});
t_1 = k_std_str_trim_f3b21b62(a2.f_2);
t_2 = __nm_bofu(((__nm_sblen(&*{t_1})) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
let mut t_5: Arc<String>;
t_5 = __nm_cat(x_0.clone(), &*{": has no text"});
r_6 = { let mut __t = a3; let __v = t_5; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
} else {
r_6 = a3;
}
x_7 = r_6;
t_8 = x_7;
t_10 = 0u64;
t_11 = (a2.f_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.ui.message_problems");
let mut t_9: Arc<String>;
let mut t_13: Tstd_Option_1fb2d2eb;
let mut r_37: Arc<Vec<Arc<String>>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = a2.f_5[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_ui_element_745b5b04_u(a0.clone(), t_9.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1fb2d2eb::C0 => {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_14 = __nm_cat(x_0.clone(), &*{": applies to "});
t_15 = __nm_cat(t_14, &*{t_9});
t_16 = __nm_cat(t_15, &*{", which is not a form or an action of the tenant"});
r_37 = { let mut __t = t_8; let __v = t_16; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
let mut v_17: Tstrata_types_UiElement;
let mut r_36: Arc<Vec<Arc<String>>>;
v_17 = __f0;
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
r_36 = t_8;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
r_36 = t_8;
}
_ => {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_19 = __nm_cat(x_0.clone(), &*{": applies to "});
t_20 = __nm_cat(t_19, &*{t_9});
t_21 = __nm_cat(t_20, &*{", which is not a form or an action of the tenant"});
r_36 = { let mut __t = t_8; let __v = t_21; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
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
t_8 = r_37;
t_10 = (t_10).wrapping_add(1u64);
}
x_38 = t_8;
return x_38;
}

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_c8e7db2b {
let mut r_14: Tstd_Option_c8e7db2b;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_14 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_0: Tstd_Map_4319e4a8;
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_TenantOperationId;
let mut t_3: Tstd_Option_113152d7;
let mut r_13: Tstd_Option_c8e7db2b;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_2 = Tstrata_types_TenantOperationId { f_0: a1 };
t_3 = k_std_map_get_086d788b_u(t_1, v_0, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_13 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_4: Tstrata_types_TenantOperationDef;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: u64;
let mut t_10: u64;
let mut t_12: Tstd_Set_284063f7;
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

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u_l_6(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u(mut a0: Arc<String>, mut a1: Tstrata_types_UiOutcome, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_8: Arc<Vec<Arc<String>>>;
let mut x_9: Arc<Vec<Arc<String>>>;
let mut r_16: Arc<Vec<Arc<String>>>;
let mut x_17: Arc<Vec<Arc<String>>>;
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_8 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: u8;
let mut t_3: u8;
let mut r_7: Arc<Vec<Arc<String>>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_c9e11118_u(t_1, a2, v_0.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
t_4 = __nm_cat(a0.clone(), &*{": navigates to "});
t_5 = __nm_cat(t_4, &*{v_0});
t_6 = __nm_cat(t_5, &*{", which is not a screen of the tenant"});
r_7 = { let mut __t = a3; let __v = t_6; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
} else {
r_7 = a3;
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
{ let __nm_s = a1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = x_9;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Tstd_Option_ac72a09a;
let mut r_15: Arc<Vec<Arc<String>>>;
v_10 = __f0;
t_11 = k_strata_kernel_ui_line_problem_49f582c0_u(v_10, 0u8);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = x_9;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_12 = __f0;
t_13 = __nm_cat(a0, &*{": its message after success "});
t_14 = __nm_cat(t_13, &*{v_12});
r_15 = { let mut __t = x_9; let __v = t_14; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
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
x_17 = r_16;
return x_17;
}

pub fn k_strata_kernel_ui_person_fields_d26a789e(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b1363a86 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_b1363a86;
let mut t_2: Tstd_Map_b1363a86;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_6bcee23c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.person_fields");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_29: Tstd_Map_b1363a86;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C5(__f0) => {
let mut v_12: Tstrata_types_UiPresentation;
let mut t_13: Arc<Vec<Tstd_Tuple2_36398dd8>>;
let mut t_14: Tstd_Map_b1363a86;
let mut t_16: u64;
let mut t_17: u64;
v_12 = __f0;
t_13 = k_std_map_entries_00560616(v_12.f_2);
t_14 = t_2;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.ui.person_fields");
let mut t_15: Tstd_Tuple2_36398dd8;
let mut t_19: Tstrata_types_UiDisplayType;
let mut t_20: Tstrata_types_UiDisplayType;
let mut t_21: u8;
let mut r_28: Tstd_Map_b1363a86;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0;
t_20 = __nm_c171b3e729f855ebf();
t_21 = k_strata_types_UiDisplayType_eq_a402c3a0_u(t_19, t_20);
if (t_21) != 0 {
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_9f8c6afd;
let mut x_24: Tstd_Set_9f8c6afd;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_26: Tstd_Set_9f8c6afd;
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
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
r_29 = t_2;
}
}
}
t_2 = r_29;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Option_15e9a4e0 { k_strata_kernel_ui_presentation_of_79e1ccba_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0>) };
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_3: Tstd_Option_15e9a4e0;
let mut t_4: Tstd_Option_15e9a4e0;
let mut t_6: u64;
let mut t_7: u64;
t_2 = k_strata_kernel_ui_elements_69a404f6(cp_1);
t_3 = __nm_c43870dcc4c5d3134();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.ui.presentation_of");
let mut t_5: Tstd_Tuple2_8c469107;
let mut r_19: Tstd_Option_15e9a4e0;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
let mut r_17: Tstd_Option_15e9a4e0;
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C5(__f0) => {
let mut v_14: Tstrata_types_UiPresentation;
let mut t_15: u8;
let mut r_16: Tstd_Option_15e9a4e0;
v_14 = __f0;
t_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0.clone(), a0.clone());
if (t_15) != 0 {
r_16 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_14)) };
} else {
r_16 = __nm_c43870dcc4c5d3134();
}
r_17 = r_16;
}
_ => {
r_17 = __nm_c43870dcc4c5d3134();
}
}
}
r_19 = r_17;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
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
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Option_15e9a4e0;
let mut t_2: Tstd_Option_15e9a4e0;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = __nm_c43870dcc4c5d3134();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.presentation_of");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_17: Tstd_Option_15e9a4e0;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
let mut r_15: Tstd_Option_15e9a4e0;
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C5(__f0) => {
let mut v_12: Tstrata_types_UiPresentation;
let mut t_13: u8;
let mut r_14: Tstd_Option_15e9a4e0;
v_12 = __f0;
t_13 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_12.f_0.clone(), a1.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_12)) };
} else {
r_14 = __nm_c43870dcc4c5d3134();
}
r_15 = r_14;
}
_ => {
r_15 = __nm_c43870dcc4c5d3134();
}
}
}
r_17 = r_15;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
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

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiPresentation, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_40db81b6 {
let mut x_0: Arc<String>;
let mut x_1: Tstrata_types_ObjectTypeId;
let mut x_2: Tstd_Option_e67dac91;
let mut x_3: Tstd_Map_b6eb4a85;
let mut x_4: Tstd_Map_8000f1a8;
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_c840c1c2;
let mut r_113: Tstd_Tuple2_40db81b6;
x_0 = __nm_cat(__nm_tcc0df3ef2c70d8fb(), &*{a1});
x_1 = a2.f_0;
x_2 = a2.f_1;
x_3 = a2.f_2;
x_4 = a0.f_1;
t_5 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_72d7be2b_u(t_5, x_4, x_1.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<Vec<Arc<String>>>;
t_7 = __nm_cat(__nm_tdc70660c456d71c5(), &*{x_0});
t_8 = __nm_cat(t_7, &*{": describes "});
t_9 = __nm_cat(t_8, &*{x_1.f_0});
t_10 = __nm_cat(t_9, &*{", which is not an object type of the tenant"});
t_11 = { let mut __t = a4; let __v = t_10; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
r_113 = Tstd_Tuple2_40db81b6 { f_0: a3, f_1: t_11 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_12: Tstrata_types_ObjectTypeDef;
v_12 = __f0;
r_113 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_o0(x_1, v_12, a3, x_0, a4, x_2, x_3);
}
_ => {
__nm_trap();
}
}
}
return r_113;
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_o0(mut x_1: Tstrata_types_ObjectTypeId, mut v_12: Tstrata_types_ObjectTypeDef, mut a3: Tstd_Set_284063f7, mut x_0: Arc<String>, mut a4: Arc<Vec<Arc<String>>>, mut x_2: Tstd_Option_e67dac91, mut x_3: Tstd_Map_b6eb4a85) -> Tstd_Tuple2_40db81b6 {
let mut x_13: Arc<String>;
let mut x_14: Tstd_Map_32c06dab;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_16: Tstd_Set_284063f7;
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: u8;
let mut r_23: Arc<Vec<Arc<String>>>;
let mut x_24: Arc<Vec<Arc<String>>>;
let mut r_47: Arc<Vec<Arc<String>>>;
let mut x_48: Arc<Vec<Arc<String>>>;
let mut t_49: Arc<Vec<Tstd_Tuple2_36398dd8>>;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_52: u64;
let mut t_53: u64;
let mut x_112: Arc<Vec<Arc<String>>>;
let mut r_113: Tstd_Tuple2_40db81b6;
x_13 = x_1.f_0;
x_14 = v_12.f_2;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_16 = k_std_set_insert_9d1a40e7_u(t_15, a3.clone(), x_13.clone());
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_set_has_d3ea80de_u(t_17, a3, x_13.clone());
if (t_18) != 0 {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_19 = __nm_cat(__nm_t6a8030def574caa1(), &*{x_0.clone()});
t_20 = __nm_cat(t_19, &*{": "});
t_21 = __nm_cat(t_20, &*{x_13.clone()});
t_22 = __nm_cat(t_21, &*{" already has a presentation; an object type has one"});
r_23 = { let mut __t = a4; let __v = t_22; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
} else {
r_23 = a4;
}
x_24 = r_23;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_47 = x_24;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_25: Tstrata_types_FieldId;
v_25 = __f0;
r_47 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_o1(x_14.clone(), v_25, x_0.clone(), x_13.clone(), x_24);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = k_std_map_entries_00560616(x_3);
t_50 = x_48;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.ui.presentation_problems");
let mut t_51: Tstd_Tuple2_36398dd8;
let mut x_55: Tstrata_types_UiDisplayType;
let mut x_56: Arc<String>;
let mut t_57: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_58: Tstd_Option_0e9265c3;
let mut r_111: Arc<Vec<Arc<String>>>;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
x_55 = t_51.f_1.f_0;
x_56 = t_51.f_0.f_0.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_58 = k_std_map_get_57f6cd71_u(t_57, x_14.clone(), t_51.f_0);
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_111 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_o2(x_56, x_55, t_50, x_0.clone(), x_13.clone());
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_98: Tstrata_types_FieldDef;
v_98 = __f0;
r_111 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_o3(x_55, v_98, t_50, x_0.clone(), x_56);
}
_ => {
__nm_trap();
}
}
}
t_50 = r_111;
t_52 = (t_52).wrapping_add(1u64);
}
x_112 = t_50;
r_113 = Tstd_Tuple2_40db81b6 { f_0: x_16, f_1: x_112 };
return r_113;
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_o1(mut x_14: Tstd_Map_32c06dab, mut v_25: Tstrata_types_FieldId, mut x_0: Arc<String>, mut x_13: Arc<String>, mut x_24: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_27: Tstd_Option_0e9265c3;
let mut r_46: Arc<Vec<Arc<String>>>;
let mut r_47: Arc<Vec<Arc<String>>>;
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = k_std_map_get_57f6cd71_u(t_26, x_14, v_25.clone());
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_28 = __nm_cat(__nm_t35f2f16f6502fd2a(), &*{x_0});
t_29 = __nm_cat(t_28, &*{": takes its title from "});
t_30 = __nm_cat(t_29, &*{v_25.f_0});
t_31 = __nm_cat(t_30, &*{", which is not a field of "});
t_32 = __nm_cat(t_31, &*{x_13});
r_46 = { let mut __t = x_24; let __v = t_32; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_33: Tstrata_types_FieldDef;
let mut r_40: u8;
let mut r_45: Arc<Vec<Arc<String>>>;
v_33 = __f0;
{ let __nm_s = v_33.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_40 = 1u8;
}
_ => {
r_40 = 0u8;
}
}
}
if (r_40) != 0 {
r_45 = x_24;
} else {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_41 = __nm_cat(__nm_t22fb65d51914f615(), &*{x_0});
t_42 = __nm_cat(t_41, &*{": takes its title from "});
t_43 = __nm_cat(t_42, &*{v_25.f_0});
t_44 = __nm_cat(t_43, &*{", which is not a string field"});
r_45 = { let mut __t = x_24; let __v = t_44; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
return r_47;
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_o2(mut x_56: Arc<String>, mut x_55: Tstrata_types_UiDisplayType, mut t_50: Arc<Vec<Arc<String>>>, mut x_0: Arc<String>, mut x_13: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_59: u8;
let mut r_97: Arc<Vec<Arc<String>>>;
let mut r_111: Arc<Vec<Arc<String>>>;
t_59 = __nm_seq(&*{x_56.clone()}, &*{"created_by"});
if (t_59) != 0 {
let mut t_60: Tstrata_types_UiDisplayType;
let mut t_61: u8;
let mut r_71: Arc<Vec<Arc<String>>>;
t_60 = __nm_c171b3e729f855ebf();
t_61 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_55.clone(), t_60);
if (t_61) != 0 {
r_71 = t_50;
} else {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
t_62 = __nm_cat(__nm_t6a44189ec214f150(), &*{x_0});
t_63 = __nm_cat(t_62, &*{": "});
t_64 = __nm_cat(t_63, &*{x_56});
t_65 = __nm_cat(t_64, &*{" is "});
t_66 = __nm_cat(t_65, &*{"a system attribute"});
t_67 = __nm_cat(t_66, &*{", to which the display type "});
t_68 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_55);
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = __nm_cat(t_69, &*{" does not apply"});
r_71 = { let mut __t = t_50; let __v = t_70; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_97 = r_71;
} else {
let mut t_72: u8;
let mut t_73: u8;
let mut t_74: u8;
let mut r_96: Arc<Vec<Arc<String>>>;
t_72 = __nm_seq(&*{x_56.clone()}, &*{"created_at"});
t_73 = __nm_seq(&*{x_56.clone()}, &*{"updated_at"});
t_74 = ((t_72) | (t_73));
if (t_74) != 0 {
let mut t_75: Tstrata_types_UiDisplayType;
let mut t_76: u8;
let mut t_77: Tstrata_types_UiDisplayType;
let mut t_78: u8;
let mut t_79: u8;
let mut r_89: Arc<Vec<Arc<String>>>;
t_75 = __nm_cb797d007ba873053();
t_76 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_55.clone(), t_75);
t_77 = __nm_ccfa2e0e607dcfe41();
t_78 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_55.clone(), t_77);
t_79 = ((t_76) | (t_78));
if (t_79) != 0 {
r_89 = t_50;
} else {
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_80 = __nm_cat(__nm_t6a44189ec214f150(), &*{x_0});
t_81 = __nm_cat(t_80, &*{": "});
t_82 = __nm_cat(t_81, &*{x_56});
t_83 = __nm_cat(t_82, &*{" is "});
t_84 = __nm_cat(t_83, &*{"a system attribute"});
t_85 = __nm_cat(t_84, &*{", to which the display type "});
t_86 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_55);
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_87, &*{" does not apply"});
r_89 = { let mut __t = t_50; let __v = t_88; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_96 = r_89;
} else {
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
t_90 = __nm_cat(__nm_t35f2f16f6502fd2a(), &*{x_0});
t_91 = __nm_cat(t_90, &*{": declares "});
t_92 = __nm_cat(t_91, &*{x_56});
t_93 = __nm_cat(t_92, &*{", which "});
t_94 = __nm_cat(t_93, &*{x_13});
t_95 = __nm_cat(t_94, &*{" does not have"});
r_96 = { let mut __t = t_50; let __v = t_95; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_97 = r_96;
}
r_111 = r_97;
return r_111;
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_o3(mut x_55: Tstrata_types_UiDisplayType, mut v_98: Tstrata_types_FieldDef, mut t_50: Arc<Vec<Arc<String>>>, mut x_0: Arc<String>, mut x_56: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_99: u8;
let mut r_110: Arc<Vec<Arc<String>>>;
let mut r_111: Arc<Vec<Arc<String>>>;
t_99 = k_strata_kernel_ui_display_applies_8d387fe1_u(x_55.clone(), v_98.f_2.clone());
if (t_99) != 0 {
r_110 = t_50;
} else {
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
t_100 = __nm_cat(__nm_t6a44189ec214f150(), &*{x_0});
t_101 = __nm_cat(t_100, &*{": "});
t_102 = __nm_cat(t_101, &*{x_56});
t_103 = __nm_cat(t_102, &*{" is "});
t_104 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_98.f_2);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_105, &*{", to which the display type "});
t_107 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_55);
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = __nm_cat(t_108, &*{" does not apply"});
r_110 = { let mut __t = t_50; let __v = t_109; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_ui_problems_8fa4825d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_f7883c28;
let mut t_2: Tstd_Set_284063f7;
let mut t_3: Tstd_Tuple3_d3bc1f12;
let mut t_4: Tstd_Tuple3_d3bc1f12;
let mut t_6: u64;
let mut t_7: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_e9a3753c();
t_2 = k_std_set_empty_f00da84b();
t_3 = Tstd_Tuple3_d3bc1f12 { f_0: t_1, f_1: t_2, f_2: a1 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.ui.problems");
let mut t_5: Tstd_Tuple2_8c469107;
let mut t_9: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut r_31: Tstd_Tuple3_d3bc1f12;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_0[__nm_ix(t_6)].clone();
t_9 = k_strata_kernel_ui_is_name_a843a340(t_5.f_0.clone());
if (t_9) != 0 {
r_13 = t_4.f_2;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_10 = k_strata_kernel_debug_str_366768f8(t_5.f_0.clone());
t_11 = __nm_cat(__nm_t0610bac91f5c0e7f(), &*{t_10});
t_12 = __nm_cat(t_11, &*{": an id is lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes"});
r_13 = { let mut __t = t_4.f_2; let __v = t_12; __nm_push("strata.kernel.ui.problems", &mut __t, __v); __t };
}
x_14 = r_13;
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_15: Tstrata_types_UiScreen;
let mut t_16: Tstd_Tuple2_eea98499;
v_15 = __f0;
t_16 = k_strata_kernel_ui_screen_problems_05cc8810_u(a0.clone(), t_5.f_0, v_15, t_4.f_0, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_16.f_0, f_1: t_4.f_1, f_2: t_16.f_1 };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_17: Tstrata_types_UiForm;
let mut t_18: Tstd_Map_2c3f6fe4;
let mut t_19: Arc<Vec<Arc<String>>>;
v_17 = __f0;
t_18 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_19 = k_strata_kernel_ui_form_problems_98cf43fe_u(a0.clone(), t_5.f_0, v_17, t_18, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_19 };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_20: Tstrata_types_UiAction;
let mut t_21: Tstd_Map_2c3f6fe4;
let mut t_22: Tstd_Map_194482bc;
let mut t_23: Arc<Vec<Arc<String>>>;
v_20 = __f0;
t_21 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_22 = k_strata_kernel_ui_forms_ec3a4667(a0.clone());
t_23 = k_strata_kernel_ui_action_problems_80625eac_u(a0.clone(), t_5.f_0, v_20, t_21, t_22, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_23 };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
let mut v_24: Tstrata_types_UiLiveBinding;
let mut t_25: Tstd_Map_2c3f6fe4;
let mut t_26: Arc<Vec<Arc<String>>>;
v_24 = __f0;
t_25 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_26 = k_strata_kernel_ui_live_problems_e534179e_u(t_5.f_0, v_24, t_25, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_26 };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
let mut v_27: Tstrata_types_UiErrorMessage;
let mut t_28: Arc<Vec<Arc<String>>>;
v_27 = __f0;
t_28 = k_strata_kernel_ui_message_problems_3e8749d8_u(a0.clone(), t_5.f_0, v_27, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_28 };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
let mut v_29: Tstrata_types_UiPresentation;
let mut t_30: Tstd_Tuple2_40db81b6;
v_29 = __f0;
t_30 = k_strata_kernel_ui_presentation_problems_578e7ff2_u(a0.clone(), t_5.f_0, v_29, t_4.f_1, x_14);
r_31 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_30.f_0, f_2: t_30.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_31;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_2;
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6(mut a0: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut t_0: u8;
let mut r_16: Tstrata_types_Result_e190b6db;
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t1e6a7ad1038bccc8());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_12: Tstrata_types_Result_e190b6db;
t_1 = Big::S(1i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*{"str.slice: range out of bounds"});
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*{"str.slice: not on character boundaries"});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
t_8 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
r_12 = k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b();
} else {
let mut t_11: Arc<Vec<Arc<String>>>;
t_11 = k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44();
r_12 = k_strata_kernel_ui_route_params_loop0_0980d684_u(a0, x_7, t_11);
}
r_16 = r_12;
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_13 = k_strata_kernel_debug_str_366768f8(a0);
t_14 = __nm_cat(__nm_t5631bd8774c8cf8b(), &*{t_13});
t_15 = __nm_cat(t_14, &*{" does not begin with /"});
r_16 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_15)) };
}
return r_16;
}

fn k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b, k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b__nm_init)) }

fn k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44, k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44__nm_init)) }

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u(mut a0: Arc<String>, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_e190b6db {
'l_tail: loop {
__nm_tick("strata.kernel.ui.route_params/loop0");
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Arc<String>;
let mut x_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u64;
let mut x_16: Arc<String>;
let mut t_17: u8;
let mut r_53: Tstrata_types_Result_e190b6db;
let mut x_54: Tstrata_types_Result_e190b6db;
let mut r_60: Tstrata_types_Result_e190b6db;
x_0 = k_std_str_find_f01bda8b_u(a1.clone(), __nm_t1e6a7ad1038bccc8());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_6 = a1.clone();
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u64;
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
r_6 = __nm_sslice(&*{a1.clone()}, ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
}
x_7 = r_6;
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_0.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_11 = __nm_bsub(t_10, x_0.clone());
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_16 = __nm_sslice(&*{a1}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = k_std_str_starts_with_27c40306_u(x_7.clone(), __nm_t51426dc2863367d8());
if (t_17) != 0 {
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u64;
let mut x_24: Arc<String>;
let mut t_25: u8;
let mut r_33: Tstrata_types_Result_e190b6db;
t_18 = Big::S(1i64);
t_19 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_20 = Big::S(1i64);
t_21 = __nm_bsub(t_19, t_20);
t_22 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_18.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_18.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_23 = (((__nm_btos(t_18.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*{x_7.clone()}, ((__nm_btos(t_18.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_7.clone()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_24 = __nm_sslice(&*{x_7}, ((__nm_btos(t_18)) as u64), ((__nm_btos(t_21)) as u64));
t_25 = k_strata_kernel_ui_is_name_a843a340(x_24.clone());
if (t_25) != 0 {
let mut t_26: Arc<Vec<Arc<String>>>;
t_26 = { let mut __t = a2; let __v = x_24; __nm_push("strata.kernel.ui.route_params/loop0", &mut __t, __v); __t };
r_33 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_26)) };
} else {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_27 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_28 = __nm_cat(__nm_t5631bd8774c8cf8b(), &*{t_27});
t_29 = __nm_cat(t_28, &*{" has the parameter "});
t_30 = k_strata_kernel_debug_str_366768f8(x_24);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = __nm_cat(t_31, &*{", which is not a name"});
r_33 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_32)) };
}
r_53 = r_33;
} else {
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_45: u8;
let mut r_52: Tstrata_types_Result_e190b6db;
t_34 = Big::S(0i64);
t_35 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
let mut t_44: Arc<dyn Fn(u32) -> u8>;
t_44 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_route_params_loop0_0980d684_u_l_37(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_45 = k_std_str_all_chars_2cab6ee1_u(x_7.clone(), t_44);
} else {
r_45 = 0u8;
}
if (r_45) != 0 {
r_52 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(a2)) };
} else {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
t_46 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_47 = __nm_cat(__nm_t5631bd8774c8cf8b(), &*{t_46});
t_48 = __nm_cat(t_47, &*{" has the segment "});
t_49 = k_strata_kernel_debug_str_366768f8(x_7);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = __nm_cat(t_50, &*{", which is not lower-case letters, digits, - and _"});
r_52 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_51)) };
}
r_53 = r_52;
}
x_54 = r_53;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_55: Arc<Vec<Arc<String>>>;
let mut t_56: Big;
let mut t_57: u8;
let mut r_58: Tstrata_types_Result_e190b6db;
v_55 = __f0;
t_56 = Big::S(0i64);
t_57 = __nm_blt(x_0, t_56);
if (t_57) != 0 {
r_58 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(v_55)) };
} else {
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Arc<String>;
let mut tcp_a2: Arc<Vec<Arc<String>>>;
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
let mut v_59: Arc<String>;
v_59 = __f0;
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
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: u8;
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
t_38 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_39 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_40 = (((a0) == (45u32)) as u8);
t_41 = (((a0) == (95u32)) as u8);
t_42 = ((t_40) | (t_41));
t_43 = ((t_39) | (t_42));
return ((t_38) | (t_43));
}

pub fn k_strata_kernel_ui_row_fields_25a87092_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_85c72a05, mut a2: Arc<String>) -> Tstd_Option_c8e7db2b {
let mut r_26: Tstd_Option_c8e7db2b;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85c72a05::C0 => {
r_26 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
let mut v_0: Tstrata_types_UiScreen;
let mut t_1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_7596ef2f;
let mut r_25: Tstd_Option_c8e7db2b;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_da988c1c_u(t_1, a0.f_9, v_0.f_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_25 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_3: Tstrata_types_ViewDef;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstd_Option_52fe7aae;
let mut r_24: Tstd_Option_c8e7db2b;
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_ab55f9eb_u(t_4, v_3.f_3, a2);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
r_24 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
let mut v_6: Tstrata_types_ViewSection;
let mut t_7: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Option_deb6976a;
let mut r_23: Tstd_Option_c8e7db2b;
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_44a7418e_u(t_7, a0.f_8, v_6.f_0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_23 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_9: Tstrata_types_QueryDef;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_c840c1c2;
let mut r_22: Tstd_Option_c8e7db2b;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_72d7be2b_u(t_10, a0.f_1, v_9.f_1);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_22 = __nm_c6c29b5aae6de8959();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_12: Tstrata_types_ObjectTypeDef;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_18: u64;
let mut t_19: u64;
let mut t_21: Tstd_Set_284063f7;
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

pub fn k_strata_kernel_ui_row_fields_25a87092_u_l_15(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiScreen, mut a3: Tstd_Map_f7883c28, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_eea98499 {
let mut x_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_ViewId;
let mut x_3: Arc<String>;
let mut x_4: Arc<Vec<Arc<String>>>;
let mut x_5: Tstd_Map_2cf67cf9;
let mut t_6: Tstrata_types_Result_e190b6db;
let mut r_11: Arc<Vec<Arc<String>>>;
let mut x_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_14: Tstd_Option_ac72a09a;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_16: Tstd_Map_f7883c28;
let mut r_23: Arc<Vec<Arc<String>>>;
let mut x_24: Arc<Vec<Arc<String>>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_26: Tstd_Option_7596ef2f;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut x_41: Arc<Vec<Arc<String>>>;
let mut t_42: Tstd_Option_ac72a09a;
let mut r_46: Arc<Vec<Arc<String>>>;
let mut x_47: Arc<Vec<Arc<String>>>;
let mut t_48: Arc<Vec<Arc<String>>>;
let mut t_50: u64;
let mut t_51: u64;
let mut x_59: Arc<Vec<Arc<String>>>;
x_0 = __nm_cat(__nm_t01a4593dacf7b512(), &*{a1.clone()});
x_1 = a2.f_0;
x_2 = a2.f_1;
x_3 = a2.f_2;
x_4 = a2.f_5;
x_5 = a0.f_9;
t_6 = k_strata_kernel_ui_route_params_e24cc4b6(x_1.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
r_11 = a4;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
v_8 = __f0;
t_9 = __nm_cat(x_0.clone(), &*{": "});
t_10 = __nm_cat(t_9, &*{v_8});
r_11 = { let mut __t = a4; let __v = t_10; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_14 = k_std_map_get_463cc6c6_u(t_13, a3.clone(), x_1.clone());
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_16 = k_std_map_insert_4382fd7b_u(t_15, a3, x_1.clone(), a1);
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_17 = __f0;
t_18 = __nm_cat(x_0.clone(), &*{": answers "});
t_19 = __nm_cat(t_18, &*{x_1.clone()});
t_20 = __nm_cat(t_19, &*{", which screen "});
t_21 = __nm_cat(t_20, &*{v_17});
t_22 = __nm_cat(t_21, &*{" answers too"});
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
t_27 = __nm_cat(x_0.clone(), &*{": shows view "});
t_28 = __nm_cat(t_27, &*{x_2.f_0});
t_29 = __nm_cat(t_28, &*{", which the tenant does not define"});
r_40 = { let mut __t = x_24; let __v = t_29; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_30: Tstrata_types_ViewDef;
let mut x_31: Arc<String>;
let mut t_32: u8;
let mut r_39: Arc<Vec<Arc<String>>>;
v_30 = __f0;
x_31 = v_30.f_1;
t_32 = __nm_seq(&*{x_31.clone()}, &*{x_1.clone()});
if (t_32) != 0 {
r_39 = x_24;
} else {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
t_33 = __nm_cat(x_0.clone(), &*{": answers "});
t_34 = __nm_cat(t_33, &*{x_1});
t_35 = __nm_cat(t_34, &*{", but its view "});
t_36 = __nm_cat(t_35, &*{x_2.f_0});
t_37 = __nm_cat(t_36, &*{" answers "});
t_38 = __nm_cat(t_37, &*{x_31});
r_39 = { let mut __t = x_24; let __v = t_38; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
x_41 = r_40;
t_42 = k_strata_kernel_ui_line_problem_49f582c0_u(x_3, 1u8);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_46 = x_41;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_43 = __f0;
t_44 = __nm_cat(x_0.clone(), &*{": its title "});
t_45 = __nm_cat(t_44, &*{v_43});
r_46 = { let mut __t = x_41; let __v = t_45; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
t_48 = x_47;
t_50 = 0u64;
t_51 = (x_4.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.ui.screen_problems");
let mut t_49: Arc<String>;
let mut t_53: u8;
let mut r_58: Arc<Vec<Arc<String>>>;
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = x_4[__nm_ix(t_50)].clone();
t_53 = k_strata_kernel_ui_is_name_a843a340(t_49.clone());
if (t_53) != 0 {
r_58 = t_48;
} else {
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
t_54 = __nm_cat(x_0.clone(), &*{": the query parameter "});
t_55 = k_strata_kernel_debug_str_366768f8(t_49);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_cat(t_56, &*{" is not a name"});
r_58 = { let mut __t = t_48; let __v = t_57; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
t_48 = r_58;
t_50 = (t_50).wrapping_add(1u64);
}
x_59 = t_48;
return Tstd_Tuple2_eea98499 { f_0: x_16, f_1: x_59 };
}

pub fn k_strata_kernel_ui_screens_d67afed6(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_2c3f6fe4 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_2c3f6fe4;
let mut t_2: Tstd_Map_2c3f6fe4;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_71813787();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.screens");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_14: Tstd_Map_2c3f6fe4;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_7: Tstrata_types_UiScreen;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_14 = k_std_map_insert_b7f161c6_u(t_8, t_2, t_3.f_0, v_7);
}
_ => {
r_14 = t_2;
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

struct __nm_Ks {
__nm_c048e8696c1d96234: std::cell::RefCell<Option<Tstd_Option_edc7e578>>,
__nm_c171b3e729f855ebf: std::cell::RefCell<Option<Tstrata_types_UiDisplayType>>,
__nm_c3dc184171d4d6159: std::cell::RefCell<Option<Tstd_Option_1fb2d2eb>>,
__nm_c43870dcc4c5d3134: std::cell::RefCell<Option<Tstd_Option_15e9a4e0>>,
__nm_c6c29b5aae6de8959: std::cell::RefCell<Option<Tstd_Option_c8e7db2b>>,
__nm_cb797d007ba873053: std::cell::RefCell<Option<Tstrata_types_UiDisplayType>>,
__nm_ccfa2e0e607dcfe41: std::cell::RefCell<Option<Tstrata_types_UiDisplayType>>,
__nm_cd01b460db30a5fa8: std::cell::RefCell<Option<Tstd_Option_f0cc04c6>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t01a4593dacf7b512: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03fcd3e3e43465e4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0610bac91f5c0e7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0a0f8f089d54d8fa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e6a7ad1038bccc8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t22fb65d51914f615: std::cell::RefCell<Option<Arc<String>>>,
__nm_t231a709046273357: std::cell::RefCell<Option<Arc<String>>>,
__nm_t275c2923bc9b7697: std::cell::RefCell<Option<Arc<String>>>,
__nm_t32fcd58128c29ae1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35f2f16f6502fd2a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3da9cff22f0c449d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t41b8b298ca10a867: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5631bd8774c8cf8b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a44189ec214f150: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a8030def574caa1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t705564b09eaeacb4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t725bc7d9adc09abf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74cb7eb7c1691907: std::cell::RefCell<Option<Arc<String>>>,
__nm_t766e66d8b8b33b76: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92e820615df0b02c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t94f2839175c1121d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9fdcb9292453770: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbba5b4f85913a364: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc0df3ef2c70d8fb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc70660c456d71c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_te62ff13f4296eeff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfdffe96f233aff75: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_8c469107>>>>,
k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c048e8696c1d96234: std::cell::RefCell::new(None), __nm_c171b3e729f855ebf: std::cell::RefCell::new(None), __nm_c3dc184171d4d6159: std::cell::RefCell::new(None), __nm_c43870dcc4c5d3134: std::cell::RefCell::new(None), __nm_c6c29b5aae6de8959: std::cell::RefCell::new(None), __nm_cb797d007ba873053: std::cell::RefCell::new(None), __nm_ccfa2e0e607dcfe41: std::cell::RefCell::new(None), __nm_cd01b460db30a5fa8: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t01a4593dacf7b512: std::cell::RefCell::new(None), __nm_t03fcd3e3e43465e4: std::cell::RefCell::new(None), __nm_t0610bac91f5c0e7f: std::cell::RefCell::new(None), __nm_t0a0f8f089d54d8fa: std::cell::RefCell::new(None), __nm_t1e6a7ad1038bccc8: std::cell::RefCell::new(None), __nm_t22fb65d51914f615: std::cell::RefCell::new(None), __nm_t231a709046273357: std::cell::RefCell::new(None), __nm_t275c2923bc9b7697: std::cell::RefCell::new(None), __nm_t32fcd58128c29ae1: std::cell::RefCell::new(None), __nm_t35f2f16f6502fd2a: std::cell::RefCell::new(None), __nm_t3da9cff22f0c449d: std::cell::RefCell::new(None), __nm_t41b8b298ca10a867: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_t5631bd8774c8cf8b: std::cell::RefCell::new(None), __nm_t6a44189ec214f150: std::cell::RefCell::new(None), __nm_t6a8030def574caa1: std::cell::RefCell::new(None), __nm_t705564b09eaeacb4: std::cell::RefCell::new(None), __nm_t725bc7d9adc09abf: std::cell::RefCell::new(None), __nm_t74cb7eb7c1691907: std::cell::RefCell::new(None), __nm_t766e66d8b8b33b76: std::cell::RefCell::new(None), __nm_t92e820615df0b02c: std::cell::RefCell::new(None), __nm_t94f2839175c1121d: std::cell::RefCell::new(None), __nm_tb9fdcb9292453770: std::cell::RefCell::new(None), __nm_tbba5b4f85913a364: std::cell::RefCell::new(None), __nm_tcc0df3ef2c70d8fb: std::cell::RefCell::new(None), __nm_tdc70660c456d71c5: std::cell::RefCell::new(None), __nm_te62ff13f4296eeff: std::cell::RefCell::new(None), __nm_tfdffe96f233aff75: std::cell::RefCell::new(None), k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f: std::cell::RefCell::new(None), k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3: std::cell::RefCell::new(None), k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca: std::cell::RefCell::new(None), k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65: std::cell::RefCell::new(None), k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d: std::cell::RefCell::new(None), k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d: std::cell::RefCell::new(None), k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b: std::cell::RefCell::new(None), k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c048e8696c1d96234() -> Tstd_Option_edc7e578 { __NM_KS.with(|k| __nm_kget(&k.__nm_c048e8696c1d96234, || Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) })) }
#[inline]
fn __nm_c171b3e729f855ebf() -> Tstrata_types_UiDisplayType { __NM_KS.with(|k| __nm_kget(&k.__nm_c171b3e729f855ebf, || Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) })) }
#[inline]
fn __nm_c3dc184171d4d6159() -> Tstd_Option_1fb2d2eb { __NM_KS.with(|k| __nm_kget(&k.__nm_c3dc184171d4d6159, || Tstd_Option_1fb2d2eb { v: Arc::new(__nm_Tstd_Option_1fb2d2eb::C0) })) }
#[inline]
fn __nm_c43870dcc4c5d3134() -> Tstd_Option_15e9a4e0 { __NM_KS.with(|k| __nm_kget(&k.__nm_c43870dcc4c5d3134, || Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) })) }
#[inline]
fn __nm_c6c29b5aae6de8959() -> Tstd_Option_c8e7db2b { __NM_KS.with(|k| __nm_kget(&k.__nm_c6c29b5aae6de8959, || Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) })) }
#[inline]
fn __nm_cb797d007ba873053() -> Tstrata_types_UiDisplayType { __NM_KS.with(|k| __nm_kget(&k.__nm_cb797d007ba873053, || Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C2) })) }
#[inline]
fn __nm_ccfa2e0e607dcfe41() -> Tstrata_types_UiDisplayType { __NM_KS.with(|k| __nm_kget(&k.__nm_ccfa2e0e607dcfe41, || Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C3) })) }
#[inline]
fn __nm_cd01b460db30a5fa8() -> Tstd_Option_f0cc04c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd01b460db30a5fa8, || Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t01a4593dacf7b512() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01a4593dacf7b512, || Arc::new(String::from("screen ")))) }
#[inline]
fn __nm_t03fcd3e3e43465e4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03fcd3e3e43465e4, || Arc::new(String::from("no interface element ")))) }
#[inline]
fn __nm_t0610bac91f5c0e7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0610bac91f5c0e7f, || Arc::new(String::from("interface element ")))) }
#[inline]
fn __nm_t0a0f8f089d54d8fa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0a0f8f089d54d8fa, || Arc::new(String::from("live binding ")))) }
#[inline]
fn __nm_t1e6a7ad1038bccc8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e6a7ad1038bccc8, || Arc::new(String::from("/")))) }
#[inline]
fn __nm_t22fb65d51914f615() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t22fb65d51914f615, || Arc::new(String::from("ui.binding.title: ")))) }
#[inline]
fn __nm_t231a709046273357() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t231a709046273357, || Arc::new(String::from("is longer than 200 bytes")))) }
#[inline]
fn __nm_t275c2923bc9b7697() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t275c2923bc9b7697, || Arc::new(String::from("action ")))) }
#[inline]
fn __nm_t32fcd58128c29ae1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t32fcd58128c29ae1, || Arc::new(String::from("form.")))) }
#[inline]
fn __nm_t35f2f16f6502fd2a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35f2f16f6502fd2a, || Arc::new(String::from("ui.binding.unknown-field: ")))) }
#[inline]
fn __nm_t3da9cff22f0c449d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3da9cff22f0c449d, || Arc::new(String::from("is empty")))) }
#[inline]
fn __nm_t41b8b298ca10a867() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t41b8b298ca10a867, || Arc::new(String::from("remove interface element ")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_t5631bd8774c8cf8b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5631bd8774c8cf8b, || Arc::new(String::from("route ")))) }
#[inline]
fn __nm_t6a44189ec214f150() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a44189ec214f150, || Arc::new(String::from("ui.binding.display-type: ")))) }
#[inline]
fn __nm_t6a8030def574caa1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a8030def574caa1, || Arc::new(String::from("ui.binding.duplicate: ")))) }
#[inline]
fn __nm_t705564b09eaeacb4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t705564b09eaeacb4, || Arc::new(String::from("schema")))) }
#[inline]
fn __nm_t725bc7d9adc09abf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t725bc7d9adc09abf, || Arc::new(String::from("form ")))) }
#[inline]
fn __nm_t74cb7eb7c1691907() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t74cb7eb7c1691907, || Arc::new(String::from("row.")))) }
#[inline]
fn __nm_t766e66d8b8b33b76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t766e66d8b8b33b76, || Arc::new(String::from("error message ")))) }
#[inline]
fn __nm_t92e820615df0b02c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92e820615df0b02c, || Arc::new(String::from("membership")))) }
#[inline]
fn __nm_t94f2839175c1121d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t94f2839175c1121d, || Arc::new(String::from("remove")))) }
#[inline]
fn __nm_tb9fdcb9292453770() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9fdcb9292453770, || Arc::new(String::from("upsert")))) }
#[inline]
fn __nm_tbba5b4f85913a364() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbba5b4f85913a364, || Arc::new(String::from("route.")))) }
#[inline]
fn __nm_tcc0df3ef2c70d8fb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc0df3ef2c70d8fb, || Arc::new(String::from("presentation ")))) }
#[inline]
fn __nm_tdc70660c456d71c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc70660c456d71c5, || Arc::new(String::from("ui.binding.unknown-object: ")))) }
#[inline]
fn __nm_te62ff13f4296eeff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te62ff13f4296eeff, || Arc::new(String::from("has a line break")))) }
#[inline]
fn __nm_tfdffe96f233aff75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfdffe96f233aff75, || Arc::new(String::from("define interface element ")))) }

