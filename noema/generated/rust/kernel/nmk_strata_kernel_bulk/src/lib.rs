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
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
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
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BatchSpec {
pub f_0: Tstrata_kernel_bulk_BulkKind,
pub f_1: Tstrata_types_ObjectTypeId,
pub f_2: u32,
}

impl Tstrata_kernel_bulk_BatchSpec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BatchSpec { f_0: Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u32 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_bulk_BulkKind {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BulkKind { pub v: Arc<__nm_Tstrata_kernel_bulk_BulkKind> }

impl Tstrata_kernel_bulk_BulkKind {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) } }
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d(mut a0: Tstrata_kernel_bulk_BulkKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_bulk_BulkKind::C0 => {
r_0 = Arc::<str>::from("load");
}
__nm_Tstrata_kernel_bulk_BulkKind::C1 => {
r_0 = Arc::<str>::from("update");
}
__nm_Tstrata_kernel_bulk_BulkKind::C2 => {
r_0 = Arc::<str>::from("delete");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(mut a0: Tstrata_kernel_bulk_BulkKind, mut a1: Tstrata_types_Intent) -> Tstd_Option_e247e6e2 {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_59: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_61: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_62: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_63: u64 = 0u64;
let mut v_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_68: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_71: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_72: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_73: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_87: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_88: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_91: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_92: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_95: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_96: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_101: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_102: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_105: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_106: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_107: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_108: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_109: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_110: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_112: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_113: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_114: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_115: u64 = 0u64;
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_117: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_118: Arc<str> = Arc::<str>::from("");
let mut v_119: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_120: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_121: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_122: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_124: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_127: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_128: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_129: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_130: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_131: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_132: u64 = 0u64;
let mut v_133: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_134: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_135: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_137: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_140: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_141: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_142: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_143: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_144: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_145: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_146: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_150: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_151: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_154: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_155: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_156: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_157: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_158: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_159: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_160: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_161: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_162: Arc<str> = Arc::<str>::from("");
let mut v_163: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_164: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_165: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_167: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_170: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_171: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_174: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_175: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_176: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_177: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_178: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_179: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_180: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_181: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_182: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_183: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_184: u64 = 0u64;
let mut v_185: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_186: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_187: Arc<str> = Arc::<str>::from("");
let mut v_188: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_189: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_190: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_191: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_193: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_196: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_197: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_198: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_199: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_200: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_201: u64 = 0u64;
let mut v_202: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_203: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_204: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_206: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_207: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_bulk_BulkKind::C0 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_28)) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
v_64 = __f3.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_68;
}
__nm_Tstrata_kernel_bulk_BulkKind::C1 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_95 = __f0.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_96 = __f0.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_99)) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
v_108 = __f2.clone();
v_109 = __f3.clone();
v_110 = __f4.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
v_114 = __f3.clone();
v_115 = __f4.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
v_118 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_119 = __f0.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_120 = __f0.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
v_129 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
v_132 = __f2.clone();
v_133 = __f3.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_137;
}
__nm_Tstrata_kernel_bulk_BulkKind::C2 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
v_142 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
v_147 = __f2.clone();
v_148 = __f3.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_155 = __f0.clone();
v_156 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
v_163 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_164 = __f0.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_165 = __f0.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_166 = __f0.clone();
v_167 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
v_170 = __f2.clone();
v_171 = __f3.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_172)) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_175 = __f0.clone();
v_176 = __f1.clone();
v_177 = __f2.clone();
v_178 = __f3.clone();
v_179 = __f4.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
v_182 = __f2.clone();
v_183 = __f3.clone();
v_184 = __f4.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_185 = __f0.clone();
v_186 = __f1.clone();
v_187 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_188 = __f0.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_189 = __f0.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_194 = __f0.clone();
v_195 = __f1.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_196 = __f0.clone();
v_197 = __f1.clone();
v_198 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
v_201 = __f2.clone();
v_202 = __f3.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_203 = __f0.clone();
v_204 = __f1.clone();
v_205 = __f2.clone();
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
return r_207;
}

pub fn k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(mut a0: u8) -> u32 {
return 1000u32;
}

