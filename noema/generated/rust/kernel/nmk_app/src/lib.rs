#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
pub use nmk_std::*;
pub use nmk_std_array::*;
pub use nmk_std_char_cyc_1::*;
pub use nmk_std_char_cyc_2::*;
pub use nmk_std_char_cyc_3::*;
pub use nmk_std_char_cyc_4::*;
pub use nmk_std_cmp::*;
pub use nmk_std_crypto::*;
pub use nmk_std_eq::*;
pub use nmk_std_f64::*;
pub use nmk_std_int::*;
pub use nmk_std_json::*;
pub use nmk_std_set::*;
pub use nmk_std_utf8::*;
pub use nmk_strata_fn::*;
pub use nmk_strata_kernel_activation::*;
pub use nmk_strata_kernel_agents_cyc_1::*;
pub use nmk_strata_kernel_agents_cyc_2::*;
pub use nmk_strata_kernel_agents_cyc_3::*;
pub use nmk_strata_kernel_agents_cyc_4::*;
pub use nmk_strata_kernel_agents_cyc_5::*;
pub use nmk_strata_kernel_agents_cyc_6::*;
pub use nmk_strata_kernel_agents_cyc_7::*;
pub use nmk_strata_kernel_agents_cyc_8::*;
pub use nmk_strata_kernel_append_only::*;
pub use nmk_strata_kernel_audience::*;
pub use nmk_strata_kernel_automation::*;
pub use nmk_strata_kernel_bulk::*;
pub use nmk_strata_kernel_composite::*;
pub use nmk_strata_kernel_debug_cyc::*;
pub use nmk_strata_kernel_editor_rules::*;
pub use nmk_strata_kernel_intent::*;
pub use nmk_strata_kernel_model::*;
pub use nmk_strata_kernel_normalise::*;
pub use nmk_strata_kernel_products::*;
pub use nmk_strata_kernel_rule_reads::*;
pub use nmk_strata_kernel_segment_flow::*;
pub use nmk_strata_kernel_segments_Referencing::*;
pub use nmk_strata_kernel_segments_SegmentTables::*;
pub use nmk_strata_kernel_segments_SegmentWrite::*;
pub use nmk_strata_kernel_state::*;
pub use nmk_strata_kernel_subject_export::*;
pub use nmk_strata_kernel_types::*;
pub use nmk_strata_kernel_ui::*;
pub use nmk_strata_types_1::*;
pub use nmk_strata_types_2::*;
pub use nmk_strata_types_3::*;

