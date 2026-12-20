#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_types_1::*;

pub fn k_strata_fn_lang_print_cf1bc3af(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: u8 = 0u8;
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut r_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut r_56: Arc<String> = Arc::new(String::new());
let mut v_57: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: u8 = 0u8;
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: u8 = 0u8;
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: u8 = 0u8;
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut r_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut r_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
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
let mut t_117: Arc<String> = Arc::new(String::new());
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
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut r_139: Arc<String> = Arc::new(String::new());
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut v_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut v_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut v_175: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_176: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut v_185: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut v_190: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut v_195: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_201: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_202: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_221: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_222: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut v_235: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut r_262: Arc<String> = Arc::new(String::new());
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_264: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut v_273: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_274: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut r_287: Arc<String> = Arc::new(String::new());
let mut v_288: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_289: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut v_298: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut r_303: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_303 = k_strata_fn_lang_value_print_960ad84b(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
t_3 = k_strata_fn_lang_scope_word_93643c5f(v_1);
t_4 = k_strata_fn_lang_print_cf1bc3af_ke8fe4a18();
t_5 = __nm_cat(t_3, &*{t_4});
r_303 = __nm_cat(t_5, &*{v_2});
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
t_9 = k_strata_fn_lang_scope_word_93643c5f(v_6);
t_10 = k_strata_fn_lang_print_cf1bc3af_ke8fe4a18();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{v_7});
t_13 = k_strata_fn_lang_print_cf1bc3af_ke8fe4a18();
t_14 = __nm_cat(t_12, &*{t_13});
r_303 = __nm_cat(t_14, &*{v_8});
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_15 = __f0;
t_16 = k_strata_fn_lang_print_cf1bc3af_k77016244();
r_303 = __nm_cat(t_16, &*{v_15});
}
__nm_Tstrata_types_Expr::C4 => {
r_303 = k_strata_fn_lang_print_cf1bc3af_k5cf2a5bc();
}
__nm_Tstrata_types_Expr::C5 => {
r_303 = k_strata_fn_lang_print_cf1bc3af_k48f40fa3();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_17 = __f0;
t_18 = k_strata_fn_lang_print_cf1bc3af_k61a096b1();
t_19 = __nm_cat(t_18, &*{v_17.f_0});
t_20 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_19, &*{t_20});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_21 = __f0;
t_22 = k_strata_fn_lang_print_cf1bc3af_kde961b52();
t_23 = k_strata_fn_lang_print_cf1bc3af(v_21);
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_24, &*{t_25});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_26 = __f0;
t_27 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_28 = t_27;
t_30 = 0u64;
t_31 = (v_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = v_26[__nm_ix(t_30)].clone();
t_33 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_34 = __nm_seq(&*{t_28.clone()}, &*{t_33});
if (t_34) != 0 {
t_35 = k_strata_fn_lang_print_cf1bc3af(t_29);
r_39 = __nm_cat(t_28, &*{t_35});
} else {
t_36 = k_strata_fn_lang_print_cf1bc3af_ke201a850();
t_37 = __nm_cat(t_28, &*{t_36});
t_38 = k_strata_fn_lang_print_cf1bc3af(t_29);
r_39 = __nm_cat(t_37, &*{t_38});
}
t_28 = r_39;
t_30 = (t_30).wrapping_add(1u64);
}
t_40 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_41 = __nm_seq(&*{t_28}, &*{t_40});
if (t_41) != 0 {
r_56 = k_strata_fn_lang_print_cf1bc3af_ke4632e07();
} else {
t_42 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_43 = t_42;
t_45 = 0u64;
t_46 = (v_26.len() as u64);
'l_L_47: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_26[__nm_ix(t_45)].clone();
t_48 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_49 = __nm_seq(&*{t_43.clone()}, &*{t_48});
if (t_49) != 0 {
t_50 = k_strata_fn_lang_print_cf1bc3af(t_44);
r_54 = __nm_cat(t_43, &*{t_50});
} else {
t_51 = k_strata_fn_lang_print_cf1bc3af_ke201a850();
t_52 = __nm_cat(t_43, &*{t_51});
t_53 = k_strata_fn_lang_print_cf1bc3af(t_44);
r_54 = __nm_cat(t_52, &*{t_53});
}
t_43 = r_54;
t_45 = (t_45).wrapping_add(1u64);
}
t_55 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_56 = __nm_cat(t_43, &*{t_55});
}
r_303 = r_56;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_57 = __f0;
t_58 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_59 = t_58;
t_61 = 0u64;
t_62 = (v_57.len() as u64);
'l_L_63: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = v_57[__nm_ix(t_61)].clone();
t_64 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_65 = __nm_seq(&*{t_59.clone()}, &*{t_64});
if (t_65) != 0 {
t_66 = k_strata_fn_lang_print_cf1bc3af(t_60);
r_70 = __nm_cat(t_59, &*{t_66});
} else {
t_67 = k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8();
t_68 = __nm_cat(t_59, &*{t_67});
t_69 = k_strata_fn_lang_print_cf1bc3af(t_60);
r_70 = __nm_cat(t_68, &*{t_69});
}
t_59 = r_70;
t_61 = (t_61).wrapping_add(1u64);
}
t_71 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_72 = __nm_seq(&*{t_59}, &*{t_71});
if (t_72) != 0 {
r_87 = k_strata_fn_lang_print_cf1bc3af_k5ca9d090();
} else {
t_73 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_74 = t_73;
t_76 = 0u64;
t_77 = (v_57.len() as u64);
'l_L_78: loop {
__nm_tick("strata.fn.lang_print");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = v_57[__nm_ix(t_76)].clone();
t_79 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_80 = __nm_seq(&*{t_74.clone()}, &*{t_79});
if (t_80) != 0 {
t_81 = k_strata_fn_lang_print_cf1bc3af(t_75);
r_85 = __nm_cat(t_74, &*{t_81});
} else {
t_82 = k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8();
t_83 = __nm_cat(t_74, &*{t_82});
t_84 = k_strata_fn_lang_print_cf1bc3af(t_75);
r_85 = __nm_cat(t_83, &*{t_84});
}
t_74 = r_85;
t_76 = (t_76).wrapping_add(1u64);
}
t_86 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_87 = __nm_cat(t_74, &*{t_86});
}
r_303 = r_87;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
{ let __nm_s = v_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_91 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_92 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = k_strata_fn_lang_print_cf1bc3af_k7b6e8d73();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_97, &*{t_98});
}
__nm_Tstrata_types_CmpOp::C1 => {
t_99 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_100 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_fn_lang_print_cf1bc3af_kae699e2d();
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_105, &*{t_106});
}
__nm_Tstrata_types_CmpOp::C2 => {
t_107 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_108 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_fn_lang_print_cf1bc3af_k53b518e5();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_113, &*{t_114});
}
__nm_Tstrata_types_CmpOp::C3 => {
t_115 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_116 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_fn_lang_print_cf1bc3af_kdbf74c9b();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_121, &*{t_122});
}
__nm_Tstrata_types_CmpOp::C4 => {
t_123 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_124 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = k_strata_fn_lang_print_cf1bc3af_kcafd1d1b();
t_127 = __nm_cat(t_125, &*{t_126});
t_128 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_129, &*{t_130});
}
__nm_Tstrata_types_CmpOp::C5 => {
t_131 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_132 = k_strata_fn_lang_print_cf1bc3af(v_89);
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = k_strata_fn_lang_print_cf1bc3af_kc6b4485a();
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_fn_lang_print_cf1bc3af(v_90);
t_137 = __nm_cat(t_135, &*{t_136});
t_138 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_139 = __nm_cat(t_137, &*{t_138});
}
_ => {
__nm_trap();
}
}
}
r_303 = r_139;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_140 = __f0;
v_141 = __f1;
t_142 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_143 = k_strata_fn_lang_print_cf1bc3af(v_140);
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_fn_lang_print_cf1bc3af_kc263c4b2();
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = k_strata_fn_lang_print_cf1bc3af(v_141);
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_148, &*{t_149});
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_150 = __f0;
t_151 = k_strata_fn_lang_print_cf1bc3af_k2b391e16();
t_152 = k_strata_fn_lang_print_cf1bc3af(v_150);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_153, &*{t_154});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_155 = __f0;
t_156 = k_strata_fn_lang_print_cf1bc3af_k2874a501();
t_157 = k_strata_fn_lang_print_cf1bc3af(v_155);
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_158, &*{t_159});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_160 = __f0;
t_161 = k_strata_fn_lang_print_cf1bc3af_k97ef9bb7();
t_162 = k_strata_fn_lang_print_cf1bc3af(v_160);
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_163, &*{t_164});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_165 = __f0;
v_166 = __f1;
t_167 = k_strata_fn_lang_print_cf1bc3af_k328ab18a();
t_168 = k_strata_fn_lang_print_cf1bc3af(v_165);
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = k_strata_fn_lang_print_cf1bc3af(v_166);
t_173 = __nm_cat(t_171, &*{t_172});
t_174 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_173, &*{t_174});
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_175 = __f0;
v_176 = __f1;
t_177 = k_strata_fn_lang_print_cf1bc3af_kd516011c();
t_178 = k_strata_fn_lang_print_cf1bc3af(v_175);
t_179 = __nm_cat(t_177, &*{t_178});
t_180 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_fn_lang_print_cf1bc3af(v_176);
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_183, &*{t_184});
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_185 = __f0;
t_186 = k_strata_fn_lang_print_cf1bc3af_k0db293a0();
t_187 = k_strata_fn_lang_print_cf1bc3af(v_185);
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_188, &*{t_189});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_190 = __f0;
t_191 = k_strata_fn_lang_print_cf1bc3af_kde1aae5a();
t_192 = k_strata_fn_lang_print_cf1bc3af(v_190);
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_193, &*{t_194});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_195 = __f0;
t_196 = k_strata_fn_lang_print_cf1bc3af_k6b793b05();
t_197 = k_strata_fn_lang_print_cf1bc3af(v_195);
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_198, &*{t_199});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_200 = __f0;
v_201 = __f1;
v_202 = __f2;
v_203 = __f3;
t_204 = k_strata_fn_lang_print_cf1bc3af_k02dbefe5();
t_205 = k_strata_fn_lang_print_cf1bc3af(v_200);
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = k_strata_fn_lang_print_cf1bc3af(v_201);
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_212 = __nm_cat(t_210, &*{t_211});
t_213 = k_strata_fn_lang_print_cf1bc3af(v_202);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = k_strata_fn_lang_print_cf1bc3af(v_203);
t_218 = __nm_cat(t_216, &*{t_217});
t_219 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_218, &*{t_219});
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_220 = __f0;
v_221 = __f1;
v_222 = __f2;
t_223 = k_strata_fn_lang_print_cf1bc3af_ke18b760b();
t_224 = k_strata_fn_lang_print_cf1bc3af(v_220);
t_225 = __nm_cat(t_223, &*{t_224});
t_226 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_227 = __nm_cat(t_225, &*{t_226});
t_228 = k_strata_fn_lang_print_cf1bc3af(v_221);
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = k_strata_fn_lang_print_cf1bc3af(v_222);
t_233 = __nm_cat(t_231, &*{t_232});
t_234 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_233, &*{t_234});
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_235 = __f0;
v_236 = __f1;
v_237 = __f2;
{ let __nm_s = v_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
t_238 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_239 = k_strata_fn_lang_print_cf1bc3af(v_236);
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_fn_lang_print_cf1bc3af_k5c738df5();
t_242 = __nm_cat(t_240, &*{t_241});
t_243 = k_strata_fn_lang_print_cf1bc3af(v_237);
t_244 = __nm_cat(t_242, &*{t_243});
t_245 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_262 = __nm_cat(t_244, &*{t_245});
}
__nm_Tstrata_types_ArithOp::C1 => {
t_246 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_247 = k_strata_fn_lang_print_cf1bc3af(v_236);
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = k_strata_fn_lang_print_cf1bc3af_kd019d540();
t_250 = __nm_cat(t_248, &*{t_249});
t_251 = k_strata_fn_lang_print_cf1bc3af(v_237);
t_252 = __nm_cat(t_250, &*{t_251});
t_253 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_262 = __nm_cat(t_252, &*{t_253});
}
__nm_Tstrata_types_ArithOp::C2 => {
t_254 = k_strata_fn_lang_print_cf1bc3af_kc8b82542();
t_255 = k_strata_fn_lang_print_cf1bc3af(v_236);
t_256 = __nm_cat(t_254, &*{t_255});
t_257 = k_strata_fn_lang_print_cf1bc3af_ka056f8bb();
t_258 = __nm_cat(t_256, &*{t_257});
t_259 = k_strata_fn_lang_print_cf1bc3af(v_237);
t_260 = __nm_cat(t_258, &*{t_259});
t_261 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_262 = __nm_cat(t_260, &*{t_261});
}
_ => {
__nm_trap();
}
}
}
r_303 = r_262;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_263 = __f0;
v_264 = __f1;
t_265 = k_strata_fn_lang_print_cf1bc3af_k0b61145e();
t_266 = k_strata_fn_lang_print_cf1bc3af(v_263);
t_267 = __nm_cat(t_265, &*{t_266});
t_268 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_fn_lang_print_cf1bc3af(v_264);
t_271 = __nm_cat(t_269, &*{t_270});
t_272 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_271, &*{t_272});
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_273 = __f0;
v_274 = __f1;
{ let __nm_s = v_273;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
t_275 = k_strata_fn_lang_print_cf1bc3af_ka11eb634();
t_276 = k_strata_fn_lang_print_cf1bc3af(v_274);
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_287 = __nm_cat(t_277, &*{t_278});
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_279 = k_strata_fn_lang_print_cf1bc3af_kc20200ac();
t_280 = k_strata_fn_lang_print_cf1bc3af(v_274);
t_281 = __nm_cat(t_279, &*{t_280});
t_282 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_287 = __nm_cat(t_281, &*{t_282});
}
__nm_Tstrata_types_DurationUnit::C2 => {
t_283 = k_strata_fn_lang_print_cf1bc3af_k94cc27d0();
t_284 = k_strata_fn_lang_print_cf1bc3af(v_274);
t_285 = __nm_cat(t_283, &*{t_284});
t_286 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_287 = __nm_cat(t_285, &*{t_286});
}
_ => {
__nm_trap();
}
}
}
r_303 = r_287;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_288 = __f0;
v_289 = __f1;
t_290 = k_strata_fn_lang_print_cf1bc3af_ke61f2d00();
t_291 = k_strata_fn_lang_print_cf1bc3af(v_288);
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = k_strata_fn_lang_print_cf1bc3af_k61f7d5fb();
t_294 = __nm_cat(t_292, &*{t_293});
t_295 = k_strata_fn_lang_print_cf1bc3af(v_289);
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_296, &*{t_297});
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_298 = __f0;
t_299 = k_strata_fn_lang_print_cf1bc3af_kfc9ea618();
t_300 = k_strata_fn_lang_print_cf1bc3af(v_298);
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = k_strata_fn_lang_print_cf1bc3af_k67e2cd79();
r_303 = __nm_cat(t_301, &*{t_302});
}
_ => {
__nm_trap();
}
}
}
return r_303;
}

