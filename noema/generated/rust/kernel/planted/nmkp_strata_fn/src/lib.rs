#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_types_1::*;

pub fn k_strata_fn_lang_print_cf1bc3af(mut a0: Tstrata_types_Expr) -> Arc<str> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: u8 = 0u8;
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<str> = Arc::<str>::from("");
let mut v_42: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: u8 = 0u8;
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: u8 = 0u8;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut r_63: Arc<str> = Arc::<str>::from("");
let mut r_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut r_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut v_164: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut r_182: Arc<str> = Arc::<str>::from("");
let mut v_183: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_184: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut r_198: Arc<str> = Arc::<str>::from("");
let mut v_199: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut v_206: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut r_209: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_209 = k_strata_fn_lang_value_print_960ad84b(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = k_strata_fn_lang_scope_word_93643c5f(v_1);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(".")));
r_209 = __nm_cat(&*(t_4), &*(v_2));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = k_strata_fn_lang_scope_word_93643c5f(v_5);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(".")));
t_10 = __nm_cat(&*(t_9), &*(v_6));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(".")));
r_209 = __nm_cat(&*(t_11), &*(v_7));
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_12 = __f0.clone();
r_209 = __nm_cat(&*(Arc::<str>::from("param.")), &*(v_12));
}
__nm_Tstrata_types_Expr::C4 => {
r_209 = Arc::<str>::from("now");
}
__nm_Tstrata_types_Expr::C5 => {
r_209 = Arc::<str>::from("principal");
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("has_role(")), &*(t_14));
r_209 = __nm_cat(&*(t_15), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_fn_lang_print_cf1bc3af(v_16);
t_18 = __nm_cat(&*(Arc::<str>::from("not(")), &*(t_17));
r_209 = __nm_cat(&*(t_18), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_19 = __f0.clone();
t_20 = Arc::<str>::from("(");
t_22 = 0u64;
t_23 = (v_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = v_19[__nm_ix(t_22)].clone();
t_25 = __nm_seq(&*(t_20.clone()), &*(Arc::<str>::from("(")));
if (t_25) != 0 {
t_26 = k_strata_fn_lang_print_cf1bc3af(t_21);
r_29 = __nm_cat(&*(t_20), &*(t_26));
} else {
t_27 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" and ")));
t_28 = k_strata_fn_lang_print_cf1bc3af(t_21);
r_29 = __nm_cat(&*(t_27), &*(t_28));
}
t_20 = r_29;
t_22 = (t_22).wrapping_add(1u64);
}
t_30 = __nm_seq(&*(t_20), &*(Arc::<str>::from("(")));
if (t_30) != 0 {
r_41 = Arc::<str>::from("true");
} else {
t_31 = Arc::<str>::from("(");
t_33 = 0u64;
t_34 = (v_19.len() as u64);
'l_L_35: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_19[__nm_ix(t_33)].clone();
t_36 = __nm_seq(&*(t_31.clone()), &*(Arc::<str>::from("(")));
if (t_36) != 0 {
t_37 = k_strata_fn_lang_print_cf1bc3af(t_32);
r_40 = __nm_cat(&*(t_31), &*(t_37));
} else {
t_38 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" and ")));
t_39 = k_strata_fn_lang_print_cf1bc3af(t_32);
r_40 = __nm_cat(&*(t_38), &*(t_39));
}
t_31 = r_40;
t_33 = (t_33).wrapping_add(1u64);
}
r_41 = __nm_cat(&*(t_31), &*(Arc::<str>::from(")")));
}
r_209 = r_41;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_42 = __f0.clone();
t_43 = Arc::<str>::from("(");
t_45 = 0u64;
t_46 = (v_42.len() as u64);
'l_L_47: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_42[__nm_ix(t_45)].clone();
t_48 = __nm_seq(&*(t_43.clone()), &*(Arc::<str>::from("(")));
if (t_48) != 0 {
t_49 = k_strata_fn_lang_print_cf1bc3af(t_44);
r_52 = __nm_cat(&*(t_43), &*(t_49));
} else {
t_50 = __nm_cat(&*(t_43), &*(Arc::<str>::from(" or ")));
t_51 = k_strata_fn_lang_print_cf1bc3af(t_44);
r_52 = __nm_cat(&*(t_50), &*(t_51));
}
t_43 = r_52;
t_45 = (t_45).wrapping_add(1u64);
}
t_53 = __nm_seq(&*(t_43), &*(Arc::<str>::from("(")));
if (t_53) != 0 {
r_64 = Arc::<str>::from("false");
} else {
t_54 = Arc::<str>::from("(");
t_56 = 0u64;
t_57 = (v_42.len() as u64);
'l_L_58: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = v_42[__nm_ix(t_56)].clone();
t_59 = __nm_seq(&*(t_54.clone()), &*(Arc::<str>::from("(")));
if (t_59) != 0 {
t_60 = k_strata_fn_lang_print_cf1bc3af(t_55);
r_63 = __nm_cat(&*(t_54), &*(t_60));
} else {
t_61 = __nm_cat(&*(t_54), &*(Arc::<str>::from(" or ")));
t_62 = k_strata_fn_lang_print_cf1bc3af(t_55);
r_63 = __nm_cat(&*(t_61), &*(t_62));
}
t_54 = r_63;
t_56 = (t_56).wrapping_add(1u64);
}
r_64 = __nm_cat(&*(t_54), &*(Arc::<str>::from(")")));
}
r_209 = r_64;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
{ let __nm_s = v_65;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_68 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_69 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(" == ")));
t_71 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_72 = __nm_cat(&*(t_70), &*(t_71));
r_98 = __nm_cat(&*(t_72), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C1 => {
t_73 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_74 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(" != ")));
t_76 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_77 = __nm_cat(&*(t_75), &*(t_76));
r_98 = __nm_cat(&*(t_77), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C2 => {
t_78 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_79 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_78));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(" < ")));
t_81 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_82 = __nm_cat(&*(t_80), &*(t_81));
r_98 = __nm_cat(&*(t_82), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C3 => {
t_83 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_84 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" <= ")));
t_86 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_87 = __nm_cat(&*(t_85), &*(t_86));
r_98 = __nm_cat(&*(t_87), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C4 => {
t_88 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_89 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" > ")));
t_91 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_92 = __nm_cat(&*(t_90), &*(t_91));
r_98 = __nm_cat(&*(t_92), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C5 => {
t_93 = k_strata_fn_lang_print_cf1bc3af(v_66);
t_94 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_93));
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(" >= ")));
t_96 = k_strata_fn_lang_print_cf1bc3af(v_67);
t_97 = __nm_cat(&*(t_95), &*(t_96));
r_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_209 = r_98;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_fn_lang_print_cf1bc3af(v_99);
t_102 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_101));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(" in ")));
t_104 = k_strata_fn_lang_print_cf1bc3af(v_100);
t_105 = __nm_cat(&*(t_103), &*(t_104));
r_209 = __nm_cat(&*(t_105), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_fn_lang_print_cf1bc3af(v_106);
t_108 = __nm_cat(&*(Arc::<str>::from("is_null(")), &*(t_107));
r_209 = __nm_cat(&*(t_108), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_fn_lang_print_cf1bc3af(v_109);
t_111 = __nm_cat(&*(Arc::<str>::from("len(")), &*(t_110));
r_209 = __nm_cat(&*(t_111), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_112 = __f0.clone();
t_113 = k_strata_fn_lang_print_cf1bc3af(v_112);
t_114 = __nm_cat(&*(Arc::<str>::from("lower(")), &*(t_113));
r_209 = __nm_cat(&*(t_114), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
t_117 = k_strata_fn_lang_print_cf1bc3af(v_115);
t_118 = __nm_cat(&*(Arc::<str>::from("contains(")), &*(t_117));
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(", ")));
t_120 = k_strata_fn_lang_print_cf1bc3af(v_116);
t_121 = __nm_cat(&*(t_119), &*(t_120));
r_209 = __nm_cat(&*(t_121), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
t_124 = k_strata_fn_lang_print_cf1bc3af(v_122);
t_125 = __nm_cat(&*(Arc::<str>::from("starts_with(")), &*(t_124));
t_126 = __nm_cat(&*(t_125), &*(Arc::<str>::from(", ")));
t_127 = k_strata_fn_lang_print_cf1bc3af(v_123);
t_128 = __nm_cat(&*(t_126), &*(t_127));
r_209 = __nm_cat(&*(t_128), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_fn_lang_print_cf1bc3af(v_129);
t_131 = __nm_cat(&*(Arc::<str>::from("is_slug(")), &*(t_130));
r_209 = __nm_cat(&*(t_131), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_132 = __f0.clone();
t_133 = k_strata_fn_lang_print_cf1bc3af(v_132);
t_134 = __nm_cat(&*(Arc::<str>::from("graphemes(")), &*(t_133));
r_209 = __nm_cat(&*(t_134), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_135 = __f0.clone();
t_136 = k_strata_fn_lang_print_cf1bc3af(v_135);
t_137 = __nm_cat(&*(Arc::<str>::from("is_emoji(")), &*(t_136));
r_209 = __nm_cat(&*(t_137), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
t_142 = k_strata_fn_lang_print_cf1bc3af(v_138);
t_143 = __nm_cat(&*(Arc::<str>::from("ancestor_of(")), &*(t_142));
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(", ")));
t_145 = k_strata_fn_lang_print_cf1bc3af(v_139);
t_146 = __nm_cat(&*(t_144), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(", ")));
t_148 = k_strata_fn_lang_print_cf1bc3af(v_140);
t_149 = __nm_cat(&*(t_147), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(", ")));
t_151 = k_strata_fn_lang_print_cf1bc3af(v_141);
t_152 = __nm_cat(&*(t_150), &*(t_151));
r_209 = __nm_cat(&*(t_152), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
v_155 = __f2.clone();
t_156 = k_strata_fn_lang_print_cf1bc3af(v_153);
t_157 = __nm_cat(&*(Arc::<str>::from("if(")), &*(t_156));
t_158 = __nm_cat(&*(t_157), &*(Arc::<str>::from(", ")));
t_159 = k_strata_fn_lang_print_cf1bc3af(v_154);
t_160 = __nm_cat(&*(t_158), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(", ")));
t_162 = k_strata_fn_lang_print_cf1bc3af(v_155);
t_163 = __nm_cat(&*(t_161), &*(t_162));
r_209 = __nm_cat(&*(t_163), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_164 = __f0.clone();
v_165 = __f1.clone();
v_166 = __f2.clone();
{ let __nm_s = v_164;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
t_167 = k_strata_fn_lang_print_cf1bc3af(v_165);
t_168 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_167));
t_169 = __nm_cat(&*(t_168), &*(Arc::<str>::from(" + ")));
t_170 = k_strata_fn_lang_print_cf1bc3af(v_166);
t_171 = __nm_cat(&*(t_169), &*(t_170));
r_182 = __nm_cat(&*(t_171), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArithOp::C1 => {
t_172 = k_strata_fn_lang_print_cf1bc3af(v_165);
t_173 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_172));
t_174 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" - ")));
t_175 = k_strata_fn_lang_print_cf1bc3af(v_166);
t_176 = __nm_cat(&*(t_174), &*(t_175));
r_182 = __nm_cat(&*(t_176), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArithOp::C2 => {
t_177 = k_strata_fn_lang_print_cf1bc3af(v_165);
t_178 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_177));
t_179 = __nm_cat(&*(t_178), &*(Arc::<str>::from(" * ")));
t_180 = k_strata_fn_lang_print_cf1bc3af(v_166);
t_181 = __nm_cat(&*(t_179), &*(t_180));
r_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_209 = r_182;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
t_185 = k_strata_fn_lang_print_cf1bc3af(v_183);
t_186 = __nm_cat(&*(Arc::<str>::from("ms_between(")), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(", ")));
t_188 = k_strata_fn_lang_print_cf1bc3af(v_184);
t_189 = __nm_cat(&*(t_187), &*(t_188));
r_209 = __nm_cat(&*(t_189), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
{ let __nm_s = v_190;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
t_192 = k_strata_fn_lang_print_cf1bc3af(v_191);
t_193 = __nm_cat(&*(Arc::<str>::from("days(")), &*(t_192));
r_198 = __nm_cat(&*(t_193), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_194 = k_strata_fn_lang_print_cf1bc3af(v_191);
t_195 = __nm_cat(&*(Arc::<str>::from("hours(")), &*(t_194));
r_198 = __nm_cat(&*(t_195), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_DurationUnit::C2 => {
t_196 = k_strata_fn_lang_print_cf1bc3af(v_191);
t_197 = __nm_cat(&*(Arc::<str>::from("minutes(")), &*(t_196));
r_198 = __nm_cat(&*(t_197), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_209 = r_198;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
t_201 = k_strata_fn_lang_print_cf1bc3af(v_199);
t_202 = __nm_cat(&*(Arc::<str>::from("concat(")), &*(t_201));
t_203 = __nm_cat(&*(t_202), &*(Arc::<str>::from(", ")));
t_204 = k_strata_fn_lang_print_cf1bc3af(v_200);
t_205 = __nm_cat(&*(t_203), &*(t_204));
r_209 = __nm_cat(&*(t_205), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_206 = __f0.clone();
t_207 = k_strata_fn_lang_print_cf1bc3af(v_206);
t_208 = __nm_cat(&*(Arc::<str>::from("text(")), &*(t_207));
r_209 = __nm_cat(&*(t_208), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_209;
}

pub fn k_strata_fn_lang_print_quote_b6867799(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_5: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut r_21: Big = Big::default();
let mut r_22: Big = Big::default();
let mut r_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut x_25: u32 = 0u32;
let mut x_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u64 = 0u64;
let mut x_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut x_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut r_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Big = Big::default();
let mut r_43: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_4b9ecb9a { f_0: Arc::<str>::from(""), f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.fn.lang_print_quote");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_2[__nm_ix(t_7)].clone();
t_10 = t_5.f_1.clone();
t_11 = __nm_beq(t_6.clone(), t_10);
if (t_11) != 0 {
t_12 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_6.clone())))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_13 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_6.clone())) as u64));
x_14 = __nm_bofu(((t_13) as u128));
t_15 = Big::S(128i64);
t_16 = __nm_blt(x_14.clone(), t_15);
if (t_16) != 0 {
r_23 = Big::S(1i64);
} else {
t_17 = Big::S(224i64);
t_18 = __nm_blt(x_14.clone(), t_17);
if (t_18) != 0 {
r_22 = Big::S(2i64);
} else {
t_19 = Big::S(240i64);
t_20 = __nm_blt(x_14, t_19);
if (t_20) != 0 {
r_21 = Big::S(3i64);
} else {
r_21 = Big::S(4i64);
}
r_22 = r_21;
}
r_23 = r_22;
}
x_24 = r_23;
x_25 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6.clone());
x_26 = __nm_bofu(((x_25) as u128));
t_27 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(x_24.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_6.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_6.clone()), x_24.clone())))))))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_28 = (((__nm_btos(t_6.clone())) as u64)).wrapping_add(((__nm_btos(x_24.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_6.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_28)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_29 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_6.clone())) as u64), ((__nm_btos(x_24.clone())) as u64));
t_30 = t_5.f_0.clone();
x_31 = __nm_bofu(((x_25) as u128));
t_32 = Big::S(39i64);
t_33 = __nm_beq(x_31.clone(), t_32);
if (t_33) != 0 {
r_40 = Arc::<str>::from("\\'");
} else {
t_34 = Big::S(92i64);
t_35 = __nm_beq(x_31.clone(), t_34);
if (t_35) != 0 {
r_39 = Arc::<str>::from("\\\\");
} else {
t_36 = Big::S(10i64);
t_37 = __nm_beq(x_31, t_36);
if (t_37) != 0 {
r_38 = Arc::<str>::from("\\n");
} else {
r_38 = x_29;
}
r_39 = r_38;
}
r_40 = r_39;
}
t_41 = __nm_cat(&*(t_30), &*(r_40));
t_42 = __nm_badd(t_6, x_24);
r_43 = Tstd_Tuple2_4b9ecb9a { f_0: t_41, f_1: t_42 };
} else {
r_43 = t_5;
}
t_5 = r_43;
t_7 = (t_7).wrapping_add(1u64);
}
t_44 = t_5.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("'")), &*(t_44));
return __nm_cat(&*(t_45), &*(Arc::<str>::from("'")));
}

