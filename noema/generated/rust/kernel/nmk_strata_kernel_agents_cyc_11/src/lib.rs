#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_10::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_agents_cyc_9::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_segments_define_33ed1fd6(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> { k_strata_kernel_segments_define_33ed1fd6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_0(mut cp_355: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> {
return { let __c0 = cp_355; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Definition| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> { k_strata_kernel_segments_define_33ed1fd6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_1(mut cp_353: Tstrata_types_TenantState, mut cp_354: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> {
return { let __c0 = cp_353; let __c1 = a0; let __c2 = cp_354; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_af620026 { k_strata_kernel_segments_define_33ed1fd6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_segments_Definition, mut cp_38: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_13: u8 = 0u8;
let mut x_14: Arc<String> = Arc::new(String::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_29: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_30: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_49: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_50: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_51: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_52: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_53: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: u8 = 0u8;
let mut r_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_60: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_61: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_62: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_63: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_72: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_75: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_76: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_77: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_78: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut x_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_90: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_91: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: u64 = 0u64;
let mut t_95: u64 = 0u64;
let mut v_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut r_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_102: Arc<String> = Arc::new(String::new());
let mut r_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_105: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_106: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_107: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut x_108: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut v_109: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut x_110: u8 = 0u8;
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_114: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_117: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_118: u32 = 0u32;
let mut r_119: u32 = 0u32;
let mut x_120: u32 = 0u32;
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: u32 = 0u32;
let mut t_125: Big = Big::default();
let mut t_126: Big = Big::default();
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Big = Big::default();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Big = Big::default();
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: u32 = 0u32;
let mut t_140: Big = Big::default();
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_146: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Big = Big::default();
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: u32 = 0u32;
let mut t_154: Big = Big::default();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_160: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_161: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_162: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_163: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_164: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_165: u32 = 0u32;
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_169: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_172: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_173: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_174: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_178: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_179: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: Big = Big::default();
let mut t_183: Big = Big::default();
let mut t_184: u8 = 0u8;
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Big = Big::default();
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_191: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Big = Big::default();
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_200: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_201: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_202: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_203: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_204: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_205: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_206: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_207: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_208: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut t_219: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_220: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_221: Big = Big::default();
let mut t_222: Big = Big::default();
let mut t_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: u8 = 0u8;
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_232: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Big = Big::default();
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_244: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_245: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_246: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_247: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_249: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_250: u8 = 0u8;
let mut t_251: u8 = 0u8;
let mut t_254: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_255: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_256: Big = Big::default();
let mut t_257: Big = Big::default();
let mut t_258: Big = Big::default();
let mut t_259: Big = Big::default();
let mut t_260: u8 = 0u8;
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_266: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_267: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Big = Big::default();
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_275: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_276: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_277: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_278: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_279: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_280: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_284: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_285: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_286: u8 = 0u8;
let mut r_287: u8 = 0u8;
let mut x_288: u8 = 0u8;
let mut v_289: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_290: u64 = 0u64;
let mut r_291: u64 = 0u64;
let mut x_292: u64 = 0u64;
let mut v_293: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_294: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_295: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_296: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_297: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_298: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_299: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_300: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_301: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_302: u64 = 0u64;
let mut v_303: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_304: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_305: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_306: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_307: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut v_308: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_309: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_310: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_311: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_312: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_313: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_314: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_315: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_316: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_317: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_318: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut r_319: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_320: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_321: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_322: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_323: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_324: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_325: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut r_326: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_327: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_328: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_329: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut x_330: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_331: Tstrata_kernel_segments_Defined = Tstrata_kernel_segments_Defined::__nm_zero();
let mut v_332: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_333: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_334: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_335: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_336: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_337: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_338: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_339: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_340: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_341: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_342: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_343: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_344: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_345: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_347: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_348: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_349: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_350: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_351: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut r_352: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
t_5 = k_strata_types_TenantId_eq_dc38ce95_u(cp_3.f_0.clone(), a0.f_0);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = k_strata_kernel_segments_define_33ed1fd6_k84bc7b6b();
t_8 = k_strata_kernel_segments_define_33ed1fd6_kd5893387();
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, t_8);
r_352 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(t_9)) };
} else {
x_10 = k_strata_kernel_segments_define_33ed1fd6_kf6b7092b();
t_11 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
x_12 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3.clone(), a0.f_1.clone(), t_11, x_10);
{ let __nm_s = x_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_13 = __f0;
x_14 = k_std_str_trim_f3b21b62(cp_4.f_1);
t_15 = __nm_bofu(((__nm_sblen(&*{x_14.clone()})) as u128));
t_16 = Big::S(0i64);
t_17 = __nm_beq(t_15, t_16);
t_18 = k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(0u8);
t_19 = k_std_str_char_len_96e96389(x_14.clone());
t_20 = __nm_blt(t_18, t_19);
t_21 = ((t_17) | (t_20));
if (t_21) != 0 {
t_22 = k_strata_kernel_segments_define_33ed1fd6_kecc97e0d();
t_23 = k_strata_kernel_segments_define_33ed1fd6_k2cda4788();
t_24 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_22, t_23);
x_25 = { let mut __t = x_12.f_1; let __v = t_24; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_26 = k_strata_kernel_segments_define_33ed1fd6_kf28c4978();
t_27 = k_strata_kernel_segments_invalid_67836d3b_u(t_26, x_25.clone());
t_28 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_27)) };
r_30 = Tstd_Tuple2_62acca40 { f_0: t_28, f_1: x_25 };
} else {
t_29 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_30 = Tstd_Tuple2_62acca40 { f_0: t_29, f_1: x_12.f_1 };
}
{ let __nm_s = r_30.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_37 = { let __c0 = cp_4.f_0.clone(); let __c1 = x_14.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_31(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_39 = k_std_array_any_831478f2_u(t_37, cp_38.clone());
if (x_39) != 0 {
t_40 = k_strata_kernel_segments_define_33ed1fd6_kecc97e0d();
t_41 = k_strata_kernel_segments_define_33ed1fd6_k35652103();
t_42 = __nm_cat(x_14.clone(), &*{t_41});
t_43 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_40, t_42);
x_44 = { let mut __t = r_30.f_1; let __v = t_43; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_45 = k_strata_kernel_segments_define_33ed1fd6_ked298165();
t_46 = __nm_cat(t_45, &*{x_14.clone()});
t_47 = k_strata_kernel_segments_invalid_67836d3b_u(t_46, x_44.clone());
t_48 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_47)) };
r_50 = Tstd_Tuple2_62acca40 { f_0: t_48, f_1: x_44 };
} else {
t_49 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_50 = Tstd_Tuple2_62acca40 { f_0: t_49, f_1: r_30.f_1 };
}
{ let __nm_s = r_50.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_51 = k_strata_kernel_segments_define_33ed1fd6_ke19598ae();
t_52 = t_51;
t_54 = 0u64;
t_55 = (cp_38.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = cp_38[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
t_57 = k_strata_types_SegmentId_eq_70eafeff_u(t_53.f_0.clone(), cp_4.f_0.clone());
if (t_57) != 0 {
r_58 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_53)) };
} else {
r_58 = k_strata_kernel_segments_define_33ed1fd6_ke19598ae();
}
r_60 = r_58;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_59 = __f0;
r_60 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
t_52 = r_60;
t_54 = (t_54).wrapping_add(1u64);
}
x_61 = t_52;
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_62 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_78 = Tstd_Tuple2_62acca40 { f_0: t_62, f_1: r_50.f_1 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_63.f_2, cp_4.f_2.clone());
t_65 = ((t_64) ^ (1u8));
t_66 = k_strata_types_FieldId_eq_929a38f5_u(v_63.f_9, cp_4.f_5.clone());
t_67 = ((t_66) ^ (1u8));
t_68 = ((t_65) | (t_67));
if (t_68) != 0 {
t_69 = k_strata_kernel_segments_define_33ed1fd6_kd918132a();
t_70 = k_strata_kernel_segments_define_33ed1fd6_ked317a00();
t_71 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_69, t_70);
x_72 = { let mut __t = r_50.f_1; let __v = t_71; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_73 = k_strata_kernel_segments_define_33ed1fd6_k68e8b844();
t_74 = k_strata_kernel_segments_invalid_67836d3b_u(t_73, x_72.clone());
t_75 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_74)) };
r_77 = Tstd_Tuple2_62acca40 { f_0: t_75, f_1: x_72 };
} else {
t_76 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_77 = Tstd_Tuple2_62acca40 { f_0: t_76, f_1: r_50.f_1 };
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_78.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
x_79 = k_strata_kernel_segments_principal_field_p_ce588556_u(cp_3.f_5.clone(), cp_4.f_2.clone(), cp_4.f_5.clone());
t_80 = Big::S(0i64);
t_81 = __nm_bofu((((x_79.len() as u64)) as u128));
t_82 = __nm_blt(t_80, t_81);
if (t_82) != 0 {
t_83 = r_78.f_1;
t_85 = 0u64;
t_86 = (x_79.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = x_79[__nm_ix(t_85)].clone();
t_88 = k_strata_kernel_segments_define_33ed1fd6_kb1957dcf();
t_89 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_88, t_84);
{ let __v = t_89; __nm_push("strata.kernel.segments.define", &mut t_83, __v); }
t_85 = (t_85).wrapping_add(1u64);
}
x_90 = t_83;
t_91 = k_strata_kernel_segments_define_33ed1fd6_k70d952b4();
t_92 = t_91;
t_94 = 0u64;
t_95 = (x_79.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = x_79[__nm_ix(t_94)].clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_93)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_97 = __f0;
t_98 = k_strata_kernel_segments_define_33ed1fd6_kb5dbacf1();
t_99 = __nm_cat(v_97, &*{t_98});
t_100 = __nm_cat(t_99, &*{t_93});
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
t_92 = r_101;
t_94 = (t_94).wrapping_add(1u64);
}
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_103 = k_strata_kernel_segments_define_33ed1fd6_k79254f65();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_102 = __f0;
r_103 = v_102;
}
_ => {
__nm_trap();
}
}
}
t_104 = k_strata_kernel_segments_invalid_67836d3b_u(r_103, x_90.clone());
t_105 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_104)) };
r_107 = Tstd_Tuple2_62acca40 { f_0: t_105, f_1: x_90 };
} else {
t_106 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_107 = Tstd_Tuple2_62acca40 { f_0: t_106, f_1: r_78.f_1 };
}
{ let __nm_s = r_107.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
x_108 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_3.clone(), a0.f_1.clone(), cp_4.f_2.clone(), cp_4.f_5.clone(), cp_4.f_3.clone(), r_107.f_1);
{ let __nm_s = x_108.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_109 = __f0;
x_110 = v_109.f_0.f_3.clone();
if (x_110) != 0 {
{ let __nm_s = cp_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_111 = k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1();
t_112 = k_strata_kernel_segments_define_33ed1fd6_k1bb13520();
t_113 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_111, t_112);
x_114 = { let mut __t = x_108.f_1; let __v = t_113; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_115 = k_strata_kernel_segments_define_33ed1fd6_k6f905195();
t_116 = k_strata_kernel_segments_invalid_67836d3b_u(t_115, x_114.clone());
t_117 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_116)) };
r_163 = Tstd_Tuple2_62acca40 { f_0: t_117, f_1: x_114 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_118 = __f0.clone();
if (v_109.f_1.clone()) != 0 {
r_119 = k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(0u8);
} else {
r_119 = k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(0u8);
}
x_120 = r_119;
t_121 = __nm_bofu(((v_118) as u128));
t_122 = __nm_bofu(((x_120) as u128));
t_123 = __nm_blt(t_121, t_122);
t_124 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_125 = __nm_bofu(((t_124) as u128));
t_126 = __nm_bofu(((v_118) as u128));
t_127 = __nm_blt(t_125, t_126);
t_128 = ((t_123) | (t_127));
if (t_128) != 0 {
t_129 = k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1();
t_130 = __nm_bofu(((v_118) as u128));
t_131 = __nm_bdec(t_130);
t_132 = k_strata_kernel_segments_define_33ed1fd6_k5cb9d2a3();
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = __nm_bofu(((x_120) as u128));
t_135 = __nm_bdec(t_134);
t_136 = __nm_cat(t_133, &*{t_135});
t_137 = k_strata_kernel_segments_define_33ed1fd6_kdd847cb8();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_140 = __nm_bofu(((t_139) as u128));
t_141 = __nm_bdec(t_140);
t_142 = __nm_cat(t_138, &*{t_141});
t_143 = k_strata_kernel_segments_define_33ed1fd6_k94ac172e();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_129, t_144);
x_146 = { let mut __t = x_108.f_1; let __v = t_145; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_147 = k_strata_kernel_segments_define_33ed1fd6_k64e6b6bb();
t_148 = __nm_bofu(((x_120) as u128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(t_147, &*{t_149});
t_151 = k_strata_kernel_segments_define_33ed1fd6_k9d731c41();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_154 = __nm_bofu(((t_153) as u128));
t_155 = __nm_bdec(t_154);
t_156 = __nm_cat(t_152, &*{t_155});
t_157 = k_strata_kernel_segments_define_33ed1fd6_kc7c9f90d();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = k_strata_kernel_segments_invalid_67836d3b_u(t_158, x_146.clone());
t_160 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_159)) };
r_162 = Tstd_Tuple2_62acca40 { f_0: t_160, f_1: x_146 };
} else {
t_161 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_162 = Tstd_Tuple2_62acca40 { f_0: t_161, f_1: x_108.f_1 };
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
r_174 = r_163;
} else {
{ let __nm_s = cp_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_164 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_173 = Tstd_Tuple2_62acca40 { f_0: t_164, f_1: x_108.f_1 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_165 = __f0.clone();
t_166 = k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1();
t_167 = k_strata_kernel_segments_define_33ed1fd6_k86315189();
t_168 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_166, t_167);
x_169 = { let mut __t = x_108.f_1; let __v = t_168; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_170 = k_strata_kernel_segments_define_33ed1fd6_k419fd19b();
t_171 = k_strata_kernel_segments_invalid_67836d3b_u(t_170, x_169.clone());
t_172 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_171)) };
r_173 = Tstd_Tuple2_62acca40 { f_0: t_172, f_1: x_169 };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
}
{ let __nm_s = r_174.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_178 = { let __c0 = cp_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_175(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_179 = k_std_array_filter_2844d08f_u(t_178, cp_38);
t_180 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_181 = __nm_bofu((((x_179.len() as u64)) as u128));
t_182 = Big::S(1i64);
t_183 = __nm_badd(t_181, t_182);
t_184 = __nm_blt(t_180, t_183);
if (t_184) != 0 {
t_185 = k_strata_kernel_segments_define_33ed1fd6_k55db8741();
t_186 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_187 = __nm_bdec(t_186);
t_188 = k_strata_kernel_segments_define_33ed1fd6_kba6106a9();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_185, t_189);
x_191 = { let mut __t = r_174.f_1; let __v = t_190; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_192 = k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a();
t_193 = k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a();
t_194 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_195 = __nm_bdec(t_194);
t_196 = __nm_cat(t_193, &*{t_195});
t_197 = k_strata_kernel_segments_define_33ed1fd6_k120674ae();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = k_strata_kernel_intent_DomainError_new_996df661_u(t_192, t_198);
t_200 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_199, x_191.clone());
t_201 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_200)) };
r_203 = Tstd_Tuple2_62acca40 { f_0: t_201, f_1: x_191 };
} else {
t_202 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_203 = Tstd_Tuple2_62acca40 { f_0: t_202, f_1: r_174.f_1 };
}
{ let __nm_s = r_203.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_204 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(v_109.f_0, cp_4.f_2.clone());
t_205 = k_std_set_elements_f0e6db89(t_204);
t_206 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
t_207 = Tstd_Tuple2_62acca40 { f_0: t_206, f_1: r_203.f_1 };
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_205.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_205[__nm_ix(t_210)].clone();
{ let __nm_s = t_208.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_219 = { let __c0 = cp_3.f_5.clone(); let __c1 = t_209.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_213(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_220 = k_std_array_filter_2844d08f_u(t_219, x_179.clone());
x_221 = __nm_bofu(((({t_220}.len() as u64)) as u128));
t_222 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_223 = Big::S(1i64);
t_224 = __nm_badd(x_221.clone(), t_223);
t_225 = __nm_blt(t_222, t_224);
if (t_225) != 0 {
t_226 = k_strata_kernel_segments_define_33ed1fd6_k41665294();
t_227 = __nm_bdec(x_221);
t_228 = k_strata_kernel_segments_define_33ed1fd6_k58c40dce();
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = __nm_cat(t_229, &*{t_209.f_0.clone()});
t_231 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_226, t_230);
x_232 = { let mut __t = t_208.f_1; let __v = t_231; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_233 = k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a();
t_234 = k_strata_kernel_segments_define_33ed1fd6_keb1e8485();
t_235 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_236 = __nm_bdec(t_235);
t_237 = __nm_cat(t_234, &*{t_236});
t_238 = k_strata_kernel_segments_define_33ed1fd6_k58c40dce();
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = __nm_cat(t_239, &*{t_209.f_0});
t_241 = k_strata_kernel_segments_define_33ed1fd6_k448327b2();
t_242 = __nm_cat(t_240, &*{t_241});
t_243 = k_strata_kernel_intent_DomainError_new_996df661_u(t_233, t_242);
t_244 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_243, x_232.clone());
t_245 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_244)) };
r_247 = Tstd_Tuple2_62acca40 { f_0: t_245, f_1: x_232 };
} else {
t_246 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_247 = Tstd_Tuple2_62acca40 { f_0: t_246, f_1: t_208.f_1 };
}
r_249 = r_247;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_248 = __f0.clone();
r_249 = t_208;
}
_ => {
__nm_trap();
}
}
}
t_208 = r_249;
t_210 = (t_210).wrapping_add(1u64);
}
{ let __nm_s = t_208.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_250 = ((v_109.f_1.clone()) ^ (1u8));
t_251 = ((x_110) & (t_250));
if (t_251) != 0 {
t_254 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_252(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_255 = k_std_array_filter_2844d08f_u(t_254, x_179);
x_256 = __nm_bofu(((({t_255}.len() as u64)) as u128));
t_257 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_258 = Big::S(1i64);
t_259 = __nm_badd(x_256.clone(), t_258);
t_260 = __nm_blt(t_257, t_259);
if (t_260) != 0 {
t_261 = k_strata_kernel_segments_define_33ed1fd6_k70ee7c73();
t_262 = __nm_bdec(x_256);
t_263 = k_strata_kernel_segments_define_33ed1fd6_kc02948fa();
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_261, t_264);
x_266 = { let mut __t = t_208.f_1; let __v = t_265; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_267 = k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a();
t_268 = k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a();
t_269 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_270 = __nm_bdec(t_269);
t_271 = __nm_cat(t_268, &*{t_270});
t_272 = k_strata_kernel_segments_define_33ed1fd6_k21a1572f();
t_273 = __nm_cat(t_271, &*{t_272});
t_274 = k_strata_kernel_intent_DomainError_new_996df661_u(t_267, t_273);
t_275 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_274, x_266.clone());
t_276 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_275)) };
r_278 = Tstd_Tuple2_62acca40 { f_0: t_276, f_1: x_266 };
} else {
t_277 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_278 = Tstd_Tuple2_62acca40 { f_0: t_277, f_1: t_208.f_1 };
}
r_280 = r_278;
} else {
t_279 = k_strata_kernel_segments_define_33ed1fd6_k441a527e();
r_280 = Tstd_Tuple2_62acca40 { f_0: t_279, f_1: t_208.f_1 };
}
{ let __nm_s = r_280.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_281 = k_strata_kernel_segments_define_33ed1fd6_k936eb1cb();
t_282 = k_strata_kernel_segments_define_33ed1fd6_k9b828a72();
t_283 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_281, t_282);
x_284 = { let mut __t = r_280.f_1; let __v = t_283; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_287 = 1u8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_285 = __f0.clone();
t_286 = k_strata_types_Expr_eq_d8adcf0d_u(v_285.f_3, cp_4.f_3.clone());
r_287 = ((t_286) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_288 = r_287;
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_291 = 1u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_289 = __f0.clone();
if (x_288) != 0 {
r_290 = (v_289.f_4).wrapping_add(1u64);
} else {
r_290 = v_289.f_4;
}
r_291 = r_290;
}
_ => {
__nm_trap();
}
}
}
x_292 = r_291;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_294 = k_strata_kernel_segments_define_33ed1fd6_kafcfef2a();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_293 = __f0.clone();
r_294 = v_293.f_8;
}
_ => {
__nm_trap();
}
}
}
r_298 = r_294;
}
__nm_Tstrata_types_Principal::C1 => {
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_296 = k_strata_kernel_segments_define_33ed1fd6_kafcfef2a();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_295 = __f0.clone();
r_296 = v_295.f_8;
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_297 = __f0;
r_298 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
x_299 = r_298;
t_300 = cp_3.f_5.f_0;
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_302 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_301 = __f0.clone();
r_302 = v_301.f_12;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_304 = k_strata_kernel_segments_define_33ed1fd6_k6d3052e2();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_303 = __f0.clone();
r_304 = v_303.f_13;
}
_ => {
__nm_trap();
}
}
}
x_305 = Tstrata_kernel_segments_Segment { f_0: cp_4.f_0.clone(), f_1: x_14, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: x_292, f_5: x_110, f_6: v_109.f_1, f_7: cp_4.f_4, f_8: x_299, f_9: cp_4.f_5, f_10: cp_4.f_6, f_11: t_300, f_12: r_302, f_13: r_304 };
t_306 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_307 = k_std_map_empty_07528fba();
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_309 = k_strata_kernel_segments_define_33ed1fd6_k32000cd6();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_308 = __f0;
r_309 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_308.f_4)) };
}
_ => {
__nm_trap();
}
}
}
t_310 = k_std_map_insert_7ddb8aa8_u(t_306, t_307, cp_4.f_0.clone(), r_309);
t_311 = k_strata_kernel_segments_define_33ed1fd6_k3467e6c8();
t_312 = k_strata_kernel_segments_define_33ed1fd6_k300ce344();
t_313 = k_strata_kernel_segments_define_33ed1fd6_k58b24510();
t_314 = { let mut __t = t_313; let __v = x_305.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_315 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
t_316 = k_strata_kernel_segments_define_33ed1fd6_k955d1e8a();
t_317 = k_strata_kernel_segments_define_33ed1fd6_k470a6f27();
if (x_288) != 0 {
t_318 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
r_319 = { let mut __t = t_318; let __v = cp_4.f_0.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_319 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
}
if (x_288) != 0 {
t_320 = k_strata_kernel_segments_define_33ed1fd6_ke88b65cb();
t_321 = k_strata_kernel_segments_define_33ed1fd6_kfe8a54df();
t_322 = k_strata_kernel_segments_define_33ed1fd6_k77e53047();
t_323 = k_strata_kernel_segments_define_33ed1fd6_k7a8bb9ab();
t_324 = Tstrata_kernel_segments_Batch { f_0: cp_4.f_0, f_1: t_321, f_2: x_292, f_3: t_322, f_4: t_323, f_5: 0u64, f_6: a0.f_3 };
t_325 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_324)) };
r_326 = { let mut __t = t_320; let __v = t_325; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_326 = k_strata_kernel_segments_define_33ed1fd6_ke88b65cb();
}
t_327 = k_strata_kernel_segments_define_33ed1fd6_k549c388a();
t_328 = k_strata_kernel_segments_define_33ed1fd6_kd35117e6();
t_329 = k_strata_kernel_segments_define_33ed1fd6_k0ed803bb();
x_330 = Tstrata_kernel_segments_SegmentWrite { f_0: t_310, f_1: t_311, f_2: t_312, f_3: t_314, f_4: t_315, f_5: t_316, f_6: t_317, f_7: r_319, f_8: r_326, f_9: t_327, f_10: t_328, f_11: t_329 };
t_331 = Tstrata_kernel_segments_Defined { f_0: x_305, f_1: x_330, f_2: x_288, f_3: x_284 };
r_333 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(t_331)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_332 = __f0;
r_333 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_332)) };
}
_ => {
__nm_trap();
}
}
}
r_335 = r_333;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_334 = __f0;
r_335 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_334)) };
}
_ => {
__nm_trap();
}
}
}
r_337 = r_335;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_336 = __f0;
r_337 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_336)) };
}
_ => {
__nm_trap();
}
}
}
r_339 = r_337;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_338 = __f0;
r_339 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_338)) };
}
_ => {
__nm_trap();
}
}
}
r_341 = r_339;
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
v_340 = __f0;
r_341 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_340)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_341;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_342 = __f0;
r_343 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_342)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_343;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_344 = __f0;
r_345 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_344)) };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_345;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_346 = __f0;
r_347 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_346)) };
}
_ => {
__nm_trap();
}
}
}
r_349 = r_347;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_348 = __f0;
r_349 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_348)) };
}
_ => {
__nm_trap();
}
}
}
r_351 = r_349;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_350 = __f0;
r_351 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_350)) };
}
_ => {
__nm_trap();
}
}
}
r_352 = r_351;
}
return r_352;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>>) };
}

