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
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_segments_cyc_1::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_299: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_299; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_3: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_2: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_7: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_13: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_14: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_17: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_18: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_29: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_30: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_31: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_40: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut r_56: u8 = 0u8;
let mut t_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_58: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_59: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_61: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_64: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_65: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_66: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_67: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_68: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_69: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_70: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_71: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_72: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_77: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_82: u8 = 0u8;
let mut r_83: u8 = 0u8;
let mut x_84: u8 = 0u8;
let mut t_85: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_89: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_90: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_91: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_93: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_94: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_95: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_96: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_98: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_101: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_102: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_103: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_104: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_105: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_106: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_107: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_108: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_109: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_110: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_111: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_112: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_113: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_114: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_115: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_118: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_119: u8 = 0u8;
let mut r_120: u8 = 0u8;
let mut x_121: u8 = 0u8;
let mut t_122: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_124: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_125: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_126: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_127: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_128: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_131: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_132: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_133: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_138: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_141: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_142: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_143: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_144: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_145: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_146: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_147: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_149: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_150: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_151: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_152: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_154: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_155: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_156: u8 = 0u8;
let mut r_157: u8 = 0u8;
let mut x_158: u8 = 0u8;
let mut t_159: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_160: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_161: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_162: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_163: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_164: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_165: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_166: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_167: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_170: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_174: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_176: u8 = 0u8;
let mut t_180: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_181: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_182: u8 = 0u8;
let mut t_183: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_186: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_187: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_188: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_189: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_190: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_191: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_194: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_195: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_199: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_200: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_201: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_202: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_203: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_204: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_205: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_206: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_208: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_209: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut t_213: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_219: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_220: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_221: u8 = 0u8;
let mut t_222: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_223: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_225: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_226: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_227: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_228: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_229: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_230: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_231: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_232: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_233: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_234: u8 = 0u8;
let mut t_235: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut t_241: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_244: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_245: u64 = 0u64;
let mut v_246: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_247: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_248: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_249: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_250: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_251: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_252: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_253: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_254: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_255: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_256: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_257: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_258: Arc<str> = Arc::<str>::from("");
let mut v_259: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_260: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_261: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_262: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_263: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_264: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_265: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_266: u64 = 0u64;
let mut v_267: Arc<str> = Arc::<str>::from("");
let mut r_268: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_269: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_270: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_271: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_272: u64 = 0u64;
let mut t_273: u64 = 0u64;
let mut t_278: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_279: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_280: u8 = 0u8;
let mut t_281: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_282: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_283: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_284: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_285: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_286: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_287: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_288: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_291: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_295: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_296: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_297: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_298: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_segments_changes_14599c0f(a0.clone());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_6 = Tstd_Tuple2_a9e8399a { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (cp_3.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = cp_3[__nm_ix(t_9)].clone();
x_13 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_12.clone(), t_8.clone());
t_14 = k_std_set_empty_1d526e9c();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_16 = Tstd_Tuple2_8a3fb8e3 { f_0: t_14, f_1: t_15 };
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = t_18.f_0.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_23 = t_18.f_1.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_1.clone();
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_26;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_1.clone();
r_29 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_31 = t_17.f_0.clone();
t_32 = t_17.f_1.clone();
r_232 = Tstd_Tuple2_8a3fb8e3 { f_0: t_31, f_1: t_32 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_33 = __f0.clone();
t_34 = t_8.f_2.clone();
t_35 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_33.clone(), t_34);
if (t_35) != 0 {
t_36 = t_18.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_56 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
t_38 = t_18.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
x_40 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_37, v_39);
t_41 = x_13.f_1.clone();
t_52 = { let __c0 = t_8.f_9.clone(); let __c1 = x_13.f_0.clone(); let __c2 = x_13.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_42(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_53 = k_std_set_elements_78e553b6(x_40);
t_54 = k_std_array_any_5fb98682_u(t_52, t_53);
r_55 = ((t_41) | (t_54));
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
if (r_56) != 0 {
t_57 = t_18.f_0.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_58 = t_18.f_1.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_70 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_59 = __f0.clone();
t_60 = t_8.f_9.clone();
t_61 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_59.clone(), t_60);
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_69 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_64 = t_17.f_0.clone();
t_65 = t_8.f_0.clone();
t_66 = v_59.f_0.clone();
t_67 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_66)) };
t_68 = Tstrata_kernel_segments_Target { f_0: t_65, f_1: v_62, f_2: t_67 };
r_69 = k_std_set_insert_4f68949e_u(t_63, t_64, t_68);
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = t_18.f_0.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = x_71;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_73 = __f0.clone();
t_74 = t_8.f_9.clone();
t_75 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_73, t_74);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_90 = x_71;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_76 = __f0.clone();
t_77 = t_18.f_1.clone();
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_78 = __f0.clone();
t_79 = t_8.f_9.clone();
t_80 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_78, t_79);
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_82 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_81 = __f0.clone();
r_82 = k_strata_types_PrincipalId_eq_f32e258b_u(v_81, v_76.clone());
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
if (x_84) != 0 {
r_89 = x_71;
} else {
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_86 = t_8.f_0.clone();
t_87 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_88 = Tstrata_kernel_segments_Target { f_0: t_86, f_1: v_76, f_2: t_87 };
r_89 = k_std_set_insert_4f68949e_u(t_85, x_71, t_88);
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
t_92 = t_17.f_1.clone();
r_191 = Tstd_Tuple2_8a3fb8e3 { f_0: r_91, f_1: t_92 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_93 = __f0.clone();
t_94 = t_18.f_1.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_95 = t_18.f_1.clone();
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_107 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_96 = __f0.clone();
t_97 = t_8.f_9.clone();
t_98 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_96.clone(), t_97);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_106 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_99 = __f0.clone();
t_100 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_101 = t_17.f_0.clone();
t_102 = t_8.f_0.clone();
t_103 = v_96.f_0.clone();
t_104 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_103)) };
t_105 = Tstrata_kernel_segments_Target { f_0: t_102, f_1: v_99, f_2: t_104 };
r_106 = k_std_set_insert_4f68949e_u(t_100, t_101, t_105);
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
x_108 = r_107;
t_109 = t_18.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = x_108;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_110 = __f0.clone();
t_111 = t_8.f_9.clone();
t_112 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_110, t_111);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_127 = x_108;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_113 = __f0.clone();
t_114 = t_18.f_1.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_120 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_115 = __f0.clone();
t_116 = t_8.f_9.clone();
t_117 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_115, t_116);
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_119 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_118 = __f0.clone();
r_119 = k_strata_types_PrincipalId_eq_f32e258b_u(v_118, v_113.clone());
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
if (x_121) != 0 {
r_126 = x_108;
} else {
t_122 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_123 = t_8.f_0.clone();
t_124 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_125 = Tstrata_kernel_segments_Target { f_0: t_123, f_1: v_113, f_2: t_124 };
r_126 = k_std_set_insert_4f68949e_u(t_122, x_108, t_125);
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
t_129 = t_17.f_1.clone();
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_128, f_1: t_129 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_130 = __f0.clone();
x_131 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_93, v_130.clone());
t_132 = t_18.f_1.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_144 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_133 = __f0.clone();
t_134 = t_8.f_9.clone();
t_135 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_133.clone(), t_134);
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_143 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_136 = __f0.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_138 = t_17.f_0.clone();
t_139 = t_8.f_0.clone();
t_140 = v_133.f_0.clone();
t_141 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_140)) };
t_142 = Tstrata_kernel_segments_Target { f_0: t_139, f_1: v_136, f_2: t_141 };
r_143 = k_std_set_insert_4f68949e_u(t_137, t_138, t_142);
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
t_146 = t_18.f_0.clone();
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_165 = x_145;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_147 = __f0.clone();
t_148 = t_8.f_9.clone();
t_149 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_147, t_148);
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_164 = x_145;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_150 = __f0.clone();
t_151 = t_18.f_1.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_157 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_152 = __f0.clone();
t_153 = t_8.f_9.clone();
t_154 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_152, t_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_155 = __f0.clone();
r_156 = k_strata_types_PrincipalId_eq_f32e258b_u(v_155, v_150.clone());
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
if (x_158) != 0 {
r_163 = x_145;
} else {
t_159 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_160 = t_8.f_0.clone();
t_161 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_162 = Tstrata_kernel_segments_Target { f_0: t_160, f_1: v_150, f_2: t_161 };
r_163 = k_std_set_insert_4f68949e_u(t_159, x_145, t_162);
}
r_164 = r_163;
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
t_166 = x_13.f_2.clone();
t_167 = k_std_map_entries_72674ccf(t_166);
t_168 = t_17.f_1.clone();
t_169 = t_168;
t_171 = 0u64;
t_172 = (t_167.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = t_167[__nm_ix(t_171)].clone();
t_174 = t_170.f_1.clone();
t_175 = t_174.f_0.clone();
t_176 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_175, v_33.clone());
if (t_176) != 0 {
t_180 = { let __c0 = t_174.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_177(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_181 = k_std_set_elements_78e553b6(x_131.clone());
t_182 = k_std_array_any_5fb98682_u(t_180, t_181);
if (t_182) != 0 {
t_183 = t_8.f_0.clone();
t_184 = t_8.f_2.clone();
t_185 = t_170.f_0.clone();
t_186 = v_130.f_0.clone();
t_187 = Tstrata_kernel_segments_Referencing { f_0: t_183, f_1: t_184, f_2: t_185, f_3: t_186 };
r_188 = { let mut __t = t_169; let __v = t_187; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_188 = t_169;
}
r_189 = r_188;
} else {
r_189 = t_169;
}
t_169 = r_189;
t_171 = (t_171).wrapping_add(1u64);
}
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_165, f_1: t_169 };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
__nm_trap();
}
}
}
r_194 = r_191;
} else {
t_192 = t_17.f_0.clone();
t_193 = t_17.f_1.clone();
r_194 = Tstd_Tuple2_8a3fb8e3 { f_0: t_192, f_1: t_193 };
}
r_231 = r_194;
} else {
t_195 = t_18.f_0.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_196 = t_17.f_0.clone();
t_197 = t_17.f_1.clone();
r_230 = Tstd_Tuple2_8a3fb8e3 { f_0: t_196, f_1: t_197 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_198 = __f0.clone();
t_199 = t_18.f_1.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_200 = t_17.f_0.clone();
t_201 = t_17.f_1.clone();
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_200, f_1: t_201 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_202 = __f0.clone();
x_203 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_198, v_202.clone());
t_204 = t_17.f_0.clone();
t_205 = x_13.f_2.clone();
t_206 = k_std_map_entries_72674ccf(t_205);
t_207 = t_17.f_1.clone();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_206.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_206[__nm_ix(t_210)].clone();
t_213 = t_209.f_1.clone();
t_214 = t_213.f_0.clone();
t_215 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_214, v_33.clone());
if (t_215) != 0 {
t_219 = { let __c0 = t_213.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_216(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_220 = k_std_set_elements_78e553b6(x_203.clone());
t_221 = k_std_array_any_5fb98682_u(t_219, t_220);
if (t_221) != 0 {
t_222 = t_8.f_0.clone();
t_223 = t_8.f_2.clone();
t_224 = t_209.f_0.clone();
t_225 = v_202.f_0.clone();
t_226 = Tstrata_kernel_segments_Referencing { f_0: t_222, f_1: t_223, f_2: t_224, f_3: t_225 };
r_227 = { let mut __t = t_208; let __v = t_226; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_227 = t_208;
}
r_228 = r_227;
} else {
r_228 = t_208;
}
t_208 = r_228;
t_210 = (t_210).wrapping_add(1u64);
}
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_204, f_1: t_208 };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_232;
t_19 = (t_19).wrapping_add(1u64);
}
x_233 = t_17;
t_234 = x_13.f_4.clone();
if (t_234) != 0 {
t_235 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_236 = t_235;
t_238 = 0u64;
t_239 = (a0.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = a0[__nm_ix(t_238)].clone();
t_241 = t_237.f_6.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_242 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
v_245 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
r_268 = { let mut __t = t_236; let __v = v_246; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_248 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_252 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_256 = __f0.clone();
v_257 = __f1.clone();
v_258 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
v_261 = __f2.clone();
v_262 = __f3.clone();
v_263 = __f4.clone();
v_264 = __f5.clone();
v_265 = __f6.clone();
v_266 = __f7.clone();
v_267 = __f8.clone();
r_268 = t_236;
}
_ => {
__nm_trap();
}
}
}
t_236 = r_268;
t_238 = (t_238).wrapping_add(1u64);
}
t_269 = x_233.f_0.clone();
t_270 = t_269;
t_272 = 0u64;
t_273 = (t_236.len() as u64);
'l_L_274: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_272) >= (t_273)) as u8)) != 0 {
break 'l_L_274;
} else {
}
t_271 = t_236[__nm_ix(t_272)].clone();
t_278 = { let __c0 = t_271.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_275(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_279 = k_std_set_elements_c3cea6e8(t_270.clone());
t_280 = k_std_array_any_4deb9a73_u(t_278, t_279);
if (t_280) != 0 {
r_285 = t_270;
} else {
t_281 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_282 = t_8.f_0.clone();
t_283 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_284 = Tstrata_kernel_segments_Target { f_0: t_282, f_1: t_271, f_2: t_283 };
r_285 = k_std_set_insert_4f68949e_u(t_281, t_270, t_284);
}
t_270 = r_285;
t_272 = (t_272).wrapping_add(1u64);
}
r_286 = t_270;
} else {
r_286 = x_233.f_0.clone();
}
x_287 = r_286;
x_288 = k_std_set_elements_c3cea6e8(x_287);
t_289 = t_7.f_0.clone();
t_290 = k_std_array_concat_85ba4464_u(t_289, x_288);
t_291 = t_7.f_1.clone();
t_292 = x_233.f_1.clone();
t_293 = k_std_array_concat_5dae7524_u(t_291, t_292);
t_7 = Tstd_Tuple2_a9e8399a { f_0: t_290, f_1: t_293 };
t_9 = (t_9).wrapping_add(1u64);
}
t_294 = t_7.f_0.clone();
t_295 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_296 = t_7.f_1.clone();
t_297 = k_std_set_of_array_dfdbf636_u(t_295, t_296);
t_298 = k_std_set_elements_605ceef8(t_297);
return Tstrata_kernel_segments_ChangePlan { f_0: t_294, f_1: t_298 };
}

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_98: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_98; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = a0; let __c1 = cp_96; let __c2 = cp_97; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_93: Tstrata_kernel_segments_Segment, mut cp_94: Tstrata_types_State, mut cp_95: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_93; let __c1 = cp_94; let __c2 = a0; let __c3 = cp_95; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_89: Tstrata_kernel_segments_Segment, mut cp_90: Tstrata_types_State, mut cp_91: Arc<Vec<Tstrata_types_Record>>, mut cp_92: Tstrata_types_Principal, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_89; let __c1 = cp_90; let __c2 = a0; let __c3 = cp_91; let __c4 = cp_92; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_State, mut cp_13: u32, mut cp_21: Arc<Vec<Tstrata_types_Record>>, mut cp_37: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u32 = 0u32;
let mut t_16: u8 = 0u8;
let mut r_17: u32 = 0u32;
let mut r_18: u32 = 0u32;
let mut x_19: u32 = 0u32;
let mut x_20: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut r_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut x_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_30: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_31: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_38: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_39: u8 = 0u8;
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_42: u32 = 0u32;
let mut t_43: u32 = 0u32;
let mut t_44: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: u32 = 0u32;
let mut x_47: u32 = 0u32;
let mut t_48: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_49: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u32 = 0u32;
let mut t_52: u32 = 0u32;
let mut t_53: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_54: u32 = 0u32;
let mut t_55: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_56: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u32 = 0u32;
let mut t_62: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_63: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_64: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_65: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_69: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_74: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_75: u32 = 0u32;
let mut t_76: u32 = 0u32;
let mut t_77: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_83: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_85: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_88: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
t_7 = cp_6.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, Arc::<str>::from("no such tenant"));
r_88 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
t_11 = cp_6.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: t_11 };
t_14 = (((cp_13) < (1u32)) as u8);
if (t_14) != 0 {
r_18 = 1u32;
} else {
t_15 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_16 = (((t_15) < (cp_13)) as u8);
if (t_16) != 0 {
r_17 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_17 = cp_13;
}
r_18 = r_17;
}
x_19 = r_18;
x_20 = __nm_bofu(((x_19) as u128));
x_22 = __nm_bofu((((cp_21.len() as u64)) as u128));
t_23 = __nm_blt(x_20.clone(), x_22.clone());
if (t_23) != 0 {
r_24 = x_20.clone();
} else {
r_24 = x_22.clone();
}
x_25 = r_24;
t_26 = Big::S(0i64);
t_27 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(x_25.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_26.clone()), x_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_28 = __nm_arr_slice("strata.kernel.segments.preview", cp_21.clone(), ((__nm_btos(t_26)) as u64), ((__nm_btos(x_25)) as u64));
t_29 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
t_30 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_29)) };
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_28[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_36 = __f0.clone();
t_38 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12.clone(), cp_37.clone(), t_32.clone(), a0.clone());
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_39 = __f0.clone();
if (v_39) != 0 {
t_40 = cp_5.f_9.clone();
t_41 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_32.clone(), t_40);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_42 = v_36.f_0.clone();
t_43 = v_36.f_1.clone();
t_44 = Tstd_Tuple2_135984bc { f_0: t_42, f_1: t_43 };
r_65 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_44)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_36.f_1.clone();
x_47 = (t_46).wrapping_add(1u32);
t_48 = k_strata_kernel_segments_evaluate_4531040b_u(cp_5.clone(), cp_6.clone(), t_32, v_45, a0.clone());
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_0.clone();
if (t_50) != 0 {
t_51 = v_36.f_0.clone();
t_52 = (t_51).wrapping_add(1u32);
t_53 = Tstd_Tuple2_135984bc { f_0: t_52, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_53)) };
} else {
t_54 = v_36.f_0.clone();
t_55 = Tstd_Tuple2_135984bc { f_0: t_54, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_55)) };
}
r_64 = r_56;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_57 = __f0.clone();
t_58 = v_57.f_0.clone();
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_60 = k_strata_types_ErrorKind_eq_2f326402_u(t_58, t_59);
if (t_60) != 0 {
t_61 = v_36.f_0.clone();
t_62 = Tstd_Tuple2_135984bc { f_0: t_61, f_1: x_47 };
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_62)) };
} else {
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_57)) };
}
r_64 = r_63;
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
r_69 = r_65;
} else {
t_66 = v_36.f_0.clone();
t_67 = v_36.f_1.clone();
t_68 = Tstd_Tuple2_135984bc { f_0: t_66, f_1: t_67 };
r_69 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_68)) };
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_31;
}
_ => {
__nm_trap();
}
}
}
t_31 = r_73;
t_33 = (t_33).wrapping_add(1u64);
}
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_74.f_1.clone();
t_77 = Tstrata_types_SegmentPreview { f_0: t_75, f_1: t_76 };
t_78 = __nm_blt(x_20.clone(), x_22);
if (t_78) != 0 {
t_79 = Big::S(1i64);
t_80 = __nm_bsub(x_20, t_79);
t_81 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_80.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_82 = cp_21[__nm_ix(((__nm_btos(t_80)) as u64))].clone();
t_83 = t_82.f_0.clone();
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_83)) };
} else {
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_85 = Tstd_Tuple2_2e484fb6 { f_0: t_77, f_1: r_84 };
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_85)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
return r_88;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_22: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_19: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_21: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_4 = { let mut __t = t_2; let __v = cp_3.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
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
t_12 = cp_3.f_9.clone();
t_13 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_8.clone(), t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_21 = t_7;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_16 = cp_3.f_0.clone();
t_17 = t_8.f_0.clone();
t_18 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_17)) };
t_19 = Tstrata_kernel_segments_Target { f_0: t_16, f_1: v_14, f_2: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_21 = k_std_array_concat_85ba4464_u(t_7, t_20);
}
_ => {
__nm_trap();
}
}
}
t_7 = r_21;
t_9 = (t_9).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_4, cp_5, t_7);
}

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_50: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_50; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_48: Tstrata_types_TenantState, mut cp_49: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_48; let __c1 = cp_49; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_10: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_18: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_8: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_12: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_13: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_21: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_31: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_44: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_45: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_4 = a0.f_1.clone();
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3, t_4, t_5, t_6);
t_8 = t_7.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_9 = __f0.clone();
t_11 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (cp_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = cp_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_17 = t_13.f_0.clone();
t_19 = k_strata_types_SegmentId_eq_70eafeff_u(t_17, cp_18.clone());
if (t_19) != 0 {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_13)) };
} else {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_22;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_23 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_24 = cp_18.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("no segment ")), &*(t_25));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_26);
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_27)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_4.clone();
t_30 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_29)) };
t_31 = k_std_map_singleton_ba3275ef_u(cp_18.clone(), t_30);
t_32 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_33 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_34 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_35 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_36 = { let mut __t = t_35; let __v = cp_18; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_37 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_38 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_39 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_40 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_41 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_42 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_43 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_44 = Tstrata_kernel_segments_SegmentWrite { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: t_36, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41, f_10: t_42, f_11: t_43 };
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_120: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_120; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_11: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_13: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_18: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_36: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_49: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_54: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_55: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_64: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_78: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_102: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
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
t_11 = t_10.f_2.clone();
t_12 = k_std_map_values_3b09f76e(t_11);
t_13 = t_10.f_0.clone();
t_14 = k_std_set_elements_78e553b6(t_13);
t_17 = { let __c0 = t_5.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_18 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_19 = 0u64;
t_20 = (t_14.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
{ let __v = (&*(t_17.clone()))(t_14[__nm_ix(t_19)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_18, __v); }
t_19 = (t_19).wrapping_add(1u64);
}
t_22 = t_5.f_2.clone();
t_23 = t_5.f_9.clone();
t_24 = Tstd_Tuple2_8f02d251 { f_0: t_22, f_1: t_23 };
t_25 = { let mut __t = t_18; let __v = t_24; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_12.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_12[__nm_ix(t_28)].clone();
t_31 = t_27.f_1.clone();
t_32 = k_std_set_elements_78e553b6(t_31);
t_35 = { let __c0 = t_27.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_36 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_37 = 0u64;
t_38 = (t_32.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
{ let __v = (&*(t_35.clone()))(t_32[__nm_ix(t_37)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_36, __v); }
t_37 = (t_37).wrapping_add(1u64);
}
t_26 = k_std_array_concat_b1c4d4b8_u(t_26, t_36);
t_28 = (t_28).wrapping_add(1u64);
}
t_40 = Arc::new(Vec::<Arc<str>>::new());
t_41 = t_40;
t_43 = 0u64;
t_44 = (t_26.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_26[__nm_ix(t_43)].clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_47 = cp_9.f_1.clone();
t_48 = t_42.f_0.clone();
t_49 = k_std_map_get_72d7be2b_u(t_46, t_47, t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = v_50.f_2.clone();
t_53 = t_42.f_1.clone();
r_54 = k_std_map_get_57f6cd71_u(t_51, t_52, t_53);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_54;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = t_41;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_55 = __f0.clone();
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = a0.f_1.clone();
t_58 = t_42.f_0.clone();
t_59 = k_std_map_get_72d7be2b_u(t_56, t_57, t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_62 = v_60.f_2.clone();
t_63 = t_42.f_1.clone();
r_64 = k_std_map_get_57f6cd71_u(t_61, t_62, t_63);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_64;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_65 = t_5.f_1.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" names ")));
t_68 = t_42.f_0.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(".")));
t_72 = t_42.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(t_71), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", which the change removes (SEG-006)")));
r_93 = { let mut __t = t_41; let __v = t_75; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_76 = __f0.clone();
t_77 = v_55.f_2.clone();
t_78 = v_76.f_2.clone();
t_79 = k_strata_types_FieldType_eq_ed28b960_u(t_77, t_78);
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = t_5.f_1.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" names ")));
t_84 = t_42.f_0.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(".")));
t_88 = t_42.f_1.clone();
t_89 = t_88.f_0.clone();
t_90 = __nm_cat(&*(t_87), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(", which the change retypes (SEG-006)")));
r_92 = { let mut __t = t_41; let __v = t_91; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_92 = t_41;
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_94;
t_43 = (t_43).wrapping_add(1u64);
}
x_95 = t_41;
t_96 = __nm_bofu((((x_95.len() as u64)) as u128));
t_97 = Big::S(0i64);
t_98 = __nm_beq(t_96, t_97);
if (t_98) != 0 {
t_99 = t_5.f_2.clone();
t_100 = t_5.f_3.clone();
t_101 = k_strata_kernel_segments_analyze_3fa0f092_u(a0.clone(), t_99, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_102 = __f0.clone();
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_103 = __f0.clone();
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = t_104;
t_107 = 0u64;
t_108 = (v_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = v_103[__nm_ix(t_107)].clone();
t_110 = t_5.f_1.clone();
t_111 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(": ")));
t_113 = __nm_cat(&*(t_112), &*(t_106));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" (SEG-006)")));
{ let __v = t_114; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_105, __v); }
t_107 = (t_107).wrapping_add(1u64);
}
r_115 = t_105;
}
_ => {
__nm_trap();
}
}
}
t_116 = t_5.f_2.clone();
t_117 = t_5.f_9.clone();
t_118 = k_strata_kernel_segments_principal_field_p_ce588556_u(a0.clone(), t_116, t_117);
r_119 = k_std_array_concat_2da9cacc_u(r_115, t_118);
} else {
r_119 = x_95;
}
t_4 = k_std_array_concat_2da9cacc_u(t_4, r_119);
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(mut cp_16: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_16, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(mut cp_34: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_34, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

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
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = k_std_map_empty_07528fba();
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_6 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_9 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_10 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_11 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_12 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_13 = cp_1.f_0.clone();
t_14 = Tstd_Tuple2_34d9bee5 { f_0: t_13, f_1: a0 };
t_15 = { let mut __t = t_12; let __v = t_14; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_16 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
return Tstrata_kernel_segments_SegmentWrite { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_15, f_11: t_16 };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent> = (Arc::new(|_p0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>);
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
t_7 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_3.clone(); let __c2 = a0.f_1.clone(); let __c3 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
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

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Timestamp, mut cp_5: Tstrata_types_Principal, mut cp_6: Arc<str>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_3, f_1: cp_4, f_2: cp_5, f_3: cp_6, f_4: a0 };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_28: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_28; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_17: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_18: u8 = 0u8;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: u8 = 0u8;
let mut r_21: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_24: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_26: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_27: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_3 = cp_2.f_5.clone();
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
r_27 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_16 = { let __c0 = cp_2.f_0.clone(); let __c1 = cp_2.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_18 = k_std_array_any_a50ee0a0_u(t_16, cp_17);
if (x_18) != 0 {
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_19 = cp_2.f_0.clone();
t_20 = cp_2.f_6.clone();
if (t_20) != 0 {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
} else {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}
t_22 = cp_2.f_4.clone();
t_23 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_24 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
t_25 = Tstrata_kernel_segments_Batch { f_0: t_19, f_1: r_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: 0u64, f_6: a0 };
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_25)) };
}
r_27 = r_26;
}
return r_27;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_5(mut cp_7: Tstrata_types_SegmentId, mut cp_10: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_14: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_15: u8 = 0u8;
t_6 = a0.f_0.clone();
t_8 = k_strata_types_SegmentId_eq_70eafeff_u(t_6, cp_7);
t_9 = a0.f_2.clone();
t_11 = (((t_9) == (cp_10)) as u8);
t_12 = ((t_8) & (t_11));
t_13 = a0.f_1.clone();
t_14 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_15 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_13, t_14);
return ((t_12) & (t_15));
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_160: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_160; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_158: Tstrata_kernel_segments_ChangePlan, mut cp_159: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_158; let __c1 = cp_159; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_15(mut cp_17: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_16 = a0.f_0.clone();
return k_strata_types_SegmentId_eq_70eafeff_u(t_16, cp_17);
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_155: Tstrata_kernel_segments_ChangePlan, mut cp_156: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_157: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_155; let __c1 = cp_156; let __c2 = cp_157; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_151: Tstrata_kernel_segments_ChangePlan, mut cp_152: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_153: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_154: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_151; let __c1 = cp_152; let __c2 = a0; let __c3 = cp_153; let __c4 = cp_154; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_35: u64, mut cp_52: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_100: Tstd_Map_3aa39e81, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_10: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_11: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_18: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_19: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut r_27: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_31: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_34: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_36: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_37: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_42: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut x_46: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_51: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_53: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_54: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_59: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_60: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_63: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_68: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut t_74: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_89: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_92: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut x_95: Big = Big::default();
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_103: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_104: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_106: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_107: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_109: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_112: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_116: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_120: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_121: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_122: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_125: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_126: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_127: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_129: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_130: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_131: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_132: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_133: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_134: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_135: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_137: u8 = 0u8;
let mut t_138: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_141: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_142: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_145: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_146: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_147: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_148: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_149: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_9 = Tstd_Tuple2_9fae6ad9 { f_0: t_7, f_1: t_8 };
t_10 = t_9;
t_12 = 0u64;
t_13 = (cp_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = cp_6[__nm_ix(t_12)].clone();
t_18 = { let __c0 = t_11.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_19 = cp_5.f_0.clone();
x_20 = k_std_array_filter_95bb7281_u(t_18, t_19);
t_21 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_22 = __nm_bofu((((x_20.len() as u64)) as u128));
x_23 = __nm_blt(t_21, t_22);
if (x_23) != 0 {
t_24 = Big::S(0i64);
t_25 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_26 = __nm_bofu((((x_20.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), t_24.clone()), t_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_27 = __nm_arr_slice("strata.kernel.segments.targets", x_20, ((__nm_btos(t_24)) as u64), ((__nm_btos(t_25)) as u64));
} else {
r_27 = x_20;
}
x_28 = r_27;
if (x_23) != 0 {
t_29 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_30 = t_11.f_0.clone();
t_31 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_32 = t_11.f_4.clone();
t_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_34 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_36 = Tstrata_kernel_segments_Batch { f_0: t_30, f_1: t_31, f_2: t_32, f_3: t_33, f_4: t_34, f_5: cp_35, f_6: a0.clone() };
r_37 = { let mut __t = t_29; let __v = t_36; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_37 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_l_40(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_42 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_43 = 0u64;
t_44 = (x_28.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(x_28[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
x_46 = k_std_set_of_array_c128c3e2_u(t_39, t_42);
t_47 = t_10.f_0.clone();
x_48 = k_std_array_concat_85ba4464_u(t_47, x_28);
t_49 = t_10.f_1.clone();
x_50 = k_std_array_concat_27633ede_u(t_49, x_38);
x_51 = Tstd_Tuple3_ac63af33 { f_0: x_46, f_1: x_48, f_2: x_50 };
t_53 = x_51;
t_55 = 0u64;
t_56 = (cp_52.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = cp_52[__nm_ix(t_55)].clone();
t_58 = t_54.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = t_11.f_0.clone();
t_61 = k_strata_types_SegmentId_eq_70eafeff_u(t_59, t_60);
if (t_61) != 0 {
t_62 = t_54.f_1.clone();
t_63 = t_53.f_0.clone();
t_64 = t_53.f_1.clone();
t_65 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_66 = Big::S(0i64);
t_67 = Tstd_Tuple5_6d2c9438 { f_0: t_63, f_1: t_64, f_2: t_65, f_3: 0u8, f_4: t_66 };
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_62.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_62[__nm_ix(t_70)].clone();
t_73 = t_68.f_3.clone();
if (t_73) != 0 {
t_74 = t_68.f_0.clone();
t_75 = t_68.f_1.clone();
t_76 = t_68.f_2.clone();
t_77 = t_68.f_3.clone();
t_78 = t_68.f_4.clone();
r_133 = Tstd_Tuple5_6d2c9438 { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78 };
} else {
t_79 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_80 = t_68.f_0.clone();
t_81 = k_std_set_size_fe7323d7(t_80);
t_82 = __nm_ble(t_79, t_81);
t_83 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_84 = t_68.f_4.clone();
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_82) | (t_85));
if (t_86) != 0 {
t_87 = t_68.f_0.clone();
t_88 = t_68.f_1.clone();
t_89 = t_68.f_2.clone();
t_90 = t_68.f_4.clone();
r_132 = Tstd_Tuple5_6d2c9438 { f_0: t_87, f_1: t_88, f_2: t_89, f_3: 1u8, f_4: t_90 };
} else {
t_91 = t_69.f_0.clone();
x_92 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_91)) };
t_93 = t_68.f_4.clone();
t_94 = Big::S(1i64);
x_95 = __nm_badd(t_93, t_94);
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_5f72b2af(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_101 = t_69.f_1.clone();
t_102 = t_69.f_0.clone();
t_103 = Tstd_Tuple2_da862ef4 { f_0: t_101, f_1: t_102 };
t_104 = k_std_map_get_b9492ba8_u(t_99, cp_100.clone(), t_103);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_106 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_69.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_105 = __f0.clone();
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_107 = t_68.f_0.clone();
t_108 = t_68.f_1.clone();
r_131 = Tstd_Tuple5_6d2c9438 { f_0: t_107, f_1: t_108, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_109 = __f0.clone();
t_110 = t_11.f_9.clone();
t_111 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_109, t_110);
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_112 = t_68.f_0.clone();
t_113 = t_68.f_1.clone();
r_130 = Tstd_Tuple5_6d2c9438 { f_0: t_112, f_1: t_113, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_116 = t_68.f_0.clone();
t_117 = k_std_set_has_f7dc0dff_u(t_115, t_116, v_114.clone());
if (t_117) != 0 {
t_118 = t_68.f_0.clone();
t_119 = t_68.f_1.clone();
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_118, f_1: t_119, f_2: x_92, f_3: 0u8, f_4: x_95 };
} else {
t_120 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_121 = t_68.f_0.clone();
t_122 = k_std_set_insert_76d61f50_u(t_120, t_121, v_114.clone());
t_123 = t_68.f_1.clone();
t_124 = t_11.f_0.clone();
t_125 = t_69.f_0.clone();
t_126 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_125)) };
t_127 = Tstrata_kernel_segments_Target { f_0: t_124, f_1: v_114, f_2: t_126 };
t_128 = { let mut __t = t_123; let __v = t_127; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_122, f_1: t_128, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
r_133 = r_132;
}
t_68 = r_133;
t_70 = (t_70).wrapping_add(1u64);
}
x_134 = t_68;
t_135 = x_134.f_0.clone();
t_136 = x_134.f_1.clone();
t_137 = x_134.f_3.clone();
if (t_137) != 0 {
t_138 = t_53.f_2.clone();
t_139 = t_11.f_0.clone();
t_140 = t_58.f_2.clone();
t_141 = t_58.f_3.clone();
t_142 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_140, t_141)) };
t_143 = t_11.f_4.clone();
t_144 = x_134.f_2.clone();
t_145 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_146 = Tstrata_kernel_segments_Batch { f_0: t_139, f_1: t_142, f_2: t_143, f_3: t_144, f_4: t_145, f_5: cp_35, f_6: a0.clone() };
r_147 = { let mut __t = t_138; let __v = t_146; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_147 = t_53.f_2.clone();
}
r_148 = Tstd_Tuple3_ac63af33 { f_0: t_135, f_1: t_136, f_2: r_147 };
} else {
r_148 = t_53;
}
t_53 = r_148;
t_55 = (t_55).wrapping_add(1u64);
}
t_149 = t_53.f_1.clone();
t_150 = t_53.f_2.clone();
t_10 = Tstd_Tuple2_9fae6ad9 { f_0: t_149, f_1: t_150 };
t_12 = (t_12).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_40(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1.clone();
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_66: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_66; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_64: Tstrata_types_State, mut cp_65: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_64; let __c1 = a0; let __c2 = cp_65; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_61: Tstrata_types_State, mut cp_62: Tstrata_kernel_segments_Segment, mut cp_63: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = cp_63; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_57: Tstrata_types_State, mut cp_58: Tstrata_kernel_segments_Segment, mut cp_59: Tstrata_types_Principal, mut cp_60: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_57; let __c1 = cp_58; let __c2 = a0; let __c3 = cp_59; let __c4 = cp_60; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_10: Tstrata_kernel_segments_Segment, mut cp_14: Tstrata_types_PrincipalId, mut cp_29: Tstrata_types_Principal, mut cp_37: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_16: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_17: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_35: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_53: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_56: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
t_6 = cp_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_56 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_11 = cp_5.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: t_11 };
t_13 = cp_10.f_0.clone();
t_15 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_16 = Tstrata_kernel_segments_Target { f_0: t_13, f_1: cp_14.clone(), f_2: t_15 };
t_17 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_10.clone(), x_12.clone(), x_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_20 = cp_10.f_2.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" record of ")));
t_24 = cp_14.f_0.clone();
t_25 = __nm_cat(&*(t_23), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" that the caller may read")));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_26);
r_53 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_27)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0.clone();
t_30 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12, cp_29, v_28.clone(), a0.clone());
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_31 = __f0.clone();
r_33 = v_31;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = k_strata_kernel_segments_evaluate_4531040b_u(cp_10.clone(), cp_5, v_28, cp_14, a0);
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_0.clone();
t_38 = cp_10.f_2.clone();
t_39 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_37, t_38);
t_40 = Tstrata_types_SegmentTestResult { f_0: t_36, f_1: t_39 };
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_40)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_42;
} else {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_44 = cp_10.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" record of ")));
t_48 = cp_14.f_0.clone();
t_49 = __nm_cat(&*(t_47), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" that the caller may read")));
t_51 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_50);
r_52 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_51)) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_54 = __f0.clone();
r_55 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

