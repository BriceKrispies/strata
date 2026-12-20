#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

pub fn k_strata_kernel_debug_int_23355a52(mut a0: Big) -> Arc<str> {
return __nm_bdec(a0);
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6(mut a0: Tstrata_types_CapabilityDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("CapabilityDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_CapabilityName_12bad06e(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", name: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", description: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e(mut a0: Tstrata_types_CapabilityName) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("CapabilityName(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c(mut a0: Tstrata_types_EntityRef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("EntityRef { ")), &*(Arc::<str>::from("kind: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", id: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_Expression_c139f414(mut a0: Tstrata_types_Expression) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Expression(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(mut a0: Tstrata_types_HoldRuleId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("HoldRuleId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503(mut a0: Tstrata_types_HoldRule) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("HoldRule { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", target: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_HoldTarget_02a345d1(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", when: ")));
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", approver: ")));
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_debug_types_CapabilityName_12bad06e(t_18);
t_20 = __nm_cat(&*(t_17), &*(t_19));
return __nm_cat(&*(t_20), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5(mut a0: Tstrata_types_HoldState) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = Arc::<str>::from("Pending");
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = Arc::<str>::from("Applied");
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = Arc::<str>::from("Rejected");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794(mut a0: Tstrata_types_InstalledProduct) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PlatformCompat| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<str>>);
let mut t_10: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<str>>);
let mut t_15: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SchemaVersion| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<str>>);
let mut t_20: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("InstalledProduct { ")), &*(Arc::<str>::from("product: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ProductId_71c8f0df(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", version: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", platform: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_PlatformCompat| -> Arc<str> { k_strata_kernel_debug_types_PlatformCompat_836bdac1(_a0) }) as Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_74b7c7ea_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", owns: ")));
t_14 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Arc<str> { k_strata_kernel_debug_types_EntityRef_3b43f67c(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_array_7d70232b_u(t_14, t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", schema_version: ")));
t_19 = { (Arc::new(move |_a0: Tstrata_types_SchemaVersion| -> Arc<str> { k_strata_kernel_debug_types_SchemaVersion_0d8946a0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<str>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_debug_option_38635440_u(t_19, t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
return __nm_cat(&*(t_22), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454(mut a0: Tstrata_types_LedgerAmount) -> Arc<str> {
let mut t_0: i64 = 0i64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_i64_83d260ae(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerAmount(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360(mut a0: Tstrata_types_LedgerDefinitionRef) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_10: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>>);
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>>);
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Unit { ")), &*(Arc::<str>::from("unit: ")));
t_2 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_22 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Pool { ")), &*(Arc::<str>::from("pool: ")));
t_6 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_22 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
t_11 = __nm_cat(&*(Arc::<str>::from("Limit { ")), &*(Arc::<str>::from("unit: ")));
t_12 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_8);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", owner: ")));
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<str> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>>) };
t_16 = k_strata_kernel_debug_option_4d8398e4_u(t_15, v_9);
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", scope: ")));
t_19 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<str> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>>) };
t_20 = k_strata_kernel_debug_option_46f475b2_u(t_19, v_10);
t_21 = __nm_cat(&*(t_18), &*(t_20));
r_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746(mut a0: Tstrata_types_LedgerExpiry) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u32 = 0u32;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("LedgerExpiry { ")), &*(Arc::<str>::from("period: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", periods: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_u32_b59a57a5(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(mut a0: Tstrata_types_LedgerLimit) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>>);
let mut t_6: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>);
let mut t_11: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>);
let mut t_16: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_21: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<str>>);
let mut t_26: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>>);
let mut t_31: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(u8) -> Arc<str>> = (Arc::new(|_p0: u8| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<str>>);
let mut t_36: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("LedgerLimit { ")), &*(Arc::<str>::from("unit: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", owner: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<str> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_4d8398e4_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", floor: ")));
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<str> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_debug_option_dfee56b9_u(t_10, t_11);
t_13 = __nm_cat(&*(t_9), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", cap: ")));
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<str> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_debug_option_dfee56b9_u(t_15, t_16);
t_18 = __nm_cat(&*(t_14), &*(t_17));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(", period_cap: ")));
t_20 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_21 = a0.f_4.clone();
t_22 = k_strata_kernel_debug_option_c8c442a3_u(t_20, t_21);
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(", period: ")));
t_25 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Arc<str> { k_strata_kernel_debug_types_LedgerPeriod_15fdd566(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<str>>) };
t_26 = a0.f_5.clone();
t_27 = k_strata_kernel_debug_option_a993a11c_u(t_25, t_26);
t_28 = __nm_cat(&*(t_24), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", scope: ")));
t_30 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<str> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>>) };
t_31 = a0.f_6.clone();
t_32 = k_strata_kernel_debug_option_46f475b2_u(t_30, t_31);
t_33 = __nm_cat(&*(t_29), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(", additions_only: ")));
t_35 = { (Arc::new(move |_a0: u8| -> Arc<str> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<str>>) };
t_36 = a0.f_7.clone();
t_37 = k_strata_kernel_debug_option_a85a9e3a_u(t_35, t_36);
t_38 = __nm_cat(&*(t_34), &*(t_37));
return __nm_cat(&*(t_38), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566(mut a0: Tstrata_types_LedgerPeriod) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_0 = Arc::<str>::from("Hour");
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_0 = Arc::<str>::from("Day");
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_0 = Arc::<str>::from("Week");
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_0 = Arc::<str>::from("Month");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(mut a0: Tstrata_types_LedgerPoolDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<str>>);
let mut t_10: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("LedgerPoolDecl { ")), &*(Arc::<str>::from("pool: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", description: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", parent: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<str> { k_strata_kernel_debug_types_LedgerPoolName_ec402583(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_e3a20f73_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
return __nm_cat(&*(t_12), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5(mut a0: Tstrata_types_LedgerTransferLimits) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>);
let mut t_2: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>);
let mut t_7: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("LedgerTransferLimits { ")), &*(Arc::<str>::from("min: ")));
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<str> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_debug_option_dfee56b9_u(t_1, t_2);
t_4 = __nm_cat(&*(t_0), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", max: ")));
t_6 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<str> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_debug_option_dfee56b9_u(t_6, t_7);
t_9 = __nm_cat(&*(t_5), &*(t_8));
return __nm_cat(&*(t_9), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(mut a0: Tstrata_types_LedgerUnitDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerExpiry| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<str>>);
let mut t_10: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerTransferLimits| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<str>>);
let mut t_15: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("LedgerUnitDecl { ")), &*(Arc::<str>::from("unit: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", description: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", expiry: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerExpiry| -> Arc<str> { k_strata_kernel_debug_types_LedgerExpiry_81e6a746(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_2cf76081_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", transfer: ")));
t_14 = { (Arc::new(move |_a0: Tstrata_types_LedgerTransferLimits| -> Arc<str> { k_strata_kernel_debug_types_LedgerTransfer_b62743d5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_option_83604a6b_u(t_14, t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
return __nm_cat(&*(t_17), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(mut a0: Tstrata_types_MailTemplateDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("MailTemplateDecl { ")), &*(Arc::<str>::from("template: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", subject: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", body: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_StructuredBloc_54014057(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d(mut a0: Tstrata_types_NoticeTemplateDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("NoticeTemplateDecl { ")), &*(Arc::<str>::from("template: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", title: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", body: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_StructuredBloc_54014057(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1(mut a0: Tstrata_types_PlatformCompat) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("PlatformCompat { ")), &*(Arc::<str>::from("min: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", below: ")));
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_efd61121_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
return __nm_cat(&*(t_8), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df(mut a0: Tstrata_types_ProductId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ProductId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620(mut a0: Tstrata_types_PublicationDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_28: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<str>>);
let mut t_33: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_38: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("PublicationDef { ")), &*(Arc::<str>::from("state_field: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", draft: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", published: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", withdrawn: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_str_366768f8(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", in_review: ")));
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_debug_option_efd61121_u(t_17, t_18);
t_20 = __nm_cat(&*(t_16), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", approved: ")));
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_debug_option_efd61121_u(t_22, t_23);
t_25 = __nm_cat(&*(t_21), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(", time_field: ")));
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_28 = a0.f_6.clone();
t_29 = k_strata_kernel_debug_option_38f43224_u(t_27, t_28);
t_30 = __nm_cat(&*(t_26), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(", review_workflow: ")));
t_32 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<str> { k_strata_kernel_debug_types_WorkflowId_c309540a(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<str>>) };
t_33 = a0.f_7.clone();
t_34 = k_strata_kernel_debug_option_2bef3ed3_u(t_32, t_33);
t_35 = __nm_cat(&*(t_31), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", review_run_field: ")));
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_debug_option_38f43224_u(t_37, t_38);
t_40 = __nm_cat(&*(t_36), &*(t_39));
return __nm_cat(&*(t_40), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33(mut a0: Tstrata_types_RetentionRule) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u32 = 0u32;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RetentionRule { ")), &*(Arc::<str>::from("days: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_u32_b59a57a5(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", from: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_RetentionStart_872b2867(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867(mut a0: Tstrata_types_RetentionStart) -> Arc<str> {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_4 = Arc::<str>::from("Created");
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_4 = Arc::<str>::from("LastChanged");
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Field { ")), &*(Arc::<str>::from("field: ")));
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e(mut a0: Tstrata_types_SchemaChange) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut v_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_68: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Permission| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<str>>);
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut v_79: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut v_85: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut v_103: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut v_106: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut v_115: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut v_137: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut v_143: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut v_149: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut v_152: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_159: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut v_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: u8 = 0u8;
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut v_214: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut v_217: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut v_223: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut v_226: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut v_229: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut v_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut v_235: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut v_238: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_260: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut v_270: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_271: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_272: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_273: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut v_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_287: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_288: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_289: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_290: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_291: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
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
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>);
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut v_311: Arc<str> = Arc::<str>::from("");
let mut v_312: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut v_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut v_322: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut v_325: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut v_328: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut v_331: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut r_334: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("DefineObject { ")), &*(Arc::<str>::from("id: ")));
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(&*(t_2), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", label: ")));
t_6 = k_strata_kernel_debug_str_366768f8(v_1);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_334 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
t_10 = __nm_cat(&*(Arc::<str>::from("DefineField { ")), &*(Arc::<str>::from("object: ")));
t_11 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_8);
t_12 = __nm_cat(&*(t_10), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", field: ")));
t_14 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6(v_9);
t_15 = __nm_cat(&*(t_13), &*(t_14));
r_334 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
v_20 = __f4.clone();
v_21 = __f5.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("DefineRelationship { ")), &*(Arc::<str>::from("object: ")));
t_23 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_16);
t_24 = __nm_cat(&*(t_22), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(", field: ")));
t_26 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_17);
t_27 = __nm_cat(&*(t_25), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", label: ")));
t_29 = k_strata_kernel_debug_str_366768f8(v_18);
t_30 = __nm_cat(&*(t_28), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(", target: ")));
t_32 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_19);
t_33 = __nm_cat(&*(t_31), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(", on_delete: ")));
t_35 = k_strata_kernel_debug_types_OnDelete_9ab17591(v_20);
t_36 = __nm_cat(&*(t_34), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", required: ")));
t_38 = k_strata_kernel_debug_bool_a84b00b3(v_21);
t_39 = __nm_cat(&*(t_37), &*(t_38));
r_334 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
t_42 = __nm_cat(&*(Arc::<str>::from("RemoveField { ")), &*(Arc::<str>::from("object: ")));
t_43 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_40);
t_44 = __nm_cat(&*(t_42), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(", field: ")));
t_46 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_41);
t_47 = __nm_cat(&*(t_45), &*(t_46));
r_334 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
t_50 = __nm_cat(&*(Arc::<str>::from("DefineConstraint { ")), &*(Arc::<str>::from("object: ")));
t_51 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_48);
t_52 = __nm_cat(&*(t_50), &*(t_51));
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(", constraint: ")));
t_54 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(v_49);
t_55 = __nm_cat(&*(t_53), &*(t_54));
r_334 = __nm_cat(&*(t_55), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
t_58 = __nm_cat(&*(Arc::<str>::from("RemoveConstraint { ")), &*(Arc::<str>::from("object: ")));
t_59 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_56);
t_60 = __nm_cat(&*(t_58), &*(t_59));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(", constraint: ")));
t_62 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_57);
t_63 = __nm_cat(&*(t_61), &*(t_62));
r_334 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_debug_types_RoleDef_dfcb8a77(v_64);
t_66 = __nm_cat(&*(Arc::<str>::from("DefineRole(")), &*(t_65));
r_334 = __nm_cat(&*(t_66), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = __nm_cat(&*(Arc::<str>::from("DefineRolePermissions { ")), &*(Arc::<str>::from("role: ")));
t_70 = k_strata_kernel_debug_types_RoleId_b47b78db(v_67);
t_71 = __nm_cat(&*(t_69), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(", permissions: ")));
t_73 = { (Arc::new(move |_a0: Tstrata_types_Permission| -> Arc<str> { k_strata_kernel_debug_types_Permission_7aeed0f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<str>>) };
t_74 = k_strata_kernel_debug_array_c5ae3805_u(t_73, v_68);
t_75 = __nm_cat(&*(t_72), &*(t_74));
r_334 = __nm_cat(&*(t_75), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_debug_types_PolicyDef_910aead9(v_76);
t_78 = __nm_cat(&*(Arc::<str>::from("DefinePolicy(")), &*(t_77));
r_334 = __nm_cat(&*(t_78), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_79);
t_81 = __nm_cat(&*(Arc::<str>::from("RemovePolicy(")), &*(t_80));
r_334 = __nm_cat(&*(t_81), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_82 = __f0.clone();
t_83 = k_strata_kernel_debug_types_WorkflowDef_b4075c49(v_82);
t_84 = __nm_cat(&*(Arc::<str>::from("DefineWorkflow(")), &*(t_83));
r_334 = __nm_cat(&*(t_84), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_85);
t_87 = __nm_cat(&*(Arc::<str>::from("RemoveWorkflow(")), &*(t_86));
r_334 = __nm_cat(&*(t_87), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_88 = __f0.clone();
t_89 = k_strata_kernel_debug_types_QueryDef_1658bd8f(v_88);
t_90 = __nm_cat(&*(Arc::<str>::from("DefineQuery(")), &*(t_89));
r_334 = __nm_cat(&*(t_90), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_QueryId_67d9cf75(v_91);
t_93 = __nm_cat(&*(Arc::<str>::from("RemoveQuery(")), &*(t_92));
r_334 = __nm_cat(&*(t_93), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_debug_types_ViewDef_1d08191b(v_94);
t_96 = __nm_cat(&*(Arc::<str>::from("DefineView(")), &*(t_95));
r_334 = __nm_cat(&*(t_96), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_97 = __f0.clone();
t_98 = k_strata_kernel_debug_types_ViewId_5cadff89(v_97);
t_99 = __nm_cat(&*(Arc::<str>::from("RemoveView(")), &*(t_98));
r_334 = __nm_cat(&*(t_99), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_100 = __f0.clone();
t_101 = k_strata_kernel_debug_types_TriggerDef_b83d4036(v_100);
t_102 = __nm_cat(&*(Arc::<str>::from("DefineTrigger(")), &*(t_101));
r_334 = __nm_cat(&*(t_102), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_103 = __f0.clone();
t_104 = k_strata_kernel_debug_types_TriggerId_d22de928(v_103);
t_105 = __nm_cat(&*(Arc::<str>::from("RemoveTrigger(")), &*(t_104));
r_334 = __nm_cat(&*(t_105), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_debug_types_AutomationDef_9b1b539e(v_106);
t_108 = __nm_cat(&*(Arc::<str>::from("DefineAutomation(")), &*(t_107));
r_334 = __nm_cat(&*(t_108), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_109);
t_111 = __nm_cat(&*(Arc::<str>::from("RemoveAutomation(")), &*(t_110));
r_334 = __nm_cat(&*(t_111), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_112 = __f0.clone();
t_113 = k_strata_kernel_debug_types_TenantOperatio_3a465b53(v_112);
t_114 = __nm_cat(&*(Arc::<str>::from("DefineOperation(")), &*(t_113));
r_334 = __nm_cat(&*(t_114), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_115 = __f0.clone();
t_116 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_115);
t_117 = __nm_cat(&*(Arc::<str>::from("RemoveOperation(")), &*(t_116));
r_334 = __nm_cat(&*(t_117), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = __nm_cat(&*(Arc::<str>::from("DefineUnique { ")), &*(Arc::<str>::from("object: ")));
t_121 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_118);
t_122 = __nm_cat(&*(t_120), &*(t_121));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(", unique: ")));
t_124 = k_strata_kernel_debug_types_UniqueDef_281bd872(v_119);
t_125 = __nm_cat(&*(t_123), &*(t_124));
r_334 = __nm_cat(&*(t_125), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
t_128 = __nm_cat(&*(Arc::<str>::from("RemoveUnique { ")), &*(Arc::<str>::from("object: ")));
t_129 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_126);
t_130 = __nm_cat(&*(t_128), &*(t_129));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(", unique: ")));
t_132 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_127);
t_133 = __nm_cat(&*(t_131), &*(t_132));
r_334 = __nm_cat(&*(t_133), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_134 = __f0.clone();
t_135 = k_strata_kernel_debug_types_SettingDef_564e7757(v_134);
t_136 = __nm_cat(&*(Arc::<str>::from("DefineSetting(")), &*(t_135));
r_334 = __nm_cat(&*(t_136), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_137);
t_139 = __nm_cat(&*(Arc::<str>::from("RemoveSetting(")), &*(t_138));
r_334 = __nm_cat(&*(t_139), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_140 = __f0.clone();
t_141 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6(v_140);
t_142 = __nm_cat(&*(Arc::<str>::from("DefineCapability(")), &*(t_141));
r_334 = __nm_cat(&*(t_142), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_143 = __f0.clone();
t_144 = k_strata_kernel_debug_types_CapabilityName_12bad06e(v_143);
t_145 = __nm_cat(&*(Arc::<str>::from("RemoveCapability(")), &*(t_144));
r_334 = __nm_cat(&*(t_145), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(v_146);
t_148 = __nm_cat(&*(Arc::<str>::from("DeclareLedgerUnit(")), &*(t_147));
r_334 = __nm_cat(&*(t_148), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_149 = __f0.clone();
t_150 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(v_149);
t_151 = __nm_cat(&*(Arc::<str>::from("DeclareLedgerPool(")), &*(t_150));
r_334 = __nm_cat(&*(t_151), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_152 = __f0.clone();
t_153 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(v_152);
t_154 = __nm_cat(&*(Arc::<str>::from("SetLedgerLimit(")), &*(t_153));
r_334 = __nm_cat(&*(t_154), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_155 = __f0.clone();
t_156 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360(v_155);
t_157 = __nm_cat(&*(Arc::<str>::from("RemoveLedgerDefinition(")), &*(t_156));
r_334 = __nm_cat(&*(t_157), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
t_160 = __nm_cat(&*(Arc::<str>::from("SetRetention { ")), &*(Arc::<str>::from("object: ")));
t_161 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_158);
t_162 = __nm_cat(&*(t_160), &*(t_161));
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(", retention: ")));
t_164 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33(v_159);
t_165 = __nm_cat(&*(t_163), &*(t_164));
r_334 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_166 = __f0.clone();
t_167 = __nm_cat(&*(Arc::<str>::from("ClearRetention { ")), &*(Arc::<str>::from("object: ")));
t_168 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_166);
t_169 = __nm_cat(&*(t_167), &*(t_168));
r_334 = __nm_cat(&*(t_169), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_170 = __f0.clone();
v_171 = __f1.clone();
t_172 = __nm_cat(&*(Arc::<str>::from("SetPublication { ")), &*(Arc::<str>::from("object: ")));
t_173 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_170);
t_174 = __nm_cat(&*(t_172), &*(t_173));
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(", publication: ")));
t_176 = k_strata_kernel_debug_types_PublicationDef_bc6af620(v_171);
t_177 = __nm_cat(&*(t_175), &*(t_176));
r_334 = __nm_cat(&*(t_177), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_178 = __f0.clone();
t_179 = __nm_cat(&*(Arc::<str>::from("ClearPublication { ")), &*(Arc::<str>::from("object: ")));
t_180 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_178);
t_181 = __nm_cat(&*(t_179), &*(t_180));
r_334 = __nm_cat(&*(t_181), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
t_184 = __nm_cat(&*(Arc::<str>::from("SetLanguageField { ")), &*(Arc::<str>::from("object: ")));
t_185 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_182);
t_186 = __nm_cat(&*(t_184), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(", field: ")));
t_188 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_183);
t_189 = __nm_cat(&*(t_187), &*(t_188));
r_334 = __nm_cat(&*(t_189), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_190 = __f0.clone();
t_191 = __nm_cat(&*(Arc::<str>::from("ClearLanguageField { ")), &*(Arc::<str>::from("object: ")));
t_192 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_190);
t_193 = __nm_cat(&*(t_191), &*(t_192));
r_334 = __nm_cat(&*(t_193), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_194 = __f0.clone();
v_195 = __f1.clone();
t_196 = __nm_cat(&*(Arc::<str>::from("SetTranslationGroup { ")), &*(Arc::<str>::from("object: ")));
t_197 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_194);
t_198 = __nm_cat(&*(t_196), &*(t_197));
t_199 = __nm_cat(&*(t_198), &*(Arc::<str>::from(", field: ")));
t_200 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_195);
t_201 = __nm_cat(&*(t_199), &*(t_200));
r_334 = __nm_cat(&*(t_201), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_202 = __f0.clone();
t_203 = __nm_cat(&*(Arc::<str>::from("ClearTranslationGroup { ")), &*(Arc::<str>::from("object: ")));
t_204 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_202);
t_205 = __nm_cat(&*(t_203), &*(t_204));
r_334 = __nm_cat(&*(t_205), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
t_208 = __nm_cat(&*(Arc::<str>::from("RemoveObject { ")), &*(Arc::<str>::from("id: ")));
t_209 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_206);
t_210 = __nm_cat(&*(t_208), &*(t_209));
t_211 = __nm_cat(&*(t_210), &*(Arc::<str>::from(", delete_records: ")));
t_212 = k_strata_kernel_debug_bool_a84b00b3(v_207);
t_213 = __nm_cat(&*(t_211), &*(t_212));
r_334 = __nm_cat(&*(t_213), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_214 = __f0.clone();
t_215 = k_strata_kernel_debug_types_RoleId_b47b78db(v_214);
t_216 = __nm_cat(&*(Arc::<str>::from("RemoveRole(")), &*(t_215));
r_334 = __nm_cat(&*(t_216), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_217 = __f0.clone();
t_218 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(v_217);
t_219 = __nm_cat(&*(Arc::<str>::from("DefineMailTemplate(")), &*(t_218));
r_334 = __nm_cat(&*(t_219), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_220 = __f0.clone();
t_221 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_220);
t_222 = __nm_cat(&*(Arc::<str>::from("RemoveMailTemplate(")), &*(t_221));
r_334 = __nm_cat(&*(t_222), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d(v_223);
t_225 = __nm_cat(&*(Arc::<str>::from("DefineNoticeTemplate(")), &*(t_224));
r_334 = __nm_cat(&*(t_225), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_226 = __f0.clone();
t_227 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_226);
t_228 = __nm_cat(&*(Arc::<str>::from("RemoveNoticeTemplate(")), &*(t_227));
r_334 = __nm_cat(&*(t_228), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_229 = __f0.clone();
t_230 = k_strata_kernel_debug_types_TokenDecl_343cbc14(v_229);
t_231 = __nm_cat(&*(Arc::<str>::from("DefineToken(")), &*(t_230));
r_334 = __nm_cat(&*(t_231), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_232 = __f0.clone();
t_233 = k_strata_kernel_debug_str_366768f8(v_232);
t_234 = __nm_cat(&*(Arc::<str>::from("RemoveToken(")), &*(t_233));
r_334 = __nm_cat(&*(t_234), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_235 = __f0.clone();
t_236 = k_strata_kernel_debug_types_InstalledProdu_4f800794(v_235);
t_237 = __nm_cat(&*(Arc::<str>::from("RecordProduct(")), &*(t_236));
r_334 = __nm_cat(&*(t_237), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_238 = __f0.clone();
t_239 = k_strata_kernel_debug_types_ProductId_71c8f0df(v_238);
t_240 = __nm_cat(&*(Arc::<str>::from("RemoveProduct(")), &*(t_239));
r_334 = __nm_cat(&*(t_240), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_241 = __f0.clone();
v_242 = __f1.clone();
t_243 = __nm_cat(&*(Arc::<str>::from("SetSearchable { ")), &*(Arc::<str>::from("object: ")));
t_244 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_241);
t_245 = __nm_cat(&*(t_243), &*(t_244));
t_246 = __nm_cat(&*(t_245), &*(Arc::<str>::from(", fields: ")));
t_247 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_248 = k_strata_kernel_debug_array_fa74faa7_u(t_247, v_242);
t_249 = __nm_cat(&*(t_246), &*(t_248));
r_334 = __nm_cat(&*(t_249), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_250 = __f0.clone();
t_251 = __nm_cat(&*(Arc::<str>::from("ClearSearchable { ")), &*(Arc::<str>::from("object: ")));
t_252 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_250);
t_253 = __nm_cat(&*(t_251), &*(t_252));
r_334 = __nm_cat(&*(t_253), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_254 = __f0.clone();
t_255 = __nm_cat(&*(Arc::<str>::from("SetAppendOnly { ")), &*(Arc::<str>::from("object: ")));
t_256 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_254);
t_257 = __nm_cat(&*(t_255), &*(t_256));
r_334 = __nm_cat(&*(t_257), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
t_261 = __nm_cat(&*(Arc::<str>::from("RenameField { ")), &*(Arc::<str>::from("object: ")));
t_262 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_258);
t_263 = __nm_cat(&*(t_261), &*(t_262));
t_264 = __nm_cat(&*(t_263), &*(Arc::<str>::from(", from: ")));
t_265 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_259);
t_266 = __nm_cat(&*(t_264), &*(t_265));
t_267 = __nm_cat(&*(t_266), &*(Arc::<str>::from(", to: ")));
t_268 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_260);
t_269 = __nm_cat(&*(t_267), &*(t_268));
r_334 = __nm_cat(&*(t_269), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_270 = __f0.clone();
v_271 = __f1.clone();
v_272 = __f2.clone();
v_273 = __f3.clone();
t_274 = __nm_cat(&*(Arc::<str>::from("MoveField { ")), &*(Arc::<str>::from("object: ")));
t_275 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_270);
t_276 = __nm_cat(&*(t_274), &*(t_275));
t_277 = __nm_cat(&*(t_276), &*(Arc::<str>::from(", field: ")));
t_278 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_271);
t_279 = __nm_cat(&*(t_277), &*(t_278));
t_280 = __nm_cat(&*(t_279), &*(Arc::<str>::from(", via: ")));
t_281 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_272);
t_282 = __nm_cat(&*(t_280), &*(t_281));
t_283 = __nm_cat(&*(t_282), &*(Arc::<str>::from(", to_field: ")));
t_284 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_273);
t_285 = __nm_cat(&*(t_283), &*(t_284));
r_334 = __nm_cat(&*(t_285), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_286 = __f0.clone();
v_287 = __f1.clone();
v_288 = __f2.clone();
v_289 = __f3.clone();
v_290 = __f4.clone();
v_291 = __f5.clone();
t_292 = __nm_cat(&*(Arc::<str>::from("RetypeField { ")), &*(Arc::<str>::from("object: ")));
t_293 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_286);
t_294 = __nm_cat(&*(t_292), &*(t_293));
t_295 = __nm_cat(&*(t_294), &*(Arc::<str>::from(", field: ")));
t_296 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_287);
t_297 = __nm_cat(&*(t_295), &*(t_296));
t_298 = __nm_cat(&*(t_297), &*(Arc::<str>::from(", ty: ")));
t_299 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_288);
t_300 = __nm_cat(&*(t_298), &*(t_299));
t_301 = __nm_cat(&*(t_300), &*(Arc::<str>::from(", encode: ")));
t_302 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_289);
t_303 = __nm_cat(&*(t_301), &*(t_302));
t_304 = __nm_cat(&*(t_303), &*(Arc::<str>::from(", decode: ")));
t_305 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_290);
t_306 = __nm_cat(&*(t_304), &*(t_305));
t_307 = __nm_cat(&*(t_306), &*(Arc::<str>::from(", deprecation_ends: ")));
t_308 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<str> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>) };
t_309 = k_strata_kernel_debug_option_44252ed0_u(t_308, v_291);
t_310 = __nm_cat(&*(t_307), &*(t_309));
r_334 = __nm_cat(&*(t_310), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_311 = __f0.clone();
v_312 = __f1.clone();
t_313 = __nm_cat(&*(Arc::<str>::from("DefineUiElement { ")), &*(Arc::<str>::from("id: ")));
t_314 = k_strata_kernel_debug_str_366768f8(v_311);
t_315 = __nm_cat(&*(t_313), &*(t_314));
t_316 = __nm_cat(&*(t_315), &*(Arc::<str>::from(", element: ")));
t_317 = k_strata_kernel_debug_types_UiElement_3d9adec9(v_312);
t_318 = __nm_cat(&*(t_316), &*(t_317));
r_334 = __nm_cat(&*(t_318), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_319 = __f0.clone();
t_320 = k_strata_kernel_debug_str_366768f8(v_319);
t_321 = __nm_cat(&*(Arc::<str>::from("RemoveUiElement(")), &*(t_320));
r_334 = __nm_cat(&*(t_321), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_322 = __f0.clone();
t_323 = k_strata_kernel_debug_types_HoldRule_9ea90503(v_322);
t_324 = __nm_cat(&*(Arc::<str>::from("DefineHoldRule(")), &*(t_323));
r_334 = __nm_cat(&*(t_324), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_325 = __f0.clone();
t_326 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(v_325);
t_327 = __nm_cat(&*(Arc::<str>::from("RemoveHoldRule(")), &*(t_326));
r_334 = __nm_cat(&*(t_327), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_328 = __f0.clone();
t_329 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2(v_328);
t_330 = __nm_cat(&*(Arc::<str>::from("DefineSeparation(")), &*(t_329));
r_334 = __nm_cat(&*(t_330), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_331 = __f0.clone();
t_332 = k_strata_kernel_debug_types_SeparationId_99a171d6(v_331);
t_333 = __nm_cat(&*(Arc::<str>::from("RemoveSeparation(")), &*(t_332));
r_334 = __nm_cat(&*(t_333), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_334;
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0(mut a0: Tstrata_types_SchemaVersion) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_u64_e56c4624(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SchemaVersion(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2(mut a0: Tstrata_types_SeparationDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("SeparationDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_SeparationId_99a171d6(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", left: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_CapabilityName_12bad06e(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", left_duty: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", right: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_types_CapabilityName_12bad06e(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", right_duty: ")));
t_17 = a0.f_4.clone();
t_18 = k_strata_kernel_debug_str_366768f8(t_17);
t_19 = __nm_cat(&*(t_16), &*(t_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6(mut a0: Tstrata_types_SeparationId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SeparationId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34(mut a0: Tstrata_types_SettingAllowed) -> Arc<str> {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut v_6: i64 = 0i64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Closed { ")), &*(Arc::<str>::from("values: ")));
t_2 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_3 = k_strata_kernel_debug_array_0944478f_u(t_2, v_0);
t_4 = __nm_cat(&*(t_1), &*(t_3));
r_17 = __nm_cat(&*(t_4), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("Range { ")), &*(Arc::<str>::from("min: ")));
t_8 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_9 = __nm_cat(&*(t_7), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(", max: ")));
t_11 = k_strata_kernel_debug_i64_83d260ae(v_6);
t_12 = __nm_cat(&*(t_10), &*(t_11));
r_17 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("Reference { ")), &*(Arc::<str>::from("object: ")));
t_15 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_13);
t_16 = __nm_cat(&*(t_14), &*(t_15));
r_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757(mut a0: Tstrata_types_SettingDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>);
let mut t_18: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>);
let mut t_23: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<str>>);
let mut t_28: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SettingAllowed| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<str>>);
let mut t_38: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("SettingDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_SettingId_649eb2b6(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", r#type: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_SettingType_73ec1b44(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", default: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_types_Value_e585e563(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", levels: ")));
t_17 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<str> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_debug_set_6944618d_u(t_17, t_18);
t_20 = __nm_cat(&*(t_16), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", locked_by: ")));
t_22 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<str> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_debug_option_9177956c_u(t_22, t_23);
t_25 = __nm_cat(&*(t_21), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(", area: ")));
t_27 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<str> { k_strata_kernel_debug_types_ProductId_71c8f0df(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<str>>) };
t_28 = a0.f_6.clone();
t_29 = k_strata_kernel_debug_option_a7394fce_u(t_27, t_28);
t_30 = __nm_cat(&*(t_26), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(", description: ")));
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_33 = a0.f_7.clone();
t_34 = k_strata_kernel_debug_option_efd61121_u(t_32, t_33);
t_35 = __nm_cat(&*(t_31), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", allowed: ")));
t_37 = { (Arc::new(move |_a0: Tstrata_types_SettingAllowed| -> Arc<str> { k_strata_kernel_debug_types_SettingAllowed_290c4c34(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<str>>) };
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_debug_option_9fb543c1_u(t_37, t_38);
t_40 = __nm_cat(&*(t_36), &*(t_39));
return __nm_cat(&*(t_40), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482(mut a0: Tstrata_types_SettingLevel) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = Arc::<str>::from("Platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = Arc::<str>::from("Tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = Arc::<str>::from("Team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = Arc::<str>::from("Person");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44(mut a0: Tstrata_types_SettingType) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SettingType(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4(mut a0: Tstrata_types_StateRevision) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_u64_e56c4624(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("StateRevision(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057(mut a0: Tstrata_types_StructuredBlocks) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("StructuredBlocks(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14(mut a0: Tstrata_types_TokenDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TokenDecl { ")), &*(Arc::<str>::from("name: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", expression: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_Expression_c139f414(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", fallback: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76(mut a0: Tstrata_types_UiAction) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_25: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_UiWhenRefused| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<str>>);
let mut t_43: Tstd_Option_3624ff86 = Tstd_Option_3624ff86::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiAction { ")), &*(Arc::<str>::from("screen: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", operation: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", form: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_option_efd61121_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", row: ")));
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_option_efd61121_u(t_18, t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", arguments: ")));
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_debug_map_5a23b334_u(t_23, t_24, t_25);
t_27 = __nm_cat(&*(t_22), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", confirm: ")));
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_debug_option_efd61121_u(t_29, t_30);
t_32 = __nm_cat(&*(t_28), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", on_success: ")));
t_34 = a0.f_7.clone();
t_35 = k_strata_kernel_debug_types_UiOutcome_22e4217a(t_34);
t_36 = __nm_cat(&*(t_33), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", on_error: ")));
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(t_38);
t_40 = __nm_cat(&*(t_37), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", when_refused: ")));
t_42 = { (Arc::new(move |_a0: Tstrata_types_UiWhenRefused| -> Arc<str> { k_strata_kernel_debug_types_UiWhenRefused_046b46d0(_a0) }) as Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<str>>) };
t_43 = a0.f_9.clone();
t_44 = k_strata_kernel_debug_option_150f0175_u(t_42, t_43);
t_45 = __nm_cat(&*(t_41), &*(t_44));
return __nm_cat(&*(t_45), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b(mut a0: Tstrata_types_UiAuth) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = Arc::<str>::from("Anyone");
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = Arc::<str>::from("Session");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781(mut a0: Tstrata_types_UiControl) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = Arc::<str>::from("Text");
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = Arc::<str>::from("Textarea");
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = Arc::<str>::from("Password");
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = Arc::<str>::from("Checkbox");
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = Arc::<str>::from("Select");
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = Arc::<str>::from("Radio");
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = Arc::<str>::from("Date");
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = Arc::<str>::from("Number");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9(mut a0: Tstrata_types_UiElement) -> Arc<str> {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_types_UiScreen_b28a84f4(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Screen(")), &*(t_1));
r_18 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_debug_types_UiForm_737d8006(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("Form(")), &*(t_4));
r_18 = __nm_cat(&*(t_5), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_debug_types_UiAction_503ccc76(v_6);
t_8 = __nm_cat(&*(Arc::<str>::from("Action(")), &*(t_7));
r_18 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010(v_9);
t_11 = __nm_cat(&*(Arc::<str>::from("LiveBinding(")), &*(t_10));
r_18 = __nm_cat(&*(t_11), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_debug_types_UiErrorMessage_453c381e(v_12);
t_14 = __nm_cat(&*(Arc::<str>::from("ErrorMessage(")), &*(t_13));
r_18 = __nm_cat(&*(t_14), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_debug_types_UiPresentation_6785b2cb(v_15);
t_17 = __nm_cat(&*(Arc::<str>::from("Presentation(")), &*(t_16));
r_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(mut a0: Tstrata_types_UiErrorDisplay) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = Arc::<str>::from("Inline");
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = Arc::<str>::from("Toast");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f(mut a0: Tstrata_types_UiErrorField) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = Arc::<str>::from("Name");
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = Arc::<str>::from("Prefix");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e(mut a0: Tstrata_types_UiErrorMessage) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_UiErrorField| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<str>>);
let mut t_20: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiErrorMessage { ")), &*(Arc::<str>::from("on: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_UiErrorOn_e8348823(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", kinds: ")));
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_array_daa2c553_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", text: ")));
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_str_366768f8(t_10);
t_12 = __nm_cat(&*(t_9), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", fallback: ")));
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_option_efd61121_u(t_14, t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", field: ")));
t_19 = { (Arc::new(move |_a0: Tstrata_types_UiErrorField| -> Arc<str> { k_strata_kernel_debug_types_UiErrorField_1669fe3f(_a0) }) as Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<str>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_debug_option_0264567f_u(t_19, t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", applies_to: ")));
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_debug_array_daa2c553_u(t_24, t_25);
t_27 = __nm_cat(&*(t_23), &*(t_26));
return __nm_cat(&*(t_27), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823(mut a0: Tstrata_types_UiErrorOn) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = Arc::<str>::from("Check");
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = Arc::<str>::from("Error");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(mut a0: Tstrata_types_UiFieldDisplay) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>>);
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_8: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_f7883c28| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>);
let mut t_9: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiFieldDisplay { ")), &*(Arc::<str>::from("display: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", props: ")));
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_6 = k_strata_kernel_debug_map_5a23b334(t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_8 = (&*(t_6))(t_7);
t_9 = a0.f_1.clone();
t_10 = k_strata_kernel_debug_option_68c0d443_u(t_8, t_9);
t_11 = __nm_cat(&*(t_4), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65(mut a0: Tstrata_types_UiField) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_UiControl = Tstrata_types_UiControl::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<str>>);
let mut t_18: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_UiOption>>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str>>);
let mut t_19: Tstd_Option_7b468963 = Tstd_Option_7b468963::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(u8) -> Arc<str>> = (Arc::new(|_p0: u8| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<str>>);
let mut t_24: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiField { ")), &*(Arc::<str>::from("name: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", input: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", label: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", control: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_types_UiControl_fd9ea781(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", options: ")));
t_17 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Arc<str> { k_strata_kernel_debug_types_UiOption_ff7218c7(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<str>>) };
t_18 = k_strata_kernel_debug_array_2293952b(t_17);
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_option_c21e8bb1_u(t_18, t_19);
t_21 = __nm_cat(&*(t_16), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", trim: ")));
t_23 = { (Arc::new(move |_a0: u8| -> Arc<str> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<str>>) };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_debug_option_a85a9e3a_u(t_23, t_24);
t_26 = __nm_cat(&*(t_22), &*(t_25));
return __nm_cat(&*(t_26), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006(mut a0: Tstrata_types_UiForm) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_UiField| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Arc<str>>);
let mut t_10: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>>);
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_29: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_f7883c28| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<str>>);
let mut t_30: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiForm { ")), &*(Arc::<str>::from("screen: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", operation: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", fields: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Arc<str> { k_strata_kernel_debug_types_UiField_55290d65(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_array_18f53501_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", submit_label: ")));
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_str_366768f8(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", on_success: ")));
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_debug_types_UiOutcome_22e4217a(t_18);
t_20 = __nm_cat(&*(t_17), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", on_error: ")));
t_22 = a0.f_5.clone();
t_23 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(t_22);
t_24 = __nm_cat(&*(t_21), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(", prefill: ")));
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_27 = k_strata_kernel_debug_map_5a23b334(t_26);
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_29 = (&*(t_27))(t_28);
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_debug_option_68c0d443_u(t_29, t_30);
t_32 = __nm_cat(&*(t_25), &*(t_31));
return __nm_cat(&*(t_32), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010(mut a0: Tstrata_types_UiLiveBinding) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u8 = 0u8;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiLiveBinding { ")), &*(Arc::<str>::from("screen: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", event: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", kinds: ")));
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_array_daa2c553_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", objects: ")));
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_bool_a84b00b3(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
return __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(mut a0: Tstrata_types_UiLiveEvent) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = Arc::<str>::from("Notice");
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = Arc::<str>::from("SessionEnded");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7(mut a0: Tstrata_types_UiOption) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiOption { ")), &*(Arc::<str>::from("value: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a(mut a0: Tstrata_types_UiOutcome) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiOutcome { ")), &*(Arc::<str>::from("toast: ")));
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_debug_option_efd61121_u(t_1, t_2);
t_4 = __nm_cat(&*(t_0), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", navigate: ")));
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_debug_option_efd61121_u(t_6, t_7);
t_9 = __nm_cat(&*(t_5), &*(t_8));
return __nm_cat(&*(t_9), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb(mut a0: Tstrata_types_UiPresentation) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_6: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_UiFieldDisplay| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<str>>);
let mut t_12: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiPresentation { ")), &*(Arc::<str>::from("object: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", title: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_38f43224_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", fields: ")));
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_UiFieldDisplay| -> Arc<str> { k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(_a0) }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<str>>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_debug_map_82f7c0fc_u(t_10, t_11, t_12);
t_14 = __nm_cat(&*(t_9), &*(t_13));
return __nm_cat(&*(t_14), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(mut a0: Tstrata_types_UiScreenKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = Arc::<str>::from("List");
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = Arc::<str>::from("Detail");
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = Arc::<str>::from("Editor");
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = Arc::<str>::from("Settings");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4(mut a0: Tstrata_types_UiScreen) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_UiScreenKind = Tstrata_types_UiScreenKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UiScreen { ")), &*(Arc::<str>::from("route: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", view: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_ViewId_5cadff89(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", title: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", kind: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", auth: ")));
t_17 = a0.f_4.clone();
t_18 = k_strata_kernel_debug_types_UiAuth_a202f85b(t_17);
t_19 = __nm_cat(&*(t_16), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(", query: ")));
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_22 = a0.f_5.clone();
t_23 = k_strata_kernel_debug_array_daa2c553_u(t_21, t_22);
t_24 = __nm_cat(&*(t_20), &*(t_23));
return __nm_cat(&*(t_24), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0(mut a0: Tstrata_types_UiWhenRefused) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = Arc::<str>::from("Hide");
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = Arc::<str>::from("Disable");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872(mut a0: Tstrata_types_UniqueDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("UniqueDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", fields: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_array_fa74faa7_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", message: ")));
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_str_366768f8(t_10);
t_12 = __nm_cat(&*(t_9), &*(t_11));
return __nm_cat(&*(t_12), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_5: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b91a9241(mut a0: Tstrata_types_EvalError) -> Arc<str> {
return a0.f_0.clone();
}

