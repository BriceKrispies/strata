#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_char_cyc_5::*;
use nmv_std_char_cyc_6::*;
use nmv_std_char_cyc_7::*;
use nmv_std_char_cyc_8::*;
use nmv_std_char_cyc_9::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_types_1::*;
use nmv_strata_verification_lean_diff_cyc_1::*;
use nmv_strata_verification_lean_diff_cyc_2::*;

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0(mut a0: Tstrata_verification_lean_diff_Op) -> Arc<str> {
let mut t_0: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_1: u64 = 0u64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: u64 = 0u64;
let mut t_25: Big = Big::default();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<str> = Arc::<str>::from("");
let mut x_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut v_30: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut v_33: u64 = 0u64;
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut v_43: u64 = 0u64;
let mut v_44: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_45: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: u64 = 0u64;
let mut v_53: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut v_58: u64 = 0u64;
let mut v_59: u8 = 0u8;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut r_65: Arc<str> = Arc::<str>::from("");
let mut v_66: u64 = 0u64;
let mut v_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Big = Big::default();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<str> = Arc::<str>::from("");
let mut v_74: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut v_84: u64 = 0u64;
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Big = Big::default();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut v_91: u64 = 0u64;
let mut v_92: u64 = 0u64;
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Big = Big::default();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Big = Big::default();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut v_100: u64 = 0u64;
let mut v_101: u64 = 0u64;
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Big = Big::default();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Big = Big::default();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut v_109: u64 = 0u64;
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Big = Big::default();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut v_116: u64 = 0u64;
let mut v_117: u64 = 0u64;
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: u64 = 0u64;
let mut v_126: u64 = 0u64;
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Big = Big::default();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Big = Big::default();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut v_134: u64 = 0u64;
let mut v_135: u64 = 0u64;
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Big = Big::default();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Big = Big::default();
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut v_143: u64 = 0u64;
let mut v_144: u64 = 0u64;
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Big = Big::default();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Big = Big::default();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut v_152: u64 = 0u64;
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut v_155: u64 = 0u64;
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Big = Big::default();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Big = Big::default();
let mut t_164: Big = Big::default();
let mut t_165: u8 = 0u8;
let mut t_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_167: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_168: u64 = 0u64;
let mut t_169: u64 = 0u64;
let mut t_170: u64 = 0u64;
let mut t_172: Big = Big::default();
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Big = Big::default();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut r_179: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut r_181: Arc<str> = Arc::<str>::from("");
let mut r_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Big = Big::default();
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut v_187: u64 = 0u64;
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Big = Big::default();
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut v_191: u64 = 0u64;
let mut v_192: u64 = 0u64;
let mut v_193: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Big = Big::default();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Big = Big::default();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_205: u8 = 0u8;
let mut v_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut r_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Big = Big::default();
let mut t_214: Big = Big::default();
let mut t_215: u8 = 0u8;
let mut t_216: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_217: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: u64 = 0u64;
let mut t_220: u64 = 0u64;
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut r_225: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_226: Arc<str> = Arc::<str>::from("");
let mut r_227: Arc<str> = Arc::<str>::from("");
let mut r_228: Arc<str> = Arc::<str>::from("");
let mut v_229: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_230: u64 = 0u64;
let mut t_231: Big = Big::default();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: u64 = 0u64;
let mut t_238: Big = Big::default();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: u64 = 0u64;
let mut t_244: u64 = 0u64;
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut v_247: Arc<str> = Arc::<str>::from("");
let mut v_248: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_249: u64 = 0u64;
let mut t_250: Big = Big::default();
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: u64 = 0u64;
let mut t_260: u64 = 0u64;
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut v_263: Arc<str> = Arc::<str>::from("");
let mut v_264: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_265: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_266: u64 = 0u64;
let mut t_267: Big = Big::default();
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: u64 = 0u64;
let mut t_277: u64 = 0u64;
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: u64 = 0u64;
let mut t_284: u64 = 0u64;
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut v_288: Arc<str> = Arc::<str>::from("");
let mut v_289: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_290: u64 = 0u64;
let mut t_291: Big = Big::default();
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: u64 = 0u64;
let mut t_303: u64 = 0u64;
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut v_306: Arc<str> = Arc::<str>::from("");
let mut v_307: Arc<str> = Arc::<str>::from("");
let mut v_308: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_309: u64 = 0u64;
let mut v_310: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut v_315: u64 = 0u64;
let mut t_316: Big = Big::default();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut r_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: u8 = 0u8;
let mut t_321: Big = Big::default();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut r_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut v_325: Arc<str> = Arc::<str>::from("");
let mut r_326: Arc<str> = Arc::<str>::from("");
let mut v_327: Arc<str> = Arc::<str>::from("");
let mut t_328: u64 = 0u64;
let mut t_329: Big = Big::default();
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut v_335: i64 = 0i64;
let mut v_336: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Big = Big::default();
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_342: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: u64 = 0u64;
let mut t_345: u64 = 0u64;
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut v_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Arc<str> = Arc::<str>::from("");
let mut r_352: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_353: Arc<str> = Arc::<str>::from("");
let mut r_354: Arc<str> = Arc::<str>::from("");
let mut v_355: i64 = 0i64;
let mut v_356: u64 = 0u64;
let mut v_357: i64 = 0i64;
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Big = Big::default();
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Big = Big::default();
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Big = Big::default();
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut v_369: i64 = 0i64;
let mut v_370: Arc<str> = Arc::<str>::from("");
let mut v_371: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut t_373: Big = Big::default();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_379: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_380: Arc<str> = Arc::<str>::from("");
let mut t_381: u64 = 0u64;
let mut t_382: u64 = 0u64;
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut v_385: Arc<str> = Arc::<str>::from("");
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut r_389: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_390: Arc<str> = Arc::<str>::from("");
let mut r_391: Arc<str> = Arc::<str>::from("");
let mut v_392: u64 = 0u64;
let mut v_393: Arc<str> = Arc::<str>::from("");
let mut v_394: Arc<str> = Arc::<str>::from("");
let mut v_395: u8 = 0u8;
let mut t_396: u64 = 0u64;
let mut t_397: Big = Big::default();
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Big = Big::default();
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: u8 = 0u8;
let mut r_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut r_411: Arc<str> = Arc::<str>::from("");
let mut v_412: i64 = 0i64;
let mut v_413: Arc<str> = Arc::<str>::from("");
let mut v_414: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_415: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Big = Big::default();
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut v_422: Arc<str> = Arc::<str>::from("");
let mut r_423: Arc<str> = Arc::<str>::from("");
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_427: u64 = 0u64;
let mut t_428: u64 = 0u64;
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut v_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut v_437: Arc<str> = Arc::<str>::from("");
let mut t_438: u64 = 0u64;
let mut t_439: Big = Big::default();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut v_443: u64 = 0u64;
let mut v_444: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_445: u64 = 0u64;
let mut t_446: Big = Big::default();
let mut t_447: Arc<str> = Arc::<str>::from("");
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: u64 = 0u64;
let mut t_453: Big = Big::default();
let mut t_454: Arc<str> = Arc::<str>::from("");
let mut t_455: Arc<str> = Arc::<str>::from("");
let mut t_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Big = Big::default();
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Arc<str> = Arc::<str>::from("");
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: u64 = 0u64;
let mut t_463: u64 = 0u64;
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut r_466: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = Arc::<str>::from("");
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu(((v_1) as u128));
t_3 = __nm_bdec(t_2);
r_4 = __nm_cat(&*(Arc::<str>::from(" hop=")), &*(t_3));
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = a0.f_1.clone();
x_7 = k_strata_verification_lean_diff_Caller_tok_21d737e6(t_6);
t_8 = a0.f_2.clone();
t_9 = (((t_8) == (1u64)) as u8);
if (t_9) != 0 {
t_10 = a0.f_0.clone();
t_11 = __nm_bofu(((t_10) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(Arc::<str>::from("op ")), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" ")));
t_15 = __nm_cat(&*(t_14), &*(x_7.clone()));
r_27 = __nm_cat(&*(t_15), &*(x_5));
} else {
t_16 = a0.f_0.clone();
t_17 = __nm_bofu(((t_16) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(&*(Arc::<str>::from("op ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" ")));
t_21 = __nm_cat(&*(t_20), &*(x_7.clone()));
t_22 = __nm_cat(&*(t_21), &*(x_5));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" type ")));
t_24 = a0.f_2.clone();
t_25 = __nm_bofu(((t_24) as u128));
t_26 = __nm_bdec(t_25);
r_27 = __nm_cat(&*(t_23), &*(t_26));
}
x_28 = r_27;
t_29 = a0.f_3.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
v_30 = __f0.clone();
t_31 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" create")));
t_32 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_30);
r_466 = __nm_cat(&*(t_31), &*(t_32));
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
t_36 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" update ")));
t_37 = __nm_bofu(((v_33) as u128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(&*(t_36), &*(t_38));
t_40 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_34);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_35);
r_466 = __nm_cat(&*(t_41), &*(t_42));
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
t_46 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" patch ")));
t_47 = k_strata_verification_lean_diff_id_text_eb452c68(v_43);
t_48 = __nm_cat(&*(t_46), &*(t_47));
t_49 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_44);
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_45);
r_466 = __nm_cat(&*(t_50), &*(t_51));
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
t_54 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" delete ")));
t_55 = k_strata_verification_lean_diff_id_text_eb452c68(v_52);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_53);
r_466 = __nm_cat(&*(t_56), &*(t_57));
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" require ")));
t_61 = __nm_bofu(((v_58) as u128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(&*(t_60), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" ")));
if (v_59) != 0 {
r_65 = Arc::<str>::from("strict");
} else {
r_65 = Arc::<str>::from("lax");
}
r_466 = __nm_cat(&*(t_64), &*(r_65));
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
t_68 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" unique ")));
t_69 = __nm_bofu(((v_66) as u128));
t_70 = __nm_bdec(t_69);
t_71 = __nm_cat(&*(t_68), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" ")));
if (v_67) != 0 {
r_73 = Arc::<str>::from("strict");
} else {
r_73 = Arc::<str>::from("lax");
}
r_466 = __nm_cat(&*(t_72), &*(r_73));
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
v_74 = __f0.clone();
t_75 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" composite")));
t_76 = Arc::<str>::from("");
t_78 = 0u64;
t_79 = (v_74.len() as u64);
'l_L_80: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_74[__nm_ix(t_78)].clone();
t_81 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" ")));
t_82 = __nm_bofu(((t_77) as u128));
t_83 = __nm_bdec(t_82);
t_76 = __nm_cat(&*(t_81), &*(t_83));
t_78 = (t_78).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_75), &*(t_76));
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" create-tenant ")));
t_87 = __nm_bofu(((v_84) as u128));
t_88 = __nm_bdec(t_87);
t_89 = __nm_cat(&*(t_86), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_90), &*(v_85));
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
t_93 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" assign ")));
t_94 = __nm_bofu(((v_91) as u128));
t_95 = __nm_bdec(t_94);
t_96 = __nm_cat(&*(t_93), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" ")));
t_98 = __nm_bofu(((v_92) as u128));
t_99 = __nm_bdec(t_98);
r_466 = __nm_cat(&*(t_97), &*(t_99));
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" revoke ")));
t_103 = __nm_bofu(((v_100) as u128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(&*(t_102), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" ")));
t_107 = __nm_bofu(((v_101) as u128));
t_108 = __nm_bdec(t_107);
r_466 = __nm_cat(&*(t_106), &*(t_108));
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
t_111 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team ")));
t_112 = __nm_bofu(((v_109) as u128));
t_113 = __nm_bdec(t_112);
t_114 = __nm_cat(&*(t_111), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_115), &*(v_110));
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
t_118 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-assign ")));
t_119 = __nm_bofu(((v_116) as u128));
t_120 = __nm_bdec(t_119);
t_121 = __nm_cat(&*(t_118), &*(t_120));
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" ")));
t_123 = __nm_bofu(((v_117) as u128));
t_124 = __nm_bdec(t_123);
r_466 = __nm_cat(&*(t_122), &*(t_124));
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
t_127 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-revoke ")));
t_128 = __nm_bofu(((v_125) as u128));
t_129 = __nm_bdec(t_128);
t_130 = __nm_cat(&*(t_127), &*(t_129));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" ")));
t_132 = __nm_bofu(((v_126) as u128));
t_133 = __nm_bdec(t_132);
r_466 = __nm_cat(&*(t_131), &*(t_133));
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
t_136 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-add ")));
t_137 = __nm_bofu(((v_134) as u128));
t_138 = __nm_bdec(t_137);
t_139 = __nm_cat(&*(t_136), &*(t_138));
t_140 = __nm_cat(&*(t_139), &*(Arc::<str>::from(" ")));
t_141 = __nm_bofu(((v_135) as u128));
t_142 = __nm_bdec(t_141);
r_466 = __nm_cat(&*(t_140), &*(t_142));
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-remove ")));
t_146 = __nm_bofu(((v_143) as u128));
t_147 = __nm_bdec(t_146);
t_148 = __nm_cat(&*(t_145), &*(t_147));
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" ")));
t_150 = __nm_bofu(((v_144) as u128));
t_151 = __nm_bdec(t_150);
r_466 = __nm_cat(&*(t_149), &*(t_151));
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
t_156 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invite ")));
t_157 = __nm_bofu(((v_152) as u128));
t_158 = __nm_bdec(t_157);
t_159 = __nm_cat(&*(t_156), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(" ")));
t_161 = __nm_cat(&*(t_160), &*(v_153));
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" ")));
t_163 = __nm_bofu((((v_154.len() as u64)) as u128));
t_164 = Big::S(0i64);
t_165 = __nm_beq(t_163, t_164);
if (t_165) != 0 {
r_182 = Arc::<str>::from("-");
} else {
t_166 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_167 = t_166;
t_169 = 0u64;
t_170 = (v_154.len() as u64);
'l_L_171: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
t_168 = v_154[__nm_ix(t_169)].clone();
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_172 = __nm_bofu(((t_168) as u128));
t_173 = __nm_bdec(t_172);
r_179 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_173)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_174 = __f0.clone();
t_175 = __nm_cat(&*(v_174), &*(Arc::<str>::from(",")));
t_176 = __nm_bofu(((t_168) as u128));
t_177 = __nm_bdec(t_176);
t_178 = __nm_cat(&*(t_175), &*(t_177));
r_179 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_178)) };
}
_ => {
__nm_trap();
}
}
}
t_167 = r_179;
t_169 = (t_169).wrapping_add(1u64);
}
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_181 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_180 = __f0.clone();
r_181 = v_180;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
t_183 = __nm_cat(&*(t_162), &*(r_182));
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" @")));
t_185 = __nm_bofu(((v_155) as u128));
t_186 = __nm_bdec(t_185);
r_466 = __nm_cat(&*(t_184), &*(t_186));
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
v_187 = __f0.clone();
t_188 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invite-revoke ")));
t_189 = __nm_bofu(((v_187) as u128));
t_190 = __nm_bdec(t_189);
r_466 = __nm_cat(&*(t_188), &*(t_190));
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
v_191 = __f0.clone();
v_192 = __f1.clone();
v_193 = __f2.clone();
t_194 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" redeem ")));
t_195 = __nm_bofu(((v_191) as u128));
t_196 = __nm_bdec(t_195);
t_197 = __nm_cat(&*(t_194), &*(t_196));
t_198 = __nm_cat(&*(t_197), &*(Arc::<str>::from(" @")));
t_199 = __nm_bofu(((v_192) as u128));
t_200 = __nm_bdec(t_199);
t_201 = __nm_cat(&*(t_198), &*(t_200));
{ let __nm_s = v_193;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_203 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_202 = __f0.clone();
r_203 = __nm_cat(&*(Arc::<str>::from(" verified=")), &*(v_202));
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_201), &*(r_203));
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
v_204 = __f0.clone();
v_205 = __f1.clone();
v_206 = __f2.clone();
t_207 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" schema")));
t_208 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_204);
t_209 = __nm_cat(&*(t_207), &*(t_208));
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(" ")));
if (v_205) != 0 {
r_211 = Arc::<str>::from("strict");
} else {
r_211 = Arc::<str>::from("lax");
}
t_212 = __nm_cat(&*(t_210), &*(r_211));
t_213 = __nm_bofu((((v_206.len() as u64)) as u128));
t_214 = Big::S(0i64);
t_215 = __nm_beq(t_213, t_214);
if (t_215) != 0 {
r_228 = Arc::<str>::from("");
} else {
t_216 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_217 = t_216;
t_219 = 0u64;
t_220 = (v_206.len() as u64);
'l_L_221: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_219) >= (t_220)) as u8)) != 0 {
break 'l_L_221;
} else {
}
t_218 = v_206[__nm_ix(t_219)].clone();
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_225 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_218)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_222 = __f0.clone();
t_223 = __nm_cat(&*(v_222), &*(Arc::<str>::from(" ; ")));
t_224 = __nm_cat(&*(t_223), &*(t_218));
r_225 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_224)) };
}
_ => {
__nm_trap();
}
}
}
t_217 = r_225;
t_219 = (t_219).wrapping_add(1u64);
}
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_227 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_226 = __f0.clone();
r_227 = v_226;
}
_ => {
__nm_trap();
}
}
}
r_228 = __nm_cat(&*(Arc::<str>::from(" ")), &*(r_227));
}
r_466 = __nm_cat(&*(t_212), &*(r_228));
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
v_229 = __f0.clone();
t_230 = a0.f_0.clone();
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bdec(t_231);
t_233 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_232));
t_234 = __nm_cat(&*(t_233), &*(Arc::<str>::from(" ")));
t_235 = __nm_cat(&*(t_234), &*(x_7));
t_236 = __nm_cat(&*(t_235), &*(Arc::<str>::from(" records ")));
t_237 = a0.f_2.clone();
t_238 = __nm_bofu(((t_237) as u128));
t_239 = __nm_bdec(t_238);
t_240 = __nm_cat(&*(t_236), &*(t_239));
t_241 = Arc::<str>::from("");
t_243 = 0u64;
t_244 = (v_229.len() as u64);
'l_L_245: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_243) >= (t_244)) as u8)) != 0 {
break 'l_L_245;
} else {
}
t_242 = v_229[__nm_ix(t_243)].clone();
t_246 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" ")));
t_241 = __nm_cat(&*(t_246), &*(t_242));
t_243 = (t_243).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_240), &*(t_241));
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
t_249 = a0.f_0.clone();
t_250 = __nm_bofu(((t_249) as u128));
t_251 = __nm_bdec(t_250);
t_252 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_251));
t_253 = __nm_cat(&*(t_252), &*(Arc::<str>::from(" ")));
t_254 = __nm_cat(&*(t_253), &*(x_7));
t_255 = __nm_cat(&*(t_254), &*(Arc::<str>::from(" query ")));
t_256 = __nm_cat(&*(t_255), &*(v_247));
t_257 = Arc::<str>::from("");
t_259 = 0u64;
t_260 = (v_248.len() as u64);
'l_L_261: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_259) >= (t_260)) as u8)) != 0 {
break 'l_L_261;
} else {
}
t_258 = v_248[__nm_ix(t_259)].clone();
t_262 = __nm_cat(&*(t_257), &*(Arc::<str>::from(" ")));
t_257 = __nm_cat(&*(t_262), &*(t_258));
t_259 = (t_259).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_256), &*(t_257));
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
v_263 = __f0.clone();
v_264 = __f1.clone();
v_265 = __f2.clone();
t_266 = a0.f_0.clone();
t_267 = __nm_bofu(((t_266) as u128));
t_268 = __nm_bdec(t_267);
t_269 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_268));
t_270 = __nm_cat(&*(t_269), &*(Arc::<str>::from(" ")));
t_271 = __nm_cat(&*(t_270), &*(x_7));
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(" search ")));
t_273 = __nm_cat(&*(t_272), &*(v_263));
t_274 = Arc::<str>::from("");
t_276 = 0u64;
t_277 = (v_264.len() as u64);
'l_L_278: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_276) >= (t_277)) as u8)) != 0 {
break 'l_L_278;
} else {
}
t_275 = v_264[__nm_ix(t_276)].clone();
t_279 = __nm_cat(&*(t_274), &*(Arc::<str>::from(" ")));
t_274 = __nm_cat(&*(t_279), &*(t_275));
t_276 = (t_276).wrapping_add(1u64);
}
t_280 = __nm_cat(&*(t_273), &*(t_274));
t_281 = Arc::<str>::from("");
t_283 = 0u64;
t_284 = (v_265.len() as u64);
'l_L_285: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_283) >= (t_284)) as u8)) != 0 {
break 'l_L_285;
} else {
}
t_282 = v_265[__nm_ix(t_283)].clone();
t_286 = __nm_cat(&*(t_281), &*(Arc::<str>::from(" ")));
t_281 = __nm_cat(&*(t_286), &*(t_282));
t_283 = (t_283).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_280), &*(t_281));
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
v_287 = __f0.clone();
v_288 = __f1.clone();
v_289 = __f2.clone();
t_290 = a0.f_0.clone();
t_291 = __nm_bofu(((t_290) as u128));
t_292 = __nm_bdec(t_291);
t_293 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_292));
t_294 = __nm_cat(&*(t_293), &*(Arc::<str>::from(" ")));
t_295 = __nm_cat(&*(t_294), &*(x_7));
t_296 = __nm_cat(&*(t_295), &*(Arc::<str>::from(" aggregate ")));
t_297 = __nm_cat(&*(t_296), &*(v_287));
t_298 = __nm_cat(&*(t_297), &*(Arc::<str>::from(" ")));
t_299 = __nm_cat(&*(t_298), &*(v_288));
t_300 = Arc::<str>::from("");
t_302 = 0u64;
t_303 = (v_289.len() as u64);
'l_L_304: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_302) >= (t_303)) as u8)) != 0 {
break 'l_L_304;
} else {
}
t_301 = v_289[__nm_ix(t_302)].clone();
t_305 = __nm_cat(&*(t_300), &*(Arc::<str>::from(" ")));
t_300 = __nm_cat(&*(t_305), &*(t_301));
t_302 = (t_302).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_299), &*(t_300));
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
v_306 = __f0.clone();
v_307 = __f1.clone();
v_308 = __f2.clone();
v_309 = __f3.clone();
v_310 = __f4.clone();
t_311 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" setting ")));
t_312 = __nm_cat(&*(t_311), &*(v_306));
t_313 = __nm_cat(&*(t_312), &*(Arc::<str>::from(" ")));
t_314 = __nm_cat(&*(t_313), &*(v_307));
{ let __nm_s = v_308;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_318 = Arc::<str>::from("");
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_315 = __f0.clone();
t_316 = __nm_bofu(((v_315) as u128));
t_317 = __nm_bdec(t_316);
r_318 = __nm_cat(&*(Arc::<str>::from(" team=")), &*(t_317));
}
_ => {
__nm_trap();
}
}
}
t_319 = __nm_cat(&*(t_314), &*(r_318));
t_320 = (((v_309) == (0u64)) as u8);
if (t_320) != 0 {
r_323 = Arc::<str>::from("");
} else {
t_321 = __nm_bofu(((v_309) as u128));
t_322 = __nm_bdec(t_321);
r_323 = __nm_cat(&*(Arc::<str>::from(" v=")), &*(t_322));
}
t_324 = __nm_cat(&*(t_319), &*(r_323));
{ let __nm_s = v_310;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_326 = Arc::<str>::from(" remove");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_325 = __f0.clone();
r_326 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_325));
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_324), &*(r_326));
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
v_327 = __f0.clone();
t_328 = a0.f_0.clone();
t_329 = __nm_bofu(((t_328) as u128));
t_330 = __nm_bdec(t_329);
t_331 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_330));
t_332 = __nm_cat(&*(t_331), &*(Arc::<str>::from(" ")));
t_333 = __nm_cat(&*(t_332), &*(x_7));
t_334 = __nm_cat(&*(t_333), &*(Arc::<str>::from(" setting ")));
r_466 = __nm_cat(&*(t_334), &*(v_327));
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
v_335 = __f0.clone();
v_336 = __f1.clone();
t_337 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger post @")));
t_338 = __nm_bofs(((v_335) as i128));
t_339 = __nm_bdec(t_338);
t_340 = __nm_cat(&*(t_337), &*(t_339));
t_341 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_342 = t_341;
t_344 = 0u64;
t_345 = (v_336.len() as u64);
'l_L_346: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_344) >= (t_345)) as u8)) != 0 {
break 'l_L_346;
} else {
}
t_343 = v_336[__nm_ix(t_344)].clone();
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_347 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_343));
r_352 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_347)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_348 = __f0.clone();
t_349 = __nm_cat(&*(v_348), &*(Arc::<str>::from(" ;")));
t_350 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_343));
t_351 = __nm_cat(&*(t_349), &*(t_350));
r_352 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_351)) };
}
_ => {
__nm_trap();
}
}
}
t_342 = r_352;
t_344 = (t_344).wrapping_add(1u64);
}
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_354 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_353 = __f0.clone();
r_354 = v_353;
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_340), &*(r_354));
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
v_355 = __f0.clone();
v_356 = __f1.clone();
v_357 = __f2.clone();
t_358 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger expire @")));
t_359 = __nm_bofs(((v_355) as i128));
t_360 = __nm_bdec(t_359);
t_361 = __nm_cat(&*(t_358), &*(t_360));
t_362 = __nm_cat(&*(t_361), &*(Arc::<str>::from(" ")));
t_363 = __nm_bofu(((v_356) as u128));
t_364 = __nm_bdec(t_363);
t_365 = __nm_cat(&*(t_362), &*(t_364));
t_366 = __nm_cat(&*(t_365), &*(Arc::<str>::from(" ")));
t_367 = __nm_bofs(((v_357) as i128));
t_368 = __nm_bdec(t_367);
r_466 = __nm_cat(&*(t_366), &*(t_368));
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
v_369 = __f0.clone();
v_370 = __f1.clone();
v_371 = __f2.clone();
t_372 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger tx @")));
t_373 = __nm_bofs(((v_369) as i128));
t_374 = __nm_bdec(t_373);
t_375 = __nm_cat(&*(t_372), &*(t_374));
t_376 = __nm_cat(&*(t_375), &*(Arc::<str>::from(" ")));
t_377 = __nm_cat(&*(t_376), &*(v_370));
t_378 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_379 = t_378;
t_381 = 0u64;
t_382 = (v_371.len() as u64);
'l_L_383: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_381) >= (t_382)) as u8)) != 0 {
break 'l_L_383;
} else {
}
t_380 = v_371[__nm_ix(t_381)].clone();
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_384 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_380));
r_389 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_384)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_385 = __f0.clone();
t_386 = __nm_cat(&*(v_385), &*(Arc::<str>::from(" ;")));
t_387 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_380));
t_388 = __nm_cat(&*(t_386), &*(t_387));
r_389 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_388)) };
}
_ => {
__nm_trap();
}
}
}
t_379 = r_389;
t_381 = (t_381).wrapping_add(1u64);
}
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_391 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_390 = __f0.clone();
r_391 = v_390;
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_377), &*(r_391));
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
v_392 = __f0.clone();
v_393 = __f1.clone();
v_394 = __f2.clone();
v_395 = __f3.clone();
t_396 = a0.f_0.clone();
t_397 = __nm_bofu(((t_396) as u128));
t_398 = __nm_bdec(t_397);
t_399 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_398));
t_400 = __nm_cat(&*(t_399), &*(Arc::<str>::from(" ")));
t_401 = __nm_cat(&*(t_400), &*(x_7));
t_402 = __nm_cat(&*(t_401), &*(Arc::<str>::from(" ledger ")));
t_403 = __nm_bofu(((v_392) as u128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(&*(t_402), &*(t_404));
t_406 = __nm_cat(&*(t_405), &*(Arc::<str>::from(" ")));
t_407 = __nm_cat(&*(t_406), &*(v_393));
t_408 = __nm_seq(&*(v_394.clone()), &*(Arc::<str>::from("")));
if (t_408) != 0 {
r_409 = Arc::<str>::from("");
} else {
r_409 = __nm_cat(&*(Arc::<str>::from(" scope=")), &*(v_394));
}
t_410 = __nm_cat(&*(t_407), &*(r_409));
if (v_395) != 0 {
r_411 = Arc::<str>::from(" own");
} else {
r_411 = Arc::<str>::from("");
}
r_466 = __nm_cat(&*(t_410), &*(r_411));
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
v_412 = __f0.clone();
v_413 = __f1.clone();
v_414 = __f2.clone();
v_415 = __f3.clone();
t_416 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invoke @")));
t_417 = __nm_bofs(((v_412) as i128));
t_418 = __nm_bdec(t_417);
t_419 = __nm_cat(&*(t_416), &*(t_418));
t_420 = __nm_cat(&*(t_419), &*(Arc::<str>::from(" ")));
t_421 = __nm_cat(&*(t_420), &*(v_413));
{ let __nm_s = v_414;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_423 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_422 = __f0.clone();
r_423 = __nm_cat(&*(Arc::<str>::from(" key=")), &*(v_422));
}
_ => {
__nm_trap();
}
}
}
t_424 = __nm_cat(&*(t_421), &*(r_423));
t_425 = Arc::<str>::from("");
t_427 = 0u64;
t_428 = (v_415.len() as u64);
'l_L_429: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = v_415[__nm_ix(t_427)].clone();
t_430 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" ")));
t_431 = t_426.f_0.clone();
t_432 = __nm_cat(&*(t_430), &*(t_431));
t_433 = __nm_cat(&*(t_432), &*(Arc::<str>::from("=")));
t_434 = t_426.f_1.clone();
t_425 = __nm_cat(&*(t_433), &*(t_434));
t_427 = (t_427).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_424), &*(t_425));
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
v_435 = __f0.clone();
t_436 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" segment ")));
r_466 = __nm_cat(&*(t_436), &*(v_435));
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
v_437 = __f0.clone();
t_438 = a0.f_0.clone();
t_439 = __nm_bofu(((t_438) as u128));
t_440 = __nm_bdec(t_439);
t_441 = __nm_cat(&*(Arc::<str>::from("plan ")), &*(t_440));
t_442 = __nm_cat(&*(t_441), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_442), &*(v_437));
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
v_443 = __f0.clone();
v_444 = __f1.clone();
t_445 = a0.f_0.clone();
t_446 = __nm_bofu(((t_445) as u128));
t_447 = __nm_bdec(t_446);
t_448 = __nm_cat(&*(Arc::<str>::from("fill ")), &*(t_447));
t_449 = __nm_cat(&*(t_448), &*(Arc::<str>::from(" ")));
t_450 = __nm_cat(&*(t_449), &*(x_7));
t_451 = __nm_cat(&*(t_450), &*(Arc::<str>::from(" type ")));
t_452 = a0.f_2.clone();
t_453 = __nm_bofu(((t_452) as u128));
t_454 = __nm_bdec(t_453);
t_455 = __nm_cat(&*(t_451), &*(t_454));
t_456 = __nm_cat(&*(t_455), &*(Arc::<str>::from(" ")));
t_457 = __nm_bofu(((v_443) as u128));
t_458 = __nm_bdec(t_457);
t_459 = __nm_cat(&*(t_456), &*(t_458));
t_460 = Arc::<str>::from("");
t_462 = 0u64;
t_463 = (v_444.len() as u64);
'l_L_464: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_462) >= (t_463)) as u8)) != 0 {
break 'l_L_464;
} else {
}
t_461 = v_444[__nm_ix(t_462)].clone();
t_465 = __nm_cat(&*(t_460), &*(Arc::<str>::from(" ")));
t_460 = __nm_cat(&*(t_465), &*(t_461));
t_462 = (t_462).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_459), &*(t_460));
}
_ => {
__nm_trap();
}
}
}
return r_466;
}