fn k_strata_kernel_segments_definer_problems_777608ef_k1513f22b__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the predicate reads (SEG-005)"));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_k1513f22b() -> Arc<String> { __nm_konst(677017262463700875u64, "k_strata_kernel_segments_definer_problems_777608ef_k1513f22b", k_strata_kernel_segments_definer_problems_777608ef_k1513f22b__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_k43bc2c63__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)"));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_k43bc2c63() -> Arc<String> { __nm_konst(15641614107051422105u64, "k_strata_kernel_segments_definer_problems_777608ef_k43bc2c63", k_strata_kernel_segments_definer_problems_777608ef_k43bc2c63__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_k9df8306b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_k9df8306b() -> Arc<String> { __nm_konst(6552503983921195115u64, "k_strata_kernel_segments_definer_problems_777608ef_k9df8306b", k_strata_kernel_segments_definer_problems_777608ef_k9df8306b__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_kc05578d3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_kc05578d3() -> Arc<Vec<Arc<String>>> { __nm_konst(13200747646078477219u64, "k_strata_kernel_segments_definer_problems_777608ef_kc05578d3", k_strata_kernel_segments_definer_problems_777608ef_kc05578d3__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_ke351f31e__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_ke351f31e() -> Tstrata_types_Action { __nm_konst(7592764491353878724u64, "k_strata_kernel_segments_definer_problems_777608ef_ke351f31e", k_strata_kernel_segments_definer_problems_777608ef_ke351f31e__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_kf2101e13__nm_init() -> Arc<String> {
return Arc::new(String::from("the definer may not read every record of "));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_kf2101e13() -> Arc<String> { __nm_konst(10919970013217814647u64, "k_strata_kernel_segments_definer_problems_777608ef_kf2101e13", k_strata_kernel_segments_definer_problems_777608ef_kf2101e13__nm_init) }

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_0(mut cp_78: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> {
return { let __c0 = cp_78; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_1(mut cp_76: Tstrata_types_TenantState, mut cp_77: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; let __c1 = cp_76; let __c2 = cp_77; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_2(mut cp_73: Tstrata_types_ObjectTypeId, mut cp_74: Tstrata_types_TenantState, mut cp_75: Tstrata_types_Principal, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_73; let __c1 = a0; let __c2 = cp_74; let __c3 = cp_75; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_definer_problems_777608ef_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_23(mut cp_24: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_24, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_3(mut cp_8: Tstrata_types_ObjectTypeId, mut cp_14: Tstrata_types_FieldId, mut cp_38: Tstrata_types_TenantState, mut cp_39: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_10: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_15: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_16: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_26: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_40: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_41: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_56: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_59: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_60: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
let mut r_64: u8 = 0u8;
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut r_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_4 = k_std_map_values_3b09f76e(a0.f_2.clone());
t_5 = k_std_set_elements_78e553b6(a0.f_0.clone());
t_9 = { let __c0 = cp_8.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_10 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_11 = 0u64;
t_12 = (t_5.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_5[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
t_15 = Tstd_Tuple2_8f02d251 { f_0: cp_8.clone(), f_1: cp_14 };
t_16 = { let mut __t = t_10; let __v = t_15; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_4.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_4[__nm_ix(t_19)].clone();
t_22 = k_std_set_elements_78e553b6(t_18.f_1);
t_25 = { let __c0 = t_18.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_26 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_27 = 0u64;
t_28 = (t_22.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
{ let __v = (&*(t_25.clone()))(t_22[__nm_ix(t_27)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_26, __v); }
t_27 = (t_27).wrapping_add(1u64);
}
t_17 = k_std_array_concat_b1c4d4b8_u(t_17, t_26);
t_19 = (t_19).wrapping_add(1u64);
}
t_30 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a0, cp_8);
t_31 = k_std_set_elements_f0e6db89(t_30);
t_32 = k_strata_kernel_segments_definer_problems_777608ef_kc05578d3();
t_33 = t_32;
t_35 = 0u64;
t_36 = (t_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_31[__nm_ix(t_35)].clone();
t_40 = k_strata_kernel_segments_definer_problems_777608ef_ke351f31e();
t_41 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_34.clone())) };
t_42 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_38.clone(), cp_39.clone(), t_40, t_41);
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
t_44 = k_strata_kernel_segments_definer_problems_777608ef_kf2101e13();
t_45 = __nm_cat(t_44, &*{t_34.f_0});
t_46 = k_strata_kernel_segments_definer_problems_777608ef_k1513f22b();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = t_33; let __v = t_47; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_48 = t_33;
}
t_33 = r_48;
t_35 = (t_35).wrapping_add(1u64);
}
t_49 = t_33;
t_51 = 0u64;
t_52 = (t_17.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_17[__nm_ix(t_51)].clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_55 = cp_38.f_5.f_1.clone();
t_56 = k_std_map_get_72d7be2b_u(t_54, t_55, t_50.f_0.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_57 = __f0;
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = k_std_map_get_57f6cd71_u(t_58, v_57.f_2, t_50.f_1.clone());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_63 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_60 = __f0;
{ let __nm_s = v_60.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_62 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_61 = __f0;
r_62 = 1u8;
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
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
if (r_64) != 0 {
t_65 = t_50.f_0.f_0;
t_66 = k_strata_kernel_segments_definer_problems_777608ef_k9df8306b();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = t_50.f_1.f_0;
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_segments_definer_problems_777608ef_k43bc2c63();
t_71 = __nm_cat(t_69, &*{t_70});
r_72 = { let mut __t = t_49; let __v = t_71; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_72 = t_49;
}
t_49 = r_72;
t_51 = (t_51).wrapping_add(1u64);
}
return t_49;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_7, f_1: a0 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_k33abebd9__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-segment"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_k33abebd9() -> Arc<String> { __nm_konst(3947452171420226812u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_k33abebd9", k_strata_kernel_segments_derive_segment_id_5a47b808_k33abebd9__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8() -> Arc<Vec<Big>> { __nm_konst(5142061271718817718u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8", k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b() -> Arc<String> { __nm_konst(10943066429374787188u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b", k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155() -> Arc<Vec<Big>> { __nm_konst(9998261520782924349u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155", k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155__nm_init) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_24: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_25: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut x_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut x_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut r_42: Big = Big::default();
let mut x_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut r_48: Big = Big::default();
let mut x_49: Big = Big::default();
let mut t_50: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_52: Arc<String> = Arc::new(String::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u64 = 0u64;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u64 = 0u64;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u64 = 0u64;
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: u64 = 0u64;
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u64 = 0u64;
let mut t_88: Arc<String> = Arc::new(String::new());
let mut x_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_2 = k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155();
x_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = k_strata_kernel_segments_derive_segment_id_5a47b808_k33abebd9();
t_5 = __nm_cat(t_4, &*{x_3.clone()});
t_6 = __nm_cat(t_5, &*{cp_1.f_0});
t_7 = __nm_cat(t_6, &*{x_3});
t_8 = __nm_cat(t_7, &*{a0.f_0});
t_9 = k_std_str_bytes_33c0a508(t_8);
x_10 = k_std_crypto_sha256_49443120(t_9);
t_11 = Big::S(16i64);
t_24 = { let __c0 = x_10; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_25 = k_std_array_tabulate_bd59c5d5_u(t_11, t_24);
t_26 = k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8();
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_25[__nm_ix(t_29)].clone();
t_32 = Big::S(4i64);
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_33 = ((__nm_btos(t_32)) as u8);
if ((((t_33) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_34 = (t_28).wrapping_shr((t_33) as u32);
x_35 = __nm_bofu(((t_34) as u128));
t_36 = ((t_28) & (15u8));
x_37 = __nm_bofu(((t_36) as u128));
t_38 = Big::S(10i64);
t_39 = __nm_blt(x_35.clone(), t_38);
if (t_39) != 0 {
t_40 = Big::S(48i64);
r_42 = __nm_badd(x_35, t_40);
} else {
t_41 = Big::S(87i64);
r_42 = __nm_badd(x_35, t_41);
}
x_43 = r_42;
t_44 = Big::S(10i64);
t_45 = __nm_blt(x_37.clone(), t_44);
if (t_45) != 0 {
t_46 = Big::S(48i64);
r_48 = __nm_badd(x_37, t_46);
} else {
t_47 = Big::S(87i64);
r_48 = __nm_badd(x_37, t_47);
}
x_49 = r_48;
t_50 = { let mut __t = t_27; let __v = x_43; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_27 = { let mut __t = t_50; let __v = x_49; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_29 = (t_29).wrapping_add(1u64);
}
x_51 = t_27;
x_52 = k_std_unicode_encode_7dd1ca56(x_51);
t_53 = Big::S(0i64);
t_54 = Big::S(8i64);
t_55 = __nm_bofu(((__nm_sblen(&*{x_52.clone()})) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), t_53.clone())) | (__nm_blt(__nm_bsub(t_55.clone(), t_53.clone()), t_54.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_56 = (((__nm_btos(t_53.clone())) as u64)).wrapping_add(((__nm_btos(t_54.clone())) as u64));
if ((((((__nm_sbound(&*{x_52.clone()}, ((__nm_btos(t_53.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_52.clone()}, t_56)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_57 = __nm_sslice(&*{x_52.clone()}, ((__nm_btos(t_53)) as u64), ((__nm_btos(t_54)) as u64));
t_58 = k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = Big::S(8i64);
t_61 = Big::S(4i64);
t_62 = __nm_bofu(((__nm_sblen(&*{x_52.clone()})) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_62.clone(), t_60.clone()), t_61.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_63 = (((__nm_btos(t_60.clone())) as u64)).wrapping_add(((__nm_btos(t_61.clone())) as u64));
if ((((((__nm_sbound(&*{x_52.clone()}, ((__nm_btos(t_60.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_52.clone()}, t_63)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_64 = __nm_sslice(&*{x_52.clone()}, ((__nm_btos(t_60)) as u64), ((__nm_btos(t_61)) as u64));
t_65 = __nm_cat(t_59, &*{t_64});
t_66 = k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = Big::S(12i64);
t_69 = Big::S(4i64);
t_70 = __nm_bofu(((__nm_sblen(&*{x_52.clone()})) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), Big::S(0i64))) | (((__nm_blt(t_70.clone(), t_68.clone())) | (__nm_blt(__nm_bsub(t_70.clone(), t_68.clone()), t_69.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_71 = (((__nm_btos(t_68.clone())) as u64)).wrapping_add(((__nm_btos(t_69.clone())) as u64));
if ((((((__nm_sbound(&*{x_52.clone()}, ((__nm_btos(t_68.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_52.clone()}, t_71)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_72 = __nm_sslice(&*{x_52.clone()}, ((__nm_btos(t_68)) as u64), ((__nm_btos(t_69)) as u64));
t_73 = __nm_cat(t_67, &*{t_72});
t_74 = k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b();
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = Big::S(16i64);
t_77 = Big::S(4i64);
t_78 = __nm_bofu(((__nm_sblen(&*{x_52.clone()})) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), t_76.clone())) | (__nm_blt(__nm_bsub(t_78.clone(), t_76.clone()), t_77.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_79 = (((__nm_btos(t_76.clone())) as u64)).wrapping_add(((__nm_btos(t_77.clone())) as u64));
if ((((((__nm_sbound(&*{x_52.clone()}, ((__nm_btos(t_76.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_52.clone()}, t_79)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_80 = __nm_sslice(&*{x_52.clone()}, ((__nm_btos(t_76)) as u64), ((__nm_btos(t_77)) as u64));
t_81 = __nm_cat(t_75, &*{t_80});
t_82 = k_strata_kernel_segments_derive_segment_id_5a47b808_kb42c5d1b();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = Big::S(20i64);
t_85 = Big::S(12i64);
t_86 = __nm_bofu(((__nm_sblen(&*{x_52.clone()})) as u128));
if (((__nm_blt(t_84.clone(), Big::S(0i64))) | (((__nm_blt(t_85.clone(), Big::S(0i64))) | (((__nm_blt(t_86.clone(), t_84.clone())) | (__nm_blt(__nm_bsub(t_86.clone(), t_84.clone()), t_85.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_87 = (((__nm_btos(t_84.clone())) as u64)).wrapping_add(((__nm_btos(t_85.clone())) as u64));
if ((((((__nm_sbound(&*{x_52.clone()}, ((__nm_btos(t_84.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_52.clone()}, t_87)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_88 = __nm_sslice(&*{x_52}, ((__nm_btos(t_84)) as u64), ((__nm_btos(t_85)) as u64));
x_89 = __nm_cat(t_83, &*{t_88});
t_90 = Tstrata_types_Uuid { f_0: x_89 };
return Tstrata_types_SegmentId { f_0: t_90 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_12(mut cp_13: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_14: Big = Big::default();
let mut x_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
t_14 = __nm_bofu((((cp_13.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_14, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_15 = {cp_13}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_16 = Big::S(6i64);
t_17 = __nm_beq(a0.clone(), t_16);
if (t_17) != 0 {
t_18 = ((x_15) & (15u8));
r_23 = ((t_18) | (128u8));
} else {
t_19 = Big::S(8i64);
t_20 = __nm_beq(a0, t_19);
if (t_20) != 0 {
t_21 = ((x_15) & (63u8));
r_22 = ((t_21) | (128u8));
} else {
r_22 = x_15;
}
r_23 = r_22;
}
return r_23;
}

pub fn k_strata_kernel_segments_draft_875a5cd2(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> { k_strata_kernel_segments_draft_875a5cd2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>>) };
}

fn k_strata_kernel_segments_draft_875a5cd2_k0de34d9d__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k0de34d9d() -> Tstd_Option_b2614e51 { __nm_konst(2696121642030817737u64, "k_strata_kernel_segments_draft_875a5cd2_k0de34d9d", k_strata_kernel_segments_draft_875a5cd2_k0de34d9d__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_k1113fa9e__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k1113fa9e() -> Tstd_Option_1e1b3699 { __nm_konst(13165179268130122179u64, "k_strata_kernel_segments_draft_875a5cd2_k1113fa9e", k_strata_kernel_segments_draft_875a5cd2_k1113fa9e__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_k12528586__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k12528586() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(9283704480456513907u64, "k_strata_kernel_segments_draft_875a5cd2_k12528586", k_strata_kernel_segments_draft_875a5cd2_k12528586__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_k6e9f8eb3__nm_init() -> Arc<String> {
return Arc::new(String::from("; "));
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k6e9f8eb3() -> Arc<String> { __nm_konst(9593654473748015839u64, "k_strata_kernel_segments_draft_875a5cd2_k6e9f8eb3", k_strata_kernel_segments_draft_875a5cd2_k6e9f8eb3__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_k733e7026__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k733e7026() -> Tstd_Option_e029f5cd { __nm_konst(8227400678808142384u64, "k_strata_kernel_segments_draft_875a5cd2_k733e7026", k_strata_kernel_segments_draft_875a5cd2_k733e7026__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_kac619601__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_segments_draft_875a5cd2_kac619601() -> Arc<String> { __nm_konst(8916913907794828857u64, "k_strata_kernel_segments_draft_875a5cd2_kac619601", k_strata_kernel_segments_draft_875a5cd2_kac619601__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_ke9f16488__nm_init() -> Arc<Vec<u8>> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u8>::new());
t_1 = { let mut __t = t_0; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
return { let mut __t = t_15; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_ke9f16488() -> Arc<Vec<u8>> { __nm_konst(2600808970738722116u64, "k_strata_kernel_segments_draft_875a5cd2_ke9f16488", k_strata_kernel_segments_draft_875a5cd2_ke9f16488__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_kf49eae02__nm_init() -> Arc<String> {
return Arc::new(String::from("draft"));
}

pub fn k_strata_kernel_segments_draft_875a5cd2_kf49eae02() -> Arc<String> { __nm_konst(2628460477294573035u64, "k_strata_kernel_segments_draft_875a5cd2_kf49eae02", k_strata_kernel_segments_draft_875a5cd2_kf49eae02__nm_init) }

fn k_strata_kernel_segments_draft_875a5cd2_kff77c056__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_kff77c056() -> Tstd_Option_ac72a09a { __nm_konst(15410588879639358481u64, "k_strata_kernel_segments_draft_875a5cd2_kff77c056", k_strata_kernel_segments_draft_875a5cd2_kff77c056__nm_init) }

pub fn k_strata_kernel_segments_draft_875a5cd2_l_0(mut cp_54: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> {
return { let __c0 = cp_54; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> { k_strata_kernel_segments_draft_875a5cd2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_1(mut cp_52: Tstrata_types_TenantState, mut cp_53: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> {
return { let __c0 = cp_52; let __c1 = cp_53; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> { k_strata_kernel_segments_draft_875a5cd2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_2(mut cp_49: Tstrata_types_TenantState, mut cp_50: Tstrata_types_Principal, mut cp_51: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> {
return { let __c0 = cp_49; let __c1 = cp_50; let __c2 = cp_51; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_ed72a8d3 { k_strata_kernel_segments_draft_875a5cd2_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_Principal, mut cp_10: Tstrata_types_ObjectTypeId, mut cp_11: Tstrata_types_FieldId, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3 {
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_8: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_9: u8 = 0u8;
let mut x_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut x_16: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut v_17: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_18: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut t_22: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_23: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_24: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_25: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_26: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_27: Tstd_Tuple2_087c59bd = Tstd_Tuple2_087c59bd::__nm_zero();
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_42: Arc<String> = Arc::new(String::new());
let mut r_43: Arc<String> = Arc::new(String::new());
let mut x_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
t_6 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_7 = k_strata_kernel_segments_draft_875a5cd2_k12528586();
x_8 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_4.clone(), cp_5.clone(), t_6, t_7);
{ let __nm_s = x_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_9 = __f0;
x_12 = k_strata_kernel_segments_principal_field_p_ce588556_u(cp_4.f_5.clone(), cp_10.clone(), cp_11.clone());
t_13 = __nm_bofu((((x_12.len() as u64)) as u128));
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
x_16 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_4.clone(), cp_5, cp_10.clone(), cp_11.clone(), a0.clone(), x_8.f_1);
{ let __nm_s = x_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_segments_draft_875a5cd2_ke9f16488();
t_19 = k_strata_kernel_segments_segment_id_of_6f5db838(t_18);
t_20 = k_strata_kernel_segments_draft_875a5cd2_kf49eae02();
t_21 = v_17.f_0.f_3.clone();
t_22 = k_strata_kernel_segments_draft_875a5cd2_k733e7026();
t_23 = k_strata_kernel_segments_draft_875a5cd2_k1113fa9e();
t_24 = cp_4.f_5.f_0;
t_25 = k_strata_kernel_segments_draft_875a5cd2_k0de34d9d();
x_26 = Tstrata_kernel_segments_Segment { f_0: t_19, f_1: t_20, f_2: cp_10, f_3: a0, f_4: 0u64, f_5: t_21, f_6: v_17.f_1, f_7: t_22, f_8: t_23, f_9: cp_11, f_10: 0u8, f_11: t_24, f_12: 0u64, f_13: t_25 };
t_27 = Tstd_Tuple2_087c59bd { f_0: x_26, f_1: v_17.f_0 };
r_29 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C0(t_27)) };
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
v_28 = __f0;
r_29 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_29;
} else {
t_30 = k_strata_kernel_segments_draft_875a5cd2_kff77c056();
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_12.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.draft");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_12[__nm_ix(t_33)].clone();
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_32)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_36 = __f0;
t_37 = k_strata_kernel_segments_draft_875a5cd2_k6e9f8eb3();
t_38 = __nm_cat(v_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{t_32});
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_39)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_40;
t_33 = (t_33).wrapping_add(1u64);
}
x_41 = t_31;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_43 = k_strata_kernel_segments_draft_875a5cd2_kac619601();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_42 = __f0;
r_43 = v_42;
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
t_45 = k_strata_kernel_segments_invalid_67836d3b_u(x_44, x_8.f_1);
r_46 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(t_45)) };
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_47 = __f0;
r_48 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_segments_erase_1b633f24(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> { k_strata_kernel_segments_erase_1b633f24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>>) };
}

fn k_strata_kernel_segments_erase_1b633f24_k1fb7682a__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_k1fb7682a() -> Tstd_Option_52fe3950 { __nm_konst(14965507060192291996u64, "k_strata_kernel_segments_erase_1b633f24_k1fb7682a", k_strata_kernel_segments_erase_1b633f24_k1fb7682a__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k263f0687__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k263f0687() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(9894189824090862325u64, "k_strata_kernel_segments_erase_1b633f24_k263f0687", k_strata_kernel_segments_erase_1b633f24_k263f0687__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k3ff8db7b__nm_init() -> Tstd_Option_083e88ae {
return Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_k3ff8db7b() -> Tstd_Option_083e88ae { __nm_konst(15071965420045857661u64, "k_strata_kernel_segments_erase_1b633f24_k3ff8db7b", k_strata_kernel_segments_erase_1b633f24_k3ff8db7b__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k480b9931__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k480b9931() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(1826829686507855391u64, "k_strata_kernel_segments_erase_1b633f24_k480b9931", k_strata_kernel_segments_erase_1b633f24_k480b9931__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k6a867cfc__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C3) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_k6a867cfc() -> Tstrata_types_SegmentReason { __nm_konst(9260920154225995015u64, "k_strata_kernel_segments_erase_1b633f24_k6a867cfc", k_strata_kernel_segments_erase_1b633f24_k6a867cfc__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k982b771a__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k982b771a() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(15963218512130881448u64, "k_strata_kernel_segments_erase_1b633f24_k982b771a", k_strata_kernel_segments_erase_1b633f24_k982b771a__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_k9fc50e2f__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k9fc50e2f() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(9311809319398763441u64, "k_strata_kernel_segments_erase_1b633f24_k9fc50e2f", k_strata_kernel_segments_erase_1b633f24_k9fc50e2f__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_kb1ecb953__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_kb1ecb953() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(17957751004378493031u64, "k_strata_kernel_segments_erase_1b633f24_kb1ecb953", k_strata_kernel_segments_erase_1b633f24_kb1ecb953__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_kdeae6f52__nm_init() -> Tstrata_types_SegmentDirection {
return Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_kdeae6f52() -> Tstrata_types_SegmentDirection { __nm_konst(5807446347452376595u64, "k_strata_kernel_segments_erase_1b633f24_kdeae6f52", k_strata_kernel_segments_erase_1b633f24_kdeae6f52__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_keca5d2fb__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_keca5d2fb() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(793334332738031740u64, "k_strata_kernel_segments_erase_1b633f24_keca5d2fb", k_strata_kernel_segments_erase_1b633f24_keca5d2fb__nm_init) }

fn k_strata_kernel_segments_erase_1b633f24_kefa5c144__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_kefa5c144() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(1481799517206646276u64, "k_strata_kernel_segments_erase_1b633f24_kefa5c144", k_strata_kernel_segments_erase_1b633f24_kefa5c144__nm_init) }

pub fn k_strata_kernel_segments_erase_1b633f24_l_0(mut cp_65: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> {
return { let __c0 = cp_65; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> { k_strata_kernel_segments_erase_1b633f24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_1(mut cp_63: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_64: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> {
return { let __c0 = a0; let __c1 = cp_63; let __c2 = cp_64; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> { k_strata_kernel_segments_erase_1b633f24_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_10(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_11);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_15(mut cp_16: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange {
let mut t_17: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_18: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
t_17 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(a0.clone())) };
t_18 = k_strata_kernel_segments_erase_1b633f24_k3ff8db7b();
return Tstrata_kernel_segments_MembershipChange { f_0: a0.f_0, f_1: cp_16, f_2: t_17, f_3: t_18 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_2(mut cp_60: Tstrata_types_PrincipalId, mut cp_61: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_62: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> {
return { let __c0 = cp_60; let __c1 = cp_61; let __c2 = cp_62; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstd_Tuple2_13c9c744 { k_strata_kernel_segments_erase_1b633f24_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_25(mut cp_26: Tstrata_kernel_segments_Occasion, mut cp_27: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent {
let mut t_28: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_29: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
t_28 = k_strata_kernel_segments_erase_1b633f24_kdeae6f52();
t_29 = k_strata_kernel_segments_erase_1b633f24_k6a867cfc();
t_30 = Big::S(1i64);
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.erase", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_31 = ((__nm_btos(t_30)) as u64);
t_32 = (cp_26.f_1).wrapping_add(t_31);
return Tstrata_types_SegmentMembershipEvent { f_0: a0.f_0, f_1: cp_27, f_2: t_28, f_3: t_29, f_4: a0.f_2, f_5: cp_26.f_2, f_6: t_32 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_3(mut cp_6: Tstrata_types_PrincipalId, mut cp_8: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_33: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
let mut t_7: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut x_9: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>);
let mut x_14: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>);
let mut t_20: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut x_24: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_34: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>);
let mut t_35: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut x_39: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>);
let mut t_43: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut x_47: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_48: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_59: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
t_7 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
x_9 = k_std_array_filter_3cda37ee_u(t_7, cp_8);
t_12 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>) };
x_14 = k_std_array_filter_d2b0d7f3_u(t_12, cp_13);
t_19 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { k_strata_kernel_segments_erase_1b633f24_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>) };
t_20 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_21 = 0u64;
t_22 = (x_9.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(x_9[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
x_24 = t_20;
t_34 = { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { k_strata_kernel_segments_erase_1b633f24_l_25(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>) };
t_35 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_36 = 0u64;
t_37 = (x_9.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
{ let __v = (&*(t_34.clone()))(x_9[__nm_ix(t_36)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_35, __v); }
t_36 = (t_36).wrapping_add(1u64);
}
x_39 = t_35;
t_42 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { k_strata_kernel_segments_erase_1b633f24_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>) };
t_43 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_44 = 0u64;
t_45 = (x_14.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
{ let __v = (&*(t_42.clone()))(x_14[__nm_ix(t_44)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_43, __v); }
t_44 = (t_44).wrapping_add(1u64);
}
x_47 = t_43;
t_48 = k_std_map_empty_07528fba();
t_49 = k_strata_kernel_segments_erase_1b633f24_keca5d2fb();
t_50 = k_strata_kernel_segments_erase_1b633f24_kefa5c144();
t_51 = k_strata_kernel_segments_erase_1b633f24_k982b771a();
t_52 = k_strata_kernel_segments_erase_1b633f24_k480b9931();
t_53 = k_strata_kernel_segments_erase_1b633f24_k480b9931();
t_54 = k_strata_kernel_segments_erase_1b633f24_kb1ecb953();
t_55 = k_strata_kernel_segments_erase_1b633f24_k9fc50e2f();
t_56 = { let mut __t = t_55; let __v = cp_6; __nm_push("strata.kernel.segments.erase", &mut __t, __v); __t };
t_57 = k_strata_kernel_segments_erase_1b633f24_k263f0687();
t_58 = k_strata_kernel_segments_erase_1b633f24_k1fb7682a();
t_59 = Tstrata_kernel_segments_SegmentWrite { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52, f_5: x_24, f_6: x_47, f_7: t_53, f_8: t_54, f_9: t_56, f_10: t_57, f_11: t_58 };
return Tstd_Tuple2_13c9c744 { f_0: t_59, f_1: x_39 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_4(mut cp_5: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_5);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_40(mut cp_41: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange {
return Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(a0.f_0, cp_41)) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> { k_strata_kernel_segments_from_decl_aa20516d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>>) };
}

fn k_strata_kernel_segments_from_decl_aa20516d_kd21e81ea__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_kd21e81ea() -> Arc<String> { __nm_konst(1536610772003657153u64, "k_strata_kernel_segments_from_decl_aa20516d_kd21e81ea", k_strata_kernel_segments_from_decl_aa20516d_kd21e81ea__nm_init) }

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_0(mut cp_28: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> {
return { let __c0 = cp_28; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentDecl| -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> { k_strata_kernel_segments_from_decl_aa20516d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_1(mut cp_26: Tstrata_types_TenantId, mut cp_27: Tstrata_types_SegmentKey, mut a0: Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> {
return { let __c0 = a0; let __c1 = cp_26; let __c2 = cp_27; (Arc::new(move |_a0: Tstd_Option_e67dac91| -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> { k_strata_kernel_segments_from_decl_aa20516d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_2(mut cp_23: Tstrata_types_SegmentDecl, mut cp_24: Tstrata_types_TenantId, mut cp_25: Tstrata_types_SegmentKey, mut a0: Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> {
return { let __c0 = cp_23; let __c1 = a0; let __c2 = cp_24; let __c3 = cp_25; (Arc::new(move |_a0: u8| -> Tstrata_types_Result_c4b92de2 { k_strata_kernel_segments_from_decl_aa20516d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_3(mut cp_4: Tstrata_types_SegmentDecl, mut cp_8: Tstd_Option_e67dac91, mut cp_14: Tstrata_types_TenantId, mut cp_15: Tstrata_types_SegmentKey, mut a0: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut x_12: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut v_18: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
t_5 = cp_4.f_2.f_0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_7 = __f0;
{ let __nm_s = cp_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_9 = k_strata_kernel_segments_from_decl_aa20516d_kd21e81ea();
r_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_9);
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0;
r_11 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_13 = __f0;
t_16 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_14, cp_15);
t_17 = Tstrata_kernel_segments_Definition { f_0: t_16, f_1: cp_4.f_0, f_2: cp_4.f_1, f_3: v_7, f_4: cp_4.f_3, f_5: v_13, f_6: a0 };
r_20 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_17)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_18);
r_20 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_21 = __f0;
r_22 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_segments_holds_capability_2de2fb15_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_0(mut cp_6: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_segments_holds_capability_2de2fb15_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Arc<String>) -> u8 {
let mut t_4: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_4 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a0)) };
t_5 = k_std_set_singleton_448112f6(t_4);
return k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, cp_3, t_5);
}

pub fn k_strata_kernel_segments_locate_b6f1ef24(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_rules_Lookup| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segments_locate_b6f1ef24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>>) };
}

fn k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2() -> Tstrata_types_Result_0fb4ac60 { __nm_konst(10174736779911996110u64, "k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2", k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2__nm_init) }

fn k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6() -> Tstd_Option_f8e46209 { __nm_konst(4025689589303615537u64, "k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6", k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6__nm_init) }

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_0(mut cp_38: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = cp_38; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segments_locate_b6f1ef24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_4: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
let mut v_3: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_5: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_9: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_10: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_21: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut v_26: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_30: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_31: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_32: u8 = 0u8;
let mut r_33: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_37: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_3 = __f0;
t_5 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(cp_4, cp_2.f_2, v_3);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_13 = k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_9 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_7.clone(), cp_2.f_9);
t_10 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a0.f_1)) };
t_11 = k_std_Option_eq_07407058_u(t_8, t_9, t_10);
if (t_11) != 0 {
r_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_7)) };
} else {
r_12 = k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6();
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_13)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_14 = __f0;
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_15;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_16 = a0.f_1.f_0.clone();
t_17 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_16)) };
t_18 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(cp_4, cp_2.f_2, cp_2.f_9.clone(), t_17);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6();
t_21 = t_20;
t_23 = 0u64;
t_24 = (v_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.segments.locate");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = v_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_22)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_26 = __f0.clone();
r_27 = t_21;
}
_ => {
__nm_trap();
}
}
}
t_21 = r_27;
t_23 = (t_23).wrapping_add(1u64);
}
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_34 = k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0;
t_29 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_30 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_28.clone(), cp_2.f_9);
t_31 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a0.f_1)) };
t_32 = k_std_Option_eq_07407058_u(t_29, t_30, t_31);
if (t_32) != 0 {
r_33 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_28)) };
} else {
r_33 = k_strata_kernel_segments_locate_b6f1ef24_k6c73dec6();
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
r_36 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_34)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_35 = __f0;
r_36 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_37 = k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2();
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> { k_strata_kernel_segments_may_read_members_0d65a689_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>>) };
}

fn k_strata_kernel_segments_may_read_members_0d65a689_k3ff016ea__nm_init() -> Arc<String> {
return Arc::new(String::from("the definer may no longer define this segment"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k3ff016ea() -> Arc<String> { __nm_konst(15128856895267528105u64, "k_strata_kernel_segments_may_read_members_0d65a689_k3ff016ea", k_strata_kernel_segments_may_read_members_0d65a689_k3ff016ea__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(10550053728553090575u64, "k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b", k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k422137b0__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k422137b0() -> Tstd_Option_e247e6e2 { __nm_konst(9795923994289661174u64, "k_strata_kernel_segments_may_read_members_0d65a689_k422137b0", k_strata_kernel_segments_may_read_members_0d65a689_k422137b0__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k546734ac__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:reach"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k546734ac() -> Arc<String> { __nm_konst(11268662420791579917u64, "k_strata_kernel_segments_may_read_members_0d65a689_k546734ac", k_strata_kernel_segments_may_read_members_0d65a689_k546734ac__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k5983455f__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:suspended"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k5983455f() -> Arc<String> { __nm_konst(17611072148821489370u64, "k_strata_kernel_segments_may_read_members_0d65a689_k5983455f", k_strata_kernel_segments_may_read_members_0d65a689_k5983455f__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k61a1f69a__nm_init() -> Arc<String> {
return Arc::new(String::from("may not read every record of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k61a1f69a() -> Arc<String> { __nm_konst(15874856118689372580u64, "k_strata_kernel_segments_may_read_members_0d65a689_k61a1f69a", k_strata_kernel_segments_may_read_members_0d65a689_k61a1f69a__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k81adf426__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k81adf426() -> Tstrata_types_ErrorKind { __nm_konst(11508946739354528752u64, "k_strata_kernel_segments_may_read_members_0d65a689_k81adf426", k_strata_kernel_segments_may_read_members_0d65a689_k81adf426__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k83acefff__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k83acefff() -> Tstrata_types_Action { __nm_konst(4433838375268498280u64, "k_strata_kernel_segments_may_read_members_0d65a689_k83acefff", k_strata_kernel_segments_may_read_members_0d65a689_k83acefff__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k962ad6f9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may no longer read what it names (D-5028)"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k962ad6f9() -> Arc<String> { __nm_konst(8526649843910123642u64, "k_strata_kernel_segments_may_read_members_0d65a689_k962ad6f9", k_strata_kernel_segments_may_read_members_0d65a689_k962ad6f9__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k97b24b25__nm_init() -> Arc<String> {
return Arc::new(String::from("segment "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k97b24b25() -> Arc<String> { __nm_konst(17458387560443418900u64, "k_strata_kernel_segments_may_read_members_0d65a689_k97b24b25", k_strata_kernel_segments_may_read_members_0d65a689_k97b24b25__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_k9ecbbc3e__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:read"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k9ecbbc3e() -> Arc<String> { __nm_konst(4523688253399011184u64, "k_strata_kernel_segments_may_read_members_0d65a689_k9ecbbc3e", k_strata_kernel_segments_may_read_members_0d65a689_k9ecbbc3e__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_kb7449148__nm_init() -> Arc<String> {
return Arc::new(String::from("may read the members"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_kb7449148() -> Arc<String> { __nm_konst(6530146073671388093u64, "k_strata_kernel_segments_may_read_members_0d65a689_kb7449148", k_strata_kernel_segments_may_read_members_0d65a689_kb7449148__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_kc4d04f80__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the reader may not read in full"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_kc4d04f80() -> Arc<String> { __nm_konst(16954632106531932401u64, "k_strata_kernel_segments_may_read_members_0d65a689_kc4d04f80", k_strata_kernel_segments_may_read_members_0d65a689_kc4d04f80__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_ke64b87f2__nm_init() -> Arc<String> {
return Arc::new(String::from(" show what its predicate reads of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_ke64b87f2() -> Arc<String> { __nm_konst(888912196793096076u64, "k_strata_kernel_segments_may_read_members_0d65a689_ke64b87f2", k_strata_kernel_segments_may_read_members_0d65a689_ke64b87f2__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_kf5fa433b__nm_init() -> Arc<String> {
return Arc::new(String::from("the members of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_kf5fa433b() -> Arc<String> { __nm_konst(5759918020819501979u64, "k_strata_kernel_segments_may_read_members_0d65a689_kf5fa433b", k_strata_kernel_segments_may_read_members_0d65a689_kf5fa433b__nm_init) }

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_0(mut cp_60: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> {
return { let __c0 = cp_60; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_types_Result_c7820ccb { k_strata_kernel_segments_may_read_members_0d65a689_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_6: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_20: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_23: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_24: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_29: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut r_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_34: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_57: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
t_4 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_5 = k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b();
x_6 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_2.clone(), cp_3.clone(), t_4, t_5);
{ let __nm_s = x_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_segments_suspended_c659b527_u(cp_2.clone(), a0.clone());
if (t_8) != 0 {
t_9 = k_strata_kernel_segments_may_read_members_0d65a689_k81adf426();
t_10 = k_strata_kernel_segments_may_read_members_0d65a689_k97b24b25();
t_11 = __nm_cat(t_10, &*{a0.f_1});
t_12 = k_strata_kernel_segments_may_read_members_0d65a689_k962ad6f9();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_intent_DomainError_new_996df661_u(t_9, t_13);
t_15 = k_strata_kernel_segments_may_read_members_0d65a689_k5983455f();
t_16 = k_strata_kernel_segments_may_read_members_0d65a689_k3ff016ea();
t_17 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_15, t_16);
t_18 = { let mut __t = x_6.f_1; let __v = t_17; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_19 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_14, t_18);
r_57 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_19)) };
} else {
x_20 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_21 = k_std_map_values_3b09f76e(x_20.f_2);
t_22 = k_strata_kernel_segments_may_read_members_0d65a689_k422137b0();
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.segments.may_read_members");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_21[__nm_ix(t_25)].clone();
{ let __nm_s = t_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_28 = k_strata_kernel_segments_may_read_members_0d65a689_k83acefff();
t_29 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_24.f_0.clone())) };
t_30 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2.clone(), cp_3.clone(), t_28, t_29);
t_31 = ((t_30) ^ (1u8));
if (t_31) != 0 {
r_32 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_24.f_0)) };
} else {
r_32 = k_strata_kernel_segments_may_read_members_0d65a689_k422137b0();
}
r_34 = r_32;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_33 = __f0.clone();
r_34 = t_23;
}
_ => {
__nm_trap();
}
}
}
t_23 = r_34;
t_25 = (t_25).wrapping_add(1u64);
}
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_35 = k_strata_kernel_segments_may_read_members_0d65a689_k9ecbbc3e();
t_36 = k_strata_kernel_segments_may_read_members_0d65a689_kb7449148();
t_37 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_35, t_36);
t_38 = { let mut __t = x_6.f_1; let __v = t_37; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_56 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_38)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_39 = __f0;
x_40 = v_39.f_0;
t_41 = k_strata_kernel_segments_may_read_members_0d65a689_k81adf426();
t_42 = k_strata_kernel_segments_may_read_members_0d65a689_kf5fa433b();
t_43 = __nm_cat(t_42, &*{a0.f_1});
t_44 = k_strata_kernel_segments_may_read_members_0d65a689_ke64b87f2();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_45, &*{x_40.clone()});
t_47 = k_strata_kernel_segments_may_read_members_0d65a689_kc4d04f80();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_41, t_48);
t_50 = k_strata_kernel_segments_may_read_members_0d65a689_k546734ac();
t_51 = k_strata_kernel_segments_may_read_members_0d65a689_k61a1f69a();
t_52 = __nm_cat(t_51, &*{x_40});
t_53 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_50, t_52);
t_54 = { let mut __t = x_6.f_1; let __v = t_53; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_55 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_49, t_54);
r_56 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_55)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_58 = __f0;
r_59 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
return r_59;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> { k_strata_kernel_segments_member_visible_1e130fae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>>) };
}

fn k_strata_kernel_segments_member_visible_1e130fae_k00133346__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_k00133346() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(8275187053338955852u64, "k_strata_kernel_segments_member_visible_1e130fae_k00133346", k_strata_kernel_segments_member_visible_1e130fae_k00133346__nm_init) }

fn k_strata_kernel_segments_member_visible_1e130fae_kf5598abd__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_kf5598abd() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(2492885746774842328u64, "k_strata_kernel_segments_member_visible_1e130fae_kf5598abd", k_strata_kernel_segments_member_visible_1e130fae_kf5598abd__nm_init) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_0(mut cp_40: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> {
return { let __c0 = cp_40; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_segments_member_visible_1e130fae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_1(mut cp_38: Tstrata_kernel_rules_Lookup, mut cp_39: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> {
return { let __c0 = cp_38; let __c1 = cp_39; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> { k_strata_kernel_segments_member_visible_1e130fae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_16(mut cp_17: Tstrata_types_TenantSchema, mut cp_19: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = k_std_map_get_72d7be2b_u(t_18, cp_17.f_1, cp_19);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_57f6cd71_u(t_22, v_21.f_2, a0);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_24 = __f0;
{ let __nm_s = v_24.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_25 = __f0;
r_26 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_2(mut cp_35: Tstrata_kernel_rules_Lookup, mut cp_36: Tstrata_types_Principal, mut cp_37: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> {
return { let __c0 = cp_35; let __c1 = cp_36; let __c2 = a0; let __c3 = cp_37; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c4a3b3f7 { k_strata_kernel_segments_member_visible_1e130fae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_3(mut cp_4: Tstrata_kernel_rules_Lookup, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_Record, mut cp_9: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_7: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_11: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut r_32: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_7 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_4.clone(), cp_5, cp_6, a0);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_8 = __f0;
if (v_8) != 0 {
t_10 = cp_4.f_0.f_5.clone();
x_11 = k_strata_kernel_segments_reads_of_21f88d02_u(t_10, cp_9.clone());
t_12 = k_std_set_elements_78e553b6(x_11.f_0);
t_13 = k_strata_kernel_segments_member_visible_1e130fae_kf5598abd();
t_14 = { let mut __t = t_13; let __v = cp_9.f_9; __nm_push("strata.kernel.segments.member_visible", &mut __t, __v); __t };
x_15 = k_std_array_concat_02eb6597_u(t_12, t_14);
t_29 = { let __c0 = cp_4.f_0.f_5; let __c1 = cp_9.f_2; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_member_visible_1e130fae_l_16(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_30 = k_std_array_any_5fb98682_u(t_29, x_15);
t_31 = ((t_30) ^ (1u8));
r_32 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_31)) };
} else {
r_32 = k_strata_kernel_segments_member_visible_1e130fae_k00133346();
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_33 = __f0;
r_34 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_segments_members_page_2520b934(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> { k_strata_kernel_segments_members_page_2520b934_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>>) };
}

fn k_strata_kernel_segments_members_page_2520b934_k103cd4a3__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_k103cd4a3() -> Tstd_Option_1e1b3699 { __nm_konst(825165840981174815u64, "k_strata_kernel_segments_members_page_2520b934_k103cd4a3", k_strata_kernel_segments_members_page_2520b934_k103cd4a3__nm_init) }

fn k_strata_kernel_segments_members_page_2520b934_k10d23ef7__nm_init() -> Tstrata_types_Result_26c40adc {
let mut t_0: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_SegmentMember>::new());
return Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_0)) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_k10d23ef7() -> Tstrata_types_Result_26c40adc { __nm_konst(11175310569803564985u64, "k_strata_kernel_segments_members_page_2520b934_k10d23ef7", k_strata_kernel_segments_members_page_2520b934_k10d23ef7__nm_init) }

fn k_strata_kernel_segments_members_page_2520b934_k75e541cd__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_members_page_2520b934_k75e541cd() -> Arc<String> { __nm_konst(10770685033327623247u64, "k_strata_kernel_segments_members_page_2520b934_k75e541cd", k_strata_kernel_segments_members_page_2520b934_k75e541cd__nm_init) }

fn k_strata_kernel_segments_members_page_2520b934_k8cc16da8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_k8cc16da8() -> Tstrata_types_ErrorKind { __nm_konst(8035982301518796555u64, "k_strata_kernel_segments_members_page_2520b934_k8cc16da8", k_strata_kernel_segments_members_page_2520b934_k8cc16da8__nm_init) }

fn k_strata_kernel_segments_members_page_2520b934_kd977b075__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_kd977b075() -> Tstrata_kernel_segments_Locate { __nm_konst(5504234619659551559u64, "k_strata_kernel_segments_members_page_2520b934_kd977b075", k_strata_kernel_segments_members_page_2520b934_kd977b075__nm_init) }

pub fn k_strata_kernel_segments_members_page_2520b934_l_0(mut cp_72: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> {
return { let __c0 = cp_72; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> { k_strata_kernel_segments_members_page_2520b934_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_1(mut cp_70: Tstrata_types_State, mut cp_71: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> {
return { let __c0 = cp_70; let __c1 = a0; let __c2 = cp_71; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> { k_strata_kernel_segments_members_page_2520b934_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_2(mut cp_67: Tstrata_types_State, mut cp_68: Tstrata_kernel_segments_Segment, mut cp_69: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> {
return { let __c0 = cp_67; let __c1 = cp_68; let __c2 = cp_69; let __c3 = a0; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> { k_strata_kernel_segments_members_page_2520b934_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_3(mut cp_63: Tstrata_types_State, mut cp_64: Tstrata_kernel_segments_Segment, mut cp_65: Tstrata_types_Principal, mut cp_66: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> {
return { let __c0 = cp_63; let __c1 = cp_64; let __c2 = cp_65; let __c3 = a0; let __c4 = cp_66; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_693af206 { k_strata_kernel_segments_members_page_2520b934_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_11: Tstrata_types_Principal, mut cp_14: Big, mut cp_18: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut x_17: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_25: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_26: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut v_30: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_31: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_32: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_33: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_37: u8 = 0u8;
let mut t_38: Tstrata_types_SegmentMember = Tstrata_types_SegmentMember::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut r_40: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut r_43: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut x_48: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_49: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_56: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_57: Tstd_Tuple2_99b49fcc = Tstd_Tuple2_99b49fcc::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut r_62: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = k_strata_kernel_segments_members_page_2520b934_k8cc16da8();
t_8 = k_strata_kernel_segments_members_page_2520b934_k75e541cd();
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, t_8);
r_62 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0;
t_12 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_10.clone(), cp_11.clone(), cp_6.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_13 = __f0;
t_15 = Big::S(1i64);
x_16 = k_std_int_max_e3d80f03_u(cp_14, t_15);
x_17 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: cp_5.f_2 };
t_19 = __nm_bofu((((cp_18.len() as u64)) as u128));
x_20 = k_std_int_min_dc475d91_u(x_16.clone(), t_19);
t_21 = Big::S(0i64);
t_22 = __nm_bofu((((cp_18.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_20.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_20.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_23 = __nm_arr_slice("strata.kernel.segments.members_page", cp_18.clone(), ((__nm_btos(t_21)) as u64), ((__nm_btos(x_20)) as u64));
t_24 = k_strata_kernel_segments_members_page_2520b934_k10d23ef7();
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.members_page");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_23[__nm_ix(t_27)].clone();
{ let __nm_s = t_25.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_30 = __f0.clone();
t_31 = k_strata_kernel_segments_members_page_2520b934_kd977b075();
x_32 = Tstrata_kernel_segments_Target { f_0: cp_6.f_0.clone(), f_1: t_26.f_1.clone(), f_2: t_31 };
t_33 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_6.clone(), x_17.clone(), x_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_34 = __f0;
{ let __nm_s = v_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_43 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_30)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_segments_member_visible_1e130fae_u(x_17.clone(), cp_11.clone(), cp_6.clone(), v_35, a0.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_37 = __f0;
if (v_37) != 0 {
t_38 = Tstrata_types_SegmentMember { f_0: t_26.f_1, f_1: t_26.f_3, f_2: t_26.f_2 };
t_39 = { let mut __t = v_30; let __v = t_38; __nm_push("strata.kernel.segments.members_page", &mut __t, __v); __t };
r_40 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_39)) };
} else {
r_40 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_30)) };
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_41 = __f0;
r_42 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_44 = __f0;
r_45 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_46 = __f0.clone();
r_47 = t_25;
}
_ => {
__nm_trap();
}
}
}
t_25 = r_47;
t_27 = (t_27).wrapping_add(1u64);
}
x_48 = t_25;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_49 = __f0;
t_50 = __nm_bofu((((cp_18.len() as u64)) as u128));
t_51 = __nm_blt(x_16.clone(), t_50);
if (t_51) != 0 {
t_52 = Big::S(1i64);
t_53 = __nm_bsub(x_16, t_52);
t_54 = __nm_bofu((((cp_18.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_53.clone())))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_55 = {cp_18}[__nm_ix(((__nm_btos(t_53)) as u64))].clone();
r_56 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_55.f_1)) };
} else {
r_56 = k_strata_kernel_segments_members_page_2520b934_k103cd4a3();
}
t_57 = Tstd_Tuple2_99b49fcc { f_0: v_49, f_1: r_56 };
r_59 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C0(t_57)) };
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_58 = __f0;
r_59 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_60 = __f0;
r_61 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
return r_62;
}

pub fn k_strata_kernel_segments_my_segments_b2816875(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> { k_strata_kernel_segments_my_segments_b2816875_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>>) };
}

fn k_strata_kernel_segments_my_segments_b2816875_k4fff31e0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is held by signed-in persons"));
}

pub fn k_strata_kernel_segments_my_segments_b2816875_k4fff31e0() -> Arc<String> { __nm_konst(9995121388835445106u64, "k_strata_kernel_segments_my_segments_b2816875_k4fff31e0", k_strata_kernel_segments_my_segments_b2816875_k4fff31e0__nm_init) }

fn k_strata_kernel_segments_my_segments_b2816875_kb3c772b2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_kb3c772b2() -> Tstrata_types_ErrorKind { __nm_konst(18308579854572964370u64, "k_strata_kernel_segments_my_segments_b2816875_kb3c772b2", k_strata_kernel_segments_my_segments_b2816875_kb3c772b2__nm_init) }

fn k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd__nm_init() -> Arc<Vec<Tstrata_types_SegmentSummary>> {
return Arc::new(Vec::<Tstrata_types_SegmentSummary>::new());
}

pub fn k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd() -> Arc<Vec<Tstrata_types_SegmentSummary>> { __nm_konst(14526310115221051629u64, "k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd", k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd__nm_init) }

pub fn k_strata_kernel_segments_my_segments_b2816875_l_0(mut cp_39: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> {
return { let __c0 = a0; let __c1 = cp_39; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Tstrata_types_Result_62aa3ec1 { k_strata_kernel_segments_my_segments_b2816875_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_1(mut cp_2: Tstrata_types_Principal, mut cp_28: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_20: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_27: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_29: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut x_35: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_36: Tstrata_types_SegmentSummary = Tstrata_types_SegmentSummary::__nm_zero();
let mut r_37: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut r_38: Tstrata_types_Result_62aa3ec1 = Tstrata_types_Result_62aa3ec1::__nm_zero();
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
t_3 = k_strata_kernel_segments_my_segments_b2816875_kb3c772b2();
t_4 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_5 = k_strata_kernel_segments_my_segments_b2816875_k4fff31e0();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_6);
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_8 = k_strata_kernel_segments_my_segments_b2816875_kb3c772b2();
t_9 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_10 = k_strata_kernel_segments_my_segments_b2816875_k4fff31e0();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, t_11);
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_12)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0;
t_16 = { let __c0 = v_13; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_17 = k_std_array_filter_3cda37ee_u(t_16, a0);
t_18 = k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.my_segments");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
t_27 = { let __c0 = t_20.f_0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_29 = k_std_array_filter_2844d08f_u(t_27, cp_28.clone());
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((x_29.len() as u64)) as u128));
t_32 = __nm_blt(t_30, t_31);
if (t_32) != 0 {
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((x_29.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.segments.my_segments", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_35 = {x_29}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_36 = Tstrata_types_SegmentSummary { f_0: x_35.f_0, f_1: x_35.f_1, f_2: t_20.f_3 };
r_37 = { let mut __t = t_19; let __v = t_36; __nm_push("strata.kernel.segments.my_segments", &mut __t, __v); __t };
} else {
r_37 = t_19;
}
t_19 = r_37;
t_21 = (t_21).wrapping_add(1u64);
}
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C0(t_19)) };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_14(mut cp_15: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_15);
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_24(mut cp_25: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_26: u8 = 0u8;
t_26 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_25);
return ((t_26) & (a0.f_10));
}

pub fn k_strata_kernel_segments_needs_for_3c15394f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_needs_for_3c15394f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0() -> Tstd_Option_156801cc { __nm_konst(5483057135361105230u64, "k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0", k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0__nm_init) }

fn k_strata_kernel_segments_needs_for_3c15394f_kb16e7134__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_kb16e7134() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(8718255379532536633u64, "k_strata_kernel_segments_needs_for_3c15394f_kb16e7134", k_strata_kernel_segments_needs_for_3c15394f_kb16e7134__nm_init) }

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_0(mut cp_95: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_95; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_needs_for_3c15394f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1(mut cp_2: Tstrata_types_State, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_12: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_13: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_20: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_21: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut v_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_24: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_29: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_30: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_32: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut x_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_37: u8 = 0u8;
let mut v_38: i64 = 0i64;
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: i64 = 0i64;
let mut v_41: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_48: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_49: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_51: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_52: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_55: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_56: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_59: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_62: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_63: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_64: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_65: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_66: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_67: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut x_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_72: u8 = 0u8;
let mut v_73: i64 = 0i64;
let mut v_74: Arc<String> = Arc::new(String::new());
let mut v_75: i64 = 0i64;
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_78: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_84: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_85: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_86: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_87: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_90: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_91: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_92: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_93: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_94: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_94 = k_strata_kernel_segments_needs_for_3c15394f_kb16e7134();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0;
x_4 = Tstrata_kernel_rules_Lookup { f_0: v_3.clone(), f_1: cp_2.f_2.clone() };
t_5 = k_std_set_empty_e303dcfe();
t_6 = t_5;
t_8 = 0u64;
t_9 = (a0.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = a0[__nm_ix(t_8)].clone();
t_12 = k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0();
t_13 = t_12;
t_15 = 0u64;
t_16 = (cp_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = cp_11[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_18 = k_strata_types_SegmentId_eq_70eafeff_u(t_14.f_0.clone(), t_7.f_0.clone());
if (t_18) != 0 {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_14)) };
} else {
r_19 = k_strata_kernel_segments_needs_for_3c15394f_k21a8acb0();
}
r_21 = r_19;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_20 = __f0.clone();
r_21 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_21;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_93 = t_6;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_22 = __f0;
{ let __nm_s = t_7.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_23 = __f0.clone();
x_24 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_22.f_2.clone(), v_23)) };
t_25 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), x_24.clone());
if (t_25) != 0 {
t_26 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_4.clone(), t_7);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_52 = t_6;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0;
x_29 = k_strata_kernel_segments_reads_of_21f88d02_u(v_3.f_5.clone(), v_22);
t_30 = k_std_map_entries_72674ccf(x_29.f_2);
t_31 = t_6;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
x_36 = k_strata_kernel_state_Record_get_4ef205d7_u(v_28.clone(), t_32.f_0);
{ let __nm_s = x_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_51 = t_31;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_37 = __f0;
r_51 = t_31;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_38 = __f0;
r_51 = t_31;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_39 = __f0;
r_51 = t_31;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_40 = __f0;
r_51 = t_31;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_41 = __f0;
t_42 = t_32.f_1.f_0.clone();
t_43 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_42, v_41.clone())) };
t_44 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), t_43);
t_45 = ((t_44) ^ (1u8));
if (t_45) != 0 {
t_46 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_47 = t_32.f_1.f_0;
t_48 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_47, v_41)) };
r_49 = k_std_set_insert_cc1161f9_u(t_46, t_31, t_48);
} else {
r_49 = t_31;
}
r_51 = r_49;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_50 = __f0;
r_51 = t_31;
}
_ => {
__nm_trap();
}
}
}
t_31 = r_51;
t_33 = (t_33).wrapping_add(1u64);
}
r_52 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_53 = __f0;
r_54 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
} else {
t_55 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_56 = k_std_set_insert_cc1161f9_u(t_55, t_6, x_24);
}
r_92 = r_56;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_57 = t_7.f_1.f_0.clone();
t_58 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_57)) };
x_59 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(v_22.f_2.clone(), v_22.f_9.clone(), t_58)) };
t_60 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), x_59.clone());
if (t_60) != 0 {
t_61 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_4.clone(), t_7);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_62 = __f0;
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = t_6;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_63 = __f0;
x_64 = k_strata_kernel_segments_reads_of_21f88d02_u(v_3.f_5.clone(), v_22);
t_65 = k_std_map_entries_72674ccf(x_64.f_2);
t_66 = t_6;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
x_71 = k_strata_kernel_state_Record_get_4ef205d7_u(v_63.clone(), t_67.f_0);
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_86 = t_66;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_72 = __f0;
r_86 = t_66;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_73 = __f0;
r_86 = t_66;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_74 = __f0;
r_86 = t_66;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_75 = __f0;
r_86 = t_66;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0;
t_77 = t_67.f_1.f_0.clone();
t_78 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_77, v_76.clone())) };
t_79 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), t_78);
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_82 = t_67.f_1.f_0;
t_83 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_82, v_76)) };
r_84 = k_std_set_insert_cc1161f9_u(t_81, t_66, t_83);
} else {
r_84 = t_66;
}
r_86 = r_84;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_85 = __f0;
r_86 = t_66;
}
_ => {
__nm_trap();
}
}
}
t_66 = r_86;
t_68 = (t_68).wrapping_add(1u64);
}
r_87 = t_66;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_87;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_88 = __f0;
r_89 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_89;
} else {
t_90 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_91 = k_std_set_insert_cc1161f9_u(t_90, t_6, x_59);
}
r_92 = r_91;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_92 = t_6;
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
t_6 = r_93;
t_8 = (t_8).wrapping_add(1u64);
}
r_94 = k_std_set_elements_51b64cf8(t_6);
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

pub fn k_strata_kernel_segments_overlay_e74f38f0(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>| -> Tstrata_types_State { k_strata_kernel_segments_overlay_e74f38f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State>) };
}

fn k_strata_kernel_segments_overlay_e74f38f0_kaf299b28__nm_init() -> Tstrata_types_Coverage {
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_kaf299b28() -> Tstrata_types_Coverage { __nm_konst(7904793561390875676u64, "k_strata_kernel_segments_overlay_e74f38f0_kaf299b28", k_strata_kernel_segments_overlay_e74f38f0_kaf299b28__nm_init) }

pub fn k_strata_kernel_segments_overlay_e74f38f0_l_0(mut cp_1: Tstrata_types_State, mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
let mut v_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_7: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_8: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_20: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_21: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_26: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_27: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_28: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut v_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_34: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_37: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_38: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_39: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut x_40: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_45: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_46: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_47: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_48: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_49: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_50: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut r_51: Tstrata_types_State = Tstrata_types_State::__nm_zero();
{ let __nm_s = cp_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_51 = cp_1;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = cp_1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_4 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_3 = __f0.clone();
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = Tstd_Tuple2_dcc56c7f { f_0: v_2, f_1: x_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.overlay");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
{ let __nm_s = t_8.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_28 = Tstd_Tuple2_dcc56c7f { f_0: t_7.f_0, f_1: t_7.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_12 = __f0;
x_13 = v_12.f_1;
x_14 = v_12.f_0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_16 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_13.clone(), x_14.clone())) };
x_17 = k_std_set_insert_cc1161f9_u(t_15, t_7.f_1, t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = t_7.f_0.f_7.clone();
t_20 = k_std_map_get_c0f25c9a_u(t_18, t_19, x_13.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_26 = t_7.f_0.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = t_7.f_0.f_7.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_25 = k_std_map_remove_de2b604d_u(t_24, v_21, x_14);
r_26 = k_std_map_insert_f262bfb6_u(t_22, t_23, x_13, t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = Tstrata_types_TenantState { f_7: r_26, ..t_7.f_0 };
r_28 = Tstd_Tuple2_dcc56c7f { f_0: x_27, f_1: x_17 };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_28;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_29 = __f0;
x_30 = v_29.f_1.clone();
x_31 = v_29.f_0.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_30.clone(), x_31.clone())) };
x_34 = k_std_set_insert_cc1161f9_u(t_32, t_7.f_1, t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = t_7.f_0.f_7.clone();
t_37 = k_std_map_get_c0f25c9a_u(t_35, t_36, x_30.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_39 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_38 = __f0;
r_39 = v_38;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = t_7.f_0.f_7.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_44 = k_std_map_insert_7a9d6b06_u(t_43, x_40, x_31, v_29);
t_45 = k_std_map_insert_f262bfb6_u(t_41, t_42, x_30, t_44);
x_46 = Tstrata_types_TenantState { f_7: t_45, ..t_7.f_0 };
r_47 = Tstd_Tuple2_dcc56c7f { f_0: x_46, f_1: x_34 };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_47;
t_9 = (t_9).wrapping_add(1u64);
}
t_48 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_7.f_0)) };
{ let __nm_s = cp_1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Coverage::C0 => {
r_50 = k_strata_kernel_segments_overlay_e74f38f0_kaf299b28();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_49 = __f0;
r_50 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_7.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = Tstrata_types_State { f_0: cp_1.f_0, f_1: t_48, f_2: r_50 };
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

fn k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb__nm_init() -> Tstd_Tuple2_8a3fb8e3 {
let mut t_0: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = k_std_set_empty_1d526e9c();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_8a3fb8e3 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb() -> Tstd_Tuple2_8a3fb8e3 { __nm_konst(13628799196301769140u64, "k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb", k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d__nm_init() -> Tstd_Tuple2_a9e8399a {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_a9e8399a { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d() -> Tstd_Tuple2_a9e8399a { __nm_konst(11375929697133527034u64, "k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d", k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_kc4c271ff__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_kc4c271ff() -> Tstrata_kernel_segments_Locate { __nm_konst(17817062674942588939u64, "k_strata_kernel_segments_plan_change_7c6bc03f_kc4c271ff", k_strata_kernel_segments_plan_change_7c6bc03f_kc4c271ff__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_kddf8e56c__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_kddf8e56c() -> Tstd_Option_e247e6e2 { __nm_konst(1850563283092042099u64, "k_strata_kernel_segments_plan_change_7c6bc03f_kddf8e56c", k_strata_kernel_segments_plan_change_7c6bc03f_kddf8e56c__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96() -> Tstrata_kernel_segments_Locate { __nm_konst(386735072598054961u64, "k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96", k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(6298421896343725179u64, "k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10", k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10__nm_init) }

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_218: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_218; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_3: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_10: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_2: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_5: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut x_11: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_12: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_13: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_14: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut v_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_19: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_21: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_22: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut v_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_26: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_39: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut v_43: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_44: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_47: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_48: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_49: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_50: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_51: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_52: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_53: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_54: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_57: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_58: u8 = 0u8;
let mut r_59: u8 = 0u8;
let mut x_60: u8 = 0u8;
let mut t_61: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_62: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_63: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_64: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_65: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_66: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_68: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_72: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_73: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_74: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_75: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_76: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_77: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_79: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_80: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_81: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_82: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_83: u8 = 0u8;
let mut r_84: u8 = 0u8;
let mut x_85: u8 = 0u8;
let mut t_86: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_89: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_90: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_91: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_92: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_93: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_94: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_95: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_96: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_98: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_99: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_100: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_101: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_102: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_103: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_104: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_105: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_106: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_107: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_108: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_109: u8 = 0u8;
let mut r_110: u8 = 0u8;
let mut x_111: u8 = 0u8;
let mut t_112: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_113: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_114: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_115: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_116: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_117: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_118: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_120: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut t_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_129: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_131: u8 = 0u8;
let mut t_132: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_133: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_134: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_135: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_136: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_137: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut v_138: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_139: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_140: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_141: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_143: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_148: u8 = 0u8;
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_153: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_154: u8 = 0u8;
let mut t_155: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_156: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_157: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_158: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_159: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_160: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_161: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_162: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_163: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_166: u64 = 0u64;
let mut t_167: u64 = 0u64;
let mut v_169: Arc<String> = Arc::new(String::new());
let mut v_170: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_171: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_172: u64 = 0u64;
let mut v_173: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_174: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_175: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_176: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_177: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_178: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_179: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_180: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_181: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_182: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_183: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_184: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_185: Arc<String> = Arc::new(String::new());
let mut v_186: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_187: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_188: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_189: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_190: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_191: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_192: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_193: u64 = 0u64;
let mut v_194: Arc<String> = Arc::new(String::new());
let mut r_195: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_198: u64 = 0u64;
let mut t_199: u64 = 0u64;
let mut t_203: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_205: u8 = 0u8;
let mut t_206: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_207: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_208: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_209: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_210: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_211: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_212: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_213: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_214: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_215: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_216: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_segments_changes_14599c0f(a0.clone());
t_4 = k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d();
t_5 = t_4;
t_7 = 0u64;
t_8 = (cp_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = cp_3[__nm_ix(t_7)].clone();
x_11 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_10.clone(), t_6.clone());
t_12 = k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb();
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_2.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_2[__nm_ix(t_15)].clone();
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_19 = k_strata_kernel_segments_plan_change_7c6bc03f_kddf8e56c();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_18.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_20.f_1)) };
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_161 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_6.f_2.clone());
if (t_24) != 0 {
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_42 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_25 = __f0.clone();
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_26 = __f0.clone();
x_27 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_25, v_26);
t_38 = { let __c0 = t_6.f_9.clone(); let __c1 = x_11.f_0.clone(); let __c2 = x_11.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_28(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_39 = k_std_set_elements_78e553b6(x_27);
t_40 = k_std_array_any_5fb98682_u(t_38, t_39);
r_41 = ((x_11.f_1.clone()) | (t_40));
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
if (r_42) != 0 {
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_43.clone(), t_6.f_9.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_49 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_47 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_43.f_0)) };
t_48 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_45, f_2: t_47 };
r_49 = k_std_set_insert_4f68949e_u(t_46, t_13.f_0, t_48);
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_66 = x_51;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_52 = __f0;
t_53 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_52, t_6.f_9.clone());
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_65 = x_51;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_54 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_55, t_6.f_9.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_58 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_57 = __f0;
r_58 = k_strata_types_PrincipalId_eq_f32e258b_u(v_57, v_54.clone());
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
if (x_60) != 0 {
r_64 = x_51;
} else {
t_61 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96();
t_63 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_54, f_2: t_62 };
r_64 = k_std_set_insert_4f68949e_u(t_61, x_51, t_63);
}
r_65 = r_64;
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
r_136 = Tstd_Tuple2_8a3fb8e3 { f_0: r_66, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_67 = __f0.clone();
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_75 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_68 = __f0.clone();
t_69 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_68.clone(), t_6.f_9.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_74 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_70 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_72 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_68.f_0)) };
t_73 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_70, f_2: t_72 };
r_74 = k_std_set_insert_4f68949e_u(t_71, t_13.f_0, t_73);
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = x_76;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_77, t_6.f_9.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_90 = x_76;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_79 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_80 = __f0;
t_81 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_80, t_6.f_9.clone());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_82 = __f0;
r_83 = k_strata_types_PrincipalId_eq_f32e258b_u(v_82, v_79.clone());
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
if (x_85) != 0 {
r_89 = x_76;
} else {
t_86 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96();
t_88 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_79, f_2: t_87 };
r_89 = k_std_set_insert_4f68949e_u(t_86, x_76, t_88);
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
r_135 = Tstd_Tuple2_8a3fb8e3 { f_0: r_91, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_92 = __f0.clone();
x_93 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_67, v_92.clone());
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_101 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_94.clone(), t_6.f_9.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_100 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_96 = __f0;
t_97 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_98 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_94.f_0)) };
t_99 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_96, f_2: t_98 };
r_100 = k_std_set_insert_4f68949e_u(t_97, t_13.f_0, t_99);
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_117 = x_102;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_103 = __f0;
t_104 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_103, t_6.f_9.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_116 = x_102;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_105 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_110 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_106, t_6.f_9.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_108 = __f0;
r_109 = k_strata_types_PrincipalId_eq_f32e258b_u(v_108, v_105.clone());
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
if (x_111) != 0 {
r_115 = x_102;
} else {
t_112 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_segments_plan_change_7c6bc03f_ked969a96();
t_114 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_105, f_2: t_113 };
r_115 = k_std_set_insert_4f68949e_u(t_112, x_102, t_114);
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
t_118 = k_std_map_entries_72674ccf(x_11.f_2.clone());
t_119 = t_13.f_1;
t_121 = 0u64;
t_122 = (t_118.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_118[__nm_ix(t_121)].clone();
t_124 = t_120.f_1.f_0.clone();
t_125 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_124, v_23.clone());
if (t_125) != 0 {
t_129 = { let __c0 = t_120.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_126(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_130 = k_std_set_elements_78e553b6(x_93.clone());
t_131 = k_std_array_any_5fb98682_u(t_129, t_130);
if (t_131) != 0 {
t_132 = Tstrata_kernel_segments_Referencing { f_0: t_6.f_0.clone(), f_1: t_6.f_2.clone(), f_2: t_120.f_0, f_3: v_92.f_0.clone() };
r_133 = { let mut __t = t_119; let __v = t_132; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_133 = t_119;
}
r_134 = r_133;
} else {
r_134 = t_119;
}
t_119 = r_134;
t_121 = (t_121).wrapping_add(1u64);
}
r_135 = Tstd_Tuple2_8a3fb8e3 { f_0: r_117, f_1: t_119 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
} else {
r_137 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
r_160 = r_137;
} else {
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_159 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_138 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_158 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_139 = __f0;
x_140 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_138, v_139.clone());
t_141 = k_std_map_entries_72674ccf(x_11.f_2.clone());
t_142 = t_13.f_1;
t_144 = 0u64;
t_145 = (t_141.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_141[__nm_ix(t_144)].clone();
t_147 = t_143.f_1.f_0.clone();
t_148 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, v_23.clone());
if (t_148) != 0 {
t_152 = { let __c0 = t_143.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_149(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_153 = k_std_set_elements_78e553b6(x_140.clone());
t_154 = k_std_array_any_5fb98682_u(t_152, t_153);
if (t_154) != 0 {
t_155 = Tstrata_kernel_segments_Referencing { f_0: t_6.f_0.clone(), f_1: t_6.f_2.clone(), f_2: t_143.f_0, f_3: v_139.f_0.clone() };
r_156 = { let mut __t = t_142; let __v = t_155; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_156 = t_142;
}
r_157 = r_156;
} else {
r_157 = t_142;
}
t_142 = r_157;
t_144 = (t_144).wrapping_add(1u64);
}
r_158 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_142 };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_161;
t_15 = (t_15).wrapping_add(1u64);
}
x_162 = t_13;
if (x_11.f_4) != 0 {
t_163 = k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10();
t_164 = t_163;
t_166 = 0u64;
t_167 = (a0.len() as u64);
'l_L_168: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = a0[__nm_ix(t_166)].clone();
{ let __nm_s = t_165.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_169 = __f0;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_170 = __f0;
v_171 = __f1;
v_172 = __f2;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_173 = __f0;
v_174 = __f1;
r_195 = { let mut __t = t_164; let __v = v_173; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_175 = __f0;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_179 = __f0;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_180 = __f0;
v_181 = __f1;
v_182 = __f2;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_183 = __f0;
v_184 = __f1;
v_185 = __f2;
r_195 = t_164;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_186 = __f0;
v_187 = __f1;
v_188 = __f2;
v_189 = __f3;
v_190 = __f4;
v_191 = __f5;
v_192 = __f6;
v_193 = __f7;
v_194 = __f8;
r_195 = t_164;
}
_ => {
__nm_trap();
}
}
}
t_164 = r_195;
t_166 = (t_166).wrapping_add(1u64);
}
t_196 = x_162.f_0;
t_198 = 0u64;
t_199 = (t_164.len() as u64);
'l_L_200: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_198) >= (t_199)) as u8)) != 0 {
break 'l_L_200;
} else {
}
t_197 = t_164[__nm_ix(t_198)].clone();
t_203 = { let __c0 = t_197.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_201(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_204 = k_std_set_elements_c3cea6e8(t_196.clone());
t_205 = k_std_array_any_4deb9a73_u(t_203, t_204);
if (t_205) != 0 {
r_209 = t_196;
} else {
t_206 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_207 = k_strata_kernel_segments_plan_change_7c6bc03f_kc4c271ff();
t_208 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: t_197, f_2: t_207 };
r_209 = k_std_set_insert_4f68949e_u(t_206, t_196, t_208);
}
t_196 = r_209;
t_198 = (t_198).wrapping_add(1u64);
}
r_210 = t_196;
} else {
r_210 = x_162.f_0;
}
x_211 = r_210;
x_212 = k_std_set_elements_c3cea6e8(x_211);
t_213 = k_std_array_concat_85ba4464_u(t_5.f_0, x_212);
t_214 = k_std_array_concat_5dae7524_u(t_5.f_1, x_162.f_1);
t_5 = Tstd_Tuple2_a9e8399a { f_0: t_213, f_1: t_214 };
t_7 = (t_7).wrapping_add(1u64);
}
t_215 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_216 = k_std_set_of_array_dfdbf636_u(t_215, t_5.f_1);
t_217 = k_std_set_elements_605ceef8(t_216);
return Tstrata_kernel_segments_ChangePlan { f_0: t_5.f_0, f_1: t_217 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_126(mut cp_128: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_127: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_127 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_127, cp_128, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_149(mut cp_151: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_150: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_150 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_150, cp_151, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_201(mut cp_202: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_202);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_28(mut cp_29: Tstrata_types_FieldId, mut cp_32: Tstd_Set_9f8c6afd, mut cp_35: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_30: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
t_30 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_29);
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = k_std_set_has_f402d93c_u(t_31, cp_32, a0.clone());
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = k_std_map_has_8cbd1594_u(t_34, cp_35, a0);
t_37 = ((t_33) | (t_36));
return ((t_30) | (t_37));
}

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

fn k_strata_kernel_segments_preview_d431df6f_k128490be__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_k128490be() -> Tstrata_types_ErrorKind { __nm_konst(13875292988622922023u64, "k_strata_kernel_segments_preview_d431df6f_k128490be", k_strata_kernel_segments_preview_d431df6f_k128490be__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_k2ffe48b3__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_preview_d431df6f_k2ffe48b3() -> Arc<String> { __nm_konst(6054199335629395436u64, "k_strata_kernel_segments_preview_d431df6f_k2ffe48b3", k_strata_kernel_segments_preview_d431df6f_k2ffe48b3__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_k59041d2a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_k59041d2a() -> Tstrata_types_ErrorKind { __nm_konst(7143550207337048158u64, "k_strata_kernel_segments_preview_d431df6f_k59041d2a", k_strata_kernel_segments_preview_d431df6f_k59041d2a__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_k661ed4a9__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_k661ed4a9() -> Tstd_Option_9c2dd50d { __nm_konst(13330242537821517674u64, "k_strata_kernel_segments_preview_d431df6f_k661ed4a9", k_strata_kernel_segments_preview_d431df6f_k661ed4a9__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_k95a190eb__nm_init() -> Tstrata_types_Result_957c1b66 {
let mut t_0: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
t_0 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
return Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_0)) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_k95a190eb() -> Tstrata_types_Result_957c1b66 { __nm_konst(14938119532654766655u64, "k_strata_kernel_segments_preview_d431df6f_k95a190eb", k_strata_kernel_segments_preview_d431df6f_k95a190eb__nm_init) }

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_82: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_82; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_80: Tstrata_types_State, mut cp_81: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = a0; let __c1 = cp_80; let __c2 = cp_81; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_77: Tstrata_kernel_segments_Segment, mut cp_78: Tstrata_types_State, mut cp_79: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_77; let __c1 = cp_78; let __c2 = a0; let __c3 = cp_79; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_73: Tstrata_kernel_segments_Segment, mut cp_74: Tstrata_types_State, mut cp_75: Arc<Vec<Tstrata_types_Record>>, mut cp_76: Tstrata_types_Principal, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_73; let __c1 = cp_74; let __c2 = a0; let __c3 = cp_75; let __c4 = cp_76; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_State, mut cp_12: u32, mut cp_20: Arc<Vec<Tstrata_types_Record>>, mut cp_35: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_11: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u32 = 0u32;
let mut t_15: u8 = 0u8;
let mut r_16: u32 = 0u32;
let mut r_17: u32 = 0u32;
let mut x_18: u32 = 0u32;
let mut x_19: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut r_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut x_27: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_29: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_30: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut v_34: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_36: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_37: u8 = 0u8;
let mut t_38: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_39: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_40: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_41: u32 = 0u32;
let mut t_42: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_43: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_44: u32 = 0u32;
let mut t_45: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_46: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_47: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_49: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_52: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_53: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_54: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_55: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_56: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_60: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_61: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_62: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_68: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_69: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_72: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
{ let __nm_s = cp_6.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = k_strata_kernel_segments_preview_d431df6f_k128490be();
t_8 = k_strata_kernel_segments_preview_d431df6f_k2ffe48b3();
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, t_8);
r_72 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
x_11 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: cp_6.f_2.clone() };
t_13 = (((cp_12) < (1u32)) as u8);
if (t_13) != 0 {
r_17 = 1u32;
} else {
t_14 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_15 = (((t_14) < (cp_12)) as u8);
if (t_15) != 0 {
r_16 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_16 = cp_12;
}
r_17 = r_16;
}
x_18 = r_17;
x_19 = __nm_bofu(((x_18) as u128));
x_21 = __nm_bofu((((cp_20.len() as u64)) as u128));
t_22 = __nm_blt(x_19.clone(), x_21.clone());
if (t_22) != 0 {
r_23 = x_19.clone();
} else {
r_23 = x_21.clone();
}
x_24 = r_23;
t_25 = Big::S(0i64);
t_26 = __nm_bofu((((cp_20.len() as u64)) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(x_24.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), t_25.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), t_25.clone()), x_24.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_27 = __nm_arr_slice("strata.kernel.segments.preview", cp_20.clone(), ((__nm_btos(t_25)) as u64), ((__nm_btos(x_24)) as u64));
t_28 = k_strata_kernel_segments_preview_d431df6f_k95a190eb();
t_29 = t_28;
t_31 = 0u64;
t_32 = (x_27.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = x_27[__nm_ix(t_31)].clone();
{ let __nm_s = t_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_34 = __f0.clone();
t_36 = k_strata_kernel_read_visible_in_a16c2a52_u(x_11.clone(), cp_35.clone(), t_30.clone(), a0.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_37 = __f0;
if (v_37) != 0 {
t_38 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_30.clone(), cp_5.f_9.clone());
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
t_39 = Tstd_Tuple2_135984bc { f_0: v_34.f_0, f_1: v_34.f_1 };
r_54 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_39)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_40 = __f0;
x_41 = (v_34.f_1).wrapping_add(1u32);
t_42 = k_strata_kernel_segments_evaluate_4531040b_u(cp_5.clone(), cp_6.clone(), t_30, v_40, a0.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_43 = __f0;
if (v_43.f_0) != 0 {
t_44 = (v_34.f_0).wrapping_add(1u32);
t_45 = Tstd_Tuple2_135984bc { f_0: t_44, f_1: x_41 };
r_47 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_45)) };
} else {
t_46 = Tstd_Tuple2_135984bc { f_0: v_34.f_0, f_1: x_41 };
r_47 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_46)) };
}
r_53 = r_47;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_segments_preview_d431df6f_k59041d2a();
t_50 = k_strata_types_ErrorKind_eq_2f326402_u(v_48.f_0.clone(), t_49);
if (t_50) != 0 {
t_51 = Tstd_Tuple2_135984bc { f_0: v_34.f_0, f_1: x_41 };
r_52 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_51)) };
} else {
r_52 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_48)) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
} else {
t_55 = Tstd_Tuple2_135984bc { f_0: v_34.f_0, f_1: v_34.f_1 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_55)) };
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_57 = __f0;
r_58 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_59 = __f0.clone();
r_60 = t_29;
}
_ => {
__nm_trap();
}
}
}
t_29 = r_60;
t_31 = (t_31).wrapping_add(1u64);
}
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_61 = __f0;
t_62 = Tstrata_types_SegmentPreview { f_0: v_61.f_0, f_1: v_61.f_1 };
t_63 = __nm_blt(x_19.clone(), x_21);
if (t_63) != 0 {
t_64 = Big::S(1i64);
t_65 = __nm_bsub(x_19, t_64);
t_66 = __nm_bofu((((cp_20.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = {cp_20}[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
r_68 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_67.f_0)) };
} else {
r_68 = k_strata_kernel_segments_preview_d431df6f_k661ed4a9();
}
t_69 = Tstd_Tuple2_2e484fb6 { f_0: t_62, f_1: r_68 };
r_71 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_69)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_70 = __f0;
r_71 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_segments_principal_field_p_ce588556_k294d4277__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds the principal of the person, so it must be a required unique string field (SEG-1548)"));
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_k294d4277() -> Arc<String> { __nm_konst(9386151146460234507u64, "k_strata_kernel_segments_principal_field_p_ce588556_k294d4277", k_strata_kernel_segments_principal_field_p_ce588556_k294d4277__nm_init) }

fn k_strata_kernel_segments_principal_field_p_ce588556_k4c34a9a7__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown subject object type "));
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_k4c34a9a7() -> Arc<String> { __nm_konst(3711656115678429006u64, "k_strata_kernel_segments_principal_field_p_ce588556_k4c34a9a7", k_strata_kernel_segments_principal_field_p_ce588556_k4c34a9a7__nm_init) }

fn k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19() -> Arc<String> { __nm_konst(11115197638045078559u64, "k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19", k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19__nm_init) }

fn k_strata_kernel_segments_principal_field_p_ce588556_k88cc52ff__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_k88cc52ff() -> Arc<String> { __nm_konst(13683495048898657126u64, "k_strata_kernel_segments_principal_field_p_ce588556_k88cc52ff", k_strata_kernel_segments_principal_field_p_ce588556_k88cc52ff__nm_init) }

fn k_strata_kernel_segments_principal_field_p_ce588556_kcf637add__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_kcf637add() -> Tstrata_types_FieldType { __nm_konst(9489259659623817219u64, "k_strata_kernel_segments_principal_field_p_ce588556_kcf637add", k_strata_kernel_segments_principal_field_p_ce588556_kcf637add__nm_init) }

fn k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91() -> Arc<Vec<Arc<String>>> { __nm_konst(12698279168351353594u64, "k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91", k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91__nm_init) }

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_0(mut cp_32: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; let __c1 = cp_32; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_1(mut cp_2: Tstrata_types_ObjectTypeId, mut cp_3: Tstrata_types_TenantSchema, mut a0: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_5: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_11: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_19: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut r_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_5 = k_std_map_get_72d7be2b_u(t_4, cp_3.f_1, cp_2.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_6 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_7 = k_strata_kernel_segments_principal_field_p_ce588556_k4c34a9a7();
t_8 = __nm_cat(t_7, &*{cp_2.f_0});
r_31 = { let mut __t = t_6; let __v = t_8; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_11 = k_std_map_get_57f6cd71_u(t_10, v_9.f_2, a0.clone());
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_12 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_13 = k_strata_kernel_segments_principal_field_p_ce588556_k88cc52ff();
t_14 = __nm_cat(t_13, &*{cp_2.f_0});
t_15 = k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{a0.f_0});
r_30 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_segments_principal_field_p_ce588556_kcf637add();
t_20 = k_strata_types_FieldType_eq_ed28b960_u(v_18.f_2, t_19);
t_21 = ((v_18.f_3) & (v_18.f_4));
t_22 = ((t_20) & (t_21));
if (t_22) != 0 {
r_29 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
} else {
t_23 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_24 = k_strata_kernel_segments_principal_field_p_ce588556_k7bbaac19();
t_25 = __nm_cat(cp_2.f_0, &*{t_24});
t_26 = __nm_cat(t_25, &*{a0.f_0});
t_27 = k_strata_kernel_segments_principal_field_p_ce588556_k294d4277();
t_28 = __nm_cat(t_26, &*{t_27});
r_29 = { let mut __t = t_23; let __v = t_28; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
r_30 = r_29;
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
return r_31;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_segments_record_needs_61eed0a7_kd184039e__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_kd184039e() -> Arc<Vec<Tstrata_kernel_segments_Target>> { __nm_konst(1447308047115042276u64, "k_strata_kernel_segments_record_needs_61eed0a7_kd184039e", k_strata_kernel_segments_record_needs_61eed0a7_kd184039e__nm_init) }

fn k_strata_kernel_segments_record_needs_61eed0a7_keec233f5__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_keec233f5() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(6720683192646029309u64, "k_strata_kernel_segments_record_needs_61eed0a7_keec233f5", k_strata_kernel_segments_record_needs_61eed0a7_keec233f5__nm_init) }

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_19: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_15: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_16: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_2 = k_strata_kernel_segments_record_needs_61eed0a7_keec233f5();
t_4 = { let mut __t = t_2; let __v = cp_3.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_6 = k_strata_kernel_segments_record_needs_61eed0a7_kd184039e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.record_needs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_8.clone(), cp_3.f_9.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_18 = t_7;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_segments_record_needs_61eed0a7_kd184039e();
t_15 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_8.f_0)) };
t_16 = Tstrata_kernel_segments_Target { f_0: cp_3.f_0.clone(), f_1: v_13, f_2: t_15 };
t_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_18 = k_std_array_concat_85ba4464_u(t_7, t_17);
}
_ => {
__nm_trap();
}
}
}
t_7 = r_18;
t_9 = (t_9).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_4, cp_5, t_7);
}

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

fn k_strata_kernel_segments_remove_68458c0f_k08d892ad__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k08d892ad() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(2346151109686963049u64, "k_strata_kernel_segments_remove_68458c0f_k08d892ad", k_strata_kernel_segments_remove_68458c0f_k08d892ad__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k1188b926__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k1188b926() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(7605246683824499417u64, "k_strata_kernel_segments_remove_68458c0f_k1188b926", k_strata_kernel_segments_remove_68458c0f_k1188b926__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k16161451__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k16161451() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __nm_konst(6405098960107986398u64, "k_strata_kernel_segments_remove_68458c0f_k16161451", k_strata_kernel_segments_remove_68458c0f_k16161451__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k526fc211__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k526fc211() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(13711263215416660203u64, "k_strata_kernel_segments_remove_68458c0f_k526fc211", k_strata_kernel_segments_remove_68458c0f_k526fc211__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k609ad3f1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k609ad3f1() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(5006306319386433329u64, "k_strata_kernel_segments_remove_68458c0f_k609ad3f1", k_strata_kernel_segments_remove_68458c0f_k609ad3f1__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k64291a68__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k64291a68() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(17479812149708760091u64, "k_strata_kernel_segments_remove_68458c0f_k64291a68", k_strata_kernel_segments_remove_68458c0f_k64291a68__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k755713aa__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k755713aa() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(350257069253153149u64, "k_strata_kernel_segments_remove_68458c0f_k755713aa", k_strata_kernel_segments_remove_68458c0f_k755713aa__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k7e12e770__nm_init() -> Arc<String> {
return Arc::new(String::from("no segment "));
}

pub fn k_strata_kernel_segments_remove_68458c0f_k7e12e770() -> Arc<String> { __nm_konst(7166490639827132634u64, "k_strata_kernel_segments_remove_68458c0f_k7e12e770", k_strata_kernel_segments_remove_68458c0f_k7e12e770__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k8552f456__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_k8552f456() -> Tstrata_types_ErrorKind { __nm_konst(2387423515390654216u64, "k_strata_kernel_segments_remove_68458c0f_k8552f456", k_strata_kernel_segments_remove_68458c0f_k8552f456__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_k9c941cab__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_k9c941cab() -> Tstd_Option_52fe3950 { __nm_konst(1226394022101082070u64, "k_strata_kernel_segments_remove_68458c0f_k9c941cab", k_strata_kernel_segments_remove_68458c0f_k9c941cab__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_ka9807dc5__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_ka9807dc5() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(6023206390003332495u64, "k_strata_kernel_segments_remove_68458c0f_ka9807dc5", k_strata_kernel_segments_remove_68458c0f_ka9807dc5__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_kf5f4638a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_kf5f4638a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(6057975829757371636u64, "k_strata_kernel_segments_remove_68458c0f_kf5f4638a", k_strata_kernel_segments_remove_68458c0f_kf5f4638a__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_kfd7e7961__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_kfd7e7961() -> Tstd_Option_156801cc { __nm_konst(7006056481523902035u64, "k_strata_kernel_segments_remove_68458c0f_kfd7e7961", k_strata_kernel_segments_remove_68458c0f_kfd7e7961__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_kfd906361__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_kfd906361() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __nm_konst(12726108383041674130u64, "k_strata_kernel_segments_remove_68458c0f_kfd906361", k_strata_kernel_segments_remove_68458c0f_kfd906361__nm_init) }

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_46: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_46; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_44: Tstrata_types_TenantState, mut cp_45: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_44; let __c1 = cp_45; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_8: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_15: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_9: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_10: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_11: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_18: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_25: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_26: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_27: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_39: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_40: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_41: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_4 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_5 = k_strata_kernel_segments_remove_68458c0f_ka9807dc5();
t_6 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3, a0.f_1, t_4, t_5);
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0;
t_9 = k_strata_kernel_segments_remove_68458c0f_kfd7e7961();
t_10 = t_9;
t_12 = 0u64;
t_13 = (cp_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = cp_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_16 = k_strata_types_SegmentId_eq_70eafeff_u(t_11.f_0.clone(), cp_15.clone());
if (t_16) != 0 {
r_17 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_11)) };
} else {
r_17 = k_strata_kernel_segments_remove_68458c0f_kfd7e7961();
}
r_19 = r_17;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_18 = __f0.clone();
r_19 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_19;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
t_20 = k_strata_kernel_segments_remove_68458c0f_k8552f456();
t_21 = k_strata_kernel_segments_remove_68458c0f_k7e12e770();
t_22 = cp_15.f_0.f_0;
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_23);
r_41 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_24)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_25 = __f0;
t_26 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_25.f_4)) };
t_27 = k_std_map_singleton_ba3275ef_u(cp_15.clone(), t_26);
t_28 = k_strata_kernel_segments_remove_68458c0f_k64291a68();
t_29 = k_strata_kernel_segments_remove_68458c0f_k526fc211();
t_30 = k_strata_kernel_segments_remove_68458c0f_k609ad3f1();
t_31 = k_strata_kernel_segments_remove_68458c0f_k1188b926();
t_32 = { let mut __t = t_31; let __v = cp_15; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_33 = k_strata_kernel_segments_remove_68458c0f_kfd906361();
t_34 = k_strata_kernel_segments_remove_68458c0f_k16161451();
t_35 = k_strata_kernel_segments_remove_68458c0f_k1188b926();
t_36 = k_strata_kernel_segments_remove_68458c0f_k08d892ad();
t_37 = k_strata_kernel_segments_remove_68458c0f_kf5f4638a();
t_38 = k_strata_kernel_segments_remove_68458c0f_k755713aa();
t_39 = k_strata_kernel_segments_remove_68458c0f_k9c941cab();
t_40 = Tstrata_kernel_segments_SegmentWrite { f_0: t_27, f_1: t_28, f_2: t_29, f_3: t_30, f_4: t_32, f_5: t_33, f_6: t_34, f_7: t_35, f_8: t_36, f_9: t_37, f_10: t_38, f_11: t_39 };
r_41 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_42 = __f0;
r_43 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k0a9344eb__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the change removes (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k0a9344eb() -> Arc<String> { __nm_konst(9679395493908729509u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k0a9344eb", k_strata_kernel_segments_schema_change_pro_41fe6d64_k0a9344eb__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597() -> Arc<Vec<Arc<String>>> { __nm_konst(7902651572544793841u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597", k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b__nm_init() -> Arc<String> {
return Arc::new(String::from("segment "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b() -> Arc<String> { __nm_konst(13370029864916672068u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b", k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k2f5fdfba__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k2f5fdfba() -> Arc<String> { __nm_konst(8042397584245675873u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k2f5fdfba", k_strata_kernel_segments_schema_change_pro_41fe6d64_k2f5fdfba__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k4836b9e6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the change retypes (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k4836b9e6() -> Arc<String> { __nm_konst(10812618686983872910u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k4836b9e6", k_strata_kernel_segments_schema_change_pro_41fe6d64_k4836b9e6__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k7dad6a33__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k7dad6a33() -> Arc<String> { __nm_konst(10695806654977786270u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k7dad6a33", k_strata_kernel_segments_schema_change_pro_41fe6d64_k7dad6a33__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40() -> Arc<String> { __nm_konst(3971253331621586002u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40", k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5() -> Tstd_Option_0e9265c3 { __nm_konst(16026550325858459324u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5", k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85__nm_init() -> Arc<String> {
return Arc::new(String::from(" names "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85() -> Arc<String> { __nm_konst(3961348856005274190u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85", k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85__nm_init) }

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_105: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_105; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_16: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_31: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_42: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_45: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_46: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_48: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_51: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut v_64: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut r_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_80: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_81: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_87: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: u64 = 0u64;
let mut t_93: u64 = 0u64;
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_3 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_9.clone(), t_5.clone());
t_11 = k_std_map_values_3b09f76e(t_10.f_2);
t_12 = k_std_set_elements_78e553b6(t_10.f_0);
t_15 = { let __c0 = t_5.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_16 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_17 = 0u64;
t_18 = (t_12.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(t_12[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
t_20 = Tstd_Tuple2_8f02d251 { f_0: t_5.f_2.clone(), f_1: t_5.f_9.clone() };
t_21 = { let mut __t = t_16; let __v = t_20; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_11.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_11[__nm_ix(t_24)].clone();
t_27 = k_std_set_elements_78e553b6(t_23.f_1);
t_30 = { let __c0 = t_23.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_28(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_31 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_32 = 0u64;
t_33 = (t_27.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
{ let __v = (&*(t_30.clone()))(t_27[__nm_ix(t_32)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_31, __v); }
t_32 = (t_32).wrapping_add(1u64);
}
t_22 = k_std_array_concat_b1c4d4b8_u(t_22, t_31);
t_24 = (t_24).wrapping_add(1u64);
}
t_35 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_22.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_22[__nm_ix(t_38)].clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = k_std_map_get_72d7be2b_u(t_41, cp_9.f_1.clone(), t_37.f_0.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_45 = k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_45 = k_std_map_get_57f6cd71_u(t_44, v_43.f_2, t_37.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_81 = t_36;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = k_std_map_get_72d7be2b_u(t_47, a0.f_1.clone(), t_37.f_0.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_51 = k_strata_kernel_segments_schema_change_pro_41fe6d64_ka0c9c6d5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_51 = k_std_map_get_57f6cd71_u(t_50, v_49.f_2, t_37.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_52 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b();
t_53 = __nm_cat(t_52, &*{t_5.f_1.clone()});
t_54 = k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = t_37.f_0.f_0;
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = t_37.f_1.f_0;
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k0a9344eb();
t_63 = __nm_cat(t_61, &*{t_62});
r_80 = { let mut __t = t_36; let __v = t_63; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_64 = __f0;
t_65 = k_strata_types_FieldType_eq_ed28b960_u(v_46.f_2, v_64.f_2);
t_66 = ((t_65) ^ (1u8));
if (t_66) != 0 {
t_67 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b();
t_68 = __nm_cat(t_67, &*{t_5.f_1.clone()});
t_69 = k_strata_kernel_segments_schema_change_pro_41fe6d64_kcc598e85();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = t_37.f_0.f_0;
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k91c50d40();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = t_37.f_1.f_0;
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k4836b9e6();
t_78 = __nm_cat(t_76, &*{t_77});
r_79 = { let mut __t = t_36; let __v = t_78; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_79 = t_36;
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_81;
t_38 = (t_38).wrapping_add(1u64);
}
x_82 = t_36;
t_83 = __nm_bofu((((x_82.len() as u64)) as u128));
t_84 = Big::S(0i64);
t_85 = __nm_beq(t_83, t_84);
if (t_85) != 0 {
t_86 = k_strata_kernel_segments_analyze_3fa0f092_u(a0.clone(), t_5.f_2.clone(), t_5.f_3);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_87 = __f0;
r_102 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_88 = __f0;
t_89 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_90 = t_89;
t_92 = 0u64;
t_93 = (v_88.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
t_91 = v_88[__nm_ix(t_92)].clone();
t_95 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k2b09a51b();
t_96 = __nm_cat(t_95, &*{t_5.f_1.clone()});
t_97 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k7dad6a33();
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = __nm_cat(t_98, &*{t_91});
t_100 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k2f5fdfba();
t_101 = __nm_cat(t_99, &*{t_100});
{ let __v = t_101; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_90, __v); }
t_92 = (t_92).wrapping_add(1u64);
}
r_102 = t_90;
}
_ => {
__nm_trap();
}
}
}
t_103 = k_strata_kernel_segments_principal_field_p_ce588556_u(a0.clone(), t_5.f_2, t_5.f_9);
r_104 = k_std_array_concat_2da9cacc_u(r_102, t_103);
} else {
r_104 = x_82;
}
t_4 = k_std_array_concat_2da9cacc_u(t_4, r_104);
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_13(mut cp_14: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_14, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_28(mut cp_29: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_29, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

fn k_strata_kernel_segments_skip_refresh_01351cbc_k1570de1d__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k1570de1d() -> Tstd_Option_52fe3950 { __nm_konst(15951553650066072248u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k1570de1d", k_strata_kernel_segments_skip_refresh_01351cbc_k1570de1d__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(15628500054960967352u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8", k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(9443763645679884609u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac", k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(5395434905791338774u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1", k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __nm_konst(15414579444381738225u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2", k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k83287101__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k83287101() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __nm_konst(9964702675927058747u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k83287101", k_strata_kernel_segments_skip_refresh_01351cbc_k83287101__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(2004773757294211221u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2", k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(15301910173079906992u64, "k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1", k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(16010244841790667074u64, "k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02", k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(17101600441716009547u64, "k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71", k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71__nm_init) }

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_15: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = k_std_map_empty_07528fba();
t_3 = k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71();
t_4 = k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac();
t_5 = k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1();
t_6 = k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02();
t_7 = k_strata_kernel_segments_skip_refresh_01351cbc_k83287101();
t_8 = k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2();
t_9 = k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02();
t_10 = k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8();
t_11 = k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2();
t_12 = k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1();
t_13 = Tstd_Tuple2_34d9bee5 { f_0: cp_1.f_0, f_1: a0 };
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_15 = k_strata_kernel_segments_skip_refresh_01351cbc_k1570de1d();
return Tstrata_kernel_segments_SegmentWrite { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_14, f_11: t_15 };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent> = (Arc::new(|_p0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>);
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
t_7 = { let __c0 = a0.f_0; let __c1 = a0.f_3; let __c2 = a0.f_1; let __c3 = a0.f_4; (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_9 = 0u64;
t_10 = (cp_1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.stamp");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(cp_1[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.segments.stamp", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Timestamp, mut cp_5: Tstrata_types_Principal, mut cp_6: Arc<String>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_3, f_1: cp_4, f_2: cp_5, f_3: cp_6, f_4: a0 };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

fn k_strata_kernel_segments_start_refresh_5da8e833_k27e8291d__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_k27e8291d() -> Tstd_Option_9c2dd50d { __nm_konst(5102368523243392572u64, "k_strata_kernel_segments_start_refresh_5da8e833_k27e8291d", k_strata_kernel_segments_start_refresh_5da8e833_k27e8291d__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30() -> Tstrata_kernel_segments_BatchScope { __nm_konst(4902131426919168282u64, "k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30", k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf__nm_init() -> Tstd_Option_c96297e8 {
return Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf() -> Tstd_Option_c96297e8 { __nm_konst(12045133901696452348u64, "k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf", k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_kb95cefcb__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_kb95cefcb() -> Tstrata_kernel_segments_BatchScope { __nm_konst(13289439112225810580u64, "k_strata_kernel_segments_start_refresh_5da8e833_kb95cefcb", k_strata_kernel_segments_start_refresh_5da8e833_kb95cefcb__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_kc57b2749__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_kc57b2749() -> Tstrata_types_SegmentReason { __nm_konst(3584134752644441459u64, "k_strata_kernel_segments_start_refresh_5da8e833_kc57b2749", k_strata_kernel_segments_start_refresh_5da8e833_kc57b2749__nm_init) }

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_21: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_3: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_14: u8 = 0u8;
let mut r_15: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_17: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_19: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_20: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_3 = ((cp_2.f_5) ^ (1u8));
if (t_3) != 0 {
r_20 = k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf();
} else {
t_12 = { let __c0 = cp_2.f_0.clone(); let __c1 = cp_2.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_14 = k_std_array_any_a50ee0a0_u(t_12, cp_13);
if (x_14) != 0 {
r_19 = k_strata_kernel_segments_start_refresh_5da8e833_k4e9758cf();
} else {
if (cp_2.f_6) != 0 {
r_15 = k_strata_kernel_segments_start_refresh_5da8e833_kb95cefcb();
} else {
r_15 = k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30();
}
t_16 = k_strata_kernel_segments_start_refresh_5da8e833_k27e8291d();
t_17 = k_strata_kernel_segments_start_refresh_5da8e833_kc57b2749();
t_18 = Tstrata_kernel_segments_Batch { f_0: cp_2.f_0, f_1: r_15, f_2: cp_2.f_4, f_3: t_16, f_4: t_17, f_5: 0u64, f_6: a0 };
r_19 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_18)) };
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_4(mut cp_5: Tstrata_types_SegmentId, mut cp_7: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_11: u8 = 0u8;
t_6 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_5);
t_8 = (((a0.f_2) == (cp_7)) as u8);
t_9 = ((t_6) & (t_8));
t_10 = k_strata_kernel_segments_start_refresh_5da8e833_k30bcde30();
t_11 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(a0.f_1, t_10);
return ((t_9) & (t_11));
}

pub fn k_strata_kernel_segments_suspended_c659b527(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_suspended_c659b527_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
}

pub fn k_strata_kernel_segments_suspended_c659b527_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_3: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_1 = __f0.clone();
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_4 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1.clone())) };
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = k_strata_kernel_segments_holds_capability_2de2fb15_u(cp_2.clone(), t_4, t_5);
t_7 = ((t_6) ^ (1u8));
t_8 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1)) };
t_9 = k_strata_kernel_segments_definer_problems_777608ef_u(cp_2, t_8, a0.f_2, a0.f_9, x_3);
t_10 = __nm_bofu(((({t_9}.len() as u64)) as u128));
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
r_14 = ((t_7) | (t_13));
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

fn k_strata_kernel_segments_targets_99f1badf_k26d7bad9__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_k26d7bad9() -> Tstd_Option_9c2dd50d { __nm_konst(9013176420556245296u64, "k_strata_kernel_segments_targets_99f1badf_k26d7bad9", k_strata_kernel_segments_targets_99f1badf_k26d7bad9__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_k4b77520a__nm_init() -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
return Tstd_Tuple2_9fae6ad9 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_targets_99f1badf_k4b77520a() -> Tstd_Tuple2_9fae6ad9 { __nm_konst(2493215744292774063u64, "k_strata_kernel_segments_targets_99f1badf_k4b77520a", k_strata_kernel_segments_targets_99f1badf_k4b77520a__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_k950ebdc1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Batch>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}

pub fn k_strata_kernel_segments_targets_99f1badf_k950ebdc1() -> Arc<Vec<Tstrata_kernel_segments_Batch>> { __nm_konst(12978651130319349325u64, "k_strata_kernel_segments_targets_99f1badf_k950ebdc1", k_strata_kernel_segments_targets_99f1badf_k950ebdc1__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_ka7627455__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_ka7627455() -> Tstrata_types_SegmentReason { __nm_konst(13034494208423209062u64, "k_strata_kernel_segments_targets_99f1badf_ka7627455", k_strata_kernel_segments_targets_99f1badf_ka7627455__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_kcc9edcf8__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_kcc9edcf8() -> Tstrata_kernel_segments_BatchScope { __nm_konst(11281804359591949640u64, "k_strata_kernel_segments_targets_99f1badf_kcc9edcf8", k_strata_kernel_segments_targets_99f1badf_kcc9edcf8__nm_init) }

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_110: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_110; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_108: Tstrata_kernel_segments_ChangePlan, mut cp_109: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_108; let __c1 = cp_109; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_13(mut cp_14: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_14);
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_105: Tstrata_kernel_segments_ChangePlan, mut cp_106: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_107: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_105; let __c1 = cp_106; let __c2 = cp_107; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_101: Tstrata_kernel_segments_ChangePlan, mut cp_102: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_103: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_104: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_101; let __c1 = cp_102; let __c2 = a0; let __c3 = cp_103; let __c4 = cp_104; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_34(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_29: u64, mut cp_44: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_73: Tstd_Map_3aa39e81, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_7: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_8: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_15: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut x_16: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut x_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_26: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_27: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_28: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_30: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_31: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_33: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_36: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut x_40: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_41: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_43: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_45: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_46: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_55: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut x_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_67: Big = Big::default();
let mut x_68: Big = Big::default();
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_71: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_74: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_75: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_76: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_77: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_82: u8 = 0u8;
let mut t_83: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_84: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_85: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_86: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_88: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_89: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_90: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_91: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_92: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_93: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_96: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_97: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_98: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_99: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_100: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
t_7 = k_strata_kernel_segments_targets_99f1badf_k4b77520a();
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_6[__nm_ix(t_10)].clone();
t_15 = { let __c0 = t_9.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
x_16 = k_std_array_filter_95bb7281_u(t_15, cp_5.f_0.clone());
t_17 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_18 = __nm_bofu((((x_16.len() as u64)) as u128));
x_19 = __nm_blt(t_17, t_18);
if (x_19) != 0 {
t_20 = Big::S(0i64);
t_21 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_22 = __nm_bofu((((x_16.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_20.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_23 = __nm_arr_slice("strata.kernel.segments.targets", x_16, ((__nm_btos(t_20)) as u64), ((__nm_btos(t_21)) as u64));
} else {
r_23 = x_16;
}
x_24 = r_23;
if (x_19) != 0 {
t_25 = k_strata_kernel_segments_targets_99f1badf_k950ebdc1();
t_26 = k_strata_kernel_segments_targets_99f1badf_kcc9edcf8();
t_27 = k_strata_kernel_segments_targets_99f1badf_k26d7bad9();
t_28 = k_strata_kernel_segments_targets_99f1badf_ka7627455();
t_30 = Tstrata_kernel_segments_Batch { f_0: t_9.f_0.clone(), f_1: t_26, f_2: t_9.f_4.clone(), f_3: t_27, f_4: t_28, f_5: cp_29, f_6: a0.clone() };
r_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_31 = k_strata_kernel_segments_targets_99f1badf_k950ebdc1();
}
x_32 = r_31;
t_33 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_l_34(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_36 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_37 = 0u64;
t_38 = (x_24.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
{ let __v = (&*(t_35.clone()))(x_24[__nm_ix(t_37)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_36, __v); }
t_37 = (t_37).wrapping_add(1u64);
}
x_40 = k_std_set_of_array_c128c3e2_u(t_33, t_36);
x_41 = k_std_array_concat_85ba4464_u(t_8.f_0, x_24);
x_42 = k_std_array_concat_27633ede_u(t_8.f_1, x_32);
x_43 = Tstd_Tuple3_ac63af33 { f_0: x_40, f_1: x_41, f_2: x_42 };
t_45 = x_43;
t_47 = 0u64;
t_48 = (cp_44.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = cp_44[__nm_ix(t_47)].clone();
t_50 = t_46.f_0.f_0.clone();
t_51 = k_strata_types_SegmentId_eq_70eafeff_u(t_50, t_9.f_0.clone());
if (t_51) != 0 {
t_52 = k_strata_kernel_segments_targets_99f1badf_k26d7bad9();
t_53 = Big::S(0i64);
t_54 = Tstd_Tuple5_6d2c9438 { f_0: t_45.f_0, f_1: t_45.f_1, f_2: t_52, f_3: 0u8, f_4: t_53 };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_46.f_1.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_46.f_1[__nm_ix(t_57)].clone();
if (t_55.f_3.clone()) != 0 {
r_92 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_55.f_2, f_3: t_55.f_3, f_4: t_55.f_4 };
} else {
t_60 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_61 = k_std_set_size_fe7323d7(t_55.f_0.clone());
t_62 = __nm_ble(t_60, t_61);
t_63 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_64 = __nm_ble(t_63, t_55.f_4.clone());
t_65 = ((t_62) | (t_64));
if (t_65) != 0 {
r_91 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_55.f_2, f_3: 1u8, f_4: t_55.f_4 };
} else {
x_66 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_56.f_0.clone())) };
t_67 = Big::S(1i64);
x_68 = __nm_badd(t_55.f_4, t_67);
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_70 = k_std_Tuple2_cmp_5f72b2af(t_69);
t_71 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_72 = (&*(t_70))(t_71);
t_74 = Tstd_Tuple2_da862ef4 { f_0: t_56.f_1.clone(), f_1: t_56.f_0.clone() };
t_75 = k_std_map_get_b9492ba8_u(t_72, cp_73.clone(), t_74);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_77 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_56.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_76 = __f0;
r_77 = v_76;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_90 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_78, t_9.f_9.clone());
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_89 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_82 = k_std_set_has_f7dc0dff_u(t_81, t_55.f_0.clone(), v_80.clone());
if (t_82) != 0 {
r_88 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
} else {
t_83 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_84 = k_std_set_insert_76d61f50_u(t_83, t_55.f_0, v_80.clone());
t_85 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_56.f_0)) };
t_86 = Tstrata_kernel_segments_Target { f_0: t_9.f_0.clone(), f_1: v_80, f_2: t_85 };
t_87 = { let mut __t = t_55.f_1; let __v = t_86; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_88 = Tstd_Tuple5_6d2c9438 { f_0: t_84, f_1: t_87, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
r_92 = r_91;
}
t_55 = r_92;
t_57 = (t_57).wrapping_add(1u64);
}
x_93 = t_55;
if (x_93.f_3) != 0 {
t_94 = t_46.f_0.f_2.clone();
t_95 = t_46.f_0.f_3;
t_96 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_94, t_95)) };
t_97 = k_strata_kernel_segments_targets_99f1badf_ka7627455();
t_98 = Tstrata_kernel_segments_Batch { f_0: t_9.f_0.clone(), f_1: t_96, f_2: t_9.f_4.clone(), f_3: x_93.f_2, f_4: t_97, f_5: cp_29, f_6: a0.clone() };
r_99 = { let mut __t = t_45.f_2; let __v = t_98; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_99 = t_45.f_2;
}
r_100 = Tstd_Tuple3_ac63af33 { f_0: x_93.f_0, f_1: x_93.f_1, f_2: r_99 };
} else {
r_100 = t_45;
}
t_45 = r_100;
t_47 = (t_47).wrapping_add(1u64);
}
t_8 = Tstd_Tuple2_9fae6ad9 { f_0: t_45.f_1, f_1: t_45.f_2 };
t_10 = (t_10).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

fn k_strata_kernel_segments_test_predicate_29f63135_k72a5e724__nm_init() -> Arc<String> {
return Arc::new(String::from(" that the caller may read"));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_k72a5e724() -> Arc<String> { __nm_konst(7513482639155460427u64, "k_strata_kernel_segments_test_predicate_29f63135_k72a5e724", k_strata_kernel_segments_test_predicate_29f63135_k72a5e724__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_k7afd3ec1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_k7afd3ec1() -> Tstrata_types_ErrorKind { __nm_konst(5002044604913052567u64, "k_strata_kernel_segments_test_predicate_29f63135_k7afd3ec1", k_strata_kernel_segments_test_predicate_29f63135_k7afd3ec1__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_k8ba25b81__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_k8ba25b81() -> Arc<String> { __nm_konst(2210135536272810871u64, "k_strata_kernel_segments_test_predicate_29f63135_k8ba25b81", k_strata_kernel_segments_test_predicate_29f63135_k8ba25b81__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d() -> Arc<String> { __nm_konst(17566978805592427274u64, "k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d", k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5__nm_init() -> Arc<String> {
return Arc::new(String::from(" record of "));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5() -> Arc<String> { __nm_konst(1061058335438242600u64, "k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5", k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2() -> Tstrata_types_ErrorKind { __nm_konst(2825707570199635520u64, "k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2", k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_kfec61afc__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_kfec61afc() -> Tstrata_kernel_segments_Locate { __nm_konst(5451273768510989769u64, "k_strata_kernel_segments_test_predicate_29f63135_kfec61afc", k_strata_kernel_segments_test_predicate_29f63135_kfec61afc__nm_init) }

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_64: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_64; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_62: Tstrata_types_State, mut cp_63: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_62; let __c1 = a0; let __c2 = cp_63; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_59: Tstrata_types_State, mut cp_60: Tstrata_kernel_segments_Segment, mut cp_61: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_59; let __c1 = cp_60; let __c2 = cp_61; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_55: Tstrata_types_State, mut cp_56: Tstrata_kernel_segments_Segment, mut cp_57: Tstrata_types_Principal, mut cp_58: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_55; let __c1 = cp_56; let __c2 = a0; let __c3 = cp_57; let __c4 = cp_58; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_10: Tstrata_kernel_segments_Segment, mut cp_12: Tstrata_types_PrincipalId, mut cp_28: Tstrata_types_Principal, mut cp_35: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_11: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_14: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_15: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_16: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_29: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_30: u8 = 0u8;
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: u8 = 0u8;
let mut t_33: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_34: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_40: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_51: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_54: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
{ let __nm_s = cp_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_6 = k_strata_kernel_segments_test_predicate_29f63135_k7afd3ec1();
t_7 = k_strata_kernel_segments_test_predicate_29f63135_k8ba25b81();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
r_54 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
x_11 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: cp_5.f_2.clone() };
t_13 = k_strata_kernel_segments_test_predicate_29f63135_kfec61afc();
x_14 = Tstrata_kernel_segments_Target { f_0: cp_10.f_0.clone(), f_1: cp_12.clone(), f_2: t_13 };
t_15 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_10.clone(), x_11.clone(), x_14);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_16 = __f0;
{ let __nm_s = v_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_17 = k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2();
t_18 = k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d();
t_19 = cp_10.f_2.f_0;
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = __nm_cat(t_22, &*{cp_12.f_0});
t_24 = k_strata_kernel_segments_test_predicate_29f63135_k72a5e724();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_17, t_25);
r_51 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_26)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_27 = __f0;
t_29 = k_strata_kernel_read_visible_in_a16c2a52_u(x_11, cp_28, v_27.clone(), a0.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_30 = __f0;
r_32 = v_30;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_31 = __f0;
r_32 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_32) != 0 {
t_33 = k_strata_kernel_segments_evaluate_4531040b_u(cp_10.clone(), cp_5, v_27, cp_12, a0);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_34 = __f0;
t_36 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_35, cp_10.f_2);
t_37 = Tstrata_types_SegmentTestResult { f_0: v_34.f_0, f_1: t_36 };
r_39 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_37)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_38 = __f0;
r_39 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_39;
} else {
t_40 = k_strata_kernel_segments_test_predicate_29f63135_kfcccb0a2();
t_41 = k_strata_kernel_segments_test_predicate_29f63135_kd6c4643d();
t_42 = cp_10.f_2.f_0;
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_segments_test_predicate_29f63135_ke29b9be5();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_45, &*{cp_12.f_0});
t_47 = k_strata_kernel_segments_test_predicate_29f63135_k72a5e724();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_40, t_48);
r_50 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_49)) };
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_52 = __f0;
r_53 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

fn k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d__nm_init() -> Tstrata_kernel_settings_Refinement {
return Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d() -> Tstrata_kernel_settings_Refinement { __nm_konst(2510172603166581318u64, "k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d", k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d__nm_init) }

fn k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf__nm_init() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
return Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { __nm_konst(492001149115920620u64, "k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf", k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf__nm_init) }

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_12: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_2: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_13: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_14: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_16: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_18: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_19: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_20: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_21: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_2 = k_std_set_elements_171b1d66(a0);
t_3 = k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_settings_definition_4873b07d_u(cp_9.f_5.clone(), t_5.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_21 = t_4;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_11 = __f0;
t_13 = k_std_map_empty_5c451277();
x_14 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_9.clone(), v_11, cp_12.clone(), t_13);
{ let __nm_s = x_14.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingSource::C0 => {
r_19 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstrata_types_SettingSource::C1 => {
r_19 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstrata_types_SettingSource::C2 => {
r_19 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstrata_types_SettingSource::C3 => {
{ let __nm_s = x_14.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_16 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_15 = __f0;
r_16 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_16;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_18 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstrata_types_Principal::C1 => {
r_18 = k_strata_kernel_settings_copy_dependencies_b1d0a440_k1f18e84d();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_17)) };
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
t_20 = Tstrata_kernel_settings_CopyDependency { f_0: t_5, f_1: x_14.f_4, f_2: x_14.f_5, f_3: r_19 };
r_21 = { let mut __t = t_4; let __v = t_20; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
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

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_9: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_10: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_3 = k_strata_kernel_automation_automation_role_d889f745_u(cp_2.f_5.clone(), v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_4 = __f0;
r_5 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
if (r_6) != 0 {
r_10 = 1u8;
} else {
t_7 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_8 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_7)) };
t_9 = k_std_set_singleton_448112f6(t_8);
r_10 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, a0, t_9);
}
return r_10;
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_2: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_2 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_8: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_3: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_10: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
t_3 = k_strata_kernel_settings_all_definitions_5b01acd2(cp_2.f_5.clone());
t_9 = { let __c0 = cp_2; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_10 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_11 = 0u64;
t_12 = (t_3.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_3[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_5, a0, cp_6, cp_7);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_4: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_4 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_2, cp_3, a0, t_4);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

fn k_strata_kernel_settings_resolve_for_with_10a75151_k0b2d529a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_k0b2d529a() -> Tstrata_types_ErrorKind { __nm_konst(14901153637540151601u64, "k_strata_kernel_settings_resolve_for_with_10a75151_k0b2d529a", k_strata_kernel_settings_resolve_for_with_10a75151_k0b2d529a__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_k7ee5de1b__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:recipient_is_a_person"));
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_k7ee5de1b() -> Arc<String> { __nm_konst(17411308404457269309u64, "k_strata_kernel_settings_resolve_for_with_10a75151_k7ee5de1b", k_strata_kernel_settings_resolve_for_with_10a75151_k7ee5de1b__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant has no principal "));
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6() -> Arc<String> { __nm_konst(8421583505883862748u64, "k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6", k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(145098801626155913u64, "k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0", k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0__nm_init) }

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_30: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_28: Tstrata_types_TenantState, mut cp_29: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_28; let __c1 = cp_29; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_PrincipalId, mut cp_15: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_6: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_11: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_27: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_6 = k_std_map_has_364f4ccb_u(t_3, cp_4.f_6.clone(), cp_5.clone());
t_10 = { let __c0 = cp_5.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_11 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(cp_4.f_5.clone());
t_12 = k_std_array_any_501939f6_u(t_10, t_11);
t_13 = ((t_6) | (t_12));
if (t_13) != 0 {
t_14 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_5)) };
r_27 = k_strata_kernel_settings_resolve_with_e4981bfc_u(cp_4, t_14, cp_15, a0);
} else {
t_16 = k_strata_kernel_settings_resolve_for_with_10a75151_k0b2d529a();
t_17 = k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6();
t_18 = __nm_cat(t_17, &*{cp_5.f_0.clone()});
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_18);
t_20 = k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0();
t_21 = k_strata_kernel_settings_resolve_for_with_10a75151_k7ee5de1b();
t_22 = k_strata_kernel_settings_resolve_for_with_10a75151_k9e9c48a6();
t_23 = __nm_cat(t_22, &*{cp_5.f_0});
t_24 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_21, t_23);
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_26 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_19, t_25);
r_27 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_26)) };
}
return r_27;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_7(mut cp_9: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
return k_std_set_has_f7dc0dff_u(t_8, a0.f_2, cp_9);
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

fn k_strata_kernel_settings_views_for_044f5176_k351f3730__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_k351f3730() -> Tstrata_types_SettingLevel { __nm_konst(14120412440047826328u64, "k_strata_kernel_settings_views_for_044f5176_k351f3730", k_strata_kernel_settings_views_for_044f5176_k351f3730__nm_init) }

fn k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5() -> Tstd_Option_deb35bda { __nm_konst(4770987182044581436u64, "k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5", k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5__nm_init) }

fn k_strata_kernel_settings_views_for_044f5176_kc09e21fc__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_kc09e21fc() -> Tstrata_types_SettingLevel { __nm_konst(9371536334043250291u64, "k_strata_kernel_settings_views_for_044f5176_kc09e21fc", k_strata_kernel_settings_views_for_044f5176_kc09e21fc__nm_init) }

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_68: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_68; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_62: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_3: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_63: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_64: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
t_3 = k_strata_kernel_settings_all_definitions_5b01acd2(cp_2.f_5.clone());
t_63 = { let __c0 = cp_2; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_l_4(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_64 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_65 = 0u64;
t_66 = (t_3.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
{ let __v = (&*(t_63.clone()))(t_3[__nm_ix(t_65)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_64, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
return t_64;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_10(mut cp_11: Tstrata_types_Principal, mut cp_16: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_18: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_22: u8 = 0u8;
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_26: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_34: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_12 = __f0.clone();
r_13 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_13) != 0 {
t_14 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0;
t_17 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_15)) };
t_18 = k_std_set_singleton_448112f6(t_17);
r_19 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_16, cp_11, t_18);
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
r_39 = r_20;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_22 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_22 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_21 = __f0.clone();
r_22 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_22) != 0 {
t_23 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
t_25 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_24)) };
t_26 = k_std_set_singleton_448112f6(t_25);
r_27 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_16, cp_11, t_26);
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
} else {
r_28 = 0u8;
}
r_39 = r_28;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_30 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_30 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_29 = __f0.clone();
r_30 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
t_31 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0;
t_33 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_32)) };
t_34 = k_std_set_singleton_448112f6(t_33);
r_35 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_16, cp_11, t_34);
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
} else {
r_36 = 0u8;
}
r_39 = r_36;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_38 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_38 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_37 = __f0;
r_38 = 1u8;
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
return r_39;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_8: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_41: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_44: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut v_45: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut r_50: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_51: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_52: u64 = 0u64;
let mut v_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_54: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_56: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut r_58: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_59: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_60: u64 = 0u64;
let mut r_61: u64 = 0u64;
t_8 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_5.clone(), a0.clone(), cp_6.clone(), cp_7);
t_9 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_40 = { let __c0 = cp_6.clone(); let __c1 = cp_5.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_l_10(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_41 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_42 = k_std_set_elements_f70c683a(t_41);
t_43 = k_std_array_filter_6476f870_u(t_40, t_42);
t_44 = k_std_set_of_array_98c26e36_u(t_9, t_43);
{ let __nm_s = cp_5.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_50 = k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_settings_views_for_044f5176_kc09e21fc();
t_48 = cp_5.f_0.f_0;
t_49 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_47, t_48);
r_50 = k_std_map_get_13336c4e_u(t_46, v_45.f_0, t_49);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_52 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_51 = __f0;
r_52 = v_51.f_4;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_61 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_61 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_53 = __f0;
{ let __nm_s = cp_5.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_58 = k_strata_kernel_settings_views_for_044f5176_k6a2fc6d5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_54 = __f0;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_strata_kernel_settings_views_for_044f5176_k351f3730();
t_57 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_56, v_53.f_0);
r_58 = k_std_map_get_13336c4e_u(t_55, v_54.f_0, t_57);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_60 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_59 = __f0;
r_60 = v_59.f_4;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_8, f_2: t_44, f_3: r_52, f_4: r_61 };
}

pub fn k_strata_kernel_summary_answer_94a35133(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> { k_strata_kernel_summary_answer_94a35133_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>>) };
}

fn k_strata_kernel_summary_answer_94a35133_kbd306941__nm_init() -> Tstd_Option_a43afa2c {
return Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}

pub fn k_strata_kernel_summary_answer_94a35133_kbd306941() -> Tstd_Option_a43afa2c { __nm_konst(8726788835179558820u64, "k_strata_kernel_summary_answer_94a35133_kbd306941", k_strata_kernel_summary_answer_94a35133_kbd306941__nm_init) }

pub fn k_strata_kernel_summary_answer_94a35133_l_0(mut cp_44: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> {
return { let __c0 = cp_44; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstd_Option_a43afa2c { k_strata_kernel_summary_answer_94a35133_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_1(mut cp_2: Tstrata_types_State, mut cp_6: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_11: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_12: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_13: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut x_21: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_25: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_26: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_29: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_36: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_37: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_38: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_39: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_40: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_41: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_42: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_43: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_43 = k_strata_kernel_summary_answer_94a35133_kbd306941();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0;
x_4 = v_3.f_5.clone();
x_5 = a0.f_1;
x_7 = k_strata_kernel_summary_served_key_98acb0bd_u(x_4.clone(), cp_6);
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_42 = k_strata_kernel_summary_answer_94a35133_kbd306941();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_summary_declared_36903441(x_4.clone());
t_11 = k_std_map_get_fde456ee_u(t_9, t_10, v_8.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_41 = k_strata_kernel_summary_answer_94a35133_kbd306941();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_12 = __f0;
x_13 = v_12.f_2.clone();
t_14 = k_strata_kernel_summary_in_audience_17598c2d_u(v_3.clone(), x_13, x_5);
t_15 = ((t_14) ^ (1u8));
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_4.clone(), v_12.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_17 = __f0;
r_19 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_18 = __f0;
r_19 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_15) | (r_19));
if (t_20) != 0 {
r_40 = k_strata_kernel_summary_answer_94a35133_kbd306941();
} else {
x_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_8.clone())) };
t_22 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2, x_21.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
t_24 = k_strata_kernel_rules_insufficient_f1fa08ec(x_21);
t_25 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_24)) };
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_25)) };
} else {
{ let __nm_s = v_3.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_38 = k_strata_kernel_summary_answer_94a35133_kbd306941();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_map_get_38819e79_u(t_27, v_26, v_8);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_37 = k_strata_kernel_summary_answer_94a35133_kbd306941();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_29 = __f0;
t_30 = ((v_29.f_1.clone()) ^ (1u8));
t_31 = x_4.f_0.f_0.clone();
t_32 = v_29.f_0.f_0.clone();
t_33 = (((t_31) < (t_32)) as u8);
t_34 = ((t_30) | (t_33));
if (t_34) != 0 {
r_36 = k_strata_kernel_summary_answer_94a35133_kbd306941();
} else {
t_35 = k_strata_kernel_summary_result_of_5ae99368_u(x_4, v_12, v_29, v_3.f_2);
r_36 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_35)) };
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
r_40 = r_39;
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_summary_differences_fdc31a59(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_differences_fdc31a59_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>> {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_keys_5340edd8(cp_1.f_2.clone());
t_4 = k_std_map_keys_5340edd8(a0.f_2.clone());
t_5 = k_std_array_concat_2da9cacc_u(t_3, t_4);
t_6 = k_std_set_of_array_7ceb5b19_u(t_2, t_5);
x_7 = k_std_set_elements_d9bfcab4(t_6);
t_17 = { let __c0 = cp_1.f_2; let __c1 = a0.f_2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_17, x_7);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_8(mut cp_11: Tstd_Map_37b1562c, mut cp_14: Tstd_Map_37b1562c, mut a0: Arc<String>) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_16: u8 = 0u8;
t_9 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_4d6dc625_u(t_10, cp_11, a0.clone());
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_4d6dc625_u(t_13, cp_14, a0);
t_16 = k_std_Option_eq_21f47bbb_u(t_9, t_12, t_15);
return ((t_16) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> { k_strata_kernel_summary_in_audience_17598c2d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_0(mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_5: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_12: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_13: u8 = 0u8;
x_3 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_2, a0);
x_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = k_std_set_has_4580e789_u(t_6, x_3.clone(), x_4);
t_11 = { let __c0 = x_3; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_12 = k_std_set_elements_7ed4fff1(cp_5.f_0);
t_13 = k_std_array_any_223d1bcd_u(t_11, t_12);
return ((t_7) | (t_13));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_8(mut cp_10: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
t_9 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_9, cp_10, a0);
}

pub fn k_strata_kernel_summary_may_see_f194e755(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> { k_strata_kernel_summary_may_see_f194e755_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>>) };
}

fn k_strata_kernel_summary_may_see_f194e755_k1684fd52__nm_init() -> Arc<String> {
return Arc::new(String::from(" sees its state"));
}

pub fn k_strata_kernel_summary_may_see_f194e755_k1684fd52() -> Arc<String> { __nm_konst(3974091707906979952u64, "k_strata_kernel_summary_may_see_f194e755_k1684fd52", k_strata_kernel_summary_may_see_f194e755_k1684fd52__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_k2a9072ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a maintained summary"));
}

pub fn k_strata_kernel_summary_may_see_f194e755_k2a9072ac() -> Arc<String> { __nm_konst(13616626662764245492u64, "k_strata_kernel_summary_may_see_f194e755_k2a9072ac", k_strata_kernel_summary_may_see_f194e755_k2a9072ac__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_k42344691__nm_init() -> Arc<String> {
return Arc::new(String::from("only the audience of "));
}

pub fn k_strata_kernel_summary_may_see_f194e755_k42344691() -> Arc<String> { __nm_konst(14251615230280836813u64, "k_strata_kernel_summary_may_see_f194e755_k42344691", k_strata_kernel_summary_may_see_f194e755_k42344691__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_ka7175508__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_ka7175508() -> Tstrata_types_Result_6525f067 { __nm_konst(6539429114415895372u64, "k_strata_kernel_summary_may_see_f194e755_ka7175508", k_strata_kernel_summary_may_see_f194e755_ka7175508__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_kf66c17b4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not served: "));
}

pub fn k_strata_kernel_summary_may_see_f194e755_kf66c17b4() -> Arc<String> { __nm_konst(877405964832819121u64, "k_strata_kernel_summary_may_see_f194e755_kf66c17b4", k_strata_kernel_summary_may_see_f194e755_kf66c17b4__nm_init) }

pub fn k_strata_kernel_summary_may_see_f194e755_l_0(mut cp_26: Tstrata_types_TenantState, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_types_Result_6525f067 { k_strata_kernel_summary_may_see_f194e755_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_1(mut cp_3: Tstrata_types_TenantState, mut cp_5: Arc<String>, mut a0: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_6: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut r_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_24: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_25: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_summary_declared_36903441(cp_3.f_5.clone());
t_6 = k_std_map_get_fde456ee_u(t_2, t_4, cp_5.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
t_7 = k_strata_kernel_summary_may_see_f194e755_k2a9072ac();
t_8 = __nm_cat(cp_5, &*{t_7});
r_25 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_9 = __f0;
x_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_summary_in_audience_17598c2d_u(cp_3.clone(), x_10, a0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_strata_kernel_summary_may_see_f194e755_k42344691();
t_14 = __nm_cat(t_13, &*{cp_5});
t_15 = k_strata_kernel_summary_may_see_f194e755_k1684fd52();
t_16 = __nm_cat(t_14, &*{t_15});
r_24 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_16)) };
} else {
t_17 = k_strata_kernel_summary_eligibility_aee1c6dd_u(cp_3.f_5, v_9);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_18 = __f0;
r_23 = k_strata_kernel_summary_may_see_f194e755_ka7175508();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_summary_may_see_f194e755_kf66c17b4();
t_21 = __nm_cat(cp_5, &*{t_20});
t_22 = __nm_cat(t_21, &*{v_19});
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1(mut a0: Tstd_Option_bf1896d2) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Option_bf1896d2 { k_strata_kernel_summary_merge_group_93fb00f1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2>) };
}

fn k_strata_kernel_summary_merge_group_93fb00f1_kc6fd4649__nm_init() -> Tstd_Option_bf1896d2 {
return Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_kc6fd4649() -> Tstd_Option_bf1896d2 { __nm_konst(15152689589966261031u64, "k_strata_kernel_summary_merge_group_93fb00f1_kc6fd4649", k_strata_kernel_summary_merge_group_93fb00f1_kc6fd4649__nm_init) }

pub fn k_strata_kernel_summary_merge_group_93fb00f1_l_0(mut cp_1: Tstd_Option_bf1896d2, mut a0: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
let mut t_2: Big = Big::default();
let mut t_3: i128 = 0i128;
let mut t_4: Big = Big::default();
let mut t_5: i128 = 0i128;
let mut t_6: Big = Big::default();
let mut t_7: i128 = 0i128;
let mut t_8: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_9: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_10: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_11: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_12: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_13: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_17: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = Big::S(0i64);
if (((__nm_blt(t_6.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_7 = ((__nm_btos(t_6)) as i128);
t_8 = k_std_map_empty_7a2b7f79();
r_10 = Tstrata_kernel_summary_Acc { f_0: t_3, f_1: t_5, f_2: t_7, f_3: t_8 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_9 = __f0;
r_10 = k_strata_kernel_summary_Acc_of_e3839de6(v_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = k_strata_kernel_summary_Acc_of_e3839de6(a0.clone());
x_13 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_11, t_12);
t_14 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_13.clone());
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_13, a0.f_0);
r_17 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_16)) };
} else {
r_17 = k_strata_kernel_summary_merge_group_93fb00f1_kc6fd4649();
}
return r_17;
}

pub fn k_strata_kernel_summary_plan_bceb590f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_summary_plan_bceb590f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_summary_plan_bceb590f_k0cdc5d61__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k0cdc5d61() -> Tstd_Option_ac72a09a { __nm_konst(6148758871925027557u64, "k_strata_kernel_summary_plan_bceb590f_k0cdc5d61", k_strata_kernel_summary_plan_bceb590f_k0cdc5d61__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k14981c61__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it has no ready commit")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k14981c61() -> Tstd_Option_ac72a09a { __nm_konst(10793140573262525932u64, "k_strata_kernel_summary_plan_bceb590f_k14981c61", k_strata_kernel_summary_plan_bceb590f_k14981c61__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k1a8c3718__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k1a8c3718() -> Arc<String> { __nm_konst(1307854404612840560u64, "k_strata_kernel_summary_plan_bceb590f_k1a8c3718", k_strata_kernel_summary_plan_bceb590f_k1a8c3718__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k2074df2d__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds for "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k2074df2d() -> Arc<String> { __nm_konst(9294172348106194890u64, "k_strata_kernel_summary_plan_bceb590f_k2074df2d", k_strata_kernel_summary_plan_bceb590f_k2074df2d__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k208a0929__nm_init() -> Tstd_Option_fc93d43d {
return Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k208a0929() -> Tstd_Option_fc93d43d { __nm_konst(11919841910098982945u64, "k_strata_kernel_summary_plan_bceb590f_k208a0929", k_strata_kernel_summary_plan_bceb590f_k208a0929__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k22301fbe__nm_init() -> Arc<String> {
return Arc::new(String::from(" in id order: one window of "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k22301fbe() -> Arc<String> { __nm_konst(15923459862200078207u64, "k_strata_kernel_summary_plan_bceb590f_k22301fbe", k_strata_kernel_summary_plan_bceb590f_k22301fbe__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k2660e623__nm_init() -> Arc<String> {
return Arc::new(String::from(" when the type holds more than "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k2660e623() -> Arc<String> { __nm_konst(9913163961518289372u64, "k_strata_kernel_summary_plan_bceb590f_k2660e623", k_strata_kernel_summary_plan_bceb590f_k2660e623__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k2ee720e6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the request has parameters or a filter")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k2ee720e6() -> Tstd_Option_ac72a09a { __nm_konst(3232571450497280695u64, "k_strata_kernel_summary_plan_bceb590f_k2ee720e6", k_strata_kernel_summary_plan_bceb590f_k2ee720e6__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k300a073a__nm_init() -> Arc<String> {
return Arc::new(String::from(" value(s)"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k300a073a() -> Arc<String> { __nm_konst(15285176532121128688u64, "k_strata_kernel_summary_plan_bceb590f_k300a073a", k_strata_kernel_summary_plan_bceb590f_k300a073a__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k46b80176__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the store holds no state for it")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k46b80176() -> Tstd_Option_ac72a09a { __nm_konst(18198884755561573093u64, "k_strata_kernel_summary_plan_bceb590f_k46b80176", k_strata_kernel_summary_plan_bceb590f_k46b80176__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k53e4e8fd__nm_init() -> Arc<String> {
return Arc::new(String::from("its audience is not eligible: "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k53e4e8fd() -> Arc<String> { __nm_konst(13676615222146337786u64, "k_strata_kernel_summary_plan_bceb590f_k53e4e8fd", k_strata_kernel_summary_plan_bceb590f_k53e4e8fd__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k5693a557__nm_init() -> Tstd_Tuple2_cb990376 {
let mut t_0: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_cb990376 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k5693a557() -> Tstd_Tuple2_cb990376 { __nm_konst(12564017950880065257u64, "k_strata_kernel_summary_plan_bceb590f_k5693a557", k_strata_kernel_summary_plan_bceb590f_k5693a557__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k6916f420__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k6916f420() -> Arc<String> { __nm_konst(2402711087137201005u64, "k_strata_kernel_summary_plan_bceb590f_k6916f420", k_strata_kernel_summary_plan_bceb590f_k6916f420__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k7d579822__nm_init() -> Arc<String> {
return Arc::new(String::from("summary "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k7d579822() -> Arc<String> { __nm_konst(195080251209653884u64, "k_strata_kernel_summary_plan_bceb590f_k7d579822", k_strata_kernel_summary_plan_bceb590f_k7d579822__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k7df99bf7__nm_init() -> Arc<String> {
return Arc::new(String::from(" records"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k7df99bf7() -> Arc<String> { __nm_konst(13588789360561411887u64, "k_strata_kernel_summary_plan_bceb590f_k7df99bf7", k_strata_kernel_summary_plan_bceb590f_k7df99bf7__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k946618e5__nm_init() -> Arc<String> {
return Arc::new(String::from("read the records the index of "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k946618e5() -> Arc<String> { __nm_konst(17892513361051695084u64, "k_strata_kernel_summary_plan_bceb590f_k946618e5", k_strata_kernel_summary_plan_bceb590f_k946618e5__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k9a6580e8__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_summary_plan_bceb590f_k9a6580e8() -> Arc<Vec<Arc<String>>> { __nm_konst(3584977606477986372u64, "k_strata_kernel_summary_plan_bceb590f_k9a6580e8", k_strata_kernel_summary_plan_bceb590f_k9a6580e8__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_k9be6ff4f__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a maintained summary"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_k9be6ff4f() -> Arc<String> { __nm_konst(3300154394258700049u64, "k_strata_kernel_summary_plan_bceb590f_k9be6ff4f", k_strata_kernel_summary_plan_bceb590f_k9be6ff4f__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ka32ca699__nm_init() -> Arc<String> {
return Arc::new(String::from("records read: 0"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_ka32ca699() -> Arc<String> { __nm_konst(14442034019078783308u64, "k_strata_kernel_summary_plan_bceb590f_ka32ca699", k_strata_kernel_summary_plan_bceb590f_ka32ca699__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ka64ede2a__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the reader holds no role of its audience")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_ka64ede2a() -> Tstd_Option_ac72a09a { __nm_konst(9856933403853840277u64, "k_strata_kernel_summary_plan_bceb590f_ka64ede2a", k_strata_kernel_summary_plan_bceb590f_ka64ede2a__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ka8e48297__nm_init() -> Arc<String> {
return Arc::new(String::from("refused with "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_ka8e48297() -> Arc<String> { __nm_konst(1262219541504919278u64, "k_strata_kernel_summary_plan_bceb590f_ka8e48297", k_strata_kernel_summary_plan_bceb590f_ka8e48297__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_kd17b7014__nm_init() -> Arc<String> {
return Arc::new(String::from("scan "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_kd17b7014() -> Arc<String> { __nm_konst(13228715758833110732u64, "k_strata_kernel_summary_plan_bceb590f_kd17b7014", k_strata_kernel_summary_plan_bceb590f_kd17b7014__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ke064baf4__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_ke064baf4() -> Arc<String> { __nm_konst(17235871533516793133u64, "k_strata_kernel_summary_plan_bceb590f_ke064baf4", k_strata_kernel_summary_plan_bceb590f_ke064baf4__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ke44011fc__nm_init() -> Arc<String> {
return Arc::new(String::from("read summary "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_ke44011fc() -> Arc<String> { __nm_konst(2987384190323744738u64, "k_strata_kernel_summary_plan_bceb590f_ke44011fc", k_strata_kernel_summary_plan_bceb590f_ke44011fc__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_ke46d4e7d__nm_init() -> Tstd_Option_987ee14d {
return Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_ke46d4e7d() -> Tstd_Option_987ee14d { __nm_konst(5563260859961157392u64, "k_strata_kernel_summary_plan_bceb590f_ke46d4e7d", k_strata_kernel_summary_plan_bceb590f_ke46d4e7d__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_kec687b1e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("no such tenant")); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_plan_bceb590f_kec687b1e() -> Arc<Vec<Arc<String>>> { __nm_konst(2033002998262113586u64, "k_strata_kernel_summary_plan_bceb590f_kec687b1e", k_strata_kernel_summary_plan_bceb590f_kec687b1e__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_kf4df081b__nm_init() -> Arc<String> {
return Arc::new(String::from(": ready, built at schema version "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_kf4df081b() -> Arc<String> { __nm_konst(15435874404385418628u64, "k_strata_kernel_summary_plan_bceb590f_kf4df081b", k_strata_kernel_summary_plan_bceb590f_kf4df081b__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_kf55111da__nm_init() -> Arc<String> {
return Arc::new(String::from(" not used: "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_kf55111da() -> Arc<String> { __nm_konst(11705783281660826034u64, "k_strata_kernel_summary_plan_bceb590f_kf55111da", k_strata_kernel_summary_plan_bceb590f_kf55111da__nm_init) }

pub fn k_strata_kernel_summary_plan_bceb590f_l_0(mut cp_124: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_124; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_plan_bceb590f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1(mut cp_2: Tstrata_types_State, mut cp_5: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_7: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut x_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_19: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_20: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_26: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_27: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_29: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut x_30: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_36: u8 = 0u8;
let mut v_37: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_38: u8 = 0u8;
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut r_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: u64 = 0u64;
let mut t_54: Big = Big::default();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Big = Big::default();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_68: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_69: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut v_70: Arc<String> = Arc::new(String::new());
let mut t_71: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_79: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut r_80: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut t_81: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut x_82: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: u32 = 0u32;
let mut t_89: u32 = 0u32;
let mut t_90: Big = Big::default();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: u32 = 0u32;
let mut t_102: Big = Big::default();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut x_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_109: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Big = Big::default();
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut r_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_123 = k_strata_kernel_summary_plan_bceb590f_kec687b1e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0;
x_4 = v_3.f_5.clone();
x_6 = cp_5.f_0.clone();
x_7 = cp_5.f_1.clone();
x_8 = cp_5.f_2.clone();
x_9 = a0.f_1;
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_44a7418e_u(t_10, x_4.f_8.clone(), x_6.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_12 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_13 = k_strata_kernel_summary_plan_bceb590f_k6916f420();
t_14 = __nm_cat(t_13, &*{x_6.f_0});
r_122 = { let mut __t = t_12; let __v = t_14; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_15 = __f0;
x_16 = k_strata_kernel_summary_key_fbce29db_u(x_6.f_0, x_7.f_0);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_summary_declared_36903441(x_4.clone());
t_19 = k_std_map_get_fde456ee_u(t_17, t_18, x_16.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
t_20 = k_strata_kernel_summary_plan_bceb590f_k208a0929();
t_21 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_22 = k_strata_kernel_summary_plan_bceb590f_k9be6ff4f();
t_23 = __nm_cat(x_16, &*{t_22});
t_24 = { let mut __t = t_21; let __v = t_23; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_80 = Tstd_Tuple2_cb990376 { f_0: t_20, f_1: t_24 };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_25 = __f0;
x_26 = v_25.f_2.clone();
{ let __nm_s = v_3.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_29 = k_strata_kernel_summary_plan_bceb590f_ke46d4e7d();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_29 = k_std_map_get_38819e79_u(t_28, v_27, x_16.clone());
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = k_strata_kernel_summary_served_key_98acb0bd_u(x_4.clone(), cp_5);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_46 = k_strata_kernel_summary_plan_bceb590f_k2ee720e6();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0;
t_33 = k_strata_kernel_summary_in_audience_17598c2d_u(v_3, x_26, x_9.clone());
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
r_45 = k_strata_kernel_summary_plan_bceb590f_ka64ede2a();
} else {
t_35 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_4.clone(), v_25);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_36 = __f0;
{ let __nm_s = x_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_40 = k_strata_kernel_summary_plan_bceb590f_k46b80176();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_37 = __f0.clone();
t_38 = ((v_37.f_1) ^ (1u8));
if (t_38) != 0 {
r_39 = k_strata_kernel_summary_plan_bceb590f_k14981c61();
} else {
r_39 = k_strata_kernel_summary_plan_bceb590f_k0cdc5d61();
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_40;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_summary_plan_bceb590f_k53e4e8fd();
t_43 = __nm_cat(t_42, &*{v_41});
r_44 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_69 = k_strata_kernel_summary_plan_bceb590f_k5693a557();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_49 = k_strata_kernel_summary_plan_bceb590f_ke44011fc();
t_50 = __nm_cat(t_49, &*{x_16});
t_51 = k_strata_kernel_summary_plan_bceb590f_kf4df081b();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = v_47.f_0.f_0;
t_54 = __nm_bofu(((t_53) as u128));
t_55 = __nm_bdec(t_54);
t_56 = __nm_cat(t_52, &*{t_55});
t_57 = k_strata_kernel_summary_plan_bceb590f_k1a8c3718();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_std_map_size_cea9dac4(v_47.f_2);
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = k_strata_kernel_summary_plan_bceb590f_ke064baf4();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = { let mut __t = t_48; let __v = t_63; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_65 = k_strata_kernel_summary_plan_bceb590f_ka32ca699();
t_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_67 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_66)) };
t_68 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
r_69 = Tstd_Tuple2_cb990376 { f_0: t_67, f_1: t_68 };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_69;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_70 = __f0;
t_71 = k_strata_kernel_summary_plan_bceb590f_k208a0929();
t_72 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_73 = k_strata_kernel_summary_plan_bceb590f_k7d579822();
t_74 = __nm_cat(t_73, &*{x_16});
t_75 = k_strata_kernel_summary_plan_bceb590f_kf55111da();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_76, &*{v_70});
t_78 = { let mut __t = t_72; let __v = t_77; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_79 = Tstd_Tuple2_cb990376 { f_0: t_71, f_1: t_78 };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_80.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
t_81 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_9)) };
x_82 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_4, v_15.clone(), x_8, t_81);
t_83 = k_strata_kernel_summary_plan_bceb590f_kd17b7014();
t_84 = v_15.f_1.f_0;
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = k_strata_kernel_summary_plan_bceb590f_k22301fbe();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_89 = (t_88).wrapping_add(1u32);
if ((((t_89) < (t_88)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.plan", &*{Arc::new(String::from("u32 overflow"))});
} else {
}
t_90 = __nm_bofu(((t_89) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(t_87, &*{t_91});
t_93 = k_strata_kernel_summary_plan_bceb590f_k7df99bf7();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = { let mut __t = r_80.f_1.clone(); let __v = t_94; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_96 = k_strata_kernel_summary_plan_bceb590f_ka8e48297();
t_97 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_kernel_summary_plan_bceb590f_k2660e623();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_102 = __nm_bofu(((t_101) as u128));
t_103 = __nm_bdec(t_102);
t_104 = __nm_cat(t_100, &*{t_103});
t_105 = k_strata_kernel_summary_plan_bceb590f_k7df99bf7();
t_106 = __nm_cat(t_104, &*{t_105});
x_107 = { let mut __t = t_95; let __v = t_106; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
{ let __nm_s = x_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
r_119 = x_107;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_119 = x_107;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_108 = __f0;
v_109 = __f1;
t_110 = k_strata_kernel_summary_plan_bceb590f_k946618e5();
t_111 = __nm_cat(t_110, &*{v_108.f_0});
t_112 = k_strata_kernel_summary_plan_bceb590f_k2074df2d();
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = __nm_bofu(((({v_109}.len() as u64)) as u128));
t_115 = __nm_bdec(t_114);
t_116 = __nm_cat(t_113, &*{t_115});
t_117 = k_strata_kernel_summary_plan_bceb590f_k300a073a();
t_118 = __nm_cat(t_116, &*{t_117});
r_119 = { let mut __t = r_80.f_1; let __v = t_118; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_119;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_120 = __f0;
r_121 = v_120;
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
_ => {
__nm_trap();
}
}
}
return r_123;
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> u8 { k_strata_kernel_summary_same_groups_7db59c8d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> u8>) };
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
return k_std_Map_eq_9fcea270_u(t_2, t_3, cp_1.f_2, a0.f_2);
}

pub fn k_strata_kernel_summary_schema_change_need_46481072(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_summary_schema_change_need_46481072_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_0(mut cp_31: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; let __c1 = cp_31; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_summary_schema_change_need_46481072_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_14: Tstrata_types_TenantSchema, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_3: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_12: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_16: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_17: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Arc<String> = Arc::new(String::new());
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut x_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_29: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_30: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_3 = k_strata_kernel_summary_declared_36903441(cp_2.clone());
t_4 = k_std_map_entries_0733fae9(t_3);
t_5 = a0;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.schema_change_needs");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(t_6.f_0.clone())) };
x_12 = k_std_set_insert_cc1161f9_u(t_10, t_5, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_summary_declared_36903441(cp_14.clone());
t_16 = k_std_map_get_fde456ee_u(t_13, t_15, t_6.f_0);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_14.clone(), v_17.clone());
t_19 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_2.clone(), t_6.f_1.clone());
t_20 = __nm_seq(&*{t_18}, &*{t_19});
t_21 = k_strata_kernel_summary_eligibility_aee1c6dd_u(cp_14.clone(), v_17);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_22 = __f0;
r_24 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_23 = __f0;
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_25 = ((t_20) & (r_24));
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
if (x_26) != 0 {
r_30 = x_12;
} else {
t_27 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_28 = t_6.f_1.f_0;
t_29 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_28.f_1)) };
r_30 = k_std_set_insert_cc1161f9_u(t_27, x_12, t_29);
}
t_5 = r_30;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_summary_served_key_98acb0bd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_served_key_98acb0bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a>) };
}

fn k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4() -> Tstd_Option_ac72a09a { __nm_konst(12373156112023493441u64, "k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4", k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4__nm_init) }

fn k_strata_kernel_summary_served_key_98acb0bd_k38bac27f__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_k38bac27f() -> Tstd_Option_414b82b7 { __nm_konst(6614778841324559011u64, "k_strata_kernel_summary_served_key_98acb0bd_k38bac27f", k_strata_kernel_summary_served_key_98acb0bd_k38bac27f__nm_init) }

pub fn k_strata_kernel_summary_served_key_98acb0bd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_7: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_8: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_14: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_15: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_16: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut v_18: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut r_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_44a7418e_u(t_2, cp_1.f_8, a0.f_0.clone());
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_33 = k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_4 = __f0;
{ let __nm_s = v_4.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_32 = k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_summary_served_key_98acb0bd_k38bac27f();
t_7 = t_6;
t_9 = 0u64;
t_10 = (v_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.summary.served_key");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = v_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_12 = k_strata_types_AggregateId_eq_ff20ac64_u(t_8.f_0.clone(), a0.f_1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_8)) };
} else {
r_13 = k_strata_kernel_summary_served_key_98acb0bd_k38bac27f();
}
r_15 = r_13;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_15;
t_9 = (t_9).wrapping_add(1u64);
}
x_16 = t_7;
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_31 = k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_17 = __f0;
{ let __nm_s = v_17.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_30 = k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_18 = __f0;
t_19 = k_std_map_size_233cef1c(a0.f_2);
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = k_std_map_size_eae46d86(a0.f_3);
t_23 = Big::S(0i64);
t_24 = __nm_beq(t_22, t_23);
t_25 = ((t_21) & (t_24));
if (t_25) != 0 {
t_26 = a0.f_0.f_0;
t_27 = a0.f_1.f_0;
t_28 = k_strata_kernel_summary_key_fbce29db_u(t_26, t_27);
r_29 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_28)) };
} else {
r_29 = k_strata_kernel_summary_served_key_98acb0bd_k2732f6b4();
}
r_30 = r_29;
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
return r_33;
}

pub fn k_strata_kernel_transition_needs_dd0853ce(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_needs_dd0853ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_transition_needs_dd0853ce_kfac5e071__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_needs_dd0853ce_kfac5e071() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(2527069084568019545u64, "k_strata_kernel_transition_needs_dd0853ce_kfac5e071", k_strata_kernel_transition_needs_dd0853ce_kfac5e071__nm_init) }

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0(mut cp_1: Tstd_Option_7beab53f, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_6: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_7: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_16: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_18: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_36: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_37: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_41: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_51: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_52: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_54: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_56: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_58: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_62: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_65: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_69: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_73: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_74: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_75: Arc<String> = Arc::new(String::new());
let mut v_76: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_78: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_79: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_80: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_82: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_83: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_84: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_87: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_88: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_91: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_94: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_95: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_98: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_99: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_101: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_102: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_103: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_104: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_106: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_107: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_112: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_113: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_115: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_116: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_118: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_119: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_120: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_121: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_122: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_123: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_130: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_131: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_132: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_133: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_134: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_135: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_136: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_137: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_138: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_140: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_141: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_142: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_143: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_144: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_145: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_146: u64 = 0u64;
let mut v_147: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_148: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_149: Arc<String> = Arc::new(String::new());
let mut t_150: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_151: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_152: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_154: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_156: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_158: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_159: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_162: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_163: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_164: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_165: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_166: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_170: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_171: Big = Big::default();
let mut t_172: u32 = 0u32;
let mut t_173: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_174: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_175: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_176: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_177: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_178: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_180: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_181: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_183: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_184: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_185: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_186: u64 = 0u64;
let mut v_187: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_188: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_189: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_190: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_191: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_192: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_193: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_195: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_196: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_197: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_198: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_199: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_200: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_201: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
r_201 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_2 = __f0;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = v_2.clone();
t_10 = 0u64;
t_11 = (v_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_5[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_transition_apply_change_fec3a354_u(t_8, t_9);
t_8 = t_13.f_1;
t_10 = (t_10).wrapping_add(1u64);
}
x_14 = t_8;
t_15 = k_strata_kernel_transition_touched_objects_1e17e29f_u(v_2.clone(), v_5.clone());
x_16 = k_std_set_elements_f0e6db89(t_15);
x_17 = k_std_set_empty_e303dcfe();
t_18 = x_17;
t_20 = 0u64;
t_21 = (x_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_16[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_72d7be2b_u(t_25, v_2.f_1.clone(), t_19.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_39 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0;
t_28 = k_std_map_values_e3472a93(v_27.f_2);
t_29 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = k_strata_kernel_types_FieldType_ref_target_01044950(t_31.f_2);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_38 = t_30;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_36 = __f0;
t_37 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_36.f_0)) };
r_38 = { let mut __t = t_30; let __v = t_37; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
r_39 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_72d7be2b_u(t_40, x_14.f_1.clone(), t_19.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_42 = __f0;
t_43 = k_std_map_values_e3472a93(v_42.f_2);
t_44 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
t_50 = k_strata_kernel_types_FieldType_ref_target_01044950(t_46.f_2);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_53 = t_45;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_51 = __f0;
t_52 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_51.f_0)) };
r_53 = { let mut __t = t_45; let __v = t_52; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_45 = r_53;
t_47 = (t_47).wrapping_add(1u64);
}
r_54 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_55 = k_std_array_concat_9cd32787_u(r_39, r_54);
t_56 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_19)) };
t_57 = { let mut __t = t_55; let __v = t_56; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_58 = k_std_set_of_array_e6506419_u(t_24, t_57);
t_18 = k_std_set_union_14dbc0a2_u(t_23, t_18, t_58);
t_20 = (t_20).wrapping_add(1u64);
}
x_59 = t_18;
t_60 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_61 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_5.clone());
t_63 = k_std_set_of_array_e6506419_u(t_61, t_62);
x_64 = k_std_set_union_14dbc0a2_u(t_60, x_59, t_63);
x_65 = k_strata_kernel_summary_schema_change_need_46481072_u(v_2, x_14, x_64);
r_200 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_5, x_65);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
v_71 = __f3.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_87 = __f0.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_88 = __f0.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = k_std_set_empty_e303dcfe();
r_200 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2, t_91, v_89, v_90);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
v_95 = __f3.clone();
t_96 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_97 = k_std_set_empty_e303dcfe();
t_98 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_92.clone(), v_93.clone())) };
x_99 = k_std_set_insert_cc1161f9_u(t_96, t_97, t_98);
t_100 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_101 = k_std_set_empty_e303dcfe();
t_102 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_92.clone(), v_93.clone())) };
t_103 = k_std_set_insert_cc1161f9_u(t_100, t_101, t_102);
x_104 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2.clone(), t_103, v_92.clone(), v_94);
t_105 = k_strata_kernel_computed_dependents_75365040_u(v_2, v_92);
t_106 = x_104;
t_108 = 0u64;
t_109 = (t_105.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_105[__nm_ix(t_108)].clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_112 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_93.clone())) };
t_113 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_107.f_0, t_107.f_1, t_112)) };
t_106 = k_std_set_insert_cc1161f9_u(t_111, t_106, t_113);
t_108 = (t_108).wrapping_add(1u64);
}
r_200 = t_106;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
v_116 = __f2.clone();
t_117 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_118 = k_std_set_empty_e303dcfe();
t_119 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_114.clone(), v_115.clone())) };
x_120 = k_std_set_insert_cc1161f9_u(t_117, t_118, t_119);
t_121 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_2, v_114);
t_122 = x_120;
t_124 = 0u64;
t_125 = (t_121.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_121[__nm_ix(t_124)].clone();
t_127 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_128 = t_123.f_0.f_0;
t_129 = t_123.f_1.f_0;
t_130 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_115.clone())) };
t_131 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_128, t_129, t_130)) };
t_122 = k_std_set_insert_cc1161f9_u(t_127, t_122, t_131);
t_124 = (t_124).wrapping_add(1u64);
}
r_200 = t_122;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
v_134 = __f2.clone();
v_135 = __f3.clone();
v_136 = __f4.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_138 = k_std_set_empty_e303dcfe();
t_139 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_140 = k_strata_kernel_erasure_needs_89af55e5_u(v_2, a0);
t_141 = k_std_set_of_array_e6506419_u(t_139, t_140);
r_200 = k_std_set_union_14dbc0a2_u(t_137, t_138, t_141);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
v_144 = __f2.clone();
v_145 = __f3.clone();
v_146 = __f4.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
t_150 = k_std_set_empty_e303dcfe();
r_200 = k_strata_kernel_operations_needs_ab004dea_u(v_2, v_147, v_148, t_150);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_151 = __f0.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_152 = __f0.clone();
r_200 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
t_155 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_156 = k_std_set_empty_e303dcfe();
t_157 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_158 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_153, v_154);
t_159 = k_std_set_of_array_e6506419_u(t_157, t_158);
r_200 = k_std_set_union_14dbc0a2_u(t_155, t_156, t_159);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_160 = __f0.clone();
v_161 = __f1.clone();
t_162 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_163 = k_std_set_empty_e303dcfe();
t_164 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_165 = k_strata_kernel_retention_needs_28aea3e9_u(v_2, a0);
t_166 = k_std_set_of_array_e6506419_u(t_164, t_165);
r_200 = k_std_set_union_14dbc0a2_u(t_162, t_163, t_166);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_170 = k_std_set_empty_e303dcfe();
t_171 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_171.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_171.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_172 = ((__nm_btos(t_171)) as u32);
t_173 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_167, v_168, t_172)) };
r_200 = k_std_set_insert_cc1161f9_u(t_169, t_170, t_173);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
v_176 = __f2.clone();
t_177 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_178 = k_std_set_empty_e303dcfe();
t_179 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_180 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_181 = k_strata_kernel_holds_intent_of_c57e0e9d(v_174);
t_182 = k_strata_kernel_transition_needs_dd0853ce_u(t_180, t_181);
t_183 = k_std_set_of_array_e6506419_u(t_179, t_182);
r_200 = k_std_set_union_14dbc0a2_u(t_177, t_178, t_183);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
v_186 = __f2.clone();
v_187 = __f3.clone();
t_188 = k_strata_kernel_holds_needs_of_f44f386c_u(v_2.clone(), v_184);
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_196 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_189 = __f0;
t_190 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_191 = k_std_set_empty_e303dcfe();
t_192 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_193 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_194 = k_strata_kernel_transition_needs_dd0853ce_u(t_193, v_189);
t_195 = k_std_set_of_array_e6506419_u(t_192, t_194);
r_196 = k_std_set_union_14dbc0a2_u(t_190, t_191, t_195);
}
_ => {
__nm_trap();
}
}
}
r_200 = r_196;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_197 = __f0.clone();
v_198 = __f1.clone();
v_199 = __f2.clone();
r_200 = k_std_set_empty_e303dcfe();
}
_ => {
__nm_trap();
}
}
}
r_201 = k_std_set_elements_51b64cf8(r_200);
}
_ => {
__nm_trap();
}
}
}
return r_201;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(7571499597105050544u64, "k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9", k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9__nm_init) }

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_6: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_7: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_35: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_37: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_38: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_40: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_41: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_50: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_51: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_52: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_56: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_57: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_58: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_59: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_60: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_61: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_63: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_64: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_65: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_66: u64 = 0u64;
let mut v_67: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_68: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_69: Arc<String> = Arc::new(String::new());
let mut v_70: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_72: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_73: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_78: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_79: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_81: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_82: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_83: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_84: u64 = 0u64;
let mut v_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_86: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_87: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_88: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_92: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_93 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_29 = __f0;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_30 = __f0;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
t_37 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_2.clone(), v_33.clone(), v_34);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_53 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_38 = __f0;
t_39 = k_std_map_entries_53c3aff2(v_35);
t_40 = v_38.f_6;
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_39[__nm_ix(t_42)].clone();
t_45 = k_strata_kernel_types_Value_is_null_1f043704(t_41.f_1.clone());
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_49 = k_std_map_insert_a112722b_u(t_47, t_40, t_41.f_0, t_41.f_1);
} else {
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_49 = k_std_map_remove_2e3a8cee_u(t_48, t_40, t_41.f_0);
}
t_40 = r_49;
t_42 = (t_42).wrapping_add(1u64);
}
x_50 = t_40;
x_51 = k_std_set_empty_e303dcfe();
t_52 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2.f_5, x_51, v_33, x_50);
r_53 = k_std_set_elements_51b64cf8(t_52);
}
_ => {
__nm_trap();
}
}
}
r_92 = r_53;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
v_60 = __f3;
v_61 = __f4;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_62 = __f0;
v_63 = __f1;
v_64 = __f2;
v_65 = __f3;
v_66 = __f4;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_67 = __f0;
v_68 = __f1;
v_69 = __f2;
r_92 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_2, v_67, v_68);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_70 = __f0;
r_92 = k_strata_kernel_ledger_intent_needs_b95cc166_u(v_2.f_0, v_70);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_71 = __f0;
r_92 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(v_2.f_0, v_71);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
r_92 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_72, v_73);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_74 = __f0;
v_75 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_76 = __f0;
v_77 = __f1;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
t_81 = k_strata_kernel_holds_intent_of_c57e0e9d(v_78);
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, t_81);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
t_86 = k_strata_kernel_holds_needs_of_f44f386c_u(v_2.f_5, v_82);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_88 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_87 = __f0;
r_88 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, v_87);
}
_ => {
__nm_trap();
}
}
}
r_92 = r_88;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_89 = __f0;
v_90 = __f1;
v_91 = __f2;
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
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
return r_93;
}

