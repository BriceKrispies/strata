#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_json::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_0, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
}

pub fn k_strata_kernel_json_str_array_b756dcfb_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_0, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
}

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_2: u64;
let mut t_3: u64;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = __nm_t3776096e9733584b();
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.str.join");
let mut t_1: Arc<String>;
let mut t_5: u8;
let mut r_7: Arc<String>;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_seq(&*{t_0.as_str()}, &*{""});
if (t_5) != 0 {
r_7 = t_1;
} else {
let mut t_6: Arc<String>;
t_6 = __nm_cat(t_0, &*{","});
r_7 = __nm_cat(t_6, &*{t_1});
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = __nm_cat(a1, &*{x_8});
return __nm_cat(t_9, &*{a2});
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46(mut a0: Tstrata_types_ArithOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = __nm_t3ce9ad7304af4621();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = __nm_t59b06877d3a0fc16();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = __nm_t25436c3c04c60ddf();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76(mut a0: Tstrata_types_CmpOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = __nm_t01c4ee08a5ba284f();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = __nm_tac485481db9099a7();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = __nm_t95f738b81a93e4ad();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = __nm_t3be59775782fb0f5();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = __nm_t81d6a50f280d5676();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = __nm_t26c280bbe730974d();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f(mut a0: Tstrata_types_DurationUnit) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = __nm_tb91a0ca99698605d();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = __nm_tfceefd5c15afa534();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = __nm_t8cdbdf80bd111b71();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_171: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o2(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_3: Tstrata_types_Scope;
let mut v_4: Arc<String>;
v_3 = __f0;
v_4 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o3(v_3, v_4);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_13: Tstrata_types_Scope;
let mut v_14: Arc<String>;
let mut v_15: Arc<String>;
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o0(v_13, v_14, v_15);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o4(v_27);
}
__nm_Tstrata_types_Expr::C4 => {
r_171 = __nm_t5b6c0817a60a0810();
}
__nm_Tstrata_types_Expr::C5 => {
r_171 = __nm_te93851e3df8e901c();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_31: Tstrata_types_RoleId;
v_31 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o5(v_31);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_34: Tstrata_types_Expr;
v_34 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o6(v_34);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_37: Arc<Vec<Tstrata_types_Expr>>;
v_37 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o7(v_37);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_41: Arc<Vec<Tstrata_types_Expr>>;
v_41 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o8(v_41);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_45: Tstrata_types_CmpOp;
let mut v_46: Tstrata_types_Expr;
let mut v_47: Tstrata_types_Expr;
v_45 = __f0;
v_46 = __f1;
v_47 = __f2;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o9(v_45, v_46, v_47);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_57: Tstrata_types_Expr;
let mut v_58: Tstrata_types_Expr;
v_57 = __f0;
v_58 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o10(v_57, v_58);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_66: Tstrata_types_Expr;
v_66 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o11(v_66);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_69: Tstrata_types_Expr;
v_69 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o12(v_69);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_72: Tstrata_types_Expr;
v_72 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o13(v_72);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_75: Tstrata_types_Expr;
let mut v_76: Tstrata_types_Expr;
v_75 = __f0;
v_76 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o14(v_75, v_76);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_84: Tstrata_types_Expr;
let mut v_85: Tstrata_types_Expr;
v_84 = __f0;
v_85 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o15(v_84, v_85);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_93: Tstrata_types_Expr;
v_93 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o16(v_93);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_96: Tstrata_types_Expr;
v_96 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o17(v_96);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_99: Tstrata_types_Expr;
v_99 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o18(v_99);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_102: Tstrata_types_Expr;
let mut v_103: Tstrata_types_Expr;
let mut v_104: Tstrata_types_Expr;
let mut v_105: Tstrata_types_Expr;
v_102 = __f0;
v_103 = __f1;
v_104 = __f2;
v_105 = __f3;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o1(v_102, v_103, v_104, v_105);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_117: Tstrata_types_Expr;
let mut v_118: Tstrata_types_Expr;
let mut v_119: Tstrata_types_Expr;
v_117 = __f0;
v_118 = __f1;
v_119 = __f2;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o19(v_117, v_118, v_119);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_129: Tstrata_types_ArithOp;
let mut v_130: Tstrata_types_Expr;
let mut v_131: Tstrata_types_Expr;
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o20(v_129, v_130, v_131);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_141: Tstrata_types_Expr;
let mut v_142: Tstrata_types_Expr;
v_141 = __f0;
v_142 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o21(v_141, v_142);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_150: Tstrata_types_DurationUnit;
let mut v_151: Tstrata_types_Expr;
v_150 = __f0;
v_151 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o22(v_150, v_151);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_159: Tstrata_types_Expr;
let mut v_160: Tstrata_types_Expr;
v_159 = __f0;
v_160 = __f1;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o23(v_159, v_160);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_168: Tstrata_types_Expr;
v_168 = __f0;
r_171 = k_strata_kernel_json_str_types_Expr_b38783a3_o24(v_168);
}
_ => {
__nm_trap();
}
}
}
return r_171;
}

fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c, k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init)) }

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o0(mut v_13: Tstrata_types_Scope, mut v_14: Arc<String>, mut v_15: Arc<String>) -> Arc<String> {
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_20: Arc<String>;
let mut t_21: Arc<Vec<Arc<String>>>;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_23: Arc<String>;
let mut t_24: Arc<Vec<Arc<String>>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut r_171: Arc<String>;
t_16 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_17 = k_strata_kernel_json_str_types_Scope_ed26290c(v_13);
t_18 = { let mut __t = t_16; let __v = t_17; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_str_via_633b9aef_u(t_19, v_14);
t_21 = { let mut __t = t_18; let __v = t_20; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_23 = k_strata_kernel_json_str_via_633b9aef_u(t_22, v_15);
t_24 = { let mut __t = t_21; let __v = t_23; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_25 = k_strata_kernel_json_str_join_b483ab00_u(t_24, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_26 = __nm_cat(__nm_tde70c86c3519ecb8(), &*{t_25});
r_171 = __nm_cat(t_26, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o1(mut v_102: Tstrata_types_Expr, mut v_103: Tstrata_types_Expr, mut v_104: Tstrata_types_Expr, mut v_105: Tstrata_types_Expr) -> Arc<String> {
let mut t_106: Arc<Vec<Arc<String>>>;
let mut t_107: Arc<String>;
let mut t_108: Arc<Vec<Arc<String>>>;
let mut t_109: Arc<String>;
let mut t_110: Arc<Vec<Arc<String>>>;
let mut t_111: Arc<String>;
let mut t_112: Arc<Vec<Arc<String>>>;
let mut t_113: Arc<String>;
let mut t_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut r_171: Arc<String>;
t_106 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_107 = k_strata_kernel_json_str_types_Expr_b38783a3(v_102);
t_108 = { let mut __t = t_106; let __v = t_107; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_109 = k_strata_kernel_json_str_types_Expr_b38783a3(v_103);
t_110 = { let mut __t = t_108; let __v = t_109; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_111 = k_strata_kernel_json_str_types_Expr_b38783a3(v_104);
t_112 = { let mut __t = t_110; let __v = t_111; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_113 = k_strata_kernel_json_str_types_Expr_b38783a3(v_105);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_str_join_b483ab00_u(t_114, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_116 = __nm_cat(__nm_t75533e56438647c6(), &*{t_115});
r_171 = __nm_cat(t_116, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o10(mut v_57: Tstrata_types_Expr, mut v_58: Tstrata_types_Expr) -> Arc<String> {
let mut t_59: Arc<Vec<Arc<String>>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<Vec<Arc<String>>>;
let mut t_62: Arc<String>;
let mut t_63: Arc<Vec<Arc<String>>>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut r_171: Arc<String>;
t_59 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_60 = k_strata_kernel_json_str_types_Expr_b38783a3(v_57);
t_61 = { let mut __t = t_59; let __v = t_60; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_62 = k_strata_kernel_json_str_types_Expr_b38783a3(v_58);
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_64 = k_strata_kernel_json_str_join_b483ab00_u(t_63, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_65 = __nm_cat(__nm_ta4b3bee344eb3fc0(), &*{t_64});
r_171 = __nm_cat(t_65, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o11(mut v_66: Tstrata_types_Expr) -> Arc<String> {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut r_171: Arc<String>;
t_67 = k_strata_kernel_json_str_types_Expr_b38783a3(v_66);
t_68 = __nm_cat(__nm_t09540f4364fa9f6c(), &*{t_67});
r_171 = __nm_cat(t_68, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o12(mut v_69: Tstrata_types_Expr) -> Arc<String> {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut r_171: Arc<String>;
t_70 = k_strata_kernel_json_str_types_Expr_b38783a3(v_69);
t_71 = __nm_cat(__nm_tc1cc3da112808a0a(), &*{t_70});
r_171 = __nm_cat(t_71, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o13(mut v_72: Tstrata_types_Expr) -> Arc<String> {
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut r_171: Arc<String>;
t_73 = k_strata_kernel_json_str_types_Expr_b38783a3(v_72);
t_74 = __nm_cat(__nm_t2ab934cef45ec8b9(), &*{t_73});
r_171 = __nm_cat(t_74, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o14(mut v_75: Tstrata_types_Expr, mut v_76: Tstrata_types_Expr) -> Arc<String> {
let mut t_77: Arc<Vec<Arc<String>>>;
let mut t_78: Arc<String>;
let mut t_79: Arc<Vec<Arc<String>>>;
let mut t_80: Arc<String>;
let mut t_81: Arc<Vec<Arc<String>>>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut r_171: Arc<String>;
t_77 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_78 = k_strata_kernel_json_str_types_Expr_b38783a3(v_75);
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_80 = k_strata_kernel_json_str_types_Expr_b38783a3(v_76);
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_82 = k_strata_kernel_json_str_join_b483ab00_u(t_81, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_83 = __nm_cat(__nm_t2cb0fe5d3758d19d(), &*{t_82});
r_171 = __nm_cat(t_83, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o15(mut v_84: Tstrata_types_Expr, mut v_85: Tstrata_types_Expr) -> Arc<String> {
let mut t_86: Arc<Vec<Arc<String>>>;
let mut t_87: Arc<String>;
let mut t_88: Arc<Vec<Arc<String>>>;
let mut t_89: Arc<String>;
let mut t_90: Arc<Vec<Arc<String>>>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut r_171: Arc<String>;
t_86 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_87 = k_strata_kernel_json_str_types_Expr_b38783a3(v_84);
t_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_89 = k_strata_kernel_json_str_types_Expr_b38783a3(v_85);
t_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_91 = k_strata_kernel_json_str_join_b483ab00_u(t_90, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_92 = __nm_cat(__nm_t3e4fd99f5d98ce92(), &*{t_91});
r_171 = __nm_cat(t_92, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o16(mut v_93: Tstrata_types_Expr) -> Arc<String> {
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut r_171: Arc<String>;
t_94 = k_strata_kernel_json_str_types_Expr_b38783a3(v_93);
t_95 = __nm_cat(__nm_t09e5d96f95e6e205(), &*{t_94});
r_171 = __nm_cat(t_95, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o17(mut v_96: Tstrata_types_Expr) -> Arc<String> {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut r_171: Arc<String>;
t_97 = k_strata_kernel_json_str_types_Expr_b38783a3(v_96);
t_98 = __nm_cat(__nm_t86a543deb2d51089(), &*{t_97});
r_171 = __nm_cat(t_98, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o18(mut v_99: Tstrata_types_Expr) -> Arc<String> {
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut r_171: Arc<String>;
t_100 = k_strata_kernel_json_str_types_Expr_b38783a3(v_99);
t_101 = __nm_cat(__nm_t71b0e26aebb98f31(), &*{t_100});
r_171 = __nm_cat(t_101, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o19(mut v_117: Tstrata_types_Expr, mut v_118: Tstrata_types_Expr, mut v_119: Tstrata_types_Expr) -> Arc<String> {
let mut t_120: Arc<Vec<Arc<String>>>;
let mut t_121: Arc<String>;
let mut t_122: Arc<Vec<Arc<String>>>;
let mut t_123: Arc<String>;
let mut t_124: Arc<Vec<Arc<String>>>;
let mut t_125: Arc<String>;
let mut t_126: Arc<Vec<Arc<String>>>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut r_171: Arc<String>;
t_120 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_121 = k_strata_kernel_json_str_types_Expr_b38783a3(v_117);
t_122 = { let mut __t = t_120; let __v = t_121; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_123 = k_strata_kernel_json_str_types_Expr_b38783a3(v_118);
t_124 = { let mut __t = t_122; let __v = t_123; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_125 = k_strata_kernel_json_str_types_Expr_b38783a3(v_119);
t_126 = { let mut __t = t_124; let __v = t_125; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_127 = k_strata_kernel_json_str_join_b483ab00_u(t_126, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_128 = __nm_cat(__nm_t651725ad14159899(), &*{t_127});
r_171 = __nm_cat(t_128, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o2(mut v_0: Tstrata_types_Value) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut r_171: Arc<String>;
t_1 = k_strata_kernel_json_str_types_Value_7f808bc4(v_0);
t_2 = __nm_cat(__nm_t36f28ae8d8bcf99a(), &*{t_1});
r_171 = __nm_cat(t_2, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o20(mut v_129: Tstrata_types_ArithOp, mut v_130: Tstrata_types_Expr, mut v_131: Tstrata_types_Expr) -> Arc<String> {
let mut t_132: Arc<Vec<Arc<String>>>;
let mut t_133: Arc<String>;
let mut t_134: Arc<Vec<Arc<String>>>;
let mut t_135: Arc<String>;
let mut t_136: Arc<Vec<Arc<String>>>;
let mut t_137: Arc<String>;
let mut t_138: Arc<Vec<Arc<String>>>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut r_171: Arc<String>;
t_132 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_133 = k_strata_kernel_json_str_types_ArithOp_d390be46(v_129);
t_134 = { let mut __t = t_132; let __v = t_133; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_135 = k_strata_kernel_json_str_types_Expr_b38783a3(v_130);
t_136 = { let mut __t = t_134; let __v = t_135; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_137 = k_strata_kernel_json_str_types_Expr_b38783a3(v_131);
t_138 = { let mut __t = t_136; let __v = t_137; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_139 = k_strata_kernel_json_str_join_b483ab00_u(t_138, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_140 = __nm_cat(__nm_t36ecbc6b998bff30(), &*{t_139});
r_171 = __nm_cat(t_140, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o21(mut v_141: Tstrata_types_Expr, mut v_142: Tstrata_types_Expr) -> Arc<String> {
let mut t_143: Arc<Vec<Arc<String>>>;
let mut t_144: Arc<String>;
let mut t_145: Arc<Vec<Arc<String>>>;
let mut t_146: Arc<String>;
let mut t_147: Arc<Vec<Arc<String>>>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut r_171: Arc<String>;
t_143 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_144 = k_strata_kernel_json_str_types_Expr_b38783a3(v_141);
t_145 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_146 = k_strata_kernel_json_str_types_Expr_b38783a3(v_142);
t_147 = { let mut __t = t_145; let __v = t_146; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_148 = k_strata_kernel_json_str_join_b483ab00_u(t_147, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_149 = __nm_cat(__nm_t1d2222e42b50269f(), &*{t_148});
r_171 = __nm_cat(t_149, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o22(mut v_150: Tstrata_types_DurationUnit, mut v_151: Tstrata_types_Expr) -> Arc<String> {
let mut t_152: Arc<Vec<Arc<String>>>;
let mut t_153: Arc<String>;
let mut t_154: Arc<Vec<Arc<String>>>;
let mut t_155: Arc<String>;
let mut t_156: Arc<Vec<Arc<String>>>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut r_171: Arc<String>;
t_152 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_153 = k_strata_kernel_json_str_types_DurationUni_94ecd93f(v_150);
t_154 = { let mut __t = t_152; let __v = t_153; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_155 = k_strata_kernel_json_str_types_Expr_b38783a3(v_151);
t_156 = { let mut __t = t_154; let __v = t_155; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_157 = k_strata_kernel_json_str_join_b483ab00_u(t_156, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_158 = __nm_cat(__nm_tda3ff97489663548(), &*{t_157});
r_171 = __nm_cat(t_158, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o23(mut v_159: Tstrata_types_Expr, mut v_160: Tstrata_types_Expr) -> Arc<String> {
let mut t_161: Arc<Vec<Arc<String>>>;
let mut t_162: Arc<String>;
let mut t_163: Arc<Vec<Arc<String>>>;
let mut t_164: Arc<String>;
let mut t_165: Arc<Vec<Arc<String>>>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut r_171: Arc<String>;
t_161 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_162 = k_strata_kernel_json_str_types_Expr_b38783a3(v_159);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_str_types_Expr_b38783a3(v_160);
t_165 = { let mut __t = t_163; let __v = t_164; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_166 = k_strata_kernel_json_str_join_b483ab00_u(t_165, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_167 = __nm_cat(__nm_t8564afcee13b7f5d(), &*{t_166});
r_171 = __nm_cat(t_167, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o24(mut v_168: Tstrata_types_Expr) -> Arc<String> {
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut r_171: Arc<String>;
t_169 = k_strata_kernel_json_str_types_Expr_b38783a3(v_168);
t_170 = __nm_cat(__nm_tac86e1ba3a43f235(), &*{t_169});
r_171 = __nm_cat(t_170, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o3(mut v_3: Tstrata_types_Scope, mut v_4: Arc<String>) -> Arc<String> {
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_9: Arc<String>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut r_171: Arc<String>;
t_5 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_6 = k_strata_kernel_json_str_types_Scope_ed26290c(v_3);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_633b9aef_u(t_8, v_4);
t_10 = { let mut __t = t_7; let __v = t_9; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_11 = k_strata_kernel_json_str_join_b483ab00_u(t_10, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_12 = __nm_cat(__nm_tf88067f41aad3c9a(), &*{t_11});
r_171 = __nm_cat(t_12, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o4(mut v_27: Arc<String>) -> Arc<String> {
let mut t_28: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut r_171: Arc<String>;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_str_via_633b9aef_u(t_28, v_27);
t_30 = __nm_cat(__nm_t5407c58bd3dfb650(), &*{t_29});
r_171 = __nm_cat(t_30, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o5(mut v_31: Tstrata_types_RoleId) -> Arc<String> {
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut r_171: Arc<String>;
t_32 = k_strata_kernel_json_str_types_RoleId_23b87417(v_31);
t_33 = __nm_cat(__nm_te0a913ec51da5495(), &*{t_32});
r_171 = __nm_cat(t_33, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o6(mut v_34: Tstrata_types_Expr) -> Arc<String> {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut r_171: Arc<String>;
t_35 = k_strata_kernel_json_str_types_Expr_b38783a3(v_34);
t_36 = __nm_cat(__nm_t5f8a833d9c6ac310(), &*{t_35});
r_171 = __nm_cat(t_36, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o7(mut v_37: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_38: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut r_171: Arc<String>;
t_38 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_39 = k_strata_kernel_json_str_array_b756dcfb_u(t_38, v_37);
t_40 = __nm_cat(__nm_td1a47b2ba7ce9eec(), &*{t_39});
r_171 = __nm_cat(t_40, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o8(mut v_41: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_42: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut r_171: Arc<String>;
t_42 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_43 = k_strata_kernel_json_str_array_b756dcfb_u(t_42, v_41);
t_44 = __nm_cat(__nm_t3bf0c1d980af75d0(), &*{t_43});
r_171 = __nm_cat(t_44, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o9(mut v_45: Tstrata_types_CmpOp, mut v_46: Tstrata_types_Expr, mut v_47: Tstrata_types_Expr) -> Arc<String> {
let mut t_48: Arc<Vec<Arc<String>>>;
let mut t_49: Arc<String>;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_51: Arc<String>;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_53: Arc<String>;
let mut t_54: Arc<Vec<Arc<String>>>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut r_171: Arc<String>;
t_48 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_49 = k_strata_kernel_json_str_types_CmpOp_87f9ff76(v_45);
t_50 = { let mut __t = t_48; let __v = t_49; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_51 = k_strata_kernel_json_str_types_Expr_b38783a3(v_46);
t_52 = { let mut __t = t_50; let __v = t_51; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_53 = k_strata_kernel_json_str_types_Expr_b38783a3(v_47);
t_54 = { let mut __t = t_52; let __v = t_53; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_55 = k_strata_kernel_json_str_join_b483ab00_u(t_54, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
t_56 = __nm_cat(__nm_tc45182136fff814e(), &*{t_55});
r_171 = __nm_cat(t_56, &*{"}"});
return r_171;
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut x_6: Arc<Vec<Arc<String>>>;
x_0 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923();
t_1 = k_strata_kernel_json_str_types_Value_7f808bc4(a0.f_0);
t_2 = __nm_cat(__nm_t1ec0206dc110e7a0(), &*{t_1});
x_3 = { let mut __t = x_0; let __v = t_2; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_4 = k_strata_kernel_json_str_types_RecordId_d5579923(a0.f_1);
t_5 = __nm_cat(__nm_t5183519a1d341112(), &*{t_4});
x_6 = { let mut __t = x_3; let __v = t_5; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_6, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923, k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init)) }

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_RoleId_23b87417(mut a0: Tstrata_types_RoleId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = __nm_tc0aba2ff2c8bbbe2();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = __nm_t21e9c3294fd9bc08();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = __nm_tf9634745558e347f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_23: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_23 = __nm_t9b6f773ca321876b();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<dyn Fn(u8) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_eee8bc13_u(t_1, v_0);
t_3 = __nm_cat(__nm_td581b20c7077afd4(), &*{t_2});
r_23 = __nm_cat(t_3, &*{"}"});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_4: i64;
let mut t_5: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_a1ced0dd_u(t_5, v_4);
t_7 = __nm_cat(__nm_t86c1a12869404014(), &*{t_6});
r_23 = __nm_cat(t_7, &*{"}"});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_str_via_633b9aef_u(t_9, v_8);
t_11 = __nm_cat(__nm_t37e236fe44b47346(), &*{t_10});
r_23 = __nm_cat(t_11, &*{"}"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_12: i64;
let mut t_13: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_14 = k_strata_kernel_json_str_via_a1ced0dd_u(t_13, v_12);
t_15 = __nm_cat(__nm_t5abcc2f43b5de8f2(), &*{t_14});
r_23 = __nm_cat(t_15, &*{"}"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_16: Tstrata_types_RecordId;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_json_str_types_RecordId_d5579923(v_16);
t_18 = __nm_cat(__nm_t19a8ac2a85bdac0e(), &*{t_17});
r_23 = __nm_cat(t_18, &*{"}"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Value>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_21 = k_strata_kernel_json_str_array_aed2592a_u(t_20, v_19);
t_22 = __nm_cat(__nm_tc6a75dc591a18b2d(), &*{t_21});
r_23 = __nm_cat(t_22, &*{"}"});
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

struct __nm_Ks {
__nm_t01c4ee08a5ba284f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t09540f4364fa9f6c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t09e5d96f95e6e205: std::cell::RefCell<Option<Arc<String>>>,
__nm_t19a8ac2a85bdac0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1d2222e42b50269f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1ec0206dc110e7a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t21e9c3294fd9bc08: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25436c3c04c60ddf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26b4f4068c15591b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26c280bbe730974d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2ab934cef45ec8b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2cb0fe5d3758d19d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36ecbc6b998bff30: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36f28ae8d8bcf99a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37e236fe44b47346: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3be59775782fb0f5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3bf0c1d980af75d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3ce9ad7304af4621: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3e4fd99f5d98ce92: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5183519a1d341112: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5407c58bd3dfb650: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59b06877d3a0fc16: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5abcc2f43b5de8f2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5b6c0817a60a0810: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5f8a833d9c6ac310: std::cell::RefCell<Option<Arc<String>>>,
__nm_t651725ad14159899: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71b0e26aebb98f31: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75533e56438647c6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81d6a50f280d5676: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8564afcee13b7f5d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t86a543deb2d51089: std::cell::RefCell<Option<Arc<String>>>,
__nm_t86c1a12869404014: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8cdbdf80bd111b71: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95f738b81a93e4ad: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9b6f773ca321876b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta4b3bee344eb3fc0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac485481db9099a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac86e1ba3a43f235: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6de26b1bbd9d889: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb91a0ca99698605d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc0aba2ff2c8bbbe2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc1cc3da112808a0a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc45182136fff814e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc6a75dc591a18b2d: std::cell::RefCell<Option<Arc<String>>>,
__nm_td1a47b2ba7ce9eec: std::cell::RefCell<Option<Arc<String>>>,
__nm_td581b20c7077afd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7e78ef9a5a89079: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda3ff97489663548: std::cell::RefCell<Option<Arc<String>>>,
__nm_tde70c86c3519ecb8: std::cell::RefCell<Option<Arc<String>>>,
__nm_te0a913ec51da5495: std::cell::RefCell<Option<Arc<String>>>,
__nm_te93851e3df8e901c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf88067f41aad3c9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf9634745558e347f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfceefd5c15afa534: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t01c4ee08a5ba284f: std::cell::RefCell::new(None), __nm_t09540f4364fa9f6c: std::cell::RefCell::new(None), __nm_t09e5d96f95e6e205: std::cell::RefCell::new(None), __nm_t19a8ac2a85bdac0e: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t1d2222e42b50269f: std::cell::RefCell::new(None), __nm_t1ec0206dc110e7a0: std::cell::RefCell::new(None), __nm_t21e9c3294fd9bc08: std::cell::RefCell::new(None), __nm_t25436c3c04c60ddf: std::cell::RefCell::new(None), __nm_t26b4f4068c15591b: std::cell::RefCell::new(None), __nm_t26c280bbe730974d: std::cell::RefCell::new(None), __nm_t2ab934cef45ec8b9: std::cell::RefCell::new(None), __nm_t2cb0fe5d3758d19d: std::cell::RefCell::new(None), __nm_t36ecbc6b998bff30: std::cell::RefCell::new(None), __nm_t36f28ae8d8bcf99a: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37e236fe44b47346: std::cell::RefCell::new(None), __nm_t3be59775782fb0f5: std::cell::RefCell::new(None), __nm_t3bf0c1d980af75d0: std::cell::RefCell::new(None), __nm_t3ce9ad7304af4621: std::cell::RefCell::new(None), __nm_t3e4fd99f5d98ce92: std::cell::RefCell::new(None), __nm_t5183519a1d341112: std::cell::RefCell::new(None), __nm_t5407c58bd3dfb650: std::cell::RefCell::new(None), __nm_t59b06877d3a0fc16: std::cell::RefCell::new(None), __nm_t5abcc2f43b5de8f2: std::cell::RefCell::new(None), __nm_t5b6c0817a60a0810: std::cell::RefCell::new(None), __nm_t5f8a833d9c6ac310: std::cell::RefCell::new(None), __nm_t651725ad14159899: std::cell::RefCell::new(None), __nm_t71b0e26aebb98f31: std::cell::RefCell::new(None), __nm_t75533e56438647c6: std::cell::RefCell::new(None), __nm_t81d6a50f280d5676: std::cell::RefCell::new(None), __nm_t8564afcee13b7f5d: std::cell::RefCell::new(None), __nm_t86a543deb2d51089: std::cell::RefCell::new(None), __nm_t86c1a12869404014: std::cell::RefCell::new(None), __nm_t8cdbdf80bd111b71: std::cell::RefCell::new(None), __nm_t95f738b81a93e4ad: std::cell::RefCell::new(None), __nm_t9b6f773ca321876b: std::cell::RefCell::new(None), __nm_ta4b3bee344eb3fc0: std::cell::RefCell::new(None), __nm_tac485481db9099a7: std::cell::RefCell::new(None), __nm_tac86e1ba3a43f235: std::cell::RefCell::new(None), __nm_tb6de26b1bbd9d889: std::cell::RefCell::new(None), __nm_tb91a0ca99698605d: std::cell::RefCell::new(None), __nm_tc0aba2ff2c8bbbe2: std::cell::RefCell::new(None), __nm_tc1cc3da112808a0a: std::cell::RefCell::new(None), __nm_tc45182136fff814e: std::cell::RefCell::new(None), __nm_tc6a75dc591a18b2d: std::cell::RefCell::new(None), __nm_td1a47b2ba7ce9eec: std::cell::RefCell::new(None), __nm_td581b20c7077afd4: std::cell::RefCell::new(None), __nm_td7e78ef9a5a89079: std::cell::RefCell::new(None), __nm_tda3ff97489663548: std::cell::RefCell::new(None), __nm_tde70c86c3519ecb8: std::cell::RefCell::new(None), __nm_te0a913ec51da5495: std::cell::RefCell::new(None), __nm_te93851e3df8e901c: std::cell::RefCell::new(None), __nm_tf88067f41aad3c9a: std::cell::RefCell::new(None), __nm_tf9634745558e347f: std::cell::RefCell::new(None), __nm_tfceefd5c15afa534: std::cell::RefCell::new(None), k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c: std::cell::RefCell::new(None), k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t01c4ee08a5ba284f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01c4ee08a5ba284f, || Arc::new(String::from("\"Eq\"")))) }
#[inline]
fn __nm_t09540f4364fa9f6c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t09540f4364fa9f6c, || Arc::new(String::from("{\"IsNull\":")))) }
#[inline]
fn __nm_t09e5d96f95e6e205() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t09e5d96f95e6e205, || Arc::new(String::from("{\"IsSlug\":")))) }
#[inline]
fn __nm_t19a8ac2a85bdac0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t19a8ac2a85bdac0e, || Arc::new(String::from("{\"Ref\":")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t1d2222e42b50269f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1d2222e42b50269f, || Arc::new(String::from("{\"MsBetween\":")))) }
#[inline]
fn __nm_t1ec0206dc110e7a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1ec0206dc110e7a0, || Arc::new(String::from("\"value\":")))) }
#[inline]
fn __nm_t21e9c3294fd9bc08() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t21e9c3294fd9bc08, || Arc::new(String::from("\"Old\"")))) }
#[inline]
fn __nm_t25436c3c04c60ddf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25436c3c04c60ddf, || Arc::new(String::from("\"Mul\"")))) }
#[inline]
fn __nm_t26b4f4068c15591b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26b4f4068c15591b, || Arc::new(String::from("}")))) }
#[inline]
fn __nm_t26c280bbe730974d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26c280bbe730974d, || Arc::new(String::from("\"Ge\"")))) }
#[inline]
fn __nm_t2ab934cef45ec8b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2ab934cef45ec8b9, || Arc::new(String::from("{\"Lower\":")))) }
#[inline]
fn __nm_t2cb0fe5d3758d19d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2cb0fe5d3758d19d, || Arc::new(String::from("{\"Contains\":")))) }
#[inline]
fn __nm_t36ecbc6b998bff30() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36ecbc6b998bff30, || Arc::new(String::from("{\"Arith\":")))) }
#[inline]
fn __nm_t36f28ae8d8bcf99a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36f28ae8d8bcf99a, || Arc::new(String::from("{\"Lit\":")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37e236fe44b47346() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37e236fe44b47346, || Arc::new(String::from("{\"Str\":")))) }
#[inline]
fn __nm_t3be59775782fb0f5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3be59775782fb0f5, || Arc::new(String::from("\"Le\"")))) }
#[inline]
fn __nm_t3bf0c1d980af75d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3bf0c1d980af75d0, || Arc::new(String::from("{\"Or\":")))) }
#[inline]
fn __nm_t3ce9ad7304af4621() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3ce9ad7304af4621, || Arc::new(String::from("\"Add\"")))) }
#[inline]
fn __nm_t3e4fd99f5d98ce92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3e4fd99f5d98ce92, || Arc::new(String::from("{\"StartsWith\":")))) }
#[inline]
fn __nm_t5183519a1d341112() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5183519a1d341112, || Arc::new(String::from("\"id\":")))) }
#[inline]
fn __nm_t5407c58bd3dfb650() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5407c58bd3dfb650, || Arc::new(String::from("{\"Param\":")))) }
#[inline]
fn __nm_t59b06877d3a0fc16() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59b06877d3a0fc16, || Arc::new(String::from("\"Sub\"")))) }
#[inline]
fn __nm_t5abcc2f43b5de8f2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5abcc2f43b5de8f2, || Arc::new(String::from("{\"Time\":")))) }
#[inline]
fn __nm_t5b6c0817a60a0810() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5b6c0817a60a0810, || Arc::new(String::from("\"Now\"")))) }
#[inline]
fn __nm_t5f8a833d9c6ac310() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5f8a833d9c6ac310, || Arc::new(String::from("{\"Not\":")))) }
#[inline]
fn __nm_t651725ad14159899() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t651725ad14159899, || Arc::new(String::from("{\"If\":")))) }
#[inline]
fn __nm_t71b0e26aebb98f31() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71b0e26aebb98f31, || Arc::new(String::from("{\"IsEmoji\":")))) }
#[inline]
fn __nm_t75533e56438647c6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75533e56438647c6, || Arc::new(String::from("{\"AncestorOf\":")))) }
#[inline]
fn __nm_t81d6a50f280d5676() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81d6a50f280d5676, || Arc::new(String::from("\"Gt\"")))) }
#[inline]
fn __nm_t8564afcee13b7f5d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8564afcee13b7f5d, || Arc::new(String::from("{\"Concat\":")))) }
#[inline]
fn __nm_t86a543deb2d51089() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t86a543deb2d51089, || Arc::new(String::from("{\"Graphemes\":")))) }
#[inline]
fn __nm_t86c1a12869404014() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t86c1a12869404014, || Arc::new(String::from("{\"Int\":")))) }
#[inline]
fn __nm_t8cdbdf80bd111b71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8cdbdf80bd111b71, || Arc::new(String::from("\"Minutes\"")))) }
#[inline]
fn __nm_t95f738b81a93e4ad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95f738b81a93e4ad, || Arc::new(String::from("\"Lt\"")))) }
#[inline]
fn __nm_t9b6f773ca321876b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9b6f773ca321876b, || Arc::new(String::from("\"Null\"")))) }
#[inline]
fn __nm_ta4b3bee344eb3fc0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta4b3bee344eb3fc0, || Arc::new(String::from("{\"In\":")))) }
#[inline]
fn __nm_tac485481db9099a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac485481db9099a7, || Arc::new(String::from("\"Ne\"")))) }
#[inline]
fn __nm_tac86e1ba3a43f235() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac86e1ba3a43f235, || Arc::new(String::from("{\"Text\":")))) }
#[inline]
fn __nm_tb6de26b1bbd9d889() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6de26b1bbd9d889, || Arc::new(String::from("]")))) }
#[inline]
fn __nm_tb91a0ca99698605d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb91a0ca99698605d, || Arc::new(String::from("\"Days\"")))) }
#[inline]
fn __nm_tc0aba2ff2c8bbbe2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc0aba2ff2c8bbbe2, || Arc::new(String::from("\"Record\"")))) }
#[inline]
fn __nm_tc1cc3da112808a0a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc1cc3da112808a0a, || Arc::new(String::from("{\"Len\":")))) }
#[inline]
fn __nm_tc45182136fff814e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc45182136fff814e, || Arc::new(String::from("{\"Cmp\":")))) }
#[inline]
fn __nm_tc6a75dc591a18b2d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc6a75dc591a18b2d, || Arc::new(String::from("{\"List\":")))) }
#[inline]
fn __nm_td1a47b2ba7ce9eec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td1a47b2ba7ce9eec, || Arc::new(String::from("{\"And\":")))) }
#[inline]
fn __nm_td581b20c7077afd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td581b20c7077afd4, || Arc::new(String::from("{\"Bool\":")))) }
#[inline]
fn __nm_td7e78ef9a5a89079() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7e78ef9a5a89079, || Arc::new(String::from("{")))) }
#[inline]
fn __nm_tda3ff97489663548() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda3ff97489663548, || Arc::new(String::from("{\"Duration\":")))) }
#[inline]
fn __nm_tde70c86c3519ecb8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tde70c86c3519ecb8, || Arc::new(String::from("{\"Through\":")))) }
#[inline]
fn __nm_te0a913ec51da5495() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te0a913ec51da5495, || Arc::new(String::from("{\"HasRole\":")))) }
#[inline]
fn __nm_te93851e3df8e901c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te93851e3df8e901c, || Arc::new(String::from("\"Principal\"")))) }
#[inline]
fn __nm_tf88067f41aad3c9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf88067f41aad3c9a, || Arc::new(String::from("{\"Var\":")))) }
#[inline]
fn __nm_tf9634745558e347f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf9634745558e347f, || Arc::new(String::from("\"New\"")))) }
#[inline]
fn __nm_tfceefd5c15afa534() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfceefd5c15afa534, || Arc::new(String::from("\"Hours\"")))) }

