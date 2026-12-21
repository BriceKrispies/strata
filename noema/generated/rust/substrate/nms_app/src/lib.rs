#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
pub use nms_std::*;
pub use nms_std_array::*;
pub use nms_std_char_cyc_1::*;
pub use nms_std_char_cyc_2::*;
pub use nms_std_char_cyc_3::*;
pub use nms_std_char_cyc_4::*;
pub use nms_std_cmp::*;
pub use nms_std_crypto::*;
pub use nms_std_eq::*;
pub use nms_std_f64::*;
pub use nms_std_int::*;
pub use nms_std_json::*;
pub use nms_std_set::*;
pub use nms_std_utf8::*;
pub use nms_strata_kernel_agents::*;
pub use nms_strata_kernel_aggregates::*;
pub use nms_strata_kernel_approvals::*;
pub use nms_strata_kernel_automation::*;
pub use nms_strata_kernel_canon::*;
pub use nms_strata_kernel_debug_cyc::*;
pub use nms_strata_kernel_declared_types::*;
pub use nms_strata_kernel_definitions::*;
pub use nms_strata_kernel_expr_cyc::*;
pub use nms_strata_kernel_holds::*;
pub use nms_strata_kernel_intent::*;
pub use nms_strata_kernel_json::*;
pub use nms_strata_kernel_json_de::*;
pub use nms_strata_kernel_json_de_types_1::*;
pub use nms_strata_kernel_json_de_types_2::*;
pub use nms_strata_kernel_json_de_types_3::*;
pub use nms_strata_kernel_json_decodes::*;
pub use nms_strata_kernel_json_str::*;
pub use nms_strata_kernel_json_types::*;
pub use nms_strata_kernel_ledger::*;
pub use nms_strata_kernel_ledger_policy::*;
pub use nms_strata_kernel_limits::*;
pub use nms_strata_kernel_model::*;
pub use nms_strata_kernel_products::*;
pub use nms_strata_kernel_read::*;
pub use nms_strata_kernel_schema::*;
pub use nms_strata_kernel_scoped::*;
pub use nms_strata_kernel_segment_flow::*;
pub use nms_strata_kernel_segments::*;
pub use nms_strata_kernel_settings::*;
pub use nms_strata_kernel_state::*;
pub use nms_strata_kernel_types::*;
pub use nms_strata_kernel_ui::*;
pub use nms_strata_substrate_bundle::*;
pub use nms_strata_substrate_json_cyc::*;
pub use nms_strata_substrate_project::*;
pub use nms_strata_substrate_staged::*;
pub use nms_strata_substrate_stages::*;
pub use nms_strata_substrate_subscribe::*;
pub use nms_strata_substrate_theme::*;
pub use nms_strata_types_1::*;
pub use nms_strata_types_2::*;

