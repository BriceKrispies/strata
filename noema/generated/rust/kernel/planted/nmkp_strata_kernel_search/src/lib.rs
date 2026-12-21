#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_search_apply_95751212_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut r_370: Tstd_Tuple2_19b4253f;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Arc<String>;
v_0 = __f0;
v_1 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o2(v_0, v_1, a0);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut v_6: Tstrata_types_ObjectTypeId;
let mut v_7: Tstrata_types_FieldDef;
v_6 = __f0;
v_7 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o3(v_6, v_7, a0);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_12: Tstrata_types_ObjectTypeId;
let mut v_13: Tstrata_types_FieldId;
let mut v_14: Arc<String>;
let mut v_15: Tstrata_types_ObjectTypeId;
let mut v_16: Tstrata_types_OnDelete;
let mut v_17: u8;
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
v_15 = __f3;
v_16 = __f4;
v_17 = __f5;
r_370 = k_strata_kernel_search_apply_95751212_u_o4(v_12, v_13, v_14, v_15, v_16, v_17, a0);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut v_22: Tstrata_types_ObjectTypeId;
let mut v_23: Tstrata_types_FieldId;
v_22 = __f0;
v_23 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o5(v_22, v_23, a0);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut v_28: Tstrata_types_ObjectTypeId;
let mut v_29: Tstrata_types_ConstraintDef;
v_28 = __f0;
v_29 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o6(v_28, v_29, a0);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut v_34: Tstrata_types_ObjectTypeId;
let mut v_35: Tstrata_types_ConstraintId;
v_34 = __f0;
v_35 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o7(v_34, v_35, a0);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut v_40: Tstrata_types_RoleDef;
v_40 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o8(v_40, a0);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut v_45: Tstrata_types_RoleId;
let mut v_46: Arc<Vec<Tstrata_types_Permission>>;
v_45 = __f0;
v_46 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o9(v_45, v_46, a0);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut v_51: Tstrata_types_PolicyDef;
v_51 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o10(v_51, a0);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut v_56: Tstrata_types_PolicyId;
v_56 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o11(v_56, a0);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut v_61: Tstrata_types_WorkflowDef;
v_61 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o12(v_61, a0);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut v_66: Tstrata_types_WorkflowId;
v_66 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o13(v_66, a0);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_71: Tstrata_types_QueryDef;
v_71 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o14(v_71, a0);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut v_76: Tstrata_types_QueryId;
v_76 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o15(v_76, a0);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut v_81: Tstrata_types_ViewDef;
v_81 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o16(v_81, a0);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut v_86: Tstrata_types_ViewId;
v_86 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o17(v_86, a0);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut v_91: Tstrata_types_TriggerDef;
v_91 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o18(v_91, a0);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut v_96: Tstrata_types_TriggerId;
v_96 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o19(v_96, a0);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut v_101: Tstrata_types_AutomationDef;
v_101 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o20(v_101, a0);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut v_106: Tstrata_types_WorkflowId;
v_106 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o21(v_106, a0);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut v_111: Tstrata_types_TenantOperationDef;
v_111 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o22(v_111, a0);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut v_116: Tstrata_types_TenantOperationId;
v_116 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o23(v_116, a0);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut v_121: Tstrata_types_ObjectTypeId;
let mut v_122: Tstrata_types_UniqueDef;
v_121 = __f0;
v_122 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o24(v_121, v_122, a0);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut v_127: Tstrata_types_ObjectTypeId;
let mut v_128: Tstrata_types_ConstraintId;
v_127 = __f0;
v_128 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o25(v_127, v_128, a0);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut v_133: Tstrata_types_SettingDef;
v_133 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o26(v_133, a0);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut v_138: Tstrata_types_SettingId;
v_138 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o27(v_138, a0);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut v_143: Tstrata_types_CapabilityDef;
v_143 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o28(v_143, a0);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut v_148: Tstrata_types_CapabilityName;
v_148 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o29(v_148, a0);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut v_153: Tstrata_types_LedgerUnitDecl;
v_153 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o30(v_153, a0);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut v_158: Tstrata_types_LedgerPoolDecl;
v_158 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o31(v_158, a0);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut v_163: Tstrata_types_LedgerLimit;
v_163 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o32(v_163, a0);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut v_168: Tstrata_types_LedgerDefinitionRef;
v_168 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o33(v_168, a0);
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut v_173: Tstrata_types_ObjectTypeId;
let mut v_174: Tstrata_types_RetentionRule;
v_173 = __f0;
v_174 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o34(v_173, v_174, a0);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut v_179: Tstrata_types_ObjectTypeId;
v_179 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o35(v_179, a0);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut v_184: Tstrata_types_ObjectTypeId;
let mut v_185: Tstrata_types_PublicationDef;
v_184 = __f0;
v_185 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o36(v_184, v_185, a0);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut v_190: Tstrata_types_ObjectTypeId;
v_190 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o37(v_190, a0);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut v_195: Tstrata_types_ObjectTypeId;
let mut v_196: Tstrata_types_FieldId;
v_195 = __f0;
v_196 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o38(v_195, v_196, a0);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut v_201: Tstrata_types_ObjectTypeId;
v_201 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o39(v_201, a0);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut v_206: Tstrata_types_ObjectTypeId;
let mut v_207: Tstrata_types_FieldId;
v_206 = __f0;
v_207 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o40(v_206, v_207, a0);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut v_212: Tstrata_types_ObjectTypeId;
v_212 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o41(v_212, a0);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut v_217: Tstrata_types_ObjectTypeId;
let mut v_218: u8;
v_217 = __f0;
v_218 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o42(v_217, v_218, a0);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut v_223: Tstrata_types_RoleId;
v_223 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o43(v_223, a0);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut v_228: Tstrata_types_MailTemplateDecl;
v_228 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o44(v_228, a0);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut v_233: Tstrata_types_TemplateId;
v_233 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o45(v_233, a0);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut v_238: Tstrata_types_NoticeTemplateDecl;
v_238 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o46(v_238, a0);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut v_243: Tstrata_types_TemplateId;
v_243 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o47(v_243, a0);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut v_248: Tstrata_types_TokenDecl;
v_248 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o48(v_248, a0);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut v_253: Arc<String>;
v_253 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o49(v_253, a0);
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut v_258: Tstrata_types_InstalledProduct;
v_258 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o50(v_258, a0);
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut v_263: Tstrata_types_ProductId;
v_263 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o51(v_263, a0);
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut v_268: Tstrata_types_ObjectTypeId;
let mut v_269: Arc<Vec<Tstrata_types_FieldId>>;
v_268 = __f0;
v_269 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o0(v_268, v_269, a0);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut v_290: Tstrata_types_ObjectTypeId;
v_290 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o1(v_290, a0);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut v_309: Tstrata_types_ObjectTypeId;
v_309 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o52(v_309, a0);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_314: Tstrata_types_ObjectTypeId;
let mut v_315: Tstrata_types_FieldId;
let mut v_316: Tstrata_types_FieldId;
v_314 = __f0;
v_315 = __f1;
v_316 = __f2;
r_370 = k_strata_kernel_search_apply_95751212_u_o53(v_314, v_315, v_316, a0);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_321: Tstrata_types_ObjectTypeId;
let mut v_322: Tstrata_types_FieldId;
let mut v_323: Tstrata_types_FieldId;
let mut v_324: Tstrata_types_FieldId;
v_321 = __f0;
v_322 = __f1;
v_323 = __f2;
v_324 = __f3;
r_370 = k_strata_kernel_search_apply_95751212_u_o54(v_321, v_322, v_323, v_324, a0);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_329: Tstrata_types_ObjectTypeId;
let mut v_330: Tstrata_types_FieldId;
let mut v_331: Tstrata_types_FieldType;
let mut v_332: Tstrata_types_Expr;
let mut v_333: Tstrata_types_Expr;
let mut v_334: Tstd_Option_b2614e51;
v_329 = __f0;
v_330 = __f1;
v_331 = __f2;
v_332 = __f3;
v_333 = __f4;
v_334 = __f5;
r_370 = k_strata_kernel_search_apply_95751212_u_o55(v_329, v_330, v_331, v_332, v_333, v_334, a0);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut v_339: Arc<String>;
let mut v_340: Tstrata_types_UiElement;
v_339 = __f0;
v_340 = __f1;
r_370 = k_strata_kernel_search_apply_95751212_u_o56(v_339, v_340, a0);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut v_345: Arc<String>;
v_345 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o57(v_345, a0);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut v_350: Tstrata_types_HoldRule;
v_350 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o58(v_350, a0);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut v_355: Tstrata_types_HoldRuleId;
v_355 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o59(v_355, a0);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut v_360: Tstrata_types_SeparationDef;
v_360 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o60(v_360, a0);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut v_365: Tstrata_types_SeparationId;
v_365 = __f0;
r_370 = k_strata_kernel_search_apply_95751212_u_o61(v_365, a0);
}
_ => {
__nm_trap();
}
}
}
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o0(mut v_268: Tstrata_types_ObjectTypeId, mut v_269: Arc<Vec<Tstrata_types_FieldId>>, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_270: Arc<String>;
let mut t_271: Big;
let mut t_272: Big;
let mut t_273: u8;
let mut r_289: Tstd_Tuple2_19b4253f;
let mut r_370: Tstd_Tuple2_19b4253f;
x_270 = v_268.f_0.clone();
t_271 = __nm_bofu((((v_269.len() as u64)) as u128));
t_272 = Big::S(0i64);
t_273 = __nm_beq(t_271, t_272);
if (t_273) != 0 {
let mut t_274: Arc<String>;
let mut t_275: Tstrata_types_Result_bf59562b;
t_274 = __nm_cat(x_270, &*{": a searchable declaration names a field; clear it to index none"});
t_275 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_274)) };
r_289 = Tstd_Tuple2_19b4253f { f_0: t_275, f_1: a0 };
} else {
let mut t_276: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_277: Tstd_Option_c840c1c2;
let mut r_288: Tstd_Tuple2_19b4253f;
t_276 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_277 = k_std_map_get_72d7be2b_u(t_276, a0.f_1.clone(), v_268.clone());
{ let __nm_s = x_277;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_278: Arc<String>;
let mut t_279: Tstrata_types_Result_bf59562b;
t_278 = __nm_cat(__nm_t9880ae915aa7ed53(), &*{x_270});
t_279 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_278)) };
r_288 = Tstd_Tuple2_19b4253f { f_0: t_279, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_280: Tstrata_types_ObjectTypeDef;
let mut t_281: Tstd_Option_a1c65d1b;
let mut x_282: Tstrata_types_ObjectTypeDef;
let mut t_283: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_284: Tstd_Map_8000f1a8;
let mut t_285: Arc<String>;
let mut t_286: Tstrata_types_Result_bf59562b;
let mut t_287: Tstrata_types_TenantSchema;
v_280 = __f0;
t_281 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_269)) };
x_282 = Tstrata_types_ObjectTypeDef { f_0: v_280.f_0, f_1: v_280.f_1, f_2: v_280.f_2, f_3: v_280.f_3, f_4: v_280.f_4, f_5: v_280.f_5, f_6: v_280.f_6, f_7: v_280.f_7, f_8: v_280.f_8, f_9: t_281, f_10: v_280.f_10 };
t_283 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_284 = k_std_map_insert_45005843_u(t_283, a0.f_1, v_268, x_282);
t_285 = __nm_cat(__nm_t447287130fa5f0e1(), &*{x_270});
t_286 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_285)) };
t_287 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: x_284, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_288 = Tstd_Tuple2_19b4253f { f_0: t_286, f_1: t_287 };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_288;
}
r_370 = r_289;
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o1(mut v_290: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_291: Arc<String>;
let mut t_292: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_293: Tstd_Option_c840c1c2;
let mut r_308: Tstd_Tuple2_19b4253f;
let mut r_370: Tstd_Tuple2_19b4253f;
x_291 = v_290.f_0.clone();
t_292 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_293 = k_std_map_get_72d7be2b_u(t_292, a0.f_1.clone(), v_290.clone());
{ let __nm_s = x_293;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_294: Arc<String>;
let mut t_295: Tstrata_types_Result_bf59562b;
t_294 = __nm_cat(__nm_t9880ae915aa7ed53(), &*{x_291});
t_295 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_294)) };
r_308 = Tstd_Tuple2_19b4253f { f_0: t_295, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_296: Tstrata_types_ObjectTypeDef;
let mut r_307: Tstd_Tuple2_19b4253f;
v_296 = __f0;
{ let __nm_s = v_296.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
let mut t_297: Arc<String>;
let mut t_298: Tstrata_types_Result_bf59562b;
t_297 = __nm_cat(x_291, &*{" declares no searchable fields"});
t_298 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_297)) };
r_307 = Tstd_Tuple2_19b4253f { f_0: t_298, f_1: a0 };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut t_300: Tstd_Option_a1c65d1b;
let mut x_301: Tstrata_types_ObjectTypeDef;
let mut t_302: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_303: Tstd_Map_8000f1a8;
let mut t_304: Arc<String>;
let mut t_305: Tstrata_types_Result_bf59562b;
let mut t_306: Tstrata_types_TenantSchema;
t_300 = __nm_c47aed6b0e14f986c();
x_301 = Tstrata_types_ObjectTypeDef { f_0: v_296.f_0, f_1: v_296.f_1, f_2: v_296.f_2, f_3: v_296.f_3, f_4: v_296.f_4, f_5: v_296.f_5, f_6: v_296.f_6, f_7: v_296.f_7, f_8: v_296.f_8, f_9: t_300, f_10: v_296.f_10 };
t_302 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_303 = k_std_map_insert_45005843_u(t_302, a0.f_1, v_290, x_301);
t_304 = __nm_cat(__nm_tafe428f5fcc57f5b(), &*{x_291});
t_305 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_304)) };
t_306 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: x_303, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_307 = Tstd_Tuple2_19b4253f { f_0: t_305, f_1: t_306 };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_307;
}
_ => {
__nm_trap();
}
}
}
r_370 = r_308;
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o10(mut v_51: Tstrata_types_PolicyDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_52: Tstrata_types_SchemaChange;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_52 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_51)) };
t_53 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_52);
t_54 = __nm_cat(t_53, &*{" is not a change of searchable fields"});
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o11(mut v_56: Tstrata_types_PolicyId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_57: Tstrata_types_SchemaChange;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_57 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_56)) };
t_58 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_57);
t_59 = __nm_cat(t_58, &*{" is not a change of searchable fields"});
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o12(mut v_61: Tstrata_types_WorkflowDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_62: Tstrata_types_SchemaChange;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_61)) };
t_63 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_62);
t_64 = __nm_cat(t_63, &*{" is not a change of searchable fields"});
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o13(mut v_66: Tstrata_types_WorkflowId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_67: Tstrata_types_SchemaChange;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_67 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_66)) };
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_67);
t_69 = __nm_cat(t_68, &*{" is not a change of searchable fields"});
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o14(mut v_71: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_72: Tstrata_types_SchemaChange;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_72);
t_74 = __nm_cat(t_73, &*{" is not a change of searchable fields"});
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o15(mut v_76: Tstrata_types_QueryId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_77: Tstrata_types_SchemaChange;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_77 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_76)) };
t_78 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_77);
t_79 = __nm_cat(t_78, &*{" is not a change of searchable fields"});
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o16(mut v_81: Tstrata_types_ViewDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_82: Tstrata_types_SchemaChange;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_82 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_81)) };
t_83 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_82);
t_84 = __nm_cat(t_83, &*{" is not a change of searchable fields"});
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o17(mut v_86: Tstrata_types_ViewId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_87: Tstrata_types_SchemaChange;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_86)) };
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_87);
t_89 = __nm_cat(t_88, &*{" is not a change of searchable fields"});
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o18(mut v_91: Tstrata_types_TriggerDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_92: Tstrata_types_SchemaChange;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_91)) };
t_93 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_92);
t_94 = __nm_cat(t_93, &*{" is not a change of searchable fields"});
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o19(mut v_96: Tstrata_types_TriggerId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_97: Tstrata_types_SchemaChange;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_97 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_96)) };
t_98 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_97);
t_99 = __nm_cat(t_98, &*{" is not a change of searchable fields"});
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o2(mut v_0: Tstrata_types_ObjectTypeId, mut v_1: Arc<String>, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_2: Tstrata_types_SchemaChange;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_2);
t_4 = __nm_cat(t_3, &*{" is not a change of searchable fields"});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o20(mut v_101: Tstrata_types_AutomationDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_102: Tstrata_types_SchemaChange;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_102);
t_104 = __nm_cat(t_103, &*{" is not a change of searchable fields"});
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o21(mut v_106: Tstrata_types_WorkflowId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_107: Tstrata_types_SchemaChange;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_106)) };
t_108 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_107);
t_109 = __nm_cat(t_108, &*{" is not a change of searchable fields"});
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o22(mut v_111: Tstrata_types_TenantOperationDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_112: Tstrata_types_SchemaChange;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_112 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_111)) };
t_113 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_112);
t_114 = __nm_cat(t_113, &*{" is not a change of searchable fields"});
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o23(mut v_116: Tstrata_types_TenantOperationId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_117: Tstrata_types_SchemaChange;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_116)) };
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_117);
t_119 = __nm_cat(t_118, &*{" is not a change of searchable fields"});
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o24(mut v_121: Tstrata_types_ObjectTypeId, mut v_122: Tstrata_types_UniqueDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_123: Tstrata_types_SchemaChange;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_123 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_121, v_122)) };
t_124 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_123);
t_125 = __nm_cat(t_124, &*{" is not a change of searchable fields"});
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o25(mut v_127: Tstrata_types_ObjectTypeId, mut v_128: Tstrata_types_ConstraintId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_129: Tstrata_types_SchemaChange;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_129 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_127, v_128)) };
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_129);
t_131 = __nm_cat(t_130, &*{" is not a change of searchable fields"});
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o26(mut v_133: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_134: Tstrata_types_SchemaChange;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_134 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_133)) };
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_134);
t_136 = __nm_cat(t_135, &*{" is not a change of searchable fields"});
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o27(mut v_138: Tstrata_types_SettingId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_139: Tstrata_types_SchemaChange;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_138)) };
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_139);
t_141 = __nm_cat(t_140, &*{" is not a change of searchable fields"});
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o28(mut v_143: Tstrata_types_CapabilityDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_144: Tstrata_types_SchemaChange;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_144 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_143)) };
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_144);
t_146 = __nm_cat(t_145, &*{" is not a change of searchable fields"});
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o29(mut v_148: Tstrata_types_CapabilityName, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_149: Tstrata_types_SchemaChange;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_148)) };
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_149);
t_151 = __nm_cat(t_150, &*{" is not a change of searchable fields"});
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o3(mut v_6: Tstrata_types_ObjectTypeId, mut v_7: Tstrata_types_FieldDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_8: Tstrata_types_SchemaChange;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_8 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_6, v_7)) };
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_8);
t_10 = __nm_cat(t_9, &*{" is not a change of searchable fields"});
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o30(mut v_153: Tstrata_types_LedgerUnitDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_154: Tstrata_types_SchemaChange;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_154 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_153)) };
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_154);
t_156 = __nm_cat(t_155, &*{" is not a change of searchable fields"});
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o31(mut v_158: Tstrata_types_LedgerPoolDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_159: Tstrata_types_SchemaChange;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_159 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_158)) };
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_159);
t_161 = __nm_cat(t_160, &*{" is not a change of searchable fields"});
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o32(mut v_163: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_164: Tstrata_types_SchemaChange;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_164);
t_166 = __nm_cat(t_165, &*{" is not a change of searchable fields"});
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o33(mut v_168: Tstrata_types_LedgerDefinitionRef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_169: Tstrata_types_SchemaChange;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_169 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_168)) };
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_169);
t_171 = __nm_cat(t_170, &*{" is not a change of searchable fields"});
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o34(mut v_173: Tstrata_types_ObjectTypeId, mut v_174: Tstrata_types_RetentionRule, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_175: Tstrata_types_SchemaChange;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_175 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_173, v_174)) };
t_176 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_175);
t_177 = __nm_cat(t_176, &*{" is not a change of searchable fields"});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o35(mut v_179: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_180: Tstrata_types_SchemaChange;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_180 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_179)) };
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_180);
t_182 = __nm_cat(t_181, &*{" is not a change of searchable fields"});
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o36(mut v_184: Tstrata_types_ObjectTypeId, mut v_185: Tstrata_types_PublicationDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_186: Tstrata_types_SchemaChange;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_186 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_184, v_185)) };
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_186);
t_188 = __nm_cat(t_187, &*{" is not a change of searchable fields"});
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o37(mut v_190: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_191: Tstrata_types_SchemaChange;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_191 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_190)) };
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_191);
t_193 = __nm_cat(t_192, &*{" is not a change of searchable fields"});
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_193)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o38(mut v_195: Tstrata_types_ObjectTypeId, mut v_196: Tstrata_types_FieldId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_197: Tstrata_types_SchemaChange;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_197 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_195, v_196)) };
t_198 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_197);
t_199 = __nm_cat(t_198, &*{" is not a change of searchable fields"});
t_200 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_200, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o39(mut v_201: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_202: Tstrata_types_SchemaChange;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_202 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_201)) };
t_203 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_202);
t_204 = __nm_cat(t_203, &*{" is not a change of searchable fields"});
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o4(mut v_12: Tstrata_types_ObjectTypeId, mut v_13: Tstrata_types_FieldId, mut v_14: Arc<String>, mut v_15: Tstrata_types_ObjectTypeId, mut v_16: Tstrata_types_OnDelete, mut v_17: u8, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_18: Tstrata_types_SchemaChange;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_12, v_13, v_14, v_15, v_16, v_17)) };
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_18);
t_20 = __nm_cat(t_19, &*{" is not a change of searchable fields"});
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o40(mut v_206: Tstrata_types_ObjectTypeId, mut v_207: Tstrata_types_FieldId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_208: Tstrata_types_SchemaChange;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_208 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_206, v_207)) };
t_209 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_208);
t_210 = __nm_cat(t_209, &*{" is not a change of searchable fields"});
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o41(mut v_212: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_213: Tstrata_types_SchemaChange;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_213 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_212)) };
t_214 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_213);
t_215 = __nm_cat(t_214, &*{" is not a change of searchable fields"});
t_216 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_215)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_216, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o42(mut v_217: Tstrata_types_ObjectTypeId, mut v_218: u8, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_219: Tstrata_types_SchemaChange;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_219 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_217, v_218)) };
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_219);
t_221 = __nm_cat(t_220, &*{" is not a change of searchable fields"});
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o43(mut v_223: Tstrata_types_RoleId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_224: Tstrata_types_SchemaChange;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_224 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_223)) };
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_224);
t_226 = __nm_cat(t_225, &*{" is not a change of searchable fields"});
t_227 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_226)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_227, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o44(mut v_228: Tstrata_types_MailTemplateDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_229: Tstrata_types_SchemaChange;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_229 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_228)) };
t_230 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_229);
t_231 = __nm_cat(t_230, &*{" is not a change of searchable fields"});
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o45(mut v_233: Tstrata_types_TemplateId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_234: Tstrata_types_SchemaChange;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_234 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_233)) };
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_234);
t_236 = __nm_cat(t_235, &*{" is not a change of searchable fields"});
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o46(mut v_238: Tstrata_types_NoticeTemplateDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_239: Tstrata_types_SchemaChange;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_239 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_238)) };
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_239);
t_241 = __nm_cat(t_240, &*{" is not a change of searchable fields"});
t_242 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_241)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_242, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o47(mut v_243: Tstrata_types_TemplateId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_244: Tstrata_types_SchemaChange;
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
let mut t_247: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_244 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_243)) };
t_245 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_244);
t_246 = __nm_cat(t_245, &*{" is not a change of searchable fields"});
t_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_247, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o48(mut v_248: Tstrata_types_TokenDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_249: Tstrata_types_SchemaChange;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_249 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_248)) };
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_249);
t_251 = __nm_cat(t_250, &*{" is not a change of searchable fields"});
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o49(mut v_253: Arc<String>, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_254: Tstrata_types_SchemaChange;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_254 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_253)) };
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_254);
t_256 = __nm_cat(t_255, &*{" is not a change of searchable fields"});
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o5(mut v_22: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_FieldId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_24: Tstrata_types_SchemaChange;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_22, v_23)) };
t_25 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_24);
t_26 = __nm_cat(t_25, &*{" is not a change of searchable fields"});
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o50(mut v_258: Tstrata_types_InstalledProduct, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_259: Tstrata_types_SchemaChange;
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_259 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_258)) };
t_260 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_259);
t_261 = __nm_cat(t_260, &*{" is not a change of searchable fields"});
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o51(mut v_263: Tstrata_types_ProductId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_264: Tstrata_types_SchemaChange;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_264 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_263)) };
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_264);
t_266 = __nm_cat(t_265, &*{" is not a change of searchable fields"});
t_267 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_266)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_267, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o52(mut v_309: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_310: Tstrata_types_SchemaChange;
let mut t_311: Arc<String>;
let mut t_312: Arc<String>;
let mut t_313: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_310 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_309)) };
t_311 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_310);
t_312 = __nm_cat(t_311, &*{" is not a change of searchable fields"});
t_313 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_312)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_313, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o53(mut v_314: Tstrata_types_ObjectTypeId, mut v_315: Tstrata_types_FieldId, mut v_316: Tstrata_types_FieldId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_317: Tstrata_types_SchemaChange;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
let mut t_320: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_317 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_314, v_315, v_316)) };
t_318 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_317);
t_319 = __nm_cat(t_318, &*{" is not a change of searchable fields"});
t_320 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_319)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_320, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o54(mut v_321: Tstrata_types_ObjectTypeId, mut v_322: Tstrata_types_FieldId, mut v_323: Tstrata_types_FieldId, mut v_324: Tstrata_types_FieldId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_325: Tstrata_types_SchemaChange;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_325 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_321, v_322, v_323, v_324)) };
t_326 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_325);
t_327 = __nm_cat(t_326, &*{" is not a change of searchable fields"});
t_328 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_327)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_328, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o55(mut v_329: Tstrata_types_ObjectTypeId, mut v_330: Tstrata_types_FieldId, mut v_331: Tstrata_types_FieldType, mut v_332: Tstrata_types_Expr, mut v_333: Tstrata_types_Expr, mut v_334: Tstd_Option_b2614e51, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_335: Tstrata_types_SchemaChange;
let mut t_336: Arc<String>;
let mut t_337: Arc<String>;
let mut t_338: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_335 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_329, v_330, v_331, v_332, v_333, v_334)) };
t_336 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_335);
t_337 = __nm_cat(t_336, &*{" is not a change of searchable fields"});
t_338 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_337)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_338, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o56(mut v_339: Arc<String>, mut v_340: Tstrata_types_UiElement, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_341: Tstrata_types_SchemaChange;
let mut t_342: Arc<String>;
let mut t_343: Arc<String>;
let mut t_344: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_341 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_339, v_340)) };
t_342 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_341);
t_343 = __nm_cat(t_342, &*{" is not a change of searchable fields"});
t_344 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_343)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_344, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o57(mut v_345: Arc<String>, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_346: Tstrata_types_SchemaChange;
let mut t_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_346 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_345)) };
t_347 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_346);
t_348 = __nm_cat(t_347, &*{" is not a change of searchable fields"});
t_349 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_348)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_349, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o58(mut v_350: Tstrata_types_HoldRule, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_351: Tstrata_types_SchemaChange;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_351 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_350)) };
t_352 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_351);
t_353 = __nm_cat(t_352, &*{" is not a change of searchable fields"});
t_354 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_353)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_354, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o59(mut v_355: Tstrata_types_HoldRuleId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_356: Tstrata_types_SchemaChange;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_356 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_355)) };
t_357 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_356);
t_358 = __nm_cat(t_357, &*{" is not a change of searchable fields"});
t_359 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_358)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_359, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o6(mut v_28: Tstrata_types_ObjectTypeId, mut v_29: Tstrata_types_ConstraintDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_30: Tstrata_types_SchemaChange;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_30 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_28, v_29)) };
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_30);
t_32 = __nm_cat(t_31, &*{" is not a change of searchable fields"});
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o60(mut v_360: Tstrata_types_SeparationDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_361: Tstrata_types_SchemaChange;
let mut t_362: Arc<String>;
let mut t_363: Arc<String>;
let mut t_364: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_361 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_360)) };
t_362 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_361);
t_363 = __nm_cat(t_362, &*{" is not a change of searchable fields"});
t_364 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_363)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_364, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o61(mut v_365: Tstrata_types_SeparationId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_366: Tstrata_types_SchemaChange;
let mut t_367: Arc<String>;
let mut t_368: Arc<String>;
let mut t_369: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_366 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_365)) };
t_367 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_366);
t_368 = __nm_cat(t_367, &*{" is not a change of searchable fields"});
t_369 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_368)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_369, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o7(mut v_34: Tstrata_types_ObjectTypeId, mut v_35: Tstrata_types_ConstraintId, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_36: Tstrata_types_SchemaChange;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_36 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_34, v_35)) };
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_36);
t_38 = __nm_cat(t_37, &*{" is not a change of searchable fields"});
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o8(mut v_40: Tstrata_types_RoleDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_41: Tstrata_types_SchemaChange;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_41);
t_43 = __nm_cat(t_42, &*{" is not a change of searchable fields"});
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_apply_95751212_u_o9(mut v_45: Tstrata_types_RoleId, mut v_46: Arc<Vec<Tstrata_types_Permission>>, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut x_47: Tstrata_types_SchemaChange;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Tstrata_types_Result_bf59562b;
let mut r_370: Tstd_Tuple2_19b4253f;
x_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_45, v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_47);
t_49 = __nm_cat(t_48, &*{" is not a change of searchable fields"});
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
return r_370;
}

