#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_types_1::*;
use nmv_strata_verification_lean_diff_cyc_1::*;
use nmv_strata_verification_lean_diff_cyc_2::*;

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0(mut a0: Tstrata_verification_lean_diff_Op) -> Arc<String> {
let mut v_0: u64 = 0u64;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut r_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<String> = Arc::new(String::new());
let mut x_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<String> = Arc::new(String::new());
let mut x_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut v_33: u64 = 0u64;
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Big = Big::default();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut v_44: u64 = 0u64;
let mut v_45: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_46: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut v_54: u64 = 0u64;
let mut v_55: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut v_61: u64 = 0u64;
let mut v_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Big = Big::default();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<String> = Arc::new(String::new());
let mut v_71: u64 = 0u64;
let mut v_72: u8 = 0u8;
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Big = Big::default();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut r_80: Arc<String> = Arc::new(String::new());
let mut v_81: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_88: u64 = 0u64;
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Big = Big::default();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut v_94: u64 = 0u64;
let mut v_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Big = Big::default();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut v_103: u64 = 0u64;
let mut v_104: u64 = 0u64;
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Big = Big::default();
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Big = Big::default();
let mut t_113: Arc<String> = Arc::new(String::new());
let mut v_114: u64 = 0u64;
let mut v_115: u64 = 0u64;
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Big = Big::default();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Big = Big::default();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut v_125: u64 = 0u64;
let mut v_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Big = Big::default();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut v_134: u64 = 0u64;
let mut v_135: u64 = 0u64;
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Big = Big::default();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Big = Big::default();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut v_145: u64 = 0u64;
let mut v_146: u64 = 0u64;
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Big = Big::default();
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Big = Big::default();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut v_156: u64 = 0u64;
let mut v_157: u64 = 0u64;
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Big = Big::default();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Big = Big::default();
let mut t_166: Arc<String> = Arc::new(String::new());
let mut v_167: u64 = 0u64;
let mut v_168: u64 = 0u64;
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Big = Big::default();
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Big = Big::default();
let mut t_177: Arc<String> = Arc::new(String::new());
let mut v_178: u64 = 0u64;
let mut v_179: Arc<String> = Arc::new(String::new());
let mut v_180: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut v_181: u64 = 0u64;
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Big = Big::default();
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: u8 = 0u8;
let mut t_195: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_196: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_197: u64 = 0u64;
let mut t_198: u64 = 0u64;
let mut t_199: u64 = 0u64;
let mut t_201: Big = Big::default();
let mut t_202: Arc<String> = Arc::new(String::new());
let mut v_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Big = Big::default();
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut r_209: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_210: Arc<String> = Arc::new(String::new());
let mut r_211: Arc<String> = Arc::new(String::new());
let mut r_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Big = Big::default();
let mut t_217: Arc<String> = Arc::new(String::new());
let mut v_218: u64 = 0u64;
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Big = Big::default();
let mut t_222: Arc<String> = Arc::new(String::new());
let mut v_223: u64 = 0u64;
let mut v_224: u64 = 0u64;
let mut v_225: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Big = Big::default();
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Big = Big::default();
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut v_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut r_238: Arc<String> = Arc::new(String::new());
let mut v_239: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_240: u8 = 0u8;
let mut v_241: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut r_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Big = Big::default();
let mut t_251: Big = Big::default();
let mut t_252: u8 = 0u8;
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_255: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: u64 = 0u64;
let mut t_258: u64 = 0u64;
let mut v_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut r_264: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_265: Arc<String> = Arc::new(String::new());
let mut r_266: Arc<String> = Arc::new(String::new());
let mut r_267: Arc<String> = Arc::new(String::new());
let mut v_268: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Big = Big::default();
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Big = Big::default();
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: u64 = 0u64;
let mut t_285: u64 = 0u64;
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut v_289: Arc<String> = Arc::new(String::new());
let mut v_290: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Big = Big::default();
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: u64 = 0u64;
let mut t_305: u64 = 0u64;
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut v_309: Arc<String> = Arc::new(String::new());
let mut v_310: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_311: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Big = Big::default();
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut t_320: Arc<String> = Arc::new(String::new());
let mut t_321: Arc<String> = Arc::new(String::new());
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: u64 = 0u64;
let mut t_326: u64 = 0u64;
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: u64 = 0u64;
let mut t_335: u64 = 0u64;
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut v_339: Arc<String> = Arc::new(String::new());
let mut v_340: Arc<String> = Arc::new(String::new());
let mut v_341: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Big = Big::default();
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: u64 = 0u64;
let mut t_359: u64 = 0u64;
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut v_363: Arc<String> = Arc::new(String::new());
let mut v_364: Arc<String> = Arc::new(String::new());
let mut v_365: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_366: u64 = 0u64;
let mut v_367: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut v_374: u64 = 0u64;
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Big = Big::default();
let mut t_377: Arc<String> = Arc::new(String::new());
let mut r_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: u8 = 0u8;
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Big = Big::default();
let mut t_383: Arc<String> = Arc::new(String::new());
let mut r_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut v_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut r_388: Arc<String> = Arc::new(String::new());
let mut v_389: Arc<String> = Arc::new(String::new());
let mut t_390: Arc<String> = Arc::new(String::new());
let mut t_391: Big = Big::default();
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut t_394: Arc<String> = Arc::new(String::new());
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Arc<String> = Arc::new(String::new());
let mut v_399: i64 = 0i64;
let mut v_400: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Big = Big::default();
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_407: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: u64 = 0u64;
let mut t_410: u64 = 0u64;
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut v_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut r_420: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_421: Arc<String> = Arc::new(String::new());
let mut r_422: Arc<String> = Arc::new(String::new());
let mut v_423: i64 = 0i64;
let mut v_424: u64 = 0u64;
let mut v_425: i64 = 0i64;
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut t_428: Big = Big::default();
let mut t_429: Arc<String> = Arc::new(String::new());
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Arc<String> = Arc::new(String::new());
let mut t_432: Arc<String> = Arc::new(String::new());
let mut t_433: Big = Big::default();
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut t_438: Big = Big::default();
let mut t_439: Arc<String> = Arc::new(String::new());
let mut v_440: i64 = 0i64;
let mut v_441: Arc<String> = Arc::new(String::new());
let mut v_442: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_443: Arc<String> = Arc::new(String::new());
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Big = Big::default();
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut t_448: Arc<String> = Arc::new(String::new());
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Arc<String> = Arc::new(String::new());
let mut t_451: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_452: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_453: Arc<String> = Arc::new(String::new());
let mut t_454: u64 = 0u64;
let mut t_455: u64 = 0u64;
let mut t_457: Arc<String> = Arc::new(String::new());
let mut t_458: Arc<String> = Arc::new(String::new());
let mut v_459: Arc<String> = Arc::new(String::new());
let mut t_460: Arc<String> = Arc::new(String::new());
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut t_463: Arc<String> = Arc::new(String::new());
let mut t_464: Arc<String> = Arc::new(String::new());
let mut r_465: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_466: Arc<String> = Arc::new(String::new());
let mut r_467: Arc<String> = Arc::new(String::new());
let mut v_468: u64 = 0u64;
let mut v_469: Arc<String> = Arc::new(String::new());
let mut v_470: Arc<String> = Arc::new(String::new());
let mut v_471: u8 = 0u8;
let mut t_472: Arc<String> = Arc::new(String::new());
let mut t_473: Big = Big::default();
let mut t_474: Arc<String> = Arc::new(String::new());
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut t_478: Arc<String> = Arc::new(String::new());
let mut t_479: Arc<String> = Arc::new(String::new());
let mut t_480: Arc<String> = Arc::new(String::new());
let mut t_481: Big = Big::default();
let mut t_482: Arc<String> = Arc::new(String::new());
let mut t_483: Arc<String> = Arc::new(String::new());
let mut t_484: Arc<String> = Arc::new(String::new());
let mut t_485: Arc<String> = Arc::new(String::new());
let mut t_486: Arc<String> = Arc::new(String::new());
let mut t_487: Arc<String> = Arc::new(String::new());
let mut t_488: u8 = 0u8;
let mut t_489: Arc<String> = Arc::new(String::new());
let mut r_490: Arc<String> = Arc::new(String::new());
let mut t_491: Arc<String> = Arc::new(String::new());
let mut r_492: Arc<String> = Arc::new(String::new());
let mut v_493: i64 = 0i64;
let mut v_494: Arc<String> = Arc::new(String::new());
let mut v_495: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_496: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Big = Big::default();
let mut t_500: Arc<String> = Arc::new(String::new());
let mut t_501: Arc<String> = Arc::new(String::new());
let mut t_502: Arc<String> = Arc::new(String::new());
let mut t_503: Arc<String> = Arc::new(String::new());
let mut t_504: Arc<String> = Arc::new(String::new());
let mut v_505: Arc<String> = Arc::new(String::new());
let mut t_506: Arc<String> = Arc::new(String::new());
let mut r_507: Arc<String> = Arc::new(String::new());
let mut t_508: Arc<String> = Arc::new(String::new());
let mut t_509: Arc<String> = Arc::new(String::new());
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_512: u64 = 0u64;
let mut t_513: u64 = 0u64;
let mut t_515: Arc<String> = Arc::new(String::new());
let mut t_516: Arc<String> = Arc::new(String::new());
let mut t_517: Arc<String> = Arc::new(String::new());
let mut t_518: Arc<String> = Arc::new(String::new());
let mut t_519: Arc<String> = Arc::new(String::new());
let mut v_520: Arc<String> = Arc::new(String::new());
let mut t_521: Arc<String> = Arc::new(String::new());
let mut t_522: Arc<String> = Arc::new(String::new());
let mut v_523: Arc<String> = Arc::new(String::new());
let mut t_524: Arc<String> = Arc::new(String::new());
let mut t_525: Big = Big::default();
let mut t_526: Arc<String> = Arc::new(String::new());
let mut t_527: Arc<String> = Arc::new(String::new());
let mut t_528: Arc<String> = Arc::new(String::new());
let mut t_529: Arc<String> = Arc::new(String::new());
let mut v_530: u64 = 0u64;
let mut v_531: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_532: Arc<String> = Arc::new(String::new());
let mut t_533: Big = Big::default();
let mut t_534: Arc<String> = Arc::new(String::new());
let mut t_535: Arc<String> = Arc::new(String::new());
let mut t_536: Arc<String> = Arc::new(String::new());
let mut t_537: Arc<String> = Arc::new(String::new());
let mut t_538: Arc<String> = Arc::new(String::new());
let mut t_539: Arc<String> = Arc::new(String::new());
let mut t_540: Arc<String> = Arc::new(String::new());
let mut t_541: Big = Big::default();
let mut t_542: Arc<String> = Arc::new(String::new());
let mut t_543: Arc<String> = Arc::new(String::new());
let mut t_544: Arc<String> = Arc::new(String::new());
let mut t_545: Arc<String> = Arc::new(String::new());
let mut t_546: Big = Big::default();
let mut t_547: Arc<String> = Arc::new(String::new());
let mut t_548: Arc<String> = Arc::new(String::new());
let mut t_549: Arc<String> = Arc::new(String::new());
let mut t_550: Arc<String> = Arc::new(String::new());
let mut t_551: Arc<String> = Arc::new(String::new());
let mut t_552: u64 = 0u64;
let mut t_553: u64 = 0u64;
let mut t_555: Arc<String> = Arc::new(String::new());
let mut t_556: Arc<String> = Arc::new(String::new());
let mut r_557: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kba91efdf();
t_2 = __nm_bofu(((v_0) as u128));
t_3 = __nm_bdec(t_2);
r_4 = __nm_cat(t_1, &*{t_3});
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
x_6 = k_strata_verification_lean_diff_Caller_tok_21d737e6(a0.f_1);
t_7 = (((a0.f_2.clone()) == (1u64)) as u8);
if (t_7) != 0 {
t_8 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c();
t_9 = __nm_bofu(((a0.f_0.clone()) as u128));
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{x_6.clone()});
r_27 = __nm_cat(t_14, &*{x_5});
} else {
t_15 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c();
t_16 = __nm_bofu(((a0.f_0.clone()) as u128));
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(t_15, &*{t_17});
t_19 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(t_20, &*{x_6.clone()});
t_22 = __nm_cat(t_21, &*{x_5});
t_23 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = __nm_bofu(((a0.f_2.clone()) as u128));
t_26 = __nm_bdec(t_25);
r_27 = __nm_cat(t_24, &*{t_26});
}
x_28 = r_27;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
v_29 = __f0;
t_30 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k584790b6();
t_31 = __nm_cat(x_28, &*{t_30});
t_32 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_29);
r_557 = __nm_cat(t_31, &*{t_32});
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
t_36 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ka7708ec2();
t_37 = __nm_cat(x_28, &*{t_36});
t_38 = __nm_bofu(((v_33) as u128));
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_34);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_35);
r_557 = __nm_cat(t_42, &*{t_43});
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
v_44 = __f0;
v_45 = __f1;
v_46 = __f2;
t_47 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k9dcae7ac();
t_48 = __nm_cat(x_28, &*{t_47});
t_49 = k_strata_verification_lean_diff_id_text_eb452c68(v_44);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_45);
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_46);
r_557 = __nm_cat(t_52, &*{t_53});
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
t_56 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k031dd511();
t_57 = __nm_cat(x_28, &*{t_56});
t_58 = k_strata_verification_lean_diff_id_text_eb452c68(v_54);
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_55);
r_557 = __nm_cat(t_59, &*{t_60});
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
t_63 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k62f9add9();
t_64 = __nm_cat(x_28, &*{t_63});
t_65 = __nm_bofu(((v_61) as u128));
t_66 = __nm_bdec(t_65);
t_67 = __nm_cat(t_64, &*{t_66});
t_68 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_69 = __nm_cat(t_67, &*{t_68});
if (v_62) != 0 {
r_70 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a();
} else {
r_70 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015();
}
r_557 = __nm_cat(t_69, &*{r_70});
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
t_73 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k28cc8d59();
t_74 = __nm_cat(x_28, &*{t_73});
t_75 = __nm_bofu(((v_71) as u128));
t_76 = __nm_bdec(t_75);
t_77 = __nm_cat(t_74, &*{t_76});
t_78 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_79 = __nm_cat(t_77, &*{t_78});
if (v_72) != 0 {
r_80 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a();
} else {
r_80 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015();
}
r_557 = __nm_cat(t_79, &*{r_80});
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
v_81 = __f0;
t_82 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k28e71005();
t_83 = __nm_cat(x_28, &*{t_82});
t_84 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_85 = t_84;
t_87 = 0u64;
t_88 = (v_81.len() as u64);
'l_L_89: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_87) >= (t_88)) as u8)) != 0 {
break 'l_L_89;
} else {
}
t_86 = v_81[__nm_ix(t_87)].clone();
t_90 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_91 = __nm_cat(t_85, &*{t_90});
t_92 = __nm_bofu(((t_86) as u128));
t_93 = __nm_bdec(t_92);
t_85 = __nm_cat(t_91, &*{t_93});
t_87 = (t_87).wrapping_add(1u64);
}
r_557 = __nm_cat(t_83, &*{t_85});
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
v_94 = __f0;
v_95 = __f1;
t_96 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k9c8342d0();
t_97 = __nm_cat(x_28, &*{t_96});
t_98 = __nm_bofu(((v_94) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(t_97, &*{t_99});
t_101 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_102 = __nm_cat(t_100, &*{t_101});
r_557 = __nm_cat(t_102, &*{v_95});
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kbccbedea();
t_106 = __nm_cat(x_28, &*{t_105});
t_107 = __nm_bofu(((v_103) as u128));
t_108 = __nm_bdec(t_107);
t_109 = __nm_cat(t_106, &*{t_108});
t_110 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = __nm_bofu(((v_104) as u128));
t_113 = __nm_bdec(t_112);
r_557 = __nm_cat(t_111, &*{t_113});
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
v_114 = __f0;
v_115 = __f1;
t_116 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kff0ec0ef();
t_117 = __nm_cat(x_28, &*{t_116});
t_118 = __nm_bofu(((v_114) as u128));
t_119 = __nm_bdec(t_118);
t_120 = __nm_cat(t_117, &*{t_119});
t_121 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = __nm_bofu(((v_115) as u128));
t_124 = __nm_bdec(t_123);
r_557 = __nm_cat(t_122, &*{t_124});
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
v_125 = __f0;
v_126 = __f1;
t_127 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kf3973020();
t_128 = __nm_cat(x_28, &*{t_127});
t_129 = __nm_bofu(((v_125) as u128));
t_130 = __nm_bdec(t_129);
t_131 = __nm_cat(t_128, &*{t_130});
t_132 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_133 = __nm_cat(t_131, &*{t_132});
r_557 = __nm_cat(t_133, &*{v_126});
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
v_134 = __f0;
v_135 = __f1;
t_136 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k2bdb4673();
t_137 = __nm_cat(x_28, &*{t_136});
t_138 = __nm_bofu(((v_134) as u128));
t_139 = __nm_bdec(t_138);
t_140 = __nm_cat(t_137, &*{t_139});
t_141 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = __nm_bofu(((v_135) as u128));
t_144 = __nm_bdec(t_143);
r_557 = __nm_cat(t_142, &*{t_144});
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
v_145 = __f0;
v_146 = __f1;
t_147 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ka8600918();
t_148 = __nm_cat(x_28, &*{t_147});
t_149 = __nm_bofu(((v_145) as u128));
t_150 = __nm_bdec(t_149);
t_151 = __nm_cat(t_148, &*{t_150});
t_152 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = __nm_bofu(((v_146) as u128));
t_155 = __nm_bdec(t_154);
r_557 = __nm_cat(t_153, &*{t_155});
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
v_156 = __f0;
v_157 = __f1;
t_158 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k36267e15();
t_159 = __nm_cat(x_28, &*{t_158});
t_160 = __nm_bofu(((v_156) as u128));
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(t_159, &*{t_161});
t_163 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = __nm_bofu(((v_157) as u128));
t_166 = __nm_bdec(t_165);
r_557 = __nm_cat(t_164, &*{t_166});
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
v_167 = __f0;
v_168 = __f1;
t_169 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k81fc0448();
t_170 = __nm_cat(x_28, &*{t_169});
t_171 = __nm_bofu(((v_167) as u128));
t_172 = __nm_bdec(t_171);
t_173 = __nm_cat(t_170, &*{t_172});
t_174 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_175 = __nm_cat(t_173, &*{t_174});
t_176 = __nm_bofu(((v_168) as u128));
t_177 = __nm_bdec(t_176);
r_557 = __nm_cat(t_175, &*{t_177});
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
v_178 = __f0;
v_179 = __f1;
v_180 = __f2;
v_181 = __f3;
t_182 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k0e21ad3f();
t_183 = __nm_cat(x_28, &*{t_182});
t_184 = __nm_bofu(((v_178) as u128));
t_185 = __nm_bdec(t_184);
t_186 = __nm_cat(t_183, &*{t_185});
t_187 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = __nm_cat(t_188, &*{v_179});
t_190 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_191 = __nm_cat(t_189, &*{t_190});
t_192 = __nm_bofu((((v_180.len() as u64)) as u128));
t_193 = Big::S(0i64);
t_194 = __nm_beq(t_192, t_193);
if (t_194) != 0 {
r_212 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k57d33633();
} else {
t_195 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df();
t_196 = t_195;
t_198 = 0u64;
t_199 = (v_180.len() as u64);
'l_L_200: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_198) >= (t_199)) as u8)) != 0 {
break 'l_L_200;
} else {
}
t_197 = v_180[__nm_ix(t_198)].clone();
{ let __nm_s = t_196;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_201 = __nm_bofu(((t_197) as u128));
t_202 = __nm_bdec(t_201);
r_209 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_202)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_203 = __f0;
t_204 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k54caf581();
t_205 = __nm_cat(v_203, &*{t_204});
t_206 = __nm_bofu(((t_197) as u128));
t_207 = __nm_bdec(t_206);
t_208 = __nm_cat(t_205, &*{t_207});
r_209 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_208)) };
}
_ => {
__nm_trap();
}
}
}
t_196 = r_209;
t_198 = (t_198).wrapping_add(1u64);
}
{ let __nm_s = t_196;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_211 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_210 = __f0;
r_211 = v_210;
}
_ => {
__nm_trap();
}
}
}
r_212 = r_211;
}
t_213 = __nm_cat(t_191, &*{r_212});
t_214 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee();
t_215 = __nm_cat(t_213, &*{t_214});
t_216 = __nm_bofu(((v_181) as u128));
t_217 = __nm_bdec(t_216);
r_557 = __nm_cat(t_215, &*{t_217});
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
v_218 = __f0;
t_219 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kc2e241c9();
t_220 = __nm_cat(x_28, &*{t_219});
t_221 = __nm_bofu(((v_218) as u128));
t_222 = __nm_bdec(t_221);
r_557 = __nm_cat(t_220, &*{t_222});
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
v_223 = __f0;
v_224 = __f1;
v_225 = __f2;
t_226 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k670c5468();
t_227 = __nm_cat(x_28, &*{t_226});
t_228 = __nm_bofu(((v_223) as u128));
t_229 = __nm_bdec(t_228);
t_230 = __nm_cat(t_227, &*{t_229});
t_231 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee();
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = __nm_bofu(((v_224) as u128));
t_234 = __nm_bdec(t_233);
t_235 = __nm_cat(t_232, &*{t_234});
{ let __nm_s = v_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_238 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_236 = __f0;
t_237 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k6ce3d80d();
r_238 = __nm_cat(t_237, &*{v_236});
}
_ => {
__nm_trap();
}
}
}
r_557 = __nm_cat(t_235, &*{r_238});
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
v_239 = __f0;
v_240 = __f1;
v_241 = __f2;
t_242 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k1e50cc39();
t_243 = __nm_cat(x_28, &*{t_242});
t_244 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_239);
t_245 = __nm_cat(t_243, &*{t_244});
t_246 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_247 = __nm_cat(t_245, &*{t_246});
if (v_240) != 0 {
r_248 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a();
} else {
r_248 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015();
}
t_249 = __nm_cat(t_247, &*{r_248});
t_250 = __nm_bofu((((v_241.len() as u64)) as u128));
t_251 = Big::S(0i64);
t_252 = __nm_beq(t_250, t_251);
if (t_252) != 0 {
r_267 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
} else {
t_253 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_254 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df();
t_255 = t_254;
t_257 = 0u64;
t_258 = (v_241.len() as u64);
'l_L_259: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_257) >= (t_258)) as u8)) != 0 {
break 'l_L_259;
} else {
}
t_256 = v_241[__nm_ix(t_257)].clone();
{ let __nm_s = t_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_264 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_256)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_260 = __f0;
t_261 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1c2f531();
t_262 = __nm_cat(v_260, &*{t_261});
t_263 = __nm_cat(t_262, &*{t_256});
r_264 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_263)) };
}
_ => {
__nm_trap();
}
}
}
t_255 = r_264;
t_257 = (t_257).wrapping_add(1u64);
}
{ let __nm_s = t_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_266 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_265 = __f0;
r_266 = v_265;
}
_ => {
__nm_trap();
}
}
}
r_267 = __nm_cat(t_253, &*{r_266});
}
r_557 = __nm_cat(t_249, &*{r_267});
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
v_268 = __f0;
t_269 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_270 = __nm_bofu(((a0.f_0) as u128));
t_271 = __nm_bdec(t_270);
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_274 = __nm_cat(t_272, &*{t_273});
t_275 = __nm_cat(t_274, &*{x_6});
t_276 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kffcfd8fd();
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = __nm_bofu(((a0.f_2) as u128));
t_279 = __nm_bdec(t_278);
t_280 = __nm_cat(t_277, &*{t_279});
t_281 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_282 = t_281;
t_284 = 0u64;
t_285 = (v_268.len() as u64);
'l_L_286: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_284) >= (t_285)) as u8)) != 0 {
break 'l_L_286;
} else {
}
t_283 = v_268[__nm_ix(t_284)].clone();
t_287 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_288 = __nm_cat(t_282, &*{t_287});
t_282 = __nm_cat(t_288, &*{t_283});
t_284 = (t_284).wrapping_add(1u64);
}
r_557 = __nm_cat(t_280, &*{t_282});
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
v_289 = __f0;
v_290 = __f1;
t_291 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_292 = __nm_bofu(((a0.f_0) as u128));
t_293 = __nm_bdec(t_292);
t_294 = __nm_cat(t_291, &*{t_293});
t_295 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = __nm_cat(t_296, &*{x_6});
t_298 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kcaa87a46();
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = __nm_cat(t_299, &*{v_289});
t_301 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_302 = t_301;
t_304 = 0u64;
t_305 = (v_290.len() as u64);
'l_L_306: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_304) >= (t_305)) as u8)) != 0 {
break 'l_L_306;
} else {
}
t_303 = v_290[__nm_ix(t_304)].clone();
t_307 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_308 = __nm_cat(t_302, &*{t_307});
t_302 = __nm_cat(t_308, &*{t_303});
t_304 = (t_304).wrapping_add(1u64);
}
r_557 = __nm_cat(t_300, &*{t_302});
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
v_309 = __f0;
v_310 = __f1;
v_311 = __f2;
t_312 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_313 = __nm_bofu(((a0.f_0) as u128));
t_314 = __nm_bdec(t_313);
t_315 = __nm_cat(t_312, &*{t_314});
t_316 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_317 = __nm_cat(t_315, &*{t_316});
t_318 = __nm_cat(t_317, &*{x_6});
t_319 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kb2bbbccd();
t_320 = __nm_cat(t_318, &*{t_319});
t_321 = __nm_cat(t_320, &*{v_309});
t_322 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_323 = t_322;
t_325 = 0u64;
t_326 = (v_310.len() as u64);
'l_L_327: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_325) >= (t_326)) as u8)) != 0 {
break 'l_L_327;
} else {
}
t_324 = v_310[__nm_ix(t_325)].clone();
t_328 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_329 = __nm_cat(t_323, &*{t_328});
t_323 = __nm_cat(t_329, &*{t_324});
t_325 = (t_325).wrapping_add(1u64);
}
t_330 = __nm_cat(t_321, &*{t_323});
t_331 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_332 = t_331;
t_334 = 0u64;
t_335 = (v_311.len() as u64);
'l_L_336: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_334) >= (t_335)) as u8)) != 0 {
break 'l_L_336;
} else {
}
t_333 = v_311[__nm_ix(t_334)].clone();
t_337 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_338 = __nm_cat(t_332, &*{t_337});
t_332 = __nm_cat(t_338, &*{t_333});
t_334 = (t_334).wrapping_add(1u64);
}
r_557 = __nm_cat(t_330, &*{t_332});
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
v_339 = __f0;
v_340 = __f1;
v_341 = __f2;
t_342 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_343 = __nm_bofu(((a0.f_0) as u128));
t_344 = __nm_bdec(t_343);
t_345 = __nm_cat(t_342, &*{t_344});
t_346 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_347 = __nm_cat(t_345, &*{t_346});
t_348 = __nm_cat(t_347, &*{x_6});
t_349 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k1caeb51f();
t_350 = __nm_cat(t_348, &*{t_349});
t_351 = __nm_cat(t_350, &*{v_339});
t_352 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_353 = __nm_cat(t_351, &*{t_352});
t_354 = __nm_cat(t_353, &*{v_340});
t_355 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_356 = t_355;
t_358 = 0u64;
t_359 = (v_341.len() as u64);
'l_L_360: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_358) >= (t_359)) as u8)) != 0 {
break 'l_L_360;
} else {
}
t_357 = v_341[__nm_ix(t_358)].clone();
t_361 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_362 = __nm_cat(t_356, &*{t_361});
t_356 = __nm_cat(t_362, &*{t_357});
t_358 = (t_358).wrapping_add(1u64);
}
r_557 = __nm_cat(t_354, &*{t_356});
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
v_363 = __f0;
v_364 = __f1;
v_365 = __f2;
v_366 = __f3;
v_367 = __f4;
t_368 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71();
t_369 = __nm_cat(x_28, &*{t_368});
t_370 = __nm_cat(t_369, &*{v_363});
t_371 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_372 = __nm_cat(t_370, &*{t_371});
t_373 = __nm_cat(t_372, &*{v_364});
{ let __nm_s = v_365;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_378 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_374 = __f0;
t_375 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5b6368de();
t_376 = __nm_bofu(((v_374) as u128));
t_377 = __nm_bdec(t_376);
r_378 = __nm_cat(t_375, &*{t_377});
}
_ => {
__nm_trap();
}
}
}
t_379 = __nm_cat(t_373, &*{r_378});
t_380 = (((v_366) == (0u64)) as u8);
if (t_380) != 0 {
r_384 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
} else {
t_381 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k4883eeb9();
t_382 = __nm_bofu(((v_366) as u128));
t_383 = __nm_bdec(t_382);
r_384 = __nm_cat(t_381, &*{t_383});
}
t_385 = __nm_cat(t_379, &*{r_384});
{ let __nm_s = v_367;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_388 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k3ea3edb0();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_386 = __f0;
t_387 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
r_388 = __nm_cat(t_387, &*{v_386});
}
_ => {
__nm_trap();
}
}
}
r_557 = __nm_cat(t_385, &*{r_388});
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
v_389 = __f0;
t_390 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_391 = __nm_bofu(((a0.f_0) as u128));
t_392 = __nm_bdec(t_391);
t_393 = __nm_cat(t_390, &*{t_392});
t_394 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_395 = __nm_cat(t_393, &*{t_394});
t_396 = __nm_cat(t_395, &*{x_6});
t_397 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71();
t_398 = __nm_cat(t_396, &*{t_397});
r_557 = __nm_cat(t_398, &*{v_389});
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
v_399 = __f0;
v_400 = __f1;
t_401 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kebefc147();
t_402 = __nm_cat(x_28, &*{t_401});
t_403 = __nm_bofs(((v_399) as i128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(t_402, &*{t_404});
t_406 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df();
t_407 = t_406;
t_409 = 0u64;
t_410 = (v_400.len() as u64);
'l_L_411: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_409) >= (t_410)) as u8)) != 0 {
break 'l_L_411;
} else {
}
t_408 = v_400[__nm_ix(t_409)].clone();
{ let __nm_s = t_407;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_412 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_413 = __nm_cat(t_412, &*{t_408});
r_420 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_413)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_414 = __f0;
t_415 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6();
t_416 = __nm_cat(v_414, &*{t_415});
t_417 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_418 = __nm_cat(t_417, &*{t_408});
t_419 = __nm_cat(t_416, &*{t_418});
r_420 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_419)) };
}
_ => {
__nm_trap();
}
}
}
t_407 = r_420;
t_409 = (t_409).wrapping_add(1u64);
}
{ let __nm_s = t_407;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_422 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_421 = __f0;
r_422 = v_421;
}
_ => {
__nm_trap();
}
}
}
r_557 = __nm_cat(t_405, &*{r_422});
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
v_423 = __f0;
v_424 = __f1;
v_425 = __f2;
t_426 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1b2811c();
t_427 = __nm_cat(x_28, &*{t_426});
t_428 = __nm_bofs(((v_423) as i128));
t_429 = __nm_bdec(t_428);
t_430 = __nm_cat(t_427, &*{t_429});
t_431 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_432 = __nm_cat(t_430, &*{t_431});
t_433 = __nm_bofu(((v_424) as u128));
t_434 = __nm_bdec(t_433);
t_435 = __nm_cat(t_432, &*{t_434});
t_436 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_437 = __nm_cat(t_435, &*{t_436});
t_438 = __nm_bofs(((v_425) as i128));
t_439 = __nm_bdec(t_438);
r_557 = __nm_cat(t_437, &*{t_439});
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
v_440 = __f0;
v_441 = __f1;
v_442 = __f2;
t_443 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k324bf1f7();
t_444 = __nm_cat(x_28, &*{t_443});
t_445 = __nm_bofs(((v_440) as i128));
t_446 = __nm_bdec(t_445);
t_447 = __nm_cat(t_444, &*{t_446});
t_448 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_449 = __nm_cat(t_447, &*{t_448});
t_450 = __nm_cat(t_449, &*{v_441});
t_451 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df();
t_452 = t_451;
t_454 = 0u64;
t_455 = (v_442.len() as u64);
'l_L_456: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_454) >= (t_455)) as u8)) != 0 {
break 'l_L_456;
} else {
}
t_453 = v_442[__nm_ix(t_454)].clone();
{ let __nm_s = t_452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_457 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_458 = __nm_cat(t_457, &*{t_453});
r_465 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_458)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_459 = __f0;
t_460 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6();
t_461 = __nm_cat(v_459, &*{t_460});
t_462 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_463 = __nm_cat(t_462, &*{t_453});
t_464 = __nm_cat(t_461, &*{t_463});
r_465 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_464)) };
}
_ => {
__nm_trap();
}
}
}
t_452 = r_465;
t_454 = (t_454).wrapping_add(1u64);
}
{ let __nm_s = t_452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_467 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_466 = __f0;
r_467 = v_466;
}
_ => {
__nm_trap();
}
}
}
r_557 = __nm_cat(t_450, &*{r_467});
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
v_468 = __f0;
v_469 = __f1;
v_470 = __f2;
v_471 = __f3;
t_472 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861();
t_473 = __nm_bofu(((a0.f_0) as u128));
t_474 = __nm_bdec(t_473);
t_475 = __nm_cat(t_472, &*{t_474});
t_476 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_477 = __nm_cat(t_475, &*{t_476});
t_478 = __nm_cat(t_477, &*{x_6});
t_479 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k4f060324();
t_480 = __nm_cat(t_478, &*{t_479});
t_481 = __nm_bofu(((v_468) as u128));
t_482 = __nm_bdec(t_481);
t_483 = __nm_cat(t_480, &*{t_482});
t_484 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_485 = __nm_cat(t_483, &*{t_484});
t_486 = __nm_cat(t_485, &*{v_469});
t_487 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_488 = __nm_seq(&*{v_470.clone()}, &*{t_487});
if (t_488) != 0 {
r_490 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
} else {
t_489 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kc09da194();
r_490 = __nm_cat(t_489, &*{v_470});
}
t_491 = __nm_cat(t_486, &*{r_490});
if (v_471) != 0 {
r_492 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kc3c53943();
} else {
r_492 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
r_557 = __nm_cat(t_491, &*{r_492});
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
v_493 = __f0;
v_494 = __f1;
v_495 = __f2;
v_496 = __f3;
t_497 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kbbd214cd();
t_498 = __nm_cat(x_28, &*{t_497});
t_499 = __nm_bofs(((v_493) as i128));
t_500 = __nm_bdec(t_499);
t_501 = __nm_cat(t_498, &*{t_500});
t_502 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_503 = __nm_cat(t_501, &*{t_502});
t_504 = __nm_cat(t_503, &*{v_494});
{ let __nm_s = v_495;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_507 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_505 = __f0;
t_506 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k0161f08b();
r_507 = __nm_cat(t_506, &*{v_505});
}
_ => {
__nm_trap();
}
}
}
t_508 = __nm_cat(t_504, &*{r_507});
t_509 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_510 = t_509;
t_512 = 0u64;
t_513 = (v_496.len() as u64);
'l_L_514: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_512) >= (t_513)) as u8)) != 0 {
break 'l_L_514;
} else {
}
t_511 = v_496[__nm_ix(t_512)].clone();
t_515 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_516 = __nm_cat(t_510, &*{t_515});
t_517 = __nm_cat(t_516, &*{t_511.f_0});
t_518 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k0a6d59e5();
t_519 = __nm_cat(t_517, &*{t_518});
t_510 = __nm_cat(t_519, &*{t_511.f_1});
t_512 = (t_512).wrapping_add(1u64);
}
r_557 = __nm_cat(t_508, &*{t_510});
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
v_520 = __f0;
t_521 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ke8cebaa0();
t_522 = __nm_cat(x_28, &*{t_521});
r_557 = __nm_cat(t_522, &*{v_520});
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
v_523 = __f0;
t_524 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ke4a17c8e();
t_525 = __nm_bofu(((a0.f_0) as u128));
t_526 = __nm_bdec(t_525);
t_527 = __nm_cat(t_524, &*{t_526});
t_528 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_529 = __nm_cat(t_527, &*{t_528});
r_557 = __nm_cat(t_529, &*{v_523});
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
v_530 = __f0;
v_531 = __f1;
t_532 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k2b91537a();
t_533 = __nm_bofu(((a0.f_0) as u128));
t_534 = __nm_bdec(t_533);
t_535 = __nm_cat(t_532, &*{t_534});
t_536 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_537 = __nm_cat(t_535, &*{t_536});
t_538 = __nm_cat(t_537, &*{x_6});
t_539 = k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30();
t_540 = __nm_cat(t_538, &*{t_539});
t_541 = __nm_bofu(((a0.f_2) as u128));
t_542 = __nm_bdec(t_541);
t_543 = __nm_cat(t_540, &*{t_542});
t_544 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_545 = __nm_cat(t_543, &*{t_544});
t_546 = __nm_bofu(((v_530) as u128));
t_547 = __nm_bdec(t_546);
t_548 = __nm_cat(t_545, &*{t_547});
t_549 = k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54();
t_550 = t_549;
t_552 = 0u64;
t_553 = (v_531.len() as u64);
'l_L_554: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_552) >= (t_553)) as u8)) != 0 {
break 'l_L_554;
} else {
}
t_551 = v_531[__nm_ix(t_552)].clone();
t_555 = k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf();
t_556 = __nm_cat(t_550, &*{t_555});
t_550 = __nm_cat(t_556, &*{t_551});
t_552 = (t_552).wrapping_add(1u64);
}
r_557 = __nm_cat(t_548, &*{t_550});
}
_ => {
__nm_trap();
}
}
}
return r_557;
}

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0161f08b__nm_init() -> Arc<String> {
return Arc::new(String::from(" key="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0161f08b() -> Arc<String> { __nm_konst(6561867596975295328u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k0161f08b", k_strata_verification_lean_diff_Op_render_34bbe9e0_k0161f08b__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k031dd511__nm_init() -> Arc<String> {
return Arc::new(String::from(" delete "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k031dd511() -> Arc<String> { __nm_konst(10190950143236329414u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k031dd511", k_strata_verification_lean_diff_Op_render_34bbe9e0_k031dd511__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861__nm_init() -> Arc<String> {
return Arc::new(String::from("read "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861() -> Arc<String> { __nm_konst(2342249892441021051u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861", k_strata_verification_lean_diff_Op_render_34bbe9e0_k05cf8861__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0a6d59e5__nm_init() -> Arc<String> {
return Arc::new(String::from("="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0a6d59e5() -> Arc<String> { __nm_konst(12320105931926861764u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k0a6d59e5", k_strata_verification_lean_diff_Op_render_34bbe9e0_k0a6d59e5__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0e21ad3f__nm_init() -> Arc<String> {
return Arc::new(String::from(" invite "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k0e21ad3f() -> Arc<String> { __nm_konst(8436270867595424005u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k0e21ad3f", k_strata_verification_lean_diff_Op_render_34bbe9e0_k0e21ad3f__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1caeb51f__nm_init() -> Arc<String> {
return Arc::new(String::from(" aggregate "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1caeb51f() -> Arc<String> { __nm_konst(7075260663802433371u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k1caeb51f", k_strata_verification_lean_diff_Op_render_34bbe9e0_k1caeb51f__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c__nm_init() -> Arc<String> {
return Arc::new(String::from("op "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c() -> Arc<String> { __nm_konst(1333859942703838825u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c", k_strata_verification_lean_diff_Op_render_34bbe9e0_k1cc7190c__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1e50cc39__nm_init() -> Arc<String> {
return Arc::new(String::from(" schema"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k1e50cc39() -> Arc<String> { __nm_konst(3772086903025656971u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k1e50cc39", k_strata_verification_lean_diff_Op_render_34bbe9e0_k1e50cc39__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71__nm_init() -> Arc<String> {
return Arc::new(String::from(" setting "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71() -> Arc<String> { __nm_konst(7989145970855074218u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71", k_strata_verification_lean_diff_Op_render_34bbe9e0_k200f2d71__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k28cc8d59__nm_init() -> Arc<String> {
return Arc::new(String::from(" unique "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k28cc8d59() -> Arc<String> { __nm_konst(13154838690206629960u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k28cc8d59", k_strata_verification_lean_diff_Op_render_34bbe9e0_k28cc8d59__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k28e71005__nm_init() -> Arc<String> {
return Arc::new(String::from(" composite"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k28e71005() -> Arc<String> { __nm_konst(7823592413441563003u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k28e71005", k_strata_verification_lean_diff_Op_render_34bbe9e0_k28e71005__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k2b91537a__nm_init() -> Arc<String> {
return Arc::new(String::from("fill "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k2b91537a() -> Arc<String> { __nm_konst(11407261677200541309u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k2b91537a", k_strata_verification_lean_diff_Op_render_34bbe9e0_k2b91537a__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k2bdb4673__nm_init() -> Arc<String> {
return Arc::new(String::from(" team-assign "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k2bdb4673() -> Arc<String> { __nm_konst(1357456973361016753u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k2bdb4673", k_strata_verification_lean_diff_Op_render_34bbe9e0_k2bdb4673__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k324bf1f7__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger tx @"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k324bf1f7() -> Arc<String> { __nm_konst(9527290287322284277u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k324bf1f7", k_strata_verification_lean_diff_Op_render_34bbe9e0_k324bf1f7__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k36267e15__nm_init() -> Arc<String> {
return Arc::new(String::from(" team-add "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k36267e15() -> Arc<String> { __nm_konst(8909023940172875063u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k36267e15", k_strata_verification_lean_diff_Op_render_34bbe9e0_k36267e15__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015__nm_init() -> Arc<String> {
return Arc::new(String::from("lax"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015() -> Arc<String> { __nm_konst(12946980940272175736u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015", k_strata_verification_lean_diff_Op_render_34bbe9e0_k38d76015__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k3ea3edb0__nm_init() -> Arc<String> {
return Arc::new(String::from(" remove"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k3ea3edb0() -> Arc<String> { __nm_konst(10232576107976945301u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k3ea3edb0", k_strata_verification_lean_diff_Op_render_34bbe9e0_k3ea3edb0__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k4883eeb9__nm_init() -> Arc<String> {
return Arc::new(String::from(" v="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k4883eeb9() -> Arc<String> { __nm_konst(1295528645755519462u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k4883eeb9", k_strata_verification_lean_diff_Op_render_34bbe9e0_k4883eeb9__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k4f060324__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k4f060324() -> Arc<String> { __nm_konst(4434265874359466803u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k4f060324", k_strata_verification_lean_diff_Op_render_34bbe9e0_k4f060324__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k54caf581__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k54caf581() -> Arc<String> { __nm_konst(12846617855143835070u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k54caf581", k_strata_verification_lean_diff_Op_render_34bbe9e0_k54caf581__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k57d33633__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k57d33633() -> Arc<String> { __nm_konst(13173401299523442527u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k57d33633", k_strata_verification_lean_diff_Op_render_34bbe9e0_k57d33633__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k584790b6__nm_init() -> Arc<String> {
return Arc::new(String::from(" create"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k584790b6() -> Arc<String> { __nm_konst(13156781010446774418u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k584790b6", k_strata_verification_lean_diff_Op_render_34bbe9e0_k584790b6__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df() -> Tstd_Option_ac72a09a { __nm_konst(17547786149438267266u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df", k_strata_verification_lean_diff_Op_render_34bbe9e0_k5a27e1df__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5b6368de__nm_init() -> Arc<String> {
return Arc::new(String::from(" team="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5b6368de() -> Arc<String> { __nm_konst(16994465203896709325u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k5b6368de", k_strata_verification_lean_diff_Op_render_34bbe9e0_k5b6368de__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54() -> Arc<String> { __nm_konst(5435139226226830973u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54", k_strata_verification_lean_diff_Op_render_34bbe9e0_k5d1e5c54__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee__nm_init() -> Arc<String> {
return Arc::new(String::from(" @"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee() -> Arc<String> { __nm_konst(6971565291197104437u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee", k_strata_verification_lean_diff_Op_render_34bbe9e0_k5e531fee__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k62f9add9__nm_init() -> Arc<String> {
return Arc::new(String::from(" require "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k62f9add9() -> Arc<String> { __nm_konst(4076194836033868786u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k62f9add9", k_strata_verification_lean_diff_Op_render_34bbe9e0_k62f9add9__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k670c5468__nm_init() -> Arc<String> {
return Arc::new(String::from(" redeem "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k670c5468() -> Arc<String> { __nm_konst(15528441358782815658u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k670c5468", k_strata_verification_lean_diff_Op_render_34bbe9e0_k670c5468__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k6ce3d80d__nm_init() -> Arc<String> {
return Arc::new(String::from(" verified="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k6ce3d80d() -> Arc<String> { __nm_konst(11221680287323850781u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k6ce3d80d", k_strata_verification_lean_diff_Op_render_34bbe9e0_k6ce3d80d__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k81fc0448__nm_init() -> Arc<String> {
return Arc::new(String::from(" team-remove "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k81fc0448() -> Arc<String> { __nm_konst(8261496611884891105u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k81fc0448", k_strata_verification_lean_diff_Op_render_34bbe9e0_k81fc0448__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k9c8342d0__nm_init() -> Arc<String> {
return Arc::new(String::from(" create-tenant "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k9c8342d0() -> Arc<String> { __nm_konst(3513903688565478899u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k9c8342d0", k_strata_verification_lean_diff_Op_render_34bbe9e0_k9c8342d0__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k9dcae7ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" patch "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_k9dcae7ac() -> Arc<String> { __nm_konst(7854604310754762732u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_k9dcae7ac", k_strata_verification_lean_diff_Op_render_34bbe9e0_k9dcae7ac__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30__nm_init() -> Arc<String> {
return Arc::new(String::from(" type "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30() -> Arc<String> { __nm_konst(4003422361324545213u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30", k_strata_verification_lean_diff_Op_render_34bbe9e0_ka0b5cf30__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka7708ec2__nm_init() -> Arc<String> {
return Arc::new(String::from(" update "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka7708ec2() -> Arc<String> { __nm_konst(3041306527731345913u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_ka7708ec2", k_strata_verification_lean_diff_Op_render_34bbe9e0_ka7708ec2__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka8600918__nm_init() -> Arc<String> {
return Arc::new(String::from(" team-revoke "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ka8600918() -> Arc<String> { __nm_konst(18065822797069347887u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_ka8600918", k_strata_verification_lean_diff_Op_render_34bbe9e0_ka8600918__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kb2bbbccd__nm_init() -> Arc<String> {
return Arc::new(String::from(" search "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kb2bbbccd() -> Arc<String> { __nm_konst(17112953535778169634u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kb2bbbccd", k_strata_verification_lean_diff_Op_render_34bbe9e0_kb2bbbccd__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kba91efdf__nm_init() -> Arc<String> {
return Arc::new(String::from(" hop="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kba91efdf() -> Arc<String> { __nm_konst(3992018611778100194u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kba91efdf", k_strata_verification_lean_diff_Op_render_34bbe9e0_kba91efdf__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kbbd214cd__nm_init() -> Arc<String> {
return Arc::new(String::from(" invoke @"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kbbd214cd() -> Arc<String> { __nm_konst(2754411252629633446u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kbbd214cd", k_strata_verification_lean_diff_Op_render_34bbe9e0_kbbd214cd__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kbccbedea__nm_init() -> Arc<String> {
return Arc::new(String::from(" assign "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kbccbedea() -> Arc<String> { __nm_konst(12653793999140551762u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kbccbedea", k_strata_verification_lean_diff_Op_render_34bbe9e0_kbccbedea__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc09da194__nm_init() -> Arc<String> {
return Arc::new(String::from(" scope="));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc09da194() -> Arc<String> { __nm_konst(7026791826759060771u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kc09da194", k_strata_verification_lean_diff_Op_render_34bbe9e0_kc09da194__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc2e241c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" invite-revoke "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc2e241c9() -> Arc<String> { __nm_konst(12806974630108897338u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kc2e241c9", k_strata_verification_lean_diff_Op_render_34bbe9e0_kc2e241c9__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc3c53943__nm_init() -> Arc<String> {
return Arc::new(String::from(" own"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kc3c53943() -> Arc<String> { __nm_konst(18395414180939798992u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kc3c53943", k_strata_verification_lean_diff_Op_render_34bbe9e0_kc3c53943__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf() -> Arc<String> { __nm_konst(3583019838091794643u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf", k_strata_verification_lean_diff_Op_render_34bbe9e0_kca8bc4cf__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kcaa87a46__nm_init() -> Arc<String> {
return Arc::new(String::from(" query "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kcaa87a46() -> Arc<String> { __nm_konst(13914452236897198193u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kcaa87a46", k_strata_verification_lean_diff_Op_render_34bbe9e0_kcaa87a46__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ke4a17c8e__nm_init() -> Arc<String> {
return Arc::new(String::from("plan "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ke4a17c8e() -> Arc<String> { __nm_konst(17187485345578667877u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_ke4a17c8e", k_strata_verification_lean_diff_Op_render_34bbe9e0_ke4a17c8e__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ke8cebaa0__nm_init() -> Arc<String> {
return Arc::new(String::from(" segment "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_ke8cebaa0() -> Arc<String> { __nm_konst(9187045608981157515u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_ke8cebaa0", k_strata_verification_lean_diff_Op_render_34bbe9e0_ke8cebaa0__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kebefc147__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger post @"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kebefc147() -> Arc<String> { __nm_konst(2837781632189947997u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kebefc147", k_strata_verification_lean_diff_Op_render_34bbe9e0_kebefc147__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6__nm_init() -> Arc<String> {
return Arc::new(String::from(" ;"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6() -> Arc<String> { __nm_konst(727931384967856819u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6", k_strata_verification_lean_diff_Op_render_34bbe9e0_kef74adc6__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1b2811c__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger expire @"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1b2811c() -> Arc<String> { __nm_konst(8843768317705038191u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1b2811c", k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1b2811c__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1c2f531__nm_init() -> Arc<String> {
return Arc::new(String::from(" ; "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1c2f531() -> Arc<String> { __nm_konst(10822213881833382268u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1c2f531", k_strata_verification_lean_diff_Op_render_34bbe9e0_kf1c2f531__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf3973020__nm_init() -> Arc<String> {
return Arc::new(String::from(" team "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kf3973020() -> Arc<String> { __nm_konst(12055274486274456237u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kf3973020", k_strata_verification_lean_diff_Op_render_34bbe9e0_kf3973020__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kff0ec0ef__nm_init() -> Arc<String> {
return Arc::new(String::from(" revoke "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kff0ec0ef() -> Arc<String> { __nm_konst(5605614607504922518u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kff0ec0ef", k_strata_verification_lean_diff_Op_render_34bbe9e0_kff0ec0ef__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kffcfd8fd__nm_init() -> Arc<String> {
return Arc::new(String::from(" records "));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kffcfd8fd() -> Arc<String> { __nm_konst(1417187493945554745u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kffcfd8fd", k_strata_verification_lean_diff_Op_render_34bbe9e0_kffcfd8fd__nm_init) }

fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a__nm_init() -> Arc<String> {
return Arc::new(String::from("strict"));
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a() -> Arc<String> { __nm_konst(18444672834950889919u64, "k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a", k_strata_verification_lean_diff_Op_render_34bbe9e0_kffd9265a__nm_init) }