fn k_strata_fn_lang_print_cf1bc3af_k02dbefe5__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k02dbefe5() -> Arc<String> { __nm_konst(5301239509788485065u64, "k_strata_fn_lang_print_cf1bc3af_k02dbefe5", k_strata_fn_lang_print_cf1bc3af_k02dbefe5__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k0b61145e__nm_init() -> Arc<String> {
return Arc::new(String::from("ms_between("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k0b61145e() -> Arc<String> { __nm_konst(5441125808114972978u64, "k_strata_fn_lang_print_cf1bc3af_k0b61145e", k_strata_fn_lang_print_cf1bc3af_k0b61145e__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k0db293a0__nm_init() -> Arc<String> {
return Arc::new(String::from("is_slug("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k0db293a0() -> Arc<String> { __nm_konst(16884840164783196055u64, "k_strata_fn_lang_print_cf1bc3af_k0db293a0", k_strata_fn_lang_print_cf1bc3af_k0db293a0__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k2874a501__nm_init() -> Arc<String> {
return Arc::new(String::from("len("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k2874a501() -> Arc<String> { __nm_konst(14561595144449680093u64, "k_strata_fn_lang_print_cf1bc3af_k2874a501", k_strata_fn_lang_print_cf1bc3af_k2874a501__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k2b391e16__nm_init() -> Arc<String> {
return Arc::new(String::from("is_null("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k2b391e16() -> Arc<String> { __nm_konst(16629871194850827428u64, "k_strata_fn_lang_print_cf1bc3af_k2b391e16", k_strata_fn_lang_print_cf1bc3af_k2b391e16__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k328ab18a__nm_init() -> Arc<String> {
return Arc::new(String::from("contains("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k328ab18a() -> Arc<String> { __nm_konst(9440505190764045356u64, "k_strata_fn_lang_print_cf1bc3af_k328ab18a", k_strata_fn_lang_print_cf1bc3af_k328ab18a__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k48f40fa3__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k48f40fa3() -> Arc<String> { __nm_konst(9853728457958434244u64, "k_strata_fn_lang_print_cf1bc3af_k48f40fa3", k_strata_fn_lang_print_cf1bc3af_k48f40fa3__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k53b518e5__nm_init() -> Arc<String> {
return Arc::new(String::from(" < "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k53b518e5() -> Arc<String> { __nm_konst(15679846164427126902u64, "k_strata_fn_lang_print_cf1bc3af_k53b518e5", k_strata_fn_lang_print_cf1bc3af_k53b518e5__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k5c738df5__nm_init() -> Arc<String> {
return Arc::new(String::from(" + "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k5c738df5() -> Arc<String> { __nm_konst(1232558654898060742u64, "k_strata_fn_lang_print_cf1bc3af_k5c738df5", k_strata_fn_lang_print_cf1bc3af_k5c738df5__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k5ca9d090__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k5ca9d090() -> Arc<String> { __nm_konst(9554046942217545261u64, "k_strata_fn_lang_print_cf1bc3af_k5ca9d090", k_strata_fn_lang_print_cf1bc3af_k5ca9d090__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k5cf2a5bc__nm_init() -> Arc<String> {
return Arc::new(String::from("now"));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k5cf2a5bc() -> Arc<String> { __nm_konst(8059060108052987878u64, "k_strata_fn_lang_print_cf1bc3af_k5cf2a5bc", k_strata_fn_lang_print_cf1bc3af_k5cf2a5bc__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k61a096b1__nm_init() -> Arc<String> {
return Arc::new(String::from("has_role("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k61a096b1() -> Arc<String> { __nm_konst(10821354982724512885u64, "k_strata_fn_lang_print_cf1bc3af_k61a096b1", k_strata_fn_lang_print_cf1bc3af_k61a096b1__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k61f7d5fb__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k61f7d5fb() -> Arc<String> { __nm_konst(17141485957263072061u64, "k_strata_fn_lang_print_cf1bc3af_k61f7d5fb", k_strata_fn_lang_print_cf1bc3af_k61f7d5fb__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k67e2cd79__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k67e2cd79() -> Arc<String> { __nm_konst(3729483989987082658u64, "k_strata_fn_lang_print_cf1bc3af_k67e2cd79", k_strata_fn_lang_print_cf1bc3af_k67e2cd79__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k6b793b05__nm_init() -> Arc<String> {
return Arc::new(String::from("is_emoji("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k6b793b05() -> Arc<String> { __nm_konst(12137210225539379797u64, "k_strata_fn_lang_print_cf1bc3af_k6b793b05", k_strata_fn_lang_print_cf1bc3af_k6b793b05__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k77016244__nm_init() -> Arc<String> {
return Arc::new(String::from("param."));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k77016244() -> Arc<String> { __nm_konst(6295581041932670744u64, "k_strata_fn_lang_print_cf1bc3af_k77016244", k_strata_fn_lang_print_cf1bc3af_k77016244__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k7b6e8d73__nm_init() -> Arc<String> {
return Arc::new(String::from(" == "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k7b6e8d73() -> Arc<String> { __nm_konst(10578750078246823535u64, "k_strata_fn_lang_print_cf1bc3af_k7b6e8d73", k_strata_fn_lang_print_cf1bc3af_k7b6e8d73__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k94cc27d0__nm_init() -> Arc<String> {
return Arc::new(String::from("minutes("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k94cc27d0() -> Arc<String> { __nm_konst(5360015742087604396u64, "k_strata_fn_lang_print_cf1bc3af_k94cc27d0", k_strata_fn_lang_print_cf1bc3af_k94cc27d0__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_k97ef9bb7__nm_init() -> Arc<String> {
return Arc::new(String::from("lower("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_k97ef9bb7() -> Arc<String> { __nm_konst(4271549276158924860u64, "k_strata_fn_lang_print_cf1bc3af_k97ef9bb7", k_strata_fn_lang_print_cf1bc3af_k97ef9bb7__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ka056f8bb__nm_init() -> Arc<String> {
return Arc::new(String::from(" * "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ka056f8bb() -> Arc<String> { __nm_konst(18190250736022145603u64, "k_strata_fn_lang_print_cf1bc3af_ka056f8bb", k_strata_fn_lang_print_cf1bc3af_ka056f8bb__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ka11eb634__nm_init() -> Arc<String> {
return Arc::new(String::from("days("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ka11eb634() -> Arc<String> { __nm_konst(15088324698748319679u64, "k_strata_fn_lang_print_cf1bc3af_ka11eb634", k_strata_fn_lang_print_cf1bc3af_ka11eb634__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kae699e2d__nm_init() -> Arc<String> {
return Arc::new(String::from(" != "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kae699e2d() -> Arc<String> { __nm_konst(9787950509481493300u64, "k_strata_fn_lang_print_cf1bc3af_kae699e2d", k_strata_fn_lang_print_cf1bc3af_kae699e2d__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8__nm_init() -> Arc<String> {
return Arc::new(String::from(" or "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8() -> Arc<String> { __nm_konst(9673573371854110142u64, "k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8", k_strata_fn_lang_print_cf1bc3af_kbd5dfbc8__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kc20200ac__nm_init() -> Arc<String> {
return Arc::new(String::from("hours("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kc20200ac() -> Arc<String> { __nm_konst(1020857276228477374u64, "k_strata_fn_lang_print_cf1bc3af_kc20200ac", k_strata_fn_lang_print_cf1bc3af_kc20200ac__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kc263c4b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" in "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kc263c4b2() -> Arc<String> { __nm_konst(2765346064877524650u64, "k_strata_fn_lang_print_cf1bc3af_kc263c4b2", k_strata_fn_lang_print_cf1bc3af_kc263c4b2__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kc6b4485a__nm_init() -> Arc<String> {
return Arc::new(String::from(" >= "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kc6b4485a() -> Arc<String> { __nm_konst(7068948991797361941u64, "k_strata_fn_lang_print_cf1bc3af_kc6b4485a", k_strata_fn_lang_print_cf1bc3af_kc6b4485a__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kc8b82542__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kc8b82542() -> Arc<String> { __nm_konst(8363796375373524310u64, "k_strata_fn_lang_print_cf1bc3af_kc8b82542", k_strata_fn_lang_print_cf1bc3af_kc8b82542__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kcafd1d1b__nm_init() -> Arc<String> {
return Arc::new(String::from(" > "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kcafd1d1b() -> Arc<String> { __nm_konst(2339904111904030679u64, "k_strata_fn_lang_print_cf1bc3af_kcafd1d1b", k_strata_fn_lang_print_cf1bc3af_kcafd1d1b__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kd019d540__nm_init() -> Arc<String> {
return Arc::new(String::from(" - "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kd019d540() -> Arc<String> { __nm_konst(4493662346293152268u64, "k_strata_fn_lang_print_cf1bc3af_kd019d540", k_strata_fn_lang_print_cf1bc3af_kd019d540__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kd516011c__nm_init() -> Arc<String> {
return Arc::new(String::from("starts_with("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kd516011c() -> Arc<String> { __nm_konst(2903134681133604431u64, "k_strata_fn_lang_print_cf1bc3af_kd516011c", k_strata_fn_lang_print_cf1bc3af_kd516011c__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kdbf74c9b__nm_init() -> Arc<String> {
return Arc::new(String::from(" <= "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kdbf74c9b() -> Arc<String> { __nm_konst(11222023497305548588u64, "k_strata_fn_lang_print_cf1bc3af_kdbf74c9b", k_strata_fn_lang_print_cf1bc3af_kdbf74c9b__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kde1aae5a__nm_init() -> Arc<String> {
return Arc::new(String::from("graphemes("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kde1aae5a() -> Arc<String> { __nm_konst(17091609999704026698u64, "k_strata_fn_lang_print_cf1bc3af_kde1aae5a", k_strata_fn_lang_print_cf1bc3af_kde1aae5a__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kde961b52__nm_init() -> Arc<String> {
return Arc::new(String::from("not("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kde961b52() -> Arc<String> { __nm_konst(6819509881024740073u64, "k_strata_fn_lang_print_cf1bc3af_kde961b52", k_strata_fn_lang_print_cf1bc3af_kde961b52__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ke18b760b__nm_init() -> Arc<String> {
return Arc::new(String::from("if("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ke18b760b() -> Arc<String> { __nm_konst(10253364724906620109u64, "k_strata_fn_lang_print_cf1bc3af_ke18b760b", k_strata_fn_lang_print_cf1bc3af_ke18b760b__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ke201a850__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ke201a850() -> Arc<String> { __nm_konst(8806069161254965477u64, "k_strata_fn_lang_print_cf1bc3af_ke201a850", k_strata_fn_lang_print_cf1bc3af_ke201a850__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ke4632e07__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ke4632e07() -> Arc<String> { __nm_konst(7571576079937445611u64, "k_strata_fn_lang_print_cf1bc3af_ke4632e07", k_strata_fn_lang_print_cf1bc3af_ke4632e07__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ke61f2d00__nm_init() -> Arc<String> {
return Arc::new(String::from("concat("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ke61f2d00() -> Arc<String> { __nm_konst(319826414181324998u64, "k_strata_fn_lang_print_cf1bc3af_ke61f2d00", k_strata_fn_lang_print_cf1bc3af_ke61f2d00__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_ke8fe4a18__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_fn_lang_print_cf1bc3af_ke8fe4a18() -> Arc<String> { __nm_konst(14423048547889441172u64, "k_strata_fn_lang_print_cf1bc3af_ke8fe4a18", k_strata_fn_lang_print_cf1bc3af_ke8fe4a18__nm_init) }

fn k_strata_fn_lang_print_cf1bc3af_kfc9ea618__nm_init() -> Arc<String> {
return Arc::new(String::from("text("));
}

pub fn k_strata_fn_lang_print_cf1bc3af_kfc9ea618() -> Arc<String> { __nm_konst(10230438604260722062u64, "k_strata_fn_lang_print_cf1bc3af_kfc9ea618", k_strata_fn_lang_print_cf1bc3af_kfc9ea618__nm_init) }

pub fn k_strata_fn_lang_print_quote_b6867799(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_5: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut r_20: Big = Big::default();
let mut r_21: Big = Big::default();
let mut r_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut x_24: u32 = 0u32;
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u64 = 0u64;
let mut x_28: Arc<String> = Arc::new(String::new());
let mut x_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut r_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Big = Big::default();
let mut r_41: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
t_0 = k_strata_fn_lang_print_quote_b6867799_kdf64e0bb();
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = k_strata_fn_lang_print_quote_b6867799_k8ce3e43e();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.fn.lang_print_quote");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = __nm_beq(t_6.clone(), t_5.f_1.clone());
if (t_10) != 0 {
t_11 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_6.clone())))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_12 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64));
x_13 = __nm_bofu(((t_12) as u128));
t_14 = Big::S(128i64);
t_15 = __nm_blt(x_13.clone(), t_14);
if (t_15) != 0 {
r_22 = Big::S(1i64);
} else {
t_16 = Big::S(224i64);
t_17 = __nm_blt(x_13.clone(), t_16);
if (t_17) != 0 {
r_21 = Big::S(2i64);
} else {
t_18 = Big::S(240i64);
t_19 = __nm_blt(x_13, t_18);
if (t_19) != 0 {
r_20 = Big::S(3i64);
} else {
r_20 = Big::S(4i64);
}
r_21 = r_20;
}
r_22 = r_21;
}
x_23 = r_22;
x_24 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6.clone());
x_25 = __nm_bofu(((x_24) as u128));
t_26 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(x_23.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), t_6.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), t_6.clone()), x_23.clone())))))))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_27 = (((__nm_btos(t_6.clone())) as u64)).wrapping_add(((__nm_btos(x_23.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_27)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.fn.lang_print_quote", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_28 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64), ((__nm_btos(x_23.clone())) as u64));
x_29 = __nm_bofu(((x_24) as u128));
t_30 = Big::S(39i64);
t_31 = __nm_beq(x_29.clone(), t_30);
if (t_31) != 0 {
r_38 = k_strata_fn_lang_print_quote_b6867799_k420cfd7b();
} else {
t_32 = Big::S(92i64);
t_33 = __nm_beq(x_29.clone(), t_32);
if (t_33) != 0 {
r_37 = k_strata_fn_lang_print_quote_b6867799_kaf76156d();
} else {
t_34 = Big::S(10i64);
t_35 = __nm_beq(x_29, t_34);
if (t_35) != 0 {
r_36 = k_strata_fn_lang_print_quote_b6867799_k5be14b42();
} else {
r_36 = x_28;
}
r_37 = r_36;
}
r_38 = r_37;
}
t_39 = __nm_cat(t_5.f_0, &*{r_38});
t_40 = __nm_badd(t_6, x_23);
r_41 = Tstd_Tuple2_4b9ecb9a { f_0: t_39, f_1: t_40 };
} else {
r_41 = t_5;
}
t_5 = r_41;
t_7 = (t_7).wrapping_add(1u64);
}
t_42 = __nm_cat(t_0, &*{t_5.f_0});
t_43 = k_strata_fn_lang_print_quote_b6867799_kdf64e0bb();
return __nm_cat(t_42, &*{t_43});
}

fn k_strata_fn_lang_print_quote_b6867799_k420cfd7b__nm_init() -> Arc<String> {
return Arc::new(String::from("\\'"));
}

pub fn k_strata_fn_lang_print_quote_b6867799_k420cfd7b() -> Arc<String> { __nm_konst(17639547971591238188u64, "k_strata_fn_lang_print_quote_b6867799_k420cfd7b", k_strata_fn_lang_print_quote_b6867799_k420cfd7b__nm_init) }

fn k_strata_fn_lang_print_quote_b6867799_k5be14b42__nm_init() -> Arc<String> {
return Arc::new(String::from("\\n"));
}

pub fn k_strata_fn_lang_print_quote_b6867799_k5be14b42() -> Arc<String> { __nm_konst(8136236977756096798u64, "k_strata_fn_lang_print_quote_b6867799_k5be14b42", k_strata_fn_lang_print_quote_b6867799_k5be14b42__nm_init) }

fn k_strata_fn_lang_print_quote_b6867799_k8ce3e43e__nm_init() -> Tstd_Tuple2_4b9ecb9a {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return Tstd_Tuple2_4b9ecb9a { f_0: Arc::new(String::new()), f_1: t_0 };
}

pub fn k_strata_fn_lang_print_quote_b6867799_k8ce3e43e() -> Tstd_Tuple2_4b9ecb9a { __nm_konst(5869688588006703518u64, "k_strata_fn_lang_print_quote_b6867799_k8ce3e43e", k_strata_fn_lang_print_quote_b6867799_k8ce3e43e__nm_init) }

fn k_strata_fn_lang_print_quote_b6867799_kaf76156d__nm_init() -> Arc<String> {
return Arc::new(String::from("\\\\"));
}

pub fn k_strata_fn_lang_print_quote_b6867799_kaf76156d() -> Arc<String> { __nm_konst(801115815760602839u64, "k_strata_fn_lang_print_quote_b6867799_kaf76156d", k_strata_fn_lang_print_quote_b6867799_kaf76156d__nm_init) }

fn k_strata_fn_lang_print_quote_b6867799_kdf64e0bb__nm_init() -> Arc<String> {
return Arc::new(String::from("'"));
}

pub fn k_strata_fn_lang_print_quote_b6867799_kdf64e0bb() -> Arc<String> { __nm_konst(1223617095410966372u64, "k_strata_fn_lang_print_quote_b6867799_kdf64e0bb", k_strata_fn_lang_print_quote_b6867799_kdf64e0bb__nm_init) }

pub fn k_strata_fn_lang_scope_word_93643c5f(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_fn_lang_scope_word_93643c5f_k2e72c500();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_fn_lang_scope_word_93643c5f_k315a1383();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_fn_lang_scope_word_93643c5f_kc21ed3cb();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_fn_lang_scope_word_93643c5f_k2e72c500__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_fn_lang_scope_word_93643c5f_k2e72c500() -> Arc<String> { __nm_konst(15057037781486236820u64, "k_strata_fn_lang_scope_word_93643c5f_k2e72c500", k_strata_fn_lang_scope_word_93643c5f_k2e72c500__nm_init) }

fn k_strata_fn_lang_scope_word_93643c5f_k315a1383__nm_init() -> Arc<String> {
return Arc::new(String::from("old"));
}

pub fn k_strata_fn_lang_scope_word_93643c5f_k315a1383() -> Arc<String> { __nm_konst(6738800963796817233u64, "k_strata_fn_lang_scope_word_93643c5f_k315a1383", k_strata_fn_lang_scope_word_93643c5f_k315a1383__nm_init) }

fn k_strata_fn_lang_scope_word_93643c5f_kc21ed3cb__nm_init() -> Arc<String> {
return Arc::new(String::from("new"));
}

pub fn k_strata_fn_lang_scope_word_93643c5f_kc21ed3cb() -> Arc<String> { __nm_konst(10895468541960959047u64, "k_strata_fn_lang_scope_word_93643c5f_kc21ed3cb", k_strata_fn_lang_scope_word_93643c5f_kc21ed3cb__nm_init) }

pub fn k_strata_fn_lang_value_print_960ad84b(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<String> = Arc::new(String::new());
let mut v_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut v_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_32 = k_strata_fn_lang_value_print_960ad84b_k558292ac();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
if (v_0) != 0 {
r_1 = k_strata_fn_lang_value_print_960ad84b_k43b79499();
} else {
r_1 = k_strata_fn_lang_value_print_960ad84b_k379abe49();
}
r_32 = r_1;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0;
t_3 = __nm_bofs(((v_2) as i128));
r_32 = __nm_bdec(t_3);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0;
r_32 = k_strata_fn_lang_print_quote_b6867799(v_4);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0;
t_6 = k_strata_fn_lang_value_print_960ad84b_k8758a0b9();
t_7 = __nm_bofs(((v_5) as i128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_fn_lang_value_print_960ad84b_k1584d71b();
r_32 = __nm_cat(t_9, &*{t_10});
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0;
t_12 = k_strata_fn_lang_value_print_960ad84b_k9a8e177f();
t_13 = __nm_bofu(((v_11.f_0) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_fn_lang_value_print_960ad84b_k1584d71b();
r_32 = __nm_cat(t_15, &*{t_16});
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_17 = __f0;
t_18 = k_strata_fn_lang_value_print_960ad84b_kf9ec4f94();
t_19 = t_18;
t_21 = 0u64;
t_22 = (v_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.fn.lang_value_print");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = v_17[__nm_ix(t_21)].clone();
t_24 = k_strata_fn_lang_value_print_960ad84b_kf9ec4f94();
t_25 = __nm_seq(&*{t_19.clone()}, &*{t_24});
if (t_25) != 0 {
t_26 = k_strata_fn_lang_value_print_960ad84b(t_20);
r_30 = __nm_cat(t_19, &*{t_26});
} else {
t_27 = k_strata_fn_lang_value_print_960ad84b_k7eb89f51();
t_28 = __nm_cat(t_19, &*{t_27});
t_29 = k_strata_fn_lang_value_print_960ad84b(t_20);
r_30 = __nm_cat(t_28, &*{t_29});
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
t_31 = k_strata_fn_lang_value_print_960ad84b_kf497905e();
r_32 = __nm_cat(t_19, &*{t_31});
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

fn k_strata_fn_lang_value_print_960ad84b_k1584d71b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k1584d71b() -> Arc<String> { __nm_konst(16194009833101498512u64, "k_strata_fn_lang_value_print_960ad84b_k1584d71b", k_strata_fn_lang_value_print_960ad84b_k1584d71b__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k379abe49__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k379abe49() -> Arc<String> { __nm_konst(16786181482348931733u64, "k_strata_fn_lang_value_print_960ad84b_k379abe49", k_strata_fn_lang_value_print_960ad84b_k379abe49__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k43b79499__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k43b79499() -> Arc<String> { __nm_konst(1384266723898467515u64, "k_strata_fn_lang_value_print_960ad84b_k43b79499", k_strata_fn_lang_value_print_960ad84b_k43b79499__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k558292ac__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k558292ac() -> Arc<String> { __nm_konst(18433869433100729446u64, "k_strata_fn_lang_value_print_960ad84b_k558292ac", k_strata_fn_lang_value_print_960ad84b_k558292ac__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k7eb89f51__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k7eb89f51() -> Arc<String> { __nm_konst(1256976398285808117u64, "k_strata_fn_lang_value_print_960ad84b_k7eb89f51", k_strata_fn_lang_value_print_960ad84b_k7eb89f51__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k8758a0b9__nm_init() -> Arc<String> {
return Arc::new(String::from("time("));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k8758a0b9() -> Arc<String> { __nm_konst(507469186670328670u64, "k_strata_fn_lang_value_print_960ad84b_k8758a0b9", k_strata_fn_lang_value_print_960ad84b_k8758a0b9__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_k9a8e177f__nm_init() -> Arc<String> {
return Arc::new(String::from("ref("));
}

pub fn k_strata_fn_lang_value_print_960ad84b_k9a8e177f() -> Arc<String> { __nm_konst(7950785448574684009u64, "k_strata_fn_lang_value_print_960ad84b_k9a8e177f", k_strata_fn_lang_value_print_960ad84b_k9a8e177f__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_kf497905e__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_fn_lang_value_print_960ad84b_kf497905e() -> Arc<String> { __nm_konst(16429644101305853481u64, "k_strata_fn_lang_value_print_960ad84b_kf497905e", k_strata_fn_lang_value_print_960ad84b_kf497905e__nm_init) }

fn k_strata_fn_lang_value_print_960ad84b_kf9ec4f94__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_fn_lang_value_print_960ad84b_kf9ec4f94() -> Arc<String> { __nm_konst(9756190897572496968u64, "k_strata_fn_lang_value_print_960ad84b_kf9ec4f94", k_strata_fn_lang_value_print_960ad84b_kf9ec4f94__nm_init) }