pub fn k_strata_kernel_search_problems_833baaed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.search.problems");
let mut t_2: Tstrata_types_ObjectTypeDef;
let mut x_6: Arc<String>;
let mut r_68: Arc<Vec<Arc<String>>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = t_2.f_0.f_0;
{ let __nm_s = t_2.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_68 = t_1;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_12: Arc<Vec<Arc<String>>>;
let mut x_13: Arc<Vec<Arc<String>>>;
let mut t_14: Big;
let mut t_15: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
let mut x_25: Arc<Vec<Arc<String>>>;
let mut t_26: Tstd_Set_9f8c6afd;
let mut t_27: Tstd_Tuple2_bf336508;
let mut t_28: Tstd_Tuple2_bf336508;
let mut t_30: u64;
let mut t_31: u64;
let mut x_67: Tstd_Tuple2_bf336508;
v_7 = __f0;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(x_8.clone(), t_9);
if (t_10) != 0 {
let mut t_11: Arc<String>;
t_11 = __nm_cat(x_6.clone(), &*{": a searchable declaration names a field"});
r_12 = { let mut __t = t_1; let __v = t_11; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_12 = t_1;
}
x_13 = r_12;
t_14 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_15 = __nm_blt(t_14, x_8.clone());
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_16 = __nm_bdec(x_8);
t_17 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(__nm_t8fb1d9bd613f09bd(), &*{t_18});
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = __nm_cat(__nm_t845cbaf71d78daef(), &*{t_20});
t_22 = __nm_cat(x_6.clone(), &*{t_21});
t_23 = __nm_cat(__nm_t59cd9d22f132bbb7(), &*{t_22});
r_24 = { let mut __t = x_13; let __v = t_23; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_24 = x_13;
}
x_25 = r_24;
t_26 = k_std_set_empty_2e508217();
t_27 = Tstd_Tuple2_bf336508 { f_0: t_26, f_1: x_25 };
t_28 = t_27;
t_30 = 0u64;
t_31 = (v_7.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.search.problems");
let mut t_29: Tstrata_types_FieldId;
let mut x_33: Arc<String>;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_35: u8;
let mut r_39: Arc<Vec<Arc<String>>>;
let mut x_40: Arc<Vec<Arc<String>>>;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_42: Tstd_Option_0e9265c3;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_66: Tstd_Set_9f8c6afd;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = v_7[__nm_ix(t_30)].clone();
x_33 = t_29.f_0.clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_35 = k_std_set_has_f402d93c_u(t_34, t_28.f_0.clone(), t_29.clone());
if (x_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
t_36 = __nm_cat(x_33.clone(), &*{" is named twice"});
t_37 = __nm_cat(__nm_teb8c5e5298111720(), &*{t_36});
t_38 = __nm_cat(x_6.clone(), &*{t_37});
r_39 = { let mut __t = t_28.f_1; let __v = t_38; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_39 = t_28.f_1;
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_42 = k_std_map_get_57f6cd71_u(t_41, t_2.f_2.clone(), t_29.clone());
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_43 = __nm_cat(x_33, &*{" is not a field"});
t_44 = __nm_cat(__nm_teb8c5e5298111720(), &*{t_43});
t_45 = __nm_cat(x_6.clone(), &*{t_44});
r_63 = { let mut __t = x_40; let __v = t_45; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_46: Tstrata_types_FieldDef;
let mut x_47: u8;
let mut x_48: Arc<String>;
let mut r_54: Arc<Vec<Arc<String>>>;
let mut x_55: Arc<Vec<Arc<String>>>;
let mut r_62: Arc<Vec<Arc<String>>>;
v_46 = __f0;
x_47 = k_strata_kernel_search_text_like_31815e69(v_46.f_2.clone());
x_48 = k_strata_kernel_types_FieldType_name_f8696b0f(v_46.f_2);
if (x_47) != 0 {
r_54 = x_40;
} else {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_49 = __nm_cat(x_48, &*{" is not text"});
t_50 = __nm_cat(__nm_taec6563c184d37a1(), &*{t_49});
t_51 = __nm_cat(x_33.clone(), &*{t_50});
t_52 = __nm_cat(__nm_teb8c5e5298111720(), &*{t_51});
t_53 = __nm_cat(x_6.clone(), &*{t_52});
r_54 = { let mut __t = x_40; let __v = t_53; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
x_55 = r_54;
{ let __nm_s = v_46.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_62 = x_55;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_56: Tstrata_types_PersonalDeclaration;
let mut t_57: u8;
let mut r_61: Arc<Vec<Arc<String>>>;
v_56 = __f0;
t_57 = ((v_56.f_2) ^ (1u8));
if (t_57) != 0 {
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
t_58 = __nm_cat(x_33, &*{" is personal and its declaration is not searchable (D-6585)"});
t_59 = __nm_cat(__nm_teb8c5e5298111720(), &*{t_58});
t_60 = __nm_cat(x_6.clone(), &*{t_59});
r_61 = { let mut __t = x_55; let __v = t_60; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_61 = x_55;
}
r_62 = r_61;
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
x_64 = r_63;
t_65 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_66 = k_std_set_insert_7629e770_u(t_65, t_28.f_0, t_29);
t_28 = Tstd_Tuple2_bf336508 { f_0: t_66, f_1: x_64 };
t_30 = (t_30).wrapping_add(1u64);
}
x_67 = t_28;
r_68 = x_67.f_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_68;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_search_text_like_31815e69(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_13: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_2: Tstrata_types_FieldType;
let mut r_9: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
_ => {
r_9 = 0u8;
}
}
}
r_13 = r_9;
}
_ => {
r_13 = 0u8;
}
}
}
return r_13;
}

struct __nm_Ks {
__nm_c47aed6b0e14f986c: std::cell::RefCell<Option<Tstd_Option_a1c65d1b>>,
__nm_t447287130fa5f0e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59cd9d22f132bbb7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t845cbaf71d78daef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8fb1d9bd613f09bd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9880ae915aa7ed53: std::cell::RefCell<Option<Arc<String>>>,
__nm_taec6563c184d37a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tafe428f5fcc57f5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb8c5e5298111720: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c47aed6b0e14f986c: std::cell::RefCell::new(None), __nm_t447287130fa5f0e1: std::cell::RefCell::new(None), __nm_t59cd9d22f132bbb7: std::cell::RefCell::new(None), __nm_t845cbaf71d78daef: std::cell::RefCell::new(None), __nm_t8fb1d9bd613f09bd: std::cell::RefCell::new(None), __nm_t9880ae915aa7ed53: std::cell::RefCell::new(None), __nm_taec6563c184d37a1: std::cell::RefCell::new(None), __nm_tafe428f5fcc57f5b: std::cell::RefCell::new(None), __nm_teb8c5e5298111720: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c47aed6b0e14f986c() -> Tstd_Option_a1c65d1b { __NM_KS.with(|k| __nm_kget(&k.__nm_c47aed6b0e14f986c, || Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) })) }
#[inline]
fn __nm_t447287130fa5f0e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t447287130fa5f0e1, || Arc::new(String::from("set searchable fields of ")))) }
#[inline]
fn __nm_t59cd9d22f132bbb7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59cd9d22f132bbb7, || Arc::new(String::from("limit: ")))) }
#[inline]
fn __nm_t845cbaf71d78daef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t845cbaf71d78daef, || Arc::new(String::from(": ")))) }
#[inline]
fn __nm_t8fb1d9bd613f09bd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8fb1d9bd613f09bd, || Arc::new(String::from(" searchable fields, more than the maximum of ")))) }
#[inline]
fn __nm_t9880ae915aa7ed53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9880ae915aa7ed53, || Arc::new(String::from("no object type ")))) }
#[inline]
fn __nm_taec6563c184d37a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taec6563c184d37a1, || Arc::new(String::from(" of type ")))) }
#[inline]
fn __nm_tafe428f5fcc57f5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tafe428f5fcc57f5b, || Arc::new(String::from("clear searchable fields of ")))) }
#[inline]
fn __nm_teb8c5e5298111720() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb8c5e5298111720, || Arc::new(String::from(": searchable field ")))) }