pub fn nm_export_product__InstalledRecord__all(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> {
return k_strata_substrate_product_InstalledRecord_a063514f(a0);
}

pub fn nm_export_product__InstalledRecord__to_json(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_bf59562b {
return k_strata_substrate_product_InstalledRecord_0a21f865(a0);
}

pub fn nm_export_product__ProductBundle__from_json(mut a0: Arc<String>) -> Tstrata_types_Result_060ccec5 {
return k_strata_substrate_product_ProductBundle_f_3efa7488(a0);
}

pub fn nm_export_product__SegmentChanges__definitions(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
return k_strata_substrate_product_SegmentChanges__e45e6091_u(a0, a1);
}

pub fn nm_export_product__SegmentChanges__is_empty(mut a0: Tstrata_substrate_product_SegmentChanges) -> u8 {
return k_strata_substrate_product_SegmentChanges__5337e0f4(a0);
}

pub fn nm_export_product__SegmentChanges__removals(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
return k_strata_substrate_product_SegmentChanges__1df6d540_u(a0, a1);
}

pub fn nm_export_project__aggregate_request(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
return k_strata_substrate_project_aggregate_reque_4f70c944_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_project__aggregate_request_with(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca, mut a5: Tstd_Map_b87f8db0, mut a6: Tstrata_types_Value) -> Tstrata_types_AggregateRequest {
return k_strata_substrate_project_aggregate_reque_c7737def_u(a0, a1, a2, a3, a4, a5, a6);
}

pub fn nm_export_project__argument_values(mut a0: Tstd_Map_be31dcb4, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
return k_strata_substrate_project_argument_values_d08af4eb_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_project__decode_cursor(mut a0: Arc<String>) -> Tstd_Option_05b8896e {
return k_strata_substrate_project_decode_cursor_4ef8bafe(a0);
}

pub fn nm_export_project__encode_cursor(mut a0: Tstrata_types_PageCursor) -> Arc<String> {
return k_strata_substrate_project_encode_cursor_a3366b75(a0);
}

pub fn nm_export_project__groups_by_row(mut a0: Arc<Vec<Tstd_Tuple2_f948a5d9>>) -> Tstd_Map_4c38d920 {
return k_strata_substrate_project_groups_by_row_35ceed2b(a0);
}

pub fn nm_export_project__match_route(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_c7b2ba11 {
return k_strata_substrate_project_match_route_b0e7ff1f_u(a0, a1);
}

pub fn nm_export_project__name_for_reader(mut a0: Arc<String>, mut a1: u8, mut a2: u8, mut a3: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
return k_strata_substrate_project_name_for_reader_b941e297_u(a0, a1, a2, a3);
}

pub fn nm_export_project__principal_value(mut a0: Tstrata_types_Principal) -> Tstrata_types_Value {
return k_strata_substrate_project_principal_value_ae0dec38(a0);
}

pub fn nm_export_project__resolved_settings(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0 {
return k_strata_substrate_project_resolved_settin_45e048f0_u(a0, a1, a2);
}

pub fn nm_export_project__section_request(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_section_request_aebf8a48_u(a0, a1, a2, a3);
}

pub fn nm_export_project__section_request_with(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_section_request_ae024f83_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_project__select_fields(mut a0: Tstrata_types_Record, mut a1: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
return k_strata_substrate_project_select_fields_ac3a2d80_u(a0, a1);
}

pub fn nm_export_project__title_field(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
return k_strata_substrate_project_title_field_ec951105_u(a0, a1);
}

pub fn nm_export_project__title_of(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0, mut a2: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
return k_strata_substrate_project_title_of_3634e7d3_u(a0, a1, a2);
}

pub fn nm_export_project__view_capability(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
return k_strata_substrate_project_view_capability_fc85f38a(a0);
}

pub fn nm_export_project__view_reads_reader(mut a0: Tstrata_types_ViewDef) -> u8 {
return k_strata_substrate_project_view_reads_read_af51f8e6(a0);
}

pub fn nm_export_project__view_settings(mut a0: Tstrata_types_ViewDef) -> Tstd_Set_d0358b3b {
return k_strata_substrate_project_view_settings_0d061544(a0);
}

pub fn nm_export_project__with_page(mut a0: Tstrata_types_ReadRequest, mut a1: Tstd_Option_e029f5cd, mut a2: Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_with_page_7fc4381f_u(a0, a1, a2);
}

pub fn nm_export_staged__abandon_plan(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
return k_strata_substrate_staged_abandon_plan_88d8b879_u(a0, a1);
}

pub fn nm_export_staged__expire(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: i64) -> u8 {
return k_strata_substrate_staged_expire_6104e5b1_u(a0, a1);
}

pub fn nm_export_staged__mark_abandoned(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
return k_strata_substrate_staged_mark_abandoned_2d1bbd56_u(a0, a1);
}

pub fn nm_export_staged__pre_authorised_abandon(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_StagingPolicy, mut a2: u8) -> u8 {
return k_strata_substrate_staged_pre_authorised_a_ddcab20b_u(a0, a1, a2);
}

pub fn nm_export_staged__refuse_while_staging(mut a0: Tstd_Option_a4ec3792) -> Tstrata_types_Result_3a53b8bc {
return k_strata_substrate_staged_refuse_while_sta_10fa760a(a0);
}

pub fn nm_export_staged__resume(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_Authority, mut a2: Tstrata_substrate_staged_Approval, mut a3: i64) -> Tstd_Tuple2_8ad48585 {
return k_strata_substrate_staged_resume_7f00ea61_u(a0, a1, a2, a3);
}

pub fn nm_export_subscribe__Selector__all(mut a0: u8) -> Tstrata_types_Selector {
return k_strata_substrate_subscribe_Selector_all_ec27eda1(a0);
}

pub fn nm_export_subscribe__Selector__from_request(mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a2: Tstd_Option_fc93d43d, mut a3: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
return k_strata_substrate_subscribe_Selector_from_db4326ae_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_subscribe__admit(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_substrate_subscribe_admit_51644478_u(a0, a1, a2);
}

pub fn nm_export_subscribe__emitted_kinds(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_substrate_subscribe_emitted_kinds_35f865e0(a0);
}

pub fn nm_export_subscribe__notice(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_notice_9b3ad2f7_u(a0, a1, a2, a3);
}

pub fn nm_export_subscribe__notice_in(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_notice_in_5d135ff3_u(a0, a1, a2, a3);
}

pub fn nm_export_subscribe__segment_notice(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_kernel_segments_Segment, mut a4: u64, mut a5: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_segment_notic_80936d0c_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_theme__known_theme(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
return k_strata_substrate_theme_known_theme_ab1e5e49(a0);
}

pub fn nm_export_theme__record_theme(mut a0: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
return k_strata_substrate_theme_record_theme_802e47aa(a0);
}

pub fn nm_export_theme__tenant_theme(mut a0: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
return k_strata_substrate_theme_tenant_theme_c267fe1b(a0);
}

pub fn nm_export_ui__Manifest__screen_of_view(mut a0: Tstrata_substrate_ui_Manifest, mut a1: Arc<String>) -> Tstd_Option_db508fe3 {
return k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(a0, a1);
}

pub fn nm_export_ui__Viewer__may_query(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_QueryId) -> u8 {
return k_strata_substrate_ui_Viewer_may_query_73c92737_u(a0, a1);
}

pub fn nm_export_ui__Viewer__may_read(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(a0, a1);
}

pub fn nm_export_ui__definition(mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
return k_strata_substrate_ui_definition_40f6d044(a0);
}

pub fn nm_export_ui__definition_for(mut a0: Tstrata_substrate_ui_Viewer) -> Tstrata_substrate_ui_Definition {
return k_strata_substrate_ui_definition_for_3cf60eaf(a0);
}

pub fn nm_export_ui__screen_view_access(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
return k_strata_substrate_ui_screen_view_access_087086f8_u(a0, a1);
}

pub fn nm_export_ui__title_text(mut a0: Arc<String>, mut a1: Tstrata_types_Json) -> Arc<String> {
return k_strata_substrate_ui_title_text_7650227e_u(a0, a1);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nms_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