pub fn k_strata_kernel_bulk_advance_ff96885e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_2e382d75 {
let mut t_0: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_19: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8>>);
let mut t_23: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_24: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_25: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_30: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_31: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_32: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_33: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_36: Tstd_Tuple2_2e382d75 = Tstd_Tuple2_2e382d75::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_38: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_39: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_40: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_46: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_47: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_48: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_54: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_55: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_56: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_57: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_58: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_62: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_63: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_65: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_71: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut r_72: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut v_73: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_74: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_75: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_78: u64 = 0u64;
let mut v_79: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_80: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_81: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_82: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_83: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_84: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: u64 = 0u64;
let mut t_89: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_90: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_91: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_92: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_93: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_94: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_95: Tstd_Tuple2_2e382d75 = Tstd_Tuple2_2e382d75::__nm_zero();
t_0 = a1.f_0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_bulk_advance_ff96885e_u_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_19 = t_0.f_5.clone();
t_20 = k_std_array_all_889fc168_u(t_18, t_19);
t_21 = ((t_20) ^ (1u8));
t_22 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8> { k_strata_types_StateRevision_eq_1e628264(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8>>) };
t_23 = t_0.f_1.clone();
t_24 = a0.f_2.clone();
t_25 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_24)) };
t_26 = k_std_Option_eq_2df30ebb_u(t_22, t_23, t_25);
t_27 = ((t_26) ^ (1u8));
t_28 = ((t_21) | (t_27));
if (t_28) != 0 {
t_29 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.clone())) };
t_30 = a1.f_0.clone();
t_31 = k_strata_kernel_transition_apply_delta_42a1018f_u(t_29, t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_36 = Tstd_Tuple2_2e382d75 { f_0: t_33, f_1: v_32 };
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_34)) };
r_36 = Tstd_Tuple2_2e382d75 { f_0: t_35, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_36;
} else {
t_37 = t_0.f_5.clone();
t_38 = a0.f_7.clone();
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.bulk.advance");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_37[__nm_ix(t_41)].clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_44 = __f0.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_45 = __f0.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_50 = v_48.f_1.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = v_48.f_1.clone();
t_54 = k_std_map_get_c0f25c9a_u(t_52, t_39.clone(), t_53);
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_56 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_55 = __f0.clone();
r_56 = v_55;
}
_ => {
__nm_trap();
}
}
}
t_57 = v_48.f_0.clone();
t_58 = k_std_map_insert_7a9d6b06_u(t_51, r_56, t_57, v_48);
r_81 = k_std_map_insert_f262bfb6_u(t_49, t_39, t_50, t_58);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_62 = k_std_map_get_c0f25c9a_u(t_61, t_39.clone(), v_59.clone());
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_72 = t_39;
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_63 = __f0.clone();
t_64 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_65 = k_std_map_remove_de2b604d_u(t_64, v_63, v_60);
t_66 = k_std_map_size_83c467e1(x_65.clone());
t_67 = Big::S(0i64);
t_68 = __nm_beq(t_66, t_67);
if (t_68) != 0 {
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_71 = k_std_map_remove_b207105e_u(t_69, t_39, v_59);
} else {
t_70 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_71 = k_std_map_insert_f262bfb6_u(t_70, t_39, v_59, x_65);
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_81 = r_72;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_73 = __f0.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_79 = __f0.clone();
r_81 = t_39;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_80 = __f0.clone();
r_81 = t_39;
}
_ => {
__nm_trap();
}
}
}
t_39 = r_81;
t_41 = (t_41).wrapping_add(1u64);
}
x_82 = t_39;
t_83 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_84 = a0.f_0.clone();
t_85 = a0.f_1.clone();
t_86 = t_0.f_2.clone();
t_87 = t_0.f_3.clone();
t_88 = t_0.f_4.clone();
t_89 = a0.f_5.clone();
t_90 = a0.f_6.clone();
t_91 = a0.f_8.clone();
t_92 = a0.f_9.clone();
t_93 = a0.f_10.clone();
t_94 = Tstrata_types_TenantState { f_0: t_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_90, f_7: x_82, f_8: t_91, f_9: t_92, f_10: t_93 };
r_95 = Tstd_Tuple2_2e382d75 { f_0: t_83, f_1: t_94 };
}
return r_95;
}

