#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a();
}

fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init() -> Arc<String> {
return Arc::new(String::from("automations-define"));
}

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a() -> Arc<String> { __nm_konst(16981122184715316551u64, "k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a", k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init) }

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut r_119: Big;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_8: Tstrata_types_Expr;
let mut t_9: Big;
let mut t_10: Big;
v_8 = __f0;
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_16: u64;
let mut t_17: u64;
v_11 = __f0;
t_12 = Big::S(1i64);
t_13 = Big::S(0i64);
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
let mut t_15: Tstrata_types_Expr;
let mut t_19: Big;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
t_19 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_15);
t_14 = __nm_badd(t_14, t_19);
t_16 = (t_16).wrapping_add(1u64);
}
r_119 = __nm_badd(t_12, t_14);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_20: Arc<Vec<Tstrata_types_Expr>>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_25: u64;
let mut t_26: u64;
v_20 = __f0;
t_21 = Big::S(1i64);
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
let mut t_24: Tstrata_types_Expr;
let mut t_28: Big;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_20[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_24);
t_23 = __nm_badd(t_23, t_28);
t_25 = (t_25).wrapping_add(1u64);
}
r_119 = __nm_badd(t_21, t_23);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_30: Tstrata_types_Expr;
let mut v_31: Tstrata_types_Expr;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
v_30 = __f1;
v_31 = __f2;
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_36: Tstrata_types_Expr;
let mut v_37: Tstrata_types_Expr;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
v_36 = __f0;
v_37 = __f1;
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_42: Tstrata_types_Expr;
let mut t_43: Big;
let mut t_44: Big;
v_42 = __f0;
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_45: Tstrata_types_Expr;
let mut t_46: Big;
let mut t_47: Big;
v_45 = __f0;
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_48: Tstrata_types_Expr;
let mut t_49: Big;
let mut t_50: Big;
v_48 = __f0;
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
v_51 = __f0;
v_52 = __f1;
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_57: Tstrata_types_Expr;
let mut v_58: Tstrata_types_Expr;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: Big;
v_57 = __f0;
v_58 = __f1;
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_63: Tstrata_types_Expr;
let mut t_64: Big;
let mut t_65: Big;
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_66: Tstrata_types_Expr;
let mut t_67: Big;
let mut t_68: Big;
v_66 = __f0;
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_69: Tstrata_types_Expr;
let mut t_70: Big;
let mut t_71: Big;
v_69 = __f0;
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_72: Tstrata_types_Expr;
let mut v_73: Tstrata_types_Expr;
let mut v_74: Tstrata_types_Expr;
let mut v_75: Tstrata_types_Expr;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
t_76 = Big::S(1i64);
t_77 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_72);
t_78 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_73);
t_79 = __nm_badd(t_77, t_78);
t_80 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74);
t_81 = __nm_badd(t_79, t_80);
t_82 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_75);
t_83 = __nm_badd(t_81, t_82);
r_119 = __nm_badd(t_76, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_84: Tstrata_types_Expr;
let mut v_85: Tstrata_types_Expr;
let mut v_86: Tstrata_types_Expr;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: Big;
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_94: Tstrata_types_Expr;
let mut v_95: Tstrata_types_Expr;
let mut t_96: Big;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: Big;
v_94 = __f1;
v_95 = __f2;
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_100: Tstrata_types_Expr;
let mut v_101: Tstrata_types_Expr;
let mut t_102: Big;
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
v_100 = __f0;
v_101 = __f1;
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_107: Tstrata_types_Expr;
let mut t_108: Big;
let mut t_109: Big;
v_107 = __f1;
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_110: Tstrata_types_Expr;
let mut v_111: Tstrata_types_Expr;
let mut t_112: Big;
let mut t_113: Big;
let mut t_114: Big;
let mut t_115: Big;
v_110 = __f0;
v_111 = __f1;
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_116: Tstrata_types_Expr;
let mut t_117: Big;
let mut t_118: Big;
v_116 = __f0;
t_117 = Big::S(1i64);
t_118 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_116);
r_119 = __nm_badd(t_117, t_118);
}
_ => {
r_119 = Big::S(1i64);
}
}
}
return r_119;
}

