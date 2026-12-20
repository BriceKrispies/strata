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
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;

pub fn k_strata_kernel_debug_array_c5ae3805_u(mut a0: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Permission>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_array_c5ae3805_u_k90d97a09();
t_1 = k_strata_kernel_debug_array_c5ae3805_u_kdb564ec4();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f() -> Arc<String> { __nm_konst(8348327185946904050u64, "k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f", k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38() -> Arc<String> { __nm_konst(4429097542434931012u64, "k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38", k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_k90d97a09__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k90d97a09() -> Arc<String> { __nm_konst(11986881935720622210u64, "k_strata_kernel_debug_array_c5ae3805_u_k90d97a09", k_strata_kernel_debug_array_c5ae3805_u_k90d97a09__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e() -> Arc<String> { __nm_konst(14701968523655196616u64, "k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e", k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e__nm_init) }

pub fn k_strata_kernel_debug_option_2ff81389_u(mut a0: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>, mut a1: Tstd_Option_41bef1c5) -> Arc<String> {
let mut v_0: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_41bef1c5::C0 => {
r_5 = k_strata_kernel_debug_option_2ff81389_u_k9f060e84();
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2ff81389_u_ka37b07a4();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2ff81389_u_kbe6f0359();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84() -> Arc<String> { __nm_konst(16358397128007317889u64, "k_strata_kernel_debug_option_2ff81389_u_k9f060e84", k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4() -> Arc<String> { __nm_konst(16343201467711660594u64, "k_strata_kernel_debug_option_2ff81389_u_ka37b07a4", k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359() -> Arc<String> { __nm_konst(8616006902196711000u64, "k_strata_kernel_debug_option_2ff81389_u_kbe6f0359", k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init) }

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5(mut a0: Tstrata_types_HoldState) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb();
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305();
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init() -> Arc<String> {
return Arc::new(String::from("Applied"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305() -> Arc<String> { __nm_konst(11806045490057818325u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305", k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init() -> Arc<String> {
return Arc::new(String::from("Pending"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb() -> Arc<String> { __nm_konst(14557923545625308753u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb", k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init() -> Arc<String> {
return Arc::new(String::from("Rejected"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc() -> Arc<String> { __nm_konst(6338581534768546881u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc", k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init) }

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e(mut a0: Tstrata_types_SchemaChange) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Permission| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>);
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut v_96: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut v_126: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut v_131: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut v_136: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut v_141: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut v_146: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut v_151: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut v_156: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut v_161: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_167: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut v_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_177: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut v_186: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut v_191: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut v_196: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut v_201: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut v_206: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut v_211: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut v_216: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut v_221: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut v_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_227: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut v_256: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_257: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut v_266: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut v_271: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_272: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut v_281: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut v_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_287: u8 = 0u8;
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut v_296: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut v_301: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut v_306: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut v_311: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut v_316: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut t_320: Arc<String> = Arc::new(String::new());
let mut v_321: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut v_326: Arc<String> = Arc::new(String::new());
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut v_331: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut v_336: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut v_341: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_342: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut v_352: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut v_357: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut v_362: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_363: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_364: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: Arc<String> = Arc::new(String::new());
let mut t_390: Arc<String> = Arc::new(String::new());
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut t_394: Arc<String> = Arc::new(String::new());
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut v_397: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_398: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_399: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_400: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_401: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_402: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Arc<String> = Arc::new(String::new());
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Arc<String> = Arc::new(String::new());
let mut t_424: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>);
let mut t_425: Arc<String> = Arc::new(String::new());
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut v_428: Arc<String> = Arc::new(String::new());
let mut v_429: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Arc<String> = Arc::new(String::new());
let mut t_432: Arc<String> = Arc::new(String::new());
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut v_438: Arc<String> = Arc::new(String::new());
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut v_443: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut v_448: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Arc<String> = Arc::new(String::new());
let mut t_451: Arc<String> = Arc::new(String::new());
let mut t_452: Arc<String> = Arc::new(String::new());
let mut v_453: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut v_458: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Arc<String> = Arc::new(String::new());
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut r_463: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_str_366768f8(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
t_12 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f();
t_13 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6(v_11);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_21);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_debug_str_366768f8(v_22);
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_OnDelete_9ab17591(v_24);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_bool_a84b00b3(v_25);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_48, &*{t_49});
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7();
t_53 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_50);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_51);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_58, &*{t_59});
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb();
t_63 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_60);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(v_61);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_68, &*{t_69});
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316();
t_73 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_70);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_71);
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_78, &*{t_79});
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_80 = __f0;
t_81 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40();
t_82 = k_strata_kernel_debug_types_RoleDef_dfcb8a77(v_80);
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_83, &*{t_84});
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
t_87 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f();
t_88 = k_strata_kernel_debug_types_RoleId_b47b78db(v_85);
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94();
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = { (Arc::new(move |_a0: Tstrata_types_Permission| -> Arc<String> { k_strata_kernel_debug_types_Permission_7aeed0f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>) };
t_93 = k_strata_kernel_debug_array_c5ae3805_u(t_92, v_86);
t_94 = __nm_cat(t_91, &*{t_93});
t_95 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_94, &*{t_95});
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401();
t_98 = k_strata_kernel_debug_types_PolicyDef_910aead9(v_96);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_99, &*{t_100});
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_101 = __f0;
t_102 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088();
t_103 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_101);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_104, &*{t_105});
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3();
t_108 = k_strata_kernel_debug_types_WorkflowDef_b4075c49(v_106);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_109, &*{t_110});
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8();
t_113 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_111);
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_114, &*{t_115});
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3();
t_118 = k_strata_kernel_debug_types_QueryDef_1658bd8f(v_116);
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_119, &*{t_120});
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570();
t_123 = k_strata_kernel_debug_types_QueryId_67d9cf75(v_121);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_124, &*{t_125});
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_126 = __f0;
t_127 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2();
t_128 = k_strata_kernel_debug_types_ViewDef_1d08191b(v_126);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_129, &*{t_130});
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_131 = __f0;
t_132 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9();
t_133 = k_strata_kernel_debug_types_ViewId_5cadff89(v_131);
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_134, &*{t_135});
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_136 = __f0;
t_137 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d();
t_138 = k_strata_kernel_debug_types_TriggerDef_b83d4036(v_136);
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_139, &*{t_140});
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_141 = __f0;
t_142 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a();
t_143 = k_strata_kernel_debug_types_TriggerId_d22de928(v_141);
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_144, &*{t_145});
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1();
t_148 = k_strata_kernel_debug_types_AutomationDef_9b1b539e(v_146);
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_149, &*{t_150});
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_151 = __f0;
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0();
t_153 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_151);
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_154, &*{t_155});
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_156 = __f0;
t_157 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165();
t_158 = k_strata_kernel_debug_types_TenantOperatio_3a465b53(v_156);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_159, &*{t_160});
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_161 = __f0;
t_162 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188();
t_163 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_161);
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_164, &*{t_165});
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_166 = __f0;
v_167 = __f1;
t_168 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051();
t_169 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_166);
t_170 = __nm_cat(t_168, &*{t_169});
t_171 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_172 = __nm_cat(t_170, &*{t_171});
t_173 = k_strata_kernel_debug_types_UniqueDef_281bd872(v_167);
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_174, &*{t_175});
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_176 = __f0;
v_177 = __f1;
t_178 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6();
t_179 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_176);
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_182 = __nm_cat(t_180, &*{t_181});
t_183 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_177);
t_184 = __nm_cat(t_182, &*{t_183});
t_185 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_184, &*{t_185});
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_186 = __f0;
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1();
t_188 = k_strata_kernel_debug_types_SettingDef_564e7757(v_186);
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_189, &*{t_190});
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_191 = __f0;
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780();
t_193 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_191);
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_194, &*{t_195});
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_196 = __f0;
t_197 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb();
t_198 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6(v_196);
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_199, &*{t_200});
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_201 = __f0;
t_202 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c();
t_203 = k_strata_kernel_debug_types_CapabilityName_12bad06e(v_201);
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_204, &*{t_205});
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c();
t_208 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(v_206);
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_209, &*{t_210});
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_211 = __f0;
t_212 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22();
t_213 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(v_211);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_214, &*{t_215});
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363();
t_218 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(v_216);
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_219, &*{t_220});
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_221 = __f0;
t_222 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e();
t_223 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360(v_221);
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_224, &*{t_225});
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_226 = __f0;
v_227 = __f1;
t_228 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530();
t_229 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_226);
t_230 = __nm_cat(t_228, &*{t_229});
t_231 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440();
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33(v_227);
t_234 = __nm_cat(t_232, &*{t_233});
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_234, &*{t_235});
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_236 = __f0;
t_237 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687();
t_238 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_236);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_239, &*{t_240});
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_241 = __f0;
v_242 = __f1;
t_243 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a();
t_244 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_241);
t_245 = __nm_cat(t_243, &*{t_244});
t_246 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1();
t_247 = __nm_cat(t_245, &*{t_246});
t_248 = k_strata_kernel_debug_types_PublicationDef_bc6af620(v_242);
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_249, &*{t_250});
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_251 = __f0;
t_252 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a();
t_253 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_251);
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_254, &*{t_255});
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_256 = __f0;
v_257 = __f1;
t_258 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686();
t_259 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_256);
t_260 = __nm_cat(t_258, &*{t_259});
t_261 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_262 = __nm_cat(t_260, &*{t_261});
t_263 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_257);
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_264, &*{t_265});
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_266 = __f0;
t_267 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf();
t_268 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_266);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_269, &*{t_270});
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_271 = __f0;
v_272 = __f1;
t_273 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2();
t_274 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_271);
t_275 = __nm_cat(t_273, &*{t_274});
t_276 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_272);
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_279, &*{t_280});
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_281 = __f0;
t_282 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4();
t_283 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_281);
t_284 = __nm_cat(t_282, &*{t_283});
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_284, &*{t_285});
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_286 = __f0;
v_287 = __f1;
t_288 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2();
t_289 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_286);
t_290 = __nm_cat(t_288, &*{t_289});
t_291 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d();
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = k_strata_kernel_debug_bool_a84b00b3(v_287);
t_294 = __nm_cat(t_292, &*{t_293});
t_295 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_294, &*{t_295});
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_296 = __f0;
t_297 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592();
t_298 = k_strata_kernel_debug_types_RoleId_b47b78db(v_296);
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_299, &*{t_300});
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_301 = __f0;
t_302 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f();
t_303 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(v_301);
t_304 = __nm_cat(t_302, &*{t_303});
t_305 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_304, &*{t_305});
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_306 = __f0;
t_307 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f();
t_308 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_306);
t_309 = __nm_cat(t_307, &*{t_308});
t_310 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_309, &*{t_310});
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_311 = __f0;
t_312 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd();
t_313 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d(v_311);
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_314, &*{t_315});
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_316 = __f0;
t_317 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d();
t_318 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_316);
t_319 = __nm_cat(t_317, &*{t_318});
t_320 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_319, &*{t_320});
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_321 = __f0;
t_322 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8();
t_323 = k_strata_kernel_debug_types_TokenDecl_343cbc14(v_321);
t_324 = __nm_cat(t_322, &*{t_323});
t_325 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_324, &*{t_325});
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_326 = __f0;
t_327 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9();
t_328 = k_strata_kernel_debug_str_366768f8(v_326);
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_329, &*{t_330});
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_331 = __f0;
t_332 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514();
t_333 = k_strata_kernel_debug_types_InstalledProdu_4f800794(v_331);
t_334 = __nm_cat(t_332, &*{t_333});
t_335 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_334, &*{t_335});
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_336 = __f0;
t_337 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277();
t_338 = k_strata_kernel_debug_types_ProductId_71c8f0df(v_336);
t_339 = __nm_cat(t_337, &*{t_338});
t_340 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_339, &*{t_340});
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_341 = __f0;
v_342 = __f1;
t_343 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b();
t_344 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_341);
t_345 = __nm_cat(t_343, &*{t_344});
t_346 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435();
t_347 = __nm_cat(t_345, &*{t_346});
t_348 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_349 = k_strata_kernel_debug_array_fa74faa7_u(t_348, v_342);
t_350 = __nm_cat(t_347, &*{t_349});
t_351 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_350, &*{t_351});
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_352 = __f0;
t_353 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161();
t_354 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_352);
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_355, &*{t_356});
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_357 = __f0;
t_358 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5();
t_359 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_357);
t_360 = __nm_cat(t_358, &*{t_359});
t_361 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_360, &*{t_361});
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_362 = __f0;
v_363 = __f1;
v_364 = __f2;
t_365 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465();
t_366 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_362);
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b();
t_369 = __nm_cat(t_367, &*{t_368});
t_370 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_363);
t_371 = __nm_cat(t_369, &*{t_370});
t_372 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876();
t_373 = __nm_cat(t_371, &*{t_372});
t_374 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_364);
t_375 = __nm_cat(t_373, &*{t_374});
t_376 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_375, &*{t_376});
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_377 = __f0;
v_378 = __f1;
v_379 = __f2;
v_380 = __f3;
t_381 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781();
t_382 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_377);
t_383 = __nm_cat(t_381, &*{t_382});
t_384 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_385 = __nm_cat(t_383, &*{t_384});
t_386 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_378);
t_387 = __nm_cat(t_385, &*{t_386});
t_388 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2();
t_389 = __nm_cat(t_387, &*{t_388});
t_390 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_379);
t_391 = __nm_cat(t_389, &*{t_390});
t_392 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8();
t_393 = __nm_cat(t_391, &*{t_392});
t_394 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_380);
t_395 = __nm_cat(t_393, &*{t_394});
t_396 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_395, &*{t_396});
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_397 = __f0;
v_398 = __f1;
v_399 = __f2;
v_400 = __f3;
v_401 = __f4;
v_402 = __f5;
t_403 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2();
t_404 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_397);
t_405 = __nm_cat(t_403, &*{t_404});
t_406 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_407 = __nm_cat(t_405, &*{t_406});
t_408 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_398);
t_409 = __nm_cat(t_407, &*{t_408});
t_410 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da();
t_411 = __nm_cat(t_409, &*{t_410});
t_412 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_399);
t_413 = __nm_cat(t_411, &*{t_412});
t_414 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e();
t_415 = __nm_cat(t_413, &*{t_414});
t_416 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_400);
t_417 = __nm_cat(t_415, &*{t_416});
t_418 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5();
t_419 = __nm_cat(t_417, &*{t_418});
t_420 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_401);
t_421 = __nm_cat(t_419, &*{t_420});
t_422 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250();
t_423 = __nm_cat(t_421, &*{t_422});
t_424 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<String> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>) };
t_425 = k_strata_kernel_debug_option_44252ed0_u(t_424, v_402);
t_426 = __nm_cat(t_423, &*{t_425});
t_427 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_426, &*{t_427});
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_428 = __f0;
v_429 = __f1;
t_430 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26();
t_431 = k_strata_kernel_debug_str_366768f8(v_428);
t_432 = __nm_cat(t_430, &*{t_431});
t_433 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c();
t_434 = __nm_cat(t_432, &*{t_433});
t_435 = k_strata_kernel_debug_types_UiElement_3d9adec9(v_429);
t_436 = __nm_cat(t_434, &*{t_435});
t_437 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_436, &*{t_437});
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_438 = __f0;
t_439 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba();
t_440 = k_strata_kernel_debug_str_366768f8(v_438);
t_441 = __nm_cat(t_439, &*{t_440});
t_442 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_441, &*{t_442});
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_443 = __f0;
t_444 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c();
t_445 = k_strata_kernel_debug_types_HoldRule_9ea90503(v_443);
t_446 = __nm_cat(t_444, &*{t_445});
t_447 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_446, &*{t_447});
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_448 = __f0;
t_449 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873();
t_450 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(v_448);
t_451 = __nm_cat(t_449, &*{t_450});
t_452 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_451, &*{t_452});
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_453 = __f0;
t_454 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a();
t_455 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2(v_453);
t_456 = __nm_cat(t_454, &*{t_455});
t_457 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_456, &*{t_457});
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_458 = __f0;
t_459 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129();
t_460 = k_strata_kernel_debug_types_SeparationId_99a171d6(v_458);
t_461 = __nm_cat(t_459, &*{t_460});
t_462 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_461, &*{t_462});
}
_ => {
__nm_trap();
}
}
}
return r_463;
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2(mut a0: Tstrata_types_SeparationDef) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008();
t_1 = k_strata_kernel_debug_types_SeparationId_99a171d6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_str_366768f8(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e();
return __nm_cat(t_18, &*{t_19});
}

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init() -> Arc<String> {
return Arc::new(String::from(", right: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357() -> Arc<String> { __nm_konst(16235022967547098475u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e() -> Arc<String> { __nm_konst(7909333296885593195u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init() -> Arc<String> {
return Arc::new(String::from(", left_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971() -> Arc<String> { __nm_konst(16531522529303203536u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init() -> Arc<String> {
return Arc::new(String::from(", left: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d() -> Arc<String> { __nm_konst(14481889235209222375u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init() -> Arc<String> {
return Arc::new(String::from(", right_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f() -> Arc<String> { __nm_konst(1172148545429874967u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init) }

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6(mut a0: Tstrata_types_SeparationId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66() -> Arc<String> { __nm_konst(17631473073642684338u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66", k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init) }

fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init() -> Arc<String> {
return Arc::new(String::from("SeparationId("));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217() -> Arc<String> { __nm_konst(9288852649847127869u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217", k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init) }

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4(mut a0: Tstrata_types_StateRevision) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7() -> Arc<String> { __nm_konst(6812051879126834807u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7", k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init) }

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init() -> Arc<String> {
return Arc::new(String::from("StateRevision("));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f() -> Arc<String> { __nm_konst(11898151779782115178u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f", k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_5: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957();
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_4 = __f0;
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957() -> Tstrata_types_Value { __nm_konst(6262551974969453265u64, "k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957", k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_b91a9241(mut a0: Tstrata_types_EvalError) -> Arc<String> {
return a0.f_0;
}