pub fn k_strata_kernel_bulk_advance_ff96885e_u_l_1(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_10: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_11: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_14: u64 = 0u64;
let mut v_15: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_16: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_17: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_2 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_3 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_6 = __f0.clone();
r_17 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_17 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_9 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_15 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_16 = __f0.clone();
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_bulk_batch_needs_dc04af91_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_l_0(mut cp_9: Tstd_Option_7beab53f, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = k_std_set_empty_e303dcfe();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_transition_needs_dd0853ce_u(cp_9.clone(), t_3);
t_11 = k_std_set_of_array_e6506419_u(t_8, t_10);
t_2 = k_std_set_union_14dbc0a2_u(t_7, t_2, t_11);
t_4 = (t_4).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_2);
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_u(mut a0: Tstd_Option_7beab53f, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_std_set_empty_e303dcfe();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_transition_needs_dd0853ce_u(a0.clone(), t_2);
t_9 = k_std_set_of_array_e6506419_u(t_7, t_8);
t_1 = k_std_set_union_14dbc0a2_u(t_6, t_1, t_9);
t_3 = (t_3).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_1);
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078(mut a0: Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_bulk_check_batch_d92dc078_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_l_0(mut cp_1: Tstrata_kernel_bulk_BatchSpec, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_6: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_kernel_bulk_BulkKind = Tstrata_kernel_bulk_BulkKind::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_14: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_20: Big = Big::default();
let mut r_21: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_22: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_23: u32 = 0u32;
let mut t_24: Big = Big::default();
let mut t_25: u32 = 0u32;
let mut t_26: u8 = 0u8;
let mut t_27: u32 = 0u32;
let mut t_28: u32 = 0u32;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: u32 = 0u32;
let mut t_33: Big = Big::default();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: u32 = 0u32;
let mut t_38: Big = Big::default();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_42: u32 = 0u32;
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: u32 = 0u32;
let mut t_52: Big = Big::default();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_56: Big = Big::default();
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstrata_kernel_bulk_BulkKind = Tstrata_kernel_bulk_BulkKind::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_70: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_71: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_2 = Big::S(0i64);
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.bulk.check_batch");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_11 = cp_1.f_0.clone();
t_12 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_13 = a0[__nm_ix(((__nm_btos(t_7.clone())) as u64))].clone();
t_14 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(t_11, t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_15 = __f0.clone();
t_16 = cp_1.f_1.clone();
r_17 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_15, t_16);
}
_ => {
__nm_trap();
}
}
}
t_18 = ((r_17) ^ (1u8));
if (t_18) != 0 {
r_19 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_7)) };
} else {
r_19 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_21 = r_19;
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_20 = __f0.clone();
r_21 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_21;
t_8 = (t_8).wrapping_add(1u64);
}
x_22 = t_6;
t_23 = cp_1.f_2.clone();
t_24 = Big::S(0i64);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_25 = ((__nm_btos(t_24)) as u32);
t_26 = (((t_23) == (t_25)) as u8);
t_27 = cp_1.f_2.clone();
t_28 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_29 = (((t_27) > (t_28)) as u8);
t_30 = ((t_26) | (t_29));
if (t_30) != 0 {
t_31 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_32 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_33 = __nm_bofu(((t_32) as u128));
t_34 = __nm_bdec(t_33);
t_35 = __nm_cat(&*(Arc::<str>::from("a bulk job declares a batch bound of 1 to ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" changes, not ")));
t_37 = cp_1.f_2.clone();
t_38 = __nm_bofu(((t_37) as u128));
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(&*(t_36), &*(t_39));
t_41 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_31, Arc::<str>::from("bulk:batch_bound"), t_40);
r_71 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_41)) };
} else {
t_42 = cp_1.f_2.clone();
t_43 = __nm_bofu(((t_42) as u128));
t_44 = __nm_bofu((((a0.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
t_46 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_47 = __nm_bofu((((a0.len() as u64)) as u128));
t_48 = __nm_bdec(t_47);
t_49 = __nm_cat(&*(Arc::<str>::from("the batch carries ")), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" changes, more than the job's bound of ")));
t_51 = cp_1.f_2.clone();
t_52 = __nm_bofu(((t_51) as u128));
t_53 = __nm_bdec(t_52);
t_54 = __nm_cat(&*(t_50), &*(t_53));
t_55 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_46, Arc::<str>::from("bulk:batch_bound"), t_54);
r_70 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_55)) };
} else {
{ let __nm_s = x_22;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_69 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_58 = __nm_bdec(v_56);
t_59 = __nm_cat(&*(Arc::<str>::from("change ")), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(" of the batch is not a ")));
t_61 = cp_1.f_0.clone();
t_62 = k_strata_kernel_bulk_BulkKind_name_e60d307d(t_61);
t_63 = __nm_cat(&*(t_60), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" of ")));
t_65 = cp_1.f_1.clone();
t_66 = t_65.f_0.clone();
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_57, Arc::<str>::from("bulk:batch_item"), t_67);
r_69 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
r_71 = r_70;
}
return r_71;
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u(mut a0: Tstrata_kernel_bulk_BatchSpec, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_4: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_kernel_bulk_BulkKind = Tstrata_kernel_bulk_BulkKind::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_12: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_18: Big = Big::default();
let mut r_19: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_20: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: Big = Big::default();
let mut t_23: u32 = 0u32;
let mut t_24: u8 = 0u8;
let mut t_25: u32 = 0u32;
let mut t_26: u32 = 0u32;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: u32 = 0u32;
let mut t_31: Big = Big::default();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: u32 = 0u32;
let mut t_36: Big = Big::default();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: u32 = 0u32;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_45: Big = Big::default();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u32 = 0u32;
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_54: Big = Big::default();
let mut t_55: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_kernel_bulk_BulkKind = Tstrata_kernel_bulk_BulkKind::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_68: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_69: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.bulk.check_batch");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_9 = a0.f_0.clone();
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_11 = a1[__nm_ix(((__nm_btos(t_5.clone())) as u64))].clone();
t_12 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(t_9, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_13 = __f0.clone();
t_14 = a0.f_1.clone();
r_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_13, t_14);
}
_ => {
__nm_trap();
}
}
}
t_16 = ((r_15) ^ (1u8));
if (t_16) != 0 {
r_17 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_5)) };
} else {
r_17 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_19 = r_17;
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_18 = __f0.clone();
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
x_20 = t_4;
t_21 = a0.f_2.clone();
t_22 = Big::S(0i64);
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_22.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_23 = ((__nm_btos(t_22)) as u32);
t_24 = (((t_21) == (t_23)) as u8);
t_25 = a0.f_2.clone();
t_26 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_27 = (((t_25) > (t_26)) as u8);
t_28 = ((t_24) | (t_27));
if (t_28) != 0 {
t_29 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_30 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(&*(Arc::<str>::from("a bulk job declares a batch bound of 1 to ")), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(" changes, not ")));
t_35 = a0.f_2.clone();
t_36 = __nm_bofu(((t_35) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(&*(t_34), &*(t_37));
t_39 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_29, Arc::<str>::from("bulk:batch_bound"), t_38);
r_69 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
} else {
t_40 = a0.f_2.clone();
t_41 = __nm_bofu(((t_40) as u128));
t_42 = __nm_bofu((((a1.len() as u64)) as u128));
t_43 = __nm_blt(t_41, t_42);
if (t_43) != 0 {
t_44 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_45 = __nm_bofu((((a1.len() as u64)) as u128));
t_46 = __nm_bdec(t_45);
t_47 = __nm_cat(&*(Arc::<str>::from("the batch carries ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" changes, more than the job's bound of ")));
t_49 = a0.f_2.clone();
t_50 = __nm_bofu(((t_49) as u128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(&*(t_48), &*(t_51));
t_53 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_44, Arc::<str>::from("bulk:batch_bound"), t_52);
r_68 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_53)) };
} else {
{ let __nm_s = x_20;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_67 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_56 = __nm_bdec(v_54);
t_57 = __nm_cat(&*(Arc::<str>::from("change ")), &*(t_56));
t_58 = __nm_cat(&*(t_57), &*(Arc::<str>::from(" of the batch is not a ")));
t_59 = a0.f_0.clone();
t_60 = k_strata_kernel_bulk_BulkKind_name_e60d307d(t_59);
t_61 = __nm_cat(&*(t_58), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(" of ")));
t_63 = a0.f_1.clone();
t_64 = t_63.f_0.clone();
t_65 = __nm_cat(&*(t_62), &*(t_64));
t_66 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_55, Arc::<str>::from("bulk:batch_item"), t_65);
r_67 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_66)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
r_69 = r_68;
}
return r_69;
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> { k_strata_kernel_bulk_decide_batch_3c887d13_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_0(mut cp_68: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> {
return { let __c0 = cp_68; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_bulk_BatchSpec| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> { k_strata_kernel_bulk_decide_batch_3c887d13_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_1(mut cp_66: Tstrata_types_State, mut cp_67: Tstrata_types_Context, mut a0: Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> {
return { let __c0 = a0; let __c1 = cp_66; let __c2 = cp_67; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Tstrata_types_Result_fc8d3ee0 { k_strata_kernel_bulk_decide_batch_3c887d13_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_2(mut cp_3: Tstrata_kernel_bulk_BatchSpec, mut cp_9: Tstrata_types_State, mut cp_22: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_4: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_12: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut t_13: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut v_18: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_19: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_23: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_24: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_25: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_26: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_30: Tstd_Tuple2_2e382d75 = Tstd_Tuple2_2e382d75::__nm_zero();
let mut t_31: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_34: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_35: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_36: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_37: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_40: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut r_43: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_55: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_60: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_fc8d3ee0 = Tstrata_types_Result_fc8d3ee0::__nm_zero();
let mut v_64: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_65: Tstrata_types_Result_fc8d3ee0 = Tstrata_types_Result_fc8d3ee0::__nm_zero();
t_4 = k_strata_kernel_bulk_check_batch_d92dc078_u(cp_3, a0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Big::S(0i64);
t_7 = __nm_bofu((((a0.len() as u64)) as u128));
t_8 = k_std_array_range_b5e8a0dd_u(t_6, t_7);
t_10 = Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
t_11 = Tstd_Tuple2_09a90051 { f_0: cp_9, f_1: t_10 };
t_12 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_11)) };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_8.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.bulk.decide_batch");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_8[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
v_18 = __f0.clone();
t_19 = v_18.f_0.clone();
t_20 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_21 = a0[__nm_ix(((__nm_btos(t_14.clone())) as u64))].clone();
t_23 = k_strata_kernel_transition_transition_3bc2a4c6_u(t_19, t_21, cp_22.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_24 = __f0.clone();
t_25 = v_18.f_0.clone();
t_26 = t_25.f_1.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_27, Arc::<str>::from("a bulk job runs on an existing tenant"));
r_43 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_28)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_29 = __f0.clone();
t_30 = k_strata_kernel_bulk_advance_ff96885e_u(v_29, v_24.clone());
t_31 = t_30.f_0.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_32 = __f0.clone();
t_33 = t_25.f_0.clone();
t_34 = t_30.f_1.clone();
t_35 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_34)) };
t_36 = t_25.f_2.clone();
t_37 = Tstrata_types_State { f_0: t_33, f_1: t_35, f_2: t_36 };
t_38 = v_18.f_1.clone();
t_39 = { let mut __t = t_38; let __v = v_24; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_40 = Tstd_Tuple2_09a90051 { f_0: t_37, f_1: t_39 };
r_42 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_40)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_41)) };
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
r_57 = r_43;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_44 = __f0.clone();
t_45 = v_44.f_0.clone();
t_46 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_47 = k_strata_types_ErrorKind_eq_2f326402_u(t_45, t_46);
if (t_47) != 0 {
r_56 = v_44;
} else {
t_48 = v_44.f_0.clone();
t_49 = __nm_bdec(t_14);
t_50 = __nm_cat(&*(Arc::<str>::from("change ")), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" of the batch: ")));
t_52 = v_44.f_1.clone();
t_53 = __nm_cat(&*(t_51), &*(t_52));
t_54 = v_44.f_2.clone();
t_55 = v_44.f_3.clone();
r_56 = Tstrata_types_DomainError { f_0: t_48, f_1: t_53, f_2: t_54, f_3: t_55 };
}
r_57 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
v_58 = __f0.clone();
r_59 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_59;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
v_60 = __f0.clone();
t_61 = v_60.f_1.clone();
r_63 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(t_61)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
v_62 = __f0.clone();
r_63 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_64 = __f0.clone();
r_65 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
return r_65;
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_bulk_BatchSpec, mut a3: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_0: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_7: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut t_8: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut v_13: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_14: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_17: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_18: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_19: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_20: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_23: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_24: Tstd_Tuple2_2e382d75 = Tstd_Tuple2_2e382d75::__nm_zero();
let mut t_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_26: u8 = 0u8;
let mut t_27: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_28: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_29: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_30: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_31: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut t_34: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut r_37: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_49: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_29c0e324 = Tstrata_types_Result_29c0e324::__nm_zero();
let mut v_54: Tstd_Tuple2_09a90051 = Tstd_Tuple2_09a90051::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_TransitionResult>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_fc8d3ee0 = Tstrata_types_Result_fc8d3ee0::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_fc8d3ee0 = Tstrata_types_Result_fc8d3ee0::__nm_zero();
t_0 = k_strata_kernel_bulk_check_batch_d92dc078_u(a2, a3.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Big::S(0i64);
t_3 = __nm_bofu((((a3.len() as u64)) as u128));
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
t_6 = Tstd_Tuple2_09a90051 { f_0: a0, f_1: t_5 };
t_7 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_6)) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.bulk.decide_batch");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_16 = a3[__nm_ix(((__nm_btos(t_9.clone())) as u64))].clone();
t_17 = k_strata_kernel_transition_transition_3bc2a4c6_u(t_14, t_16, a1.clone());
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_18 = __f0.clone();
t_19 = v_13.f_0.clone();
t_20 = t_19.f_1.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_21, Arc::<str>::from("a bulk job runs on an existing tenant"));
r_37 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_22)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_bulk_advance_ff96885e_u(v_23, v_18.clone());
t_25 = t_24.f_0.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_26 = __f0.clone();
t_27 = t_19.f_0.clone();
t_28 = t_24.f_1.clone();
t_29 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_28)) };
t_30 = t_19.f_2.clone();
t_31 = Tstrata_types_State { f_0: t_27, f_1: t_29, f_2: t_30 };
t_32 = v_13.f_1.clone();
t_33 = { let mut __t = t_32; let __v = v_18; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_34 = Tstd_Tuple2_09a90051 { f_0: t_31, f_1: t_33 };
r_36 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_34)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_35)) };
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
r_51 = r_37;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_38 = __f0.clone();
t_39 = v_38.f_0.clone();
t_40 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_41 = k_strata_types_ErrorKind_eq_2f326402_u(t_39, t_40);
if (t_41) != 0 {
r_50 = v_38;
} else {
t_42 = v_38.f_0.clone();
t_43 = __nm_bdec(t_9);
t_44 = __nm_cat(&*(Arc::<str>::from("change ")), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" of the batch: ")));
t_46 = v_38.f_1.clone();
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = v_38.f_2.clone();
t_49 = v_38.f_3.clone();
r_50 = Tstrata_types_DomainError { f_0: t_42, f_1: t_47, f_2: t_48, f_3: t_49 };
}
r_51 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
v_52 = __f0.clone();
r_53 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_53;
t_10 = (t_10).wrapping_add(1u64);
}
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
v_54 = __f0.clone();
t_55 = v_54.f_1.clone();
r_57 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(t_55)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
v_56 = __f0.clone();
r_57 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_58 = __f0.clone();
r_59 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
return r_59;
}

pub fn k_strata_kernel_bulk_refuse_d6f234a5_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.bulk.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