pub fn k_strata_fn_lang_scope_word_93643c5f(mut a0: Tstrata_types_Scope) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = Arc::<str>::from("record");
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = Arc::<str>::from("old");
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = Arc::<str>::from("new");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_fn_lang_value_print_960ad84b(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut v_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: u8 = 0u8;
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_25 = Arc::<str>::from("null");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
if (v_0) != 0 {
r_1 = Arc::<str>::from("true");
} else {
r_1 = Arc::<str>::from("false");
}
r_25 = r_1;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofs(((v_2) as i128));
r_25 = __nm_bdec(t_3);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_25 = k_strata_fn_lang_print_quote_b6867799(v_4);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
t_6 = __nm_bofs(((v_5) as i128));
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(&*(Arc::<str>::from("time(")), &*(t_7));
r_25 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = __nm_bofu(((t_10) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(Arc::<str>::from("ref(")), &*(t_12));
r_25 = __nm_cat(&*(t_13), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_14 = __f0.clone();
t_15 = Arc::<str>::from("[");
t_17 = 0u64;
t_18 = (v_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.fn.lang_value_print");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = v_14[__nm_ix(t_17)].clone();
t_20 = __nm_seq(&*(t_15.clone()), &*(Arc::<str>::from("[")));
if (t_20) != 0 {
t_21 = k_strata_fn_lang_value_print_960ad84b(t_16);
r_24 = __nm_cat(&*(t_15), &*(t_21));
} else {
t_22 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", ")));
t_23 = k_strata_fn_lang_value_print_960ad84b(t_16);
r_24 = __nm_cat(&*(t_22), &*(t_23));
}
t_15 = r_24;
t_17 = (t_17).wrapping_add(1u64);
}
r_25 = __nm_cat(&*(t_15), &*(Arc::<str>::from("]")));
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