pub fn nm_export_activation__activated(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationDef {
return k_strata_kernel_activation_activated_e6d5e91a(a0);
}

pub fn nm_export_agents__visible_operations(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>> {
return k_strata_kernel_agents_visible_operations_713587f8_u(a0, a1);
}

pub fn nm_export_aggregates__needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_aggregates_needs_703c5eda_u(a0, a1);
}

pub fn nm_export_aggregates__run(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_aggregates_run_aae142fb_u(a0, a1, a2);
}

pub fn nm_export_aggregates__section_aggregate(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_414b82b7 {
return k_strata_kernel_aggregates_section_aggrega_402e7555_u(a0, a1, a2);
}

pub fn nm_export_append_only__is_append_only(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_kernel_append_only_is_append_only_1ab4676b_u(a0, a1);
}

pub fn nm_export_append_only__restore_refusal(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
return k_strata_kernel_append_only_restore_refusa_b154b650_u(a0, a1);
}

pub fn nm_export_approvals__Refusal__describe(mut a0: Tstrata_kernel_approvals_Refusal) -> Arc<String> {
return k_strata_kernel_approvals_Refusal_describe_8cfa3d41(a0);
}

pub fn nm_export_approvals__Refusal__forbidden(mut a0: Tstrata_kernel_approvals_Refusal) -> u8 {
return k_strata_kernel_approvals_Refusal_forbidde_19864b14(a0);
}

pub fn nm_export_approvals__decide(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstd_Option_1e1b3699, mut a4: Tstrata_types_Timestamp, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
return k_strata_kernel_approvals_decide_893f247b_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_approvals__policy_roles(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
return k_strata_kernel_approvals_policy_roles_48489d3e_u(a0, a1);
}

pub fn nm_export_audience__AudienceClass__is_shareable(mut a0: Tstrata_kernel_audience_AudienceClass) -> u8 {
return k_strata_kernel_audience_AudienceClass_is__f341b0cc(a0);
}

pub fn nm_export_audience__AudienceClass__key(mut a0: Tstrata_kernel_audience_AudienceClass) -> Tstd_Option_ac72a09a {
return k_strata_kernel_audience_AudienceClass_key_4165a991(a0);
}

pub fn nm_export_audience__audience_class(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass {
return k_strata_kernel_audience_audience_class_afbfe261_u(a0, a1, a2, a3);
}

pub fn nm_export_audience__class_of(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass {
return k_strata_kernel_audience_class_of_f13e367c_u(a0, a1, a2);
}

pub fn nm_export_automation__reserved_prefix(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
return k_strata_kernel_automation_reserved_prefix_555061cb(a0);
}

pub fn nm_export_blocks__ValueType__as_str(mut a0: Tstrata_kernel_blocks_ValueType) -> Arc<String> {
return k_strata_kernel_blocks_ValueType_as_str_72618c32(a0);
}

pub fn nm_export_bulk__BulkKind__name(mut a0: Tstrata_kernel_bulk_BulkKind) -> Arc<String> {
return k_strata_kernel_bulk_BulkKind_name_e60d307d(a0);
}

pub fn nm_export_bulk__batch_needs(mut a0: Tstd_Option_7beab53f, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_bulk_batch_needs_dc04af91_u(a0, a1);
}

pub fn nm_export_bulk__check_batch(mut a0: Tstrata_kernel_bulk_BatchSpec, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_kernel_bulk_check_batch_d92dc078_u(a0, a1);
}

pub fn nm_export_bulk__decide_batch(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_bulk_BatchSpec, mut a3: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
return k_strata_kernel_bulk_decide_batch_3c887d13_u(a0, a1, a2, a3);
}

pub fn nm_export_composite__check_fields(mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_kernel_composite_check_fields_3cb6f09c(a0);
}

pub fn nm_export_composite__fold(mut a0: Arc<String>) -> Arc<String> {
return k_strata_kernel_composite_fold_35332b8d(a0);
}

pub fn nm_export_composite__key(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_d710a7be {
return k_strata_kernel_composite_key_b379e0fa(a0);
}

pub fn nm_export_composite__prefix_end(mut a0: Arc<Vec<u8>>) -> Tstd_Option_d710a7be {
return k_strata_kernel_composite_prefix_end_8c47e146(a0);
}

pub fn nm_export_composite__string_prefix(mut a0: Arc<Vec<Tstrata_types_Value>>, mut a1: Arc<String>) -> Tstd_Option_d710a7be {
return k_strata_kernel_composite_string_prefix_cc39bc6b_u(a0, a1);
}

pub fn nm_export_declared_types__TypeKind__as_str(mut a0: Tstrata_kernel_declared_types_TypeKind) -> Arc<String> {
return k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0);
}

pub fn nm_export_dependencies__ChangeClass__name(mut a0: Tstrata_kernel_dependencies_ChangeClass) -> Arc<String> {
return k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(a0);
}

pub fn nm_export_dependencies__DependencyGraph__readers_of(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
return k_strata_kernel_dependencies_DependencyGra_3bfc424f_u(a0, a1);
}

pub fn nm_export_editor_rules__readable_fields(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
return k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_editor_rules__record_rules(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
return k_strata_kernel_editor_rules_record_rules_3a8d1752_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_erasure__erase_archived(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
return k_strata_kernel_erasure_erase_archived_3fddb9a2_u(a0, a1, a2, a3);
}

pub fn nm_export_erasure__needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_erasure_needs_89af55e5_u(a0, a1);
}

pub fn nm_export_evolution__PinBook__pin(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook {
return k_strata_kernel_evolution_PinBook_pin_f7786a8c_u(a0, a1, a2);
}

pub fn nm_export_evolution__PinBook__pin_at(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook {
return k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_u(a0, a1, a2);
}

pub fn nm_export_evolution__Touch__overlaps(mut a0: Tstrata_kernel_evolution_Touch, mut a1: Tstrata_kernel_evolution_Touch) -> u8 {
return k_strata_kernel_evolution_Touch_overlaps_546de260_u(a0, a1);
}

pub fn nm_export_evolution__footprints(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
return k_strata_kernel_evolution_footprints_6ec2ac2e_u(a0, a1);
}

pub fn nm_export_evolution__has_left_inverse(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_evolution_has_left_inverse_06eba880(a0);
}

pub fn nm_export_evolution__project_record(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee {
return k_strata_kernel_evolution_project_record_2a5c76da_u(a0, a1, a2, a3);
}

pub fn nm_export_evolution__rebase(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase {
return k_strata_kernel_evolution_rebase_f0bb5111_u(a0, a1, a2, a3);
}

pub fn nm_export_evolution__switch_back(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstd_Tuple2_8f02d251, mut a3: u64, mut a4: Arc<Vec<Tstrata_types_Value>>, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4 {
return k_strata_kernel_evolution_switch_back_fc89d129_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_holds__needs_of(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5 {
return k_strata_kernel_holds_needs_of_f44f386c_u(a0, a1);
}

pub fn nm_export_holds__pending_for(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>> {
return k_strata_kernel_holds_pending_for_0743032f_u(a0, a1, a2);
}

pub fn nm_export_intent__DomainError__describe(mut a0: Tstrata_types_DomainError) -> Arc<String> {
return k_strata_kernel_intent_DomainError_describ_6f64c79e(a0);
}

pub fn nm_export_intent__DomainError__with(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(a0, a1);
}

pub fn nm_export_ledger__Replay__agrees(mut a0: Tstrata_kernel_ledger_Replay, mut a1: i64, mut a2: u64) -> u8 {
return k_strata_kernel_ledger_Replay_agrees_7fce23ea_u(a0, a1, a2);
}

pub fn nm_export_ledger__Replay__feed(mut a0: Tstrata_kernel_ledger_Replay, mut a1: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
return k_strata_kernel_ledger_Replay_feed_c7d8f452_u(a0, a1);
}

pub fn nm_export_ledger__anonymise(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
return k_strata_kernel_ledger_anonymise_f4715a41_u(a0, a1);
}

pub fn nm_export_ledger__balance_needs(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_balance_needs_54d19970_u(a0, a1, a2, a3);
}

pub fn nm_export_ledger__declarations(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
return k_strata_kernel_ledger_declarations_91c22ab5(a0);
}

pub fn nm_export_ledger__entries_needs(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
return k_strata_kernel_ledger_entries_needs_f369df3b_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_ledger__entries_of(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return k_strata_kernel_ledger_entries_of_8fb5aec8_u(a0, a1);
}

pub fn nm_export_ledger__header_of(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
return k_strata_kernel_ledger_header_of_0af356f5_u(a0, a1);
}

pub fn nm_export_ledger__intent_needs(mut a0: Tstrata_types_TenantId, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_intent_needs_b95cc166_u(a0, a1);
}

pub fn nm_export_ledger__may_hear(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
return k_strata_kernel_ledger_may_hear_33bcf88c_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_ledger__may_read_account(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_LedgerOwner) -> u8 {
return k_strata_kernel_ledger_may_read_account_97bf67c3_u(a0, a1, a2);
}

pub fn nm_export_ledger__own_owner(mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3847f1f4 {
return k_strata_kernel_ledger_own_owner_6b1aac48(a0);
}

pub fn nm_export_ledger__partial(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_LedgerNeed, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
return k_strata_kernel_ledger_partial_523eab0e_u(a0, a1, a2);
}

pub fn nm_export_ledger__pool_tree(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
return k_strata_kernel_ledger_pool_tree_a1314f42_u(a0, a1);
}

pub fn nm_export_ledger__post(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPostingRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
return k_strata_kernel_ledger_post_2c275c46_u(a0, a1, a2);
}

pub fn nm_export_ledger__posting_needs(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_posting_needs_ea575041_u(a0, a1);
}

pub fn nm_export_ledger__ranked_needs(mut a0: Tstrata_types_LedgerUnit, mut a1: Arc<String>, mut a2: Tstrata_types_LedgerOrder, mut a3: u32, mut a4: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
return k_strata_kernel_ledger_ranked_needs_6097b1c5_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_ledger__read_balance(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: u8, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
return k_strata_kernel_ledger_read_balance_ba483680_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_ledger__read_definitions(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
return k_strata_kernel_ledger_read_definitions_5894fe42_u(a0, a1);
}

pub fn nm_export_ledger__read_entries(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd, mut a6: u8, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
return k_strata_kernel_ledger_read_entries_5ca58da7_u(a0, a1, a2, a3, a4, a5, a6, a7);
}

pub fn nm_export_ledger__read_ranked(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstrata_types_LedgerOrder, mut a4: u32, mut a5: Tstd_Option_e029f5cd, mut a6: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
return k_strata_kernel_ledger_read_ranked_ee486932_u(a0, a1, a2, a3, a4, a5, a6);
}

pub fn nm_export_ledger__read_tree_balance(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
return k_strata_kernel_ledger_read_tree_balance_5274675e_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_ledger__replayed_balance(mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_937e7a6c {
return k_strata_kernel_ledger_replayed_balance_b0bc4d90(a0);
}

pub fn nm_export_ledger__schema_change_needs(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_schema_change_needs_d698a0c7(a0);
}

pub fn nm_export_ledger__tidy_state(mut a0: Tstd_Option_7f437f1b) -> Tstd_Option_7f437f1b {
return k_strata_kernel_ledger_tidy_state_f7aadfe2(a0);
}

pub fn nm_export_ledger__tree_needs(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_tree_needs_288dc18c_u(a0, a1, a2, a3);
}

pub fn nm_export_ledger__verify_access(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_kernel_ledger_verify_access_1f2060d4_u(a0, a1);
}

pub fn nm_export_ledger_chain__heads(mut a0: Tstd_Option_7f437f1b) -> Tstd_Map_b2ba5ea5 {
return k_strata_kernel_ledger_chain_heads_b1605b4d(a0);
}

pub fn nm_export_ledger_expiry__life_end(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_kernel_ledger_expiry_life_end_697901f2_u(a0, a1);
}

pub fn nm_export_ledger_expiry__needs(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(a0, a1);
}

pub fn nm_export_ledger_policy__account_permitted(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
return k_strata_kernel_ledger_policy_account_perm_667cf088_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_ledger_policy__bounded(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0, a1);
}

pub fn nm_export_ledger_policy__entry_permitted(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerAccount, mut a4: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_dfd4e427_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_ledger_policy__entry_permitted_for(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>, mut a6: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(a0, a1, a2, a3, a4, a5, a6);
}

pub fn nm_export_ledger_policy__owns(mut a0: Tstrata_types_Principal, mut a1: Tstd_Option_fa0a2375) -> u8 {
return k_strata_kernel_ledger_policy_owns_9299a1e5_u(a0, a1);
}

pub fn nm_export_ledger_transaction__needs(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(a0, a1);
}

pub fn nm_export_object_meta__is_object_meta(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_object_meta_is_object_meta_e4e3a82f(a0);
}

pub fn nm_export_object_meta__removal_needs(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_object_meta_removal_needs_b74e1e80_u(a0, a1);
}

pub fn nm_export_operations__needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_operations_needs_ab004dea_u(a0, a1, a2, a3);
}

pub fn nm_export_operations__reads_individual(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
return k_strata_kernel_operations_reads_individua_64ec0137(a0);
}

pub fn nm_export_operations__refine_needs(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_operations_refine_needs_94e8277f_u(a0, a1, a2);
}

pub fn nm_export_operations__result_of(mut a0: Tstrata_types_Output, mut a1: Tstrata_types_StateRevision, mut a2: u8) -> Tstd_Option_e1203502 {
return k_strata_kernel_operations_result_of_f030807f_u(a0, a1, a2);
}

pub fn nm_export_query_plan__explain_query(mut a0: Tstrata_types_State, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_Principal, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4 {
return k_strata_kernel_query_plan_explain_query_6f15d3a1_u(a0, a1, a2, a3);
}

pub fn nm_export_query_plan__field_stats(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats {
return k_strata_kernel_query_plan_field_stats_0de41159_u(a0, a1);
}

pub fn nm_export_query_plan__field_stats_of(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats {
return k_strata_kernel_query_plan_field_stats_of_7a6356cc_u(a0, a1, a2, a3);
}

pub fn nm_export_query_plan__index_pairs(mut a0: Tstrata_types_TenantSchema) -> Tstd_Set_79a5675e {
return k_strata_kernel_query_plan_index_pairs_48406927(a0);
}

pub fn nm_export_query_plan__plan_name(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_bb81b09c) -> Arc<String> {
return k_strata_kernel_query_plan_plan_name_dc20b6cf_u(a0, a1, a2);
}

pub fn nm_export_query_plan__query_stats(mut a0: Tstrata_types_State, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats {
return k_strata_kernel_query_plan_query_stats_9b6602b8_u(a0, a1);
}

pub fn nm_export_query_plan__read_missing(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_query_plan_read_missing_b3dc81c3_u(a0, a1, a2);
}

pub fn nm_export_query_plan__read_missing_with_stats(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_query_plan_read_missing_wi_0147f859_u(a0, a1, a2, a3);
}

pub fn nm_export_query_plan__read_named_planned(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078 {
return k_strata_kernel_query_plan_read_named_plan_62c80ec7_u(a0, a1, a2, a3);
}

pub fn nm_export_query_plan__stat_key(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
return k_strata_kernel_query_plan_stat_key_19fbfc22(a0);
}

pub fn nm_export_query_plan__stat_values(mut a0: Tstd_Option_c822ccc5) -> Tstd_Option_1153bb03 {
return k_strata_kernel_query_plan_stat_values_b29b66d2(a0);
}

pub fn nm_export_query_plan__type_stats(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_query_plan_TypeStats {
return k_strata_kernel_query_plan_type_stats_f425c5bc(a0);
}

pub fn nm_export_read__audience_needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_audience_needs_3570adbd_u(a0, a1);
}

pub fn nm_export_read__read_needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_read_needs_155572f4_u(a0, a1);
}

pub fn nm_export_read__read_needs_with_stats(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest, mut a2: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(a0, a1, a2);
}

pub fn nm_export_retention__due_need(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Timestamp, mut a2: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
return k_strata_kernel_retention_due_need_2ab47f41_u(a0, a1, a2);
}

pub fn nm_export_retention__due_page(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
return k_strata_kernel_retention_due_page_182e01fb_u(a0, a1, a2, a3);
}

pub fn nm_export_retention__needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_retention_needs_28aea3e9_u(a0, a1);
}

pub fn nm_export_rewrite__new_cells(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return k_strata_kernel_rewrite_new_cells_04ff42d5_u(a0, a1);
}

pub fn nm_export_rule_reads__balance(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
return k_strata_kernel_rule_reads_balance_1bf90f2c_u(a0, a1, a2, a3);
}

pub fn nm_export_rule_reads__balance_account(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Option_bf4275f8 {
return k_strata_kernel_rule_reads_balance_account_3000616e_u(a0, a1, a2, a3);
}

pub fn nm_export_rule_reads__balance_need(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Option_d7d56b19 {
return k_strata_kernel_rule_reads_balance_need_861697d4_u(a0, a1, a2, a3);
}

pub fn nm_export_rule_reads__setting(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
return k_strata_kernel_rule_reads_setting_a002ea08_u(a0, a1, a2);
}

pub fn nm_export_rules__held_capabilities(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_284063f7 {
return k_strata_kernel_rules_held_capabilities_53793ef5_u(a0, a1);
}

pub fn nm_export_rules__owners_of(mut a0: Tstrata_types_TenantState) -> Tstd_Set_129b97bf {
return k_strata_kernel_rules_owners_of_6c59172a(a0);
}

pub fn nm_export_search__SearchCursor__decode(mut a0: Arc<String>) -> Tstd_Option_b2fc6127 {
return k_strata_kernel_search_SearchCursor_decode_2dea1a6f(a0);
}

pub fn nm_export_search__SearchCursor__encode(mut a0: Tstrata_kernel_search_SearchCursor) -> Arc<String> {
return k_strata_kernel_search_SearchCursor_encode_8657b833(a0);
}

pub fn nm_export_search__candidates_in(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>> {
return k_strata_kernel_search_candidates_in_b331c903_u(a0, a1, a2);
}

pub fn nm_export_search__entries_of(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
return k_strata_kernel_search_entries_of_821c06e8_u(a0, a1);
}

pub fn nm_export_search__is_search(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_search_is_search_40ee9cb6(a0);
}

pub fn nm_export_segment_flow__decide(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
return k_strata_kernel_segment_flow_decide_abdfcfdf_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_segment_flow__event_params(mut a0: u64, mut a1: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
return k_strata_kernel_segment_flow_event_params_b6b1d694_u(a0, a1);
}

pub fn nm_export_segment_flow__hop_of(mut a0: Tstrata_types_SegmentMembershipEvent) -> u32 {
return k_strata_kernel_segment_flow_hop_of_a94543e6(a0);
}

pub fn nm_export_segment_flow__matches(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_SegmentMembershipEvent) -> u8 {
return k_strata_kernel_segment_flow_matches_209e16f8_u(a0, a1);
}

pub fn nm_export_segment_flow__restore_write(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Tstrata_kernel_segments_SegmentWrite {
return k_strata_kernel_segment_flow_restore_write_881eeed9(a0);
}

pub fn nm_export_segment_flow__subject_need(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
return k_strata_kernel_segment_flow_subject_need_ef44f9b7_u(a0, a1);
}

pub fn nm_export_segment_flow__subject_of(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_kernel_segments_Segment, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
return k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(a0, a1, a2);
}

pub fn nm_export_segments__BatchScope__key(mut a0: Tstrata_kernel_segments_BatchScope) -> Arc<String> {
return k_strata_kernel_segments_BatchScope_key_9f4db964(a0);
}

pub fn nm_export_segments__Reads__field_names(mut a0: Tstrata_kernel_segments_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(a0, a1);
}

pub fn nm_export_segments__Reads__objects(mut a0: Tstrata_kernel_segments_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef {
return k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a0, a1);
}

pub fn nm_export_segments__Referencing__need(mut a0: Tstrata_kernel_segments_Referencing) -> Tstrata_types_StateNeed {
return k_strata_kernel_segments_Referencing_need_ca28391b(a0);
}

pub fn nm_export_segments__SegmentTables__apply(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
return k_strata_kernel_segments_SegmentTables_app_ee9100c2_u(a0, a1);
}

pub fn nm_export_segments__SegmentTables__catalog(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return k_strata_kernel_segments_SegmentTables_cat_670e44e8(a0);
}

pub fn nm_export_segments__SegmentTables__check(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
return k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(a0, a1);
}

pub fn nm_export_segments__SegmentTables__due(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
return k_strata_kernel_segments_SegmentTables_due_39d139b2_u(a0, a1, a2, a3);
}

pub fn nm_export_segments__SegmentTables__events_after(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: u64, mut a2: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
return k_strata_kernel_segments_SegmentTables_eve_0615ee61_u(a0, a1, a2);
}

pub fn nm_export_segments__SegmentTables__members_after(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstd_Option_1e1b3699, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return k_strata_kernel_segments_SegmentTables_mem_ccf07813_u(a0, a1, a2, a3);
}

pub fn nm_export_segments__SegmentTables__memberships_of(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return k_strata_kernel_segments_SegmentTables_mem_74f366df_u(a0, a1);
}

pub fn nm_export_segments__SegmentTables__rows(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
return k_strata_kernel_segments_SegmentTables_row_862ec45c_u(a0, a1);
}

pub fn nm_export_segments__SegmentWrite__is_empty(mut a0: Tstrata_kernel_segments_SegmentWrite) -> u8 {
return k_strata_kernel_segments_SegmentWrite_is_e_7d350312(a0);
}

pub fn nm_export_segments__SegmentWrite__merge(mut a0: Tstrata_kernel_segments_SegmentWrite, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
return k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_u(a0, a1);
}

pub fn nm_export_segments__after_map(mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstd_Map_3aa39e81 {
return k_strata_kernel_segments_after_map_dbfdb546(a0);
}

pub fn nm_export_segments__analyze(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_971ee488 {
return k_strata_kernel_segments_analyze_3fa0f092_u(a0, a1, a2);
}

pub fn nm_export_segments__batch_current(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_kernel_segments_Batch) -> u8 {
return k_strata_kernel_segments_batch_current_c095229c_u(a0, a1);
}

pub fn nm_export_segments__batch_load(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_kernel_segments_Batch, mut a2: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
return k_strata_kernel_segments_batch_load_f921f36f_u(a0, a1, a2);
}

pub fn nm_export_segments__batch_targets(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_kernel_segments_Batch, mut a2: Arc<Vec<Tstrata_types_Record>>, mut a3: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a4: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
return k_strata_kernel_segments_batch_targets_3dd986bb_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__changes(mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Arc<Vec<Tstd_Tuple2_6da49e2a>> {
return k_strata_kernel_segments_changes_14599c0f(a0);
}

pub fn nm_export_segments__count(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstd_Option_2613afbc, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3 {
return k_strata_kernel_segments_count_3d91d0a9_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__count_plan(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan {
return k_strata_kernel_segments_count_plan_f0a52508_u(a0, a1, a2);
}

pub fn nm_export_segments__decide_targets(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Rows, mut a4: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
return k_strata_kernel_segments_decide_targets_b0650388_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__decide_write(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Rows, mut a4: Tstrata_kernel_segments_Occasion, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
return k_strata_kernel_segments_decide_write_7e44a47d_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_segments__define(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_kernel_segments_Definition, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
return k_strata_kernel_segments_define_33ed1fd6_u(a0, a1, a2, a3);
}

pub fn nm_export_segments__definer_problems(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_definer_problems_777608ef_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__derive_segment_id(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(a0, a1);
}

pub fn nm_export_segments__draft(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3 {
return k_strata_kernel_segments_draft_875a5cd2_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__erase(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_PrincipalId, mut a4: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
return k_strata_kernel_segments_erase_1b633f24_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__evaluate(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_PrincipalId, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80 {
return k_strata_kernel_segments_evaluate_4531040b_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__evaluate_all(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Set_129b97bf) -> Tstd_Set_129b97bf {
return k_strata_kernel_segments_evaluate_all_905573ac_u(a0, a1, a2, a3);
}

pub fn nm_export_segments__from_decl(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey, mut a2: Tstrata_types_SegmentDecl, mut a3: Tstd_Option_e67dac91, mut a4: u8) -> Tstrata_types_Result_c4b92de2 {
return k_strata_kernel_segments_from_decl_aa20516d_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__holds_capability(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
return k_strata_kernel_segments_holds_capability_2de2fb15_u(a0, a1, a2);
}

pub fn nm_export_segments__indexable(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_segments_indexable_a5e848cd(a0);
}

pub fn nm_export_segments__locate(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
return k_strata_kernel_segments_locate_b6f1ef24_u(a0, a1, a2);
}

pub fn nm_export_segments__may_read_members(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
return k_strata_kernel_segments_may_read_members_0d65a689_u(a0, a1, a2);
}

pub fn nm_export_segments__member_visible(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
return k_strata_kernel_segments_member_visible_1e130fae_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_segments__members_page(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a4: Big, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
return k_strata_kernel_segments_members_page_2520b934_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_segments__my_segments(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_Principal, mut a2: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
return k_strata_kernel_segments_my_segments_b2816875_u(a0, a1, a2);
}

pub fn nm_export_segments__needs_for(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_segments_needs_for_3c15394f_u(a0, a1, a2);
}

pub fn nm_export_segments__next_wake(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51 {
return k_strata_kernel_segments_next_wake_42d6cef9_u(a0, a1);
}

pub fn nm_export_segments__overlay(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
return k_strata_kernel_segments_overlay_e74f38f0_u(a0, a1);
}

pub fn nm_export_segments__pairs(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstd_Tuple2_8b48a8ec>> {
return k_strata_kernel_segments_pairs_d51a0978(a0);
}

pub fn nm_export_segments__person_of(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId) -> Tstd_Option_1e1b3699 {
return k_strata_kernel_segments_person_of_a0ed6d69_u(a0, a1);
}

pub fn nm_export_segments__plan_change(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
return k_strata_kernel_segments_plan_change_7c6bc03f_u(a0, a1, a2);
}

pub fn nm_export_segments__preview(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_types_Record>>, mut a4: u32, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
return k_strata_kernel_segments_preview_d431df6f_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_segments__principal_field_problems(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_principal_field_p_ce588556_u(a0, a1, a2);
}

pub fn nm_export_segments__reads_of(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads {
return k_strata_kernel_segments_reads_of_21f88d02_u(a0, a1);
}

pub fn nm_export_segments__record_needs(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_segments_record_needs_61eed0a7_u(a0, a1, a2);
}

pub fn nm_export_segments__remove(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_types_SegmentId, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
return k_strata_kernel_segments_remove_68458c0f_u(a0, a1, a2, a3);
}

pub fn nm_export_segments__schema_change_problems(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_schema_change_pro_41fe6d64_u(a0, a1, a2);
}

pub fn nm_export_segments__segment_id_of(mut a0: Arc<Vec<u8>>) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_segment_id_of_6f5db838(a0);
}

pub fn nm_export_segments__skip_refresh(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
return k_strata_kernel_segments_skip_refresh_01351cbc_u(a0, a1);
}

pub fn nm_export_segments__stamp(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a1: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return k_strata_kernel_segments_stamp_cc652fbc_u(a0, a1);
}

pub fn nm_export_segments__start_refresh(mut a0: Tstrata_kernel_segments_Segment, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a2: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
return k_strata_kernel_segments_start_refresh_5da8e833_u(a0, a1, a2);
}

pub fn nm_export_segments__suspended(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_segments_Segment) -> u8 {
return k_strata_kernel_segments_suspended_c659b527_u(a0, a1);
}

pub fn nm_export_segments__targets(mut a0: Tstrata_kernel_segments_ChangePlan, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a3: Tstd_Map_3aa39e81, mut a4: u64, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
return k_strata_kernel_segments_targets_99f1badf_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_segments__test_predicate(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_kernel_segments_Reads, mut a4: Tstrata_types_PrincipalId, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
return k_strata_kernel_segments_test_predicate_29f63135_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_settings__CopyDependency__key_part(mut a0: Tstrata_kernel_settings_CopyDependency) -> Arc<String> {
return k_strata_kernel_settings_CopyDependency_ke_1c039856(a0);
}

pub fn nm_export_settings__all_definitions(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SettingDef>> {
return k_strata_kernel_settings_all_definitions_5b01acd2(a0);
}

pub fn nm_export_settings__copy_dependencies(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
return k_strata_kernel_settings_copy_dependencies_b1d0a440_u(a0, a1, a2);
}

pub fn nm_export_settings__may_read(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_settings_may_read_effbd5bd_u(a0, a1);
}

pub fn nm_export_settings__open_levels(mut a0: Tstrata_types_SettingDef) -> Tstd_Set_be3942e6 {
return k_strata_kernel_settings_open_levels_af3d69f1(a0);
}

pub fn nm_export_settings__platform_value_problem(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
return k_strata_kernel_settings_platform_value_pr_df88270a(a0);
}

pub fn nm_export_settings__resolve_all(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
return k_strata_kernel_settings_resolve_all_c2a7e261_u(a0, a1);
}

pub fn nm_export_settings__resolve_all_with(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(a0, a1, a2);
}

pub fn nm_export_settings__resolve_for(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
return k_strata_kernel_settings_resolve_for_ea5a0c0f_u(a0, a1, a2);
}

pub fn nm_export_settings__resolve_for_with(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
return k_strata_kernel_settings_resolve_for_with_10a75151_u(a0, a1, a2, a3);
}

pub fn nm_export_settings__shareable(mut a0: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
return k_strata_kernel_settings_shareable_88912117(a0);
}

pub fn nm_export_settings__views_for(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
return k_strata_kernel_settings_views_for_044f5176_u(a0, a1, a2);
}

pub fn nm_export_settings__write_capability(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
return k_strata_kernel_settings_write_capability_0a43624e(a0);
}

pub fn nm_export_state__TenantState__record_count(mut a0: Tstrata_types_TenantState) -> Big {
return k_strata_kernel_state_TenantState_record_c_07506b19(a0);
}

pub fn nm_export_subject_export__export_archived(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
return k_strata_kernel_subject_export_export_arch_4729cf75_u(a0, a1, a2);
}

pub fn nm_export_subject_export__export_needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_subject_export_export_need_76df212f_u(a0, a1, a2);
}

pub fn nm_export_subject_export__export_page(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
return k_strata_kernel_subject_export_export_page_43a1184d_u(a0, a1, a2);
}

pub fn nm_export_subject_export__subjects_of(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstd_Set_129b97bf {
return k_strata_kernel_subject_export_subjects_of_37b8fdaf_u(a0, a1);
}

pub fn nm_export_summary__answer(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
return k_strata_kernel_summary_answer_94a35133_u(a0, a1, a2);
}

pub fn nm_export_summary__differences(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_summary_differences_fdc31a59_u(a0, a1);
}

pub fn nm_export_summary__in_audience(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDecl, mut a2: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_summary_in_audience_17598c2d_u(a0, a1, a2);
}

pub fn nm_export_summary__may_see(mut a0: Tstrata_types_TenantState, mut a1: Arc<String>, mut a2: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
return k_strata_kernel_summary_may_see_f194e755_u(a0, a1, a2);
}

pub fn nm_export_summary__merge_group(mut a0: Tstd_Option_bf1896d2, mut a1: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
return k_strata_kernel_summary_merge_group_93fb00f1_u(a0, a1);
}

pub fn nm_export_summary__plan(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_summary_plan_bceb590f_u(a0, a1, a2);
}

pub fn nm_export_summary__same_groups(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> u8 {
return k_strata_kernel_summary_same_groups_7db59c8d_u(a0, a1);
}

pub fn nm_export_summary__schema_change_needs(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_summary_schema_change_need_46481072_u(a0, a1, a2);
}

pub fn nm_export_summary__served_key(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
return k_strata_kernel_summary_served_key_98acb0bd_u(a0, a1);
}

pub fn nm_export_templates__is_template_change(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_templates_is_template_chan_9a9c6a4f(a0);
}

pub fn nm_export_templates__tokens(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TokenDecl>> {
return k_strata_kernel_templates_tokens_44efb69a(a0);
}

pub fn nm_export_transition__needs(mut a0: Tstd_Option_7beab53f, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_transition_needs_dd0853ce_u(a0, a1);
}

pub fn nm_export_transition__refine_needs(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_transition_refine_needs_69ac52d8_u(a0, a1);
}

pub fn nm_export_ui__is_ui_change(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_ui_is_ui_change_cc0c8b0e(a0);
}

pub fn nm_export_ui__person_fields(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b1363a86 {
return k_strata_kernel_ui_person_fields_d26a789e(a0);
}

pub fn nm_export_ui__presentation_of(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
return k_strata_kernel_ui_presentation_of_79e1ccba_u(a0, a1);
}

pub fn nm_export_world__World__aggregate(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_world_World_aggregate_6bc9652f_u(a0, a1, a2);
}

pub fn nm_export_world__World__hash(mut a0: Tstrata_kernel_world_World) -> Arc<String> {
return k_strata_kernel_world_World_hash_94f163f7(a0);
}

pub fn nm_export_world__World__search(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_kernel_search_SearchRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cafd5406 {
return k_strata_kernel_world_World_search_aef1885a_u(a0, a1, a2);
}

pub fn nm_export_world__World__tenant_hash(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Arc<String> {
return k_strata_kernel_world_World_tenant_hash_a419df17_u(a0, a1);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmk_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
