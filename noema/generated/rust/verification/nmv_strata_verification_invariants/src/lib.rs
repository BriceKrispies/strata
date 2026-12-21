#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_kernel_world::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_verification_evidence::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_25b0533c {
pub f_0: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>,
pub f_1: Arc<Vec<Arc<String>>>,
}

impl Tstd_Tuple2_25b0533c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_25b0533c { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_verification_invariants_InvariantResult {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: u8,
pub f_3: Arc<Vec<Arc<String>>>,
pub f_4: Big,
pub f_5: Tstrata_verification_evidence_Class,
}

impl Tstrata_verification_invariants_InvariantResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_invariants_InvariantResult { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: 0u8, f_3: Arc::new(Vec::new()), f_4: Big::default(), f_5: Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) } } }
}

pub fn k_std_array_any_03769a73_u(mut a0: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>, mut a1: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Tstrata_verification_invariants_InvariantResult;
let mut r_5: u8;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
let mut t_0: Tstrata_types_Coverage;
let mut x_1: Tstrata_kernel_rules_Lookup;
let mut t_2: Arc<Vec<Tstd_Tuple2_f2b70a2f>>;
let mut t_3: Tstd_Tuple5_53b93f5a;
let mut t_4: Tstd_Tuple5_53b93f5a;
let mut t_6: u64;
let mut t_7: u64;
let mut x_110: Tstd_Tuple5_53b93f5a;
let mut t_114: Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>;
let mut t_115: Arc<Vec<Tstd_Set_a4e5261e>>;
let mut t_116: u8;
let mut t_117: u8;
let mut r_118: Arc<Vec<Arc<String>>>;
let mut x_119: Arc<Vec<Arc<String>>>;
let mut t_120: Arc<Vec<Tstd_Tuple2_2e9cfd43>>;
let mut t_121: Arc<Vec<Arc<String>>>;
let mut t_123: u64;
let mut t_124: u64;
let mut x_146: Arc<Vec<Arc<String>>>;
let mut t_147: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_148: Arc<Vec<Arc<String>>>;
let mut t_149: Tstrata_verification_invariants_InvariantResult;
let mut t_150: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_151: Tstrata_verification_invariants_InvariantResult;
let mut t_152: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_153: Tstrata_verification_invariants_InvariantResult;
let mut t_154: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_155: Tstrata_verification_invariants_InvariantResult;
let mut t_156: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_157: Tstrata_verification_invariants_InvariantResult;
let mut t_158: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_159: Tstrata_verification_invariants_InvariantResult;
let mut t_160: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_161: Tstrata_verification_invariants_InvariantResult;
t_0 = __nm_cbd20a4116759aed0();
x_1 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: t_0 };
t_2 = k_std_map_entries_0156a372(a0.f_7.clone());
t_3 = k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.invariants.check_tenant");
let mut t_5: Tstd_Tuple2_f2b70a2f;
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Map_8000f1a8;
let mut t_11: Tstd_Option_c840c1c2;
let mut r_109: Tstd_Tuple5_53b93f5a;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = a0.f_5.f_1.clone();
t_11 = k_std_map_get_72d7be2b_u(t_9, t_10, t_5.f_0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_12: Big;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<Vec<Arc<String>>>;
t_12 = k_std_map_size_83c467e1(t_5.f_1);
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(t_13, &*{" record(s) of undefined object type "});
t_15 = t_5.f_0.f_0;
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { let mut __t = t_4.f_4; let __v = t_16; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_109 = Tstd_Tuple5_53b93f5a { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_17 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_18: Tstrata_types_ObjectTypeDef;
v_18 = __f0;
r_109 = k_strata_verification_invariants_check_ten_4d769c2c_o0(t_5, t_4, a0.clone(), x_1.clone(), v_18);
}
_ => {
__nm_trap();
}
}
}
t_4 = r_109;
t_6 = (t_6).wrapping_add(1u64);
}
x_110 = t_4;
t_114 = { (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> u8 { k_strata_verification_invariants_check_ten_4d769c2c_l_111(_a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>) };
t_115 = k_std_map_values_87b83d1c(a0.f_6.clone());
t_116 = k_std_array_any_bc66c06f_u(t_114, t_115);
t_117 = ((t_116) ^ (1u8));
if (t_117) != 0 {
r_118 = k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71();
} else {
r_118 = k_strata_verification_invariants_check_ten_4d769c2c_k688448b3();
}
x_119 = r_118;
t_120 = k_std_map_entries_120b7e2e(a0.f_6);
t_121 = x_119;
t_123 = 0u64;
t_124 = (t_120.len() as u64);
'l_L_125: loop {
__nm_tick("strata.verification.invariants.check_tenant");
let mut t_122: Tstd_Tuple2_2e9cfd43;
let mut x_126: Arc<String>;
let mut t_127: Big;
let mut t_128: Big;
let mut t_129: u8;
let mut r_131: Arc<Vec<Arc<String>>>;
let mut x_132: Arc<Vec<Arc<String>>>;
let mut t_133: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_134: Arc<Vec<Arc<String>>>;
let mut t_136: u64;
let mut t_137: u64;
if ((((t_123) >= (t_124)) as u8)) != 0 {
break 'l_L_125;
} else {
}
t_122 = t_120[__nm_ix(t_123)].clone();
x_126 = t_122.f_0.f_0;
t_127 = k_std_set_size_906a4d9b(t_122.f_1.clone());
t_128 = Big::S(0i64);
t_129 = __nm_beq(t_127, t_128);
if (t_129) != 0 {
let mut t_130: Arc<String>;
t_130 = __nm_cat(x_126.clone(), &*{" is a member with no role"});
r_131 = { let mut __t = t_121; let __v = t_130; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_131 = t_121;
}
x_132 = r_131;
t_133 = k_std_set_elements_7ed4fff1(t_122.f_1);
t_134 = x_132;
t_136 = 0u64;
t_137 = (t_133.len() as u64);
'l_L_138: loop {
__nm_tick("strata.verification.invariants.check_tenant");
let mut t_135: Tstrata_types_RoleId;
let mut t_139: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_140: Tstd_Map_d57eb5a3;
let mut t_141: u8;
let mut t_142: u8;
let mut r_145: Arc<Vec<Arc<String>>>;
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = t_133[__nm_ix(t_136)].clone();
t_139 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_140 = a0.f_5.f_2.clone();
t_141 = k_std_map_has_17017063_u(t_139, t_140, t_135.clone());
t_142 = ((t_141) ^ (1u8));
if (t_142) != 0 {
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
t_143 = __nm_cat(x_126.clone(), &*{" holds undefined role "});
t_144 = __nm_cat(t_143, &*{t_135.f_0});
r_145 = { let mut __t = t_134; let __v = t_144; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_145 = t_134;
}
t_134 = r_145;
t_136 = (t_136).wrapping_add(1u64);
}
t_121 = t_134;
t_123 = (t_123).wrapping_add(1u64);
}
x_146 = t_121;
t_147 = k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21();
t_148 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(a0.f_5);
t_149 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_t9f24bf71ccaa1101(), __nm_t9e6128447fbd239d(), t_148);
t_150 = { let mut __t = t_147; let __v = t_149; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_151 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_t4f9e0b36de842d07(), __nm_t435be0717f51e0c8(), x_110.f_0);
t_152 = { let mut __t = t_150; let __v = t_151; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_153 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_te22559ca71399b8f(), __nm_t0739c691837476fc(), x_110.f_1);
t_154 = { let mut __t = t_152; let __v = t_153; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_155 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_t627e710a9741a130(), __nm_tb1722781a8a58647(), x_110.f_2);
t_156 = { let mut __t = t_154; let __v = t_155; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_157 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_tbc7b84007eabbf70(), __nm_t56e716b706c99fe2(), x_110.f_3);
t_158 = { let mut __t = t_156; let __v = t_157; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_159 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_tb5811df5f3fef317(), __nm_teed3e11bad0f0502(), x_110.f_4);
t_160 = { let mut __t = t_158; let __v = t_159; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_161 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_t92e820615df0b02c(), __nm_t266498f90678b906(), x_146);
return { let mut __t = t_160; let __v = t_161; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
}

fn k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_tada33abf183c639b(); __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71, k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71__nm_init)) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21__nm_init() -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
return Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21() -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21, k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21__nm_init)) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k688448b3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k688448b3() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_invariants_check_ten_4d769c2c_k688448b3, k_strata_verification_invariants_check_ten_4d769c2c_k688448b3__nm_init)) }

fn k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3__nm_init() -> Tstd_Tuple5_53b93f5a {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Arc::new(Vec::<Arc<String>>::new());
t_2 = Arc::new(Vec::<Arc<String>>::new());
t_3 = Arc::new(Vec::<Arc<String>>::new());
t_4 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple5_53b93f5a { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3() -> Tstd_Tuple5_53b93f5a { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3, k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3__nm_init)) }

pub fn k_strata_verification_invariants_check_ten_4d769c2c_l_111(mut a0: Tstd_Set_a4e5261e) -> u8 {
let mut t_112: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_113: Tstrata_types_RoleId;
t_112 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_112, a0, t_113);
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_o0(mut t_5: Tstd_Tuple2_f2b70a2f, mut t_4: Tstd_Tuple5_53b93f5a, mut a0: Tstrata_types_TenantState, mut x_1: Tstrata_kernel_rules_Lookup, mut v_18: Tstrata_types_ObjectTypeDef) -> Tstd_Tuple5_53b93f5a {
let mut t_19: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut t_20: Tstd_Tuple5_53b93f5a;
let mut t_22: u64;
let mut t_23: u64;
let mut r_109: Tstd_Tuple5_53b93f5a;
t_19 = k_std_map_entries_3e431efe(t_5.f_1);
t_20 = t_4;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.verification.invariants.check_tenant");
let mut t_21: Tstd_Tuple2_6f32a235;
let mut x_25: Arc<String>;
let mut x_26: u64;
let mut t_27: Big;
let mut x_28: Arc<String>;
let mut t_29: Arc<String>;
let mut x_30: Arc<String>;
let mut t_31: Tstrata_types_RecordId;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: Tstrata_types_ObjectTypeId;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut r_40: Tstd_Tuple5_53b93f5a;
let mut x_41: Tstd_Tuple5_53b93f5a;
let mut t_42: u8;
let mut t_43: u8;
let mut r_50: Tstd_Tuple5_53b93f5a;
let mut x_51: Tstd_Tuple5_53b93f5a;
let mut t_52: Tstd_Option_f8e46209;
let mut t_53: Tstrata_types_Principal;
let mut t_54: Tstrata_types_Timestamp;
let mut x_55: Tstrata_types_Result_bdeb424f;
let mut r_108: Tstd_Tuple5_53b93f5a;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
x_25 = t_5.f_0.f_0.clone();
x_26 = t_21.f_0.f_0.clone();
t_27 = __nm_bofu(((x_26) as u128));
x_28 = __nm_bdec(t_27);
t_29 = __nm_cat(x_25, &*{"/"});
x_30 = __nm_cat(t_29, &*{x_28});
t_31 = t_21.f_1.f_0.clone();
t_32 = k_strata_types_RecordId_eq_5262f089_u(t_31, t_21.f_0);
t_33 = ((t_32) ^ (1u8));
t_34 = t_21.f_1.f_1.clone();
t_35 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_34, t_5.f_0.clone());
t_36 = ((t_35) ^ (1u8));
t_37 = ((t_33) | (t_36));
if (t_37) != 0 {
let mut t_38: Arc<String>;
let mut t_39: Arc<Vec<Arc<String>>>;
t_38 = __nm_cat(x_30.clone(), &*{" is stored under the wrong key"});
t_39 = { let mut __t = t_20.f_4; let __v = t_38; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_40 = Tstd_Tuple5_53b93f5a { f_0: t_20.f_0, f_1: t_20.f_1, f_2: t_20.f_2, f_3: t_20.f_3, f_4: t_39 };
} else {
r_40 = Tstd_Tuple5_53b93f5a { f_0: t_20.f_0, f_1: t_20.f_1, f_2: t_20.f_2, f_3: t_20.f_3, f_4: t_20.f_4 };
}
x_41 = r_40;
t_42 = (((x_26) < (a0.f_3.clone())) as u8);
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<Vec<Arc<String>>>;
t_44 = __nm_cat(x_30.clone(), &*{" has an id the counter has not reached ("});
t_45 = __nm_bofu(((a0.f_3.clone()) as u128));
t_46 = __nm_bdec(t_45);
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = __nm_cat(t_47, &*{")"});
t_49 = { let mut __t = x_41.f_4; let __v = t_48; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_50 = Tstd_Tuple5_53b93f5a { f_0: x_41.f_0, f_1: x_41.f_1, f_2: x_41.f_2, f_3: x_41.f_3, f_4: t_49 };
} else {
r_50 = Tstd_Tuple5_53b93f5a { f_0: x_41.f_0, f_1: x_41.f_1, f_2: x_41.f_2, f_3: x_41.f_3, f_4: x_41.f_4 };
}
x_51 = r_50;
t_52 = __nm_c2ad431bdd3230290();
t_53 = __nm_c77900374458a0d90();
t_54 = t_21.f_1.f_5.clone();
x_55 = k_strata_kernel_rules_validate_record_0aafab07_u(x_1.clone(), a0.f_5.clone(), v_18.clone(), t_21.f_1, t_52, t_53, t_54);
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_56: Tstrata_kernel_rules_Validation;
let mut t_57: Tstd_Tuple5_53b93f5a;
let mut t_59: u64;
let mut t_60: u64;
v_56 = __f0;
t_57 = x_51;
t_59 = 0u64;
t_60 = (v_56.f_1.len() as u64);
'l_L_61: loop {
__nm_tick("strata.verification.invariants.check_tenant");
let mut t_58: Tstrata_kernel_rules_Failure;
let mut t_62: Tstrata_types_ErrorKind;
let mut t_63: u8;
let mut r_102: Tstd_Tuple5_53b93f5a;
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = v_56.f_1[__nm_ix(t_59)].clone();
t_62 = __nm_c0f2ba9c12fb64e54();
t_63 = k_strata_types_ErrorKind_eq_2f326402_u(t_58.f_1.clone(), t_62);
if (t_63) != 0 {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<Vec<Arc<String>>>;
t_64 = __nm_cat(x_30.clone(), &*{": "});
t_65 = t_58.f_0.f_0.clone();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{" ("});
t_68 = t_58.f_0.f_2;
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = __nm_cat(t_69, &*{")"});
t_71 = { let mut __t = t_57.f_1; let __v = t_70; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_102 = Tstd_Tuple5_53b93f5a { f_0: t_57.f_0, f_1: t_71, f_2: t_57.f_2, f_3: t_57.f_3, f_4: t_57.f_4 };
} else {
let mut t_72: Tstrata_types_ErrorKind;
let mut t_73: u8;
let mut r_101: Tstd_Tuple5_53b93f5a;
t_72 = __nm_cdc05058dfd2a35f1();
t_73 = k_strata_types_ErrorKind_eq_2f326402_u(t_58.f_1.clone(), t_72);
if (t_73) != 0 {
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<Vec<Arc<String>>>;
t_74 = __nm_cat(x_30.clone(), &*{": "});
t_75 = t_58.f_0.f_0.clone();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_76, &*{" ("});
t_78 = t_58.f_0.f_2;
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = __nm_cat(t_79, &*{")"});
t_81 = { let mut __t = t_57.f_2; let __v = t_80; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_101 = Tstd_Tuple5_53b93f5a { f_0: t_57.f_0, f_1: t_57.f_1, f_2: t_81, f_3: t_57.f_3, f_4: t_57.f_4 };
} else {
let mut t_82: Tstrata_types_ErrorKind;
let mut t_83: u8;
let mut r_100: Tstd_Tuple5_53b93f5a;
t_82 = __nm_c7f3188641c83acb5();
t_83 = k_strata_types_ErrorKind_eq_2f326402_u(t_58.f_1, t_82);
if (t_83) != 0 {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<Vec<Arc<String>>>;
t_84 = __nm_cat(x_30.clone(), &*{": "});
t_85 = t_58.f_0.f_0.clone();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = __nm_cat(t_86, &*{" ("});
t_88 = t_58.f_0.f_2;
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_cat(t_89, &*{")"});
t_91 = { let mut __t = t_57.f_3; let __v = t_90; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_100 = Tstd_Tuple5_53b93f5a { f_0: t_57.f_0, f_1: t_57.f_1, f_2: t_57.f_2, f_3: t_91, f_4: t_57.f_4 };
} else {
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<Vec<Arc<String>>>;
t_92 = __nm_cat(x_30.clone(), &*{": "});
t_93 = t_58.f_0.f_0.clone();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = __nm_cat(t_94, &*{" ("});
t_96 = t_58.f_0.f_2;
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_cat(t_97, &*{")"});
t_99 = { let mut __t = t_57.f_0; let __v = t_98; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_100 = Tstd_Tuple5_53b93f5a { f_0: t_99, f_1: t_57.f_1, f_2: t_57.f_2, f_3: t_57.f_3, f_4: t_57.f_4 };
}
r_101 = r_100;
}
r_102 = r_101;
}
t_57 = r_102;
t_59 = (t_59).wrapping_add(1u64);
}
r_108 = t_57;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_103: Tstrata_types_DomainError;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<Vec<Arc<String>>>;
v_103 = __f0;
t_104 = __nm_cat(x_30, &*{": "});
t_105 = k_strata_kernel_intent_DomainError_describ_6f64c79e(v_103);
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = { let mut __t = x_51.f_0; let __v = t_106; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_108 = Tstd_Tuple5_53b93f5a { f_0: t_107, f_1: x_51.f_1, f_2: x_51.f_2, f_3: x_51.f_3, f_4: x_51.f_4 };
}
_ => {
__nm_trap();
}
}
}
t_20 = r_108;
t_22 = (t_22).wrapping_add(1u64);
}
r_109 = t_20;
return r_109;
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66(mut a0: Tstrata_kernel_world_World) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd5cfc42>>;
let mut t_1: Tstd_Tuple2_25b0533c;
let mut t_2: Tstd_Tuple2_25b0533c;
let mut t_4: u64;
let mut t_5: u64;
let mut x_62: Tstd_Tuple2_25b0533c;
let mut t_63: Tstrata_verification_invariants_InvariantResult;
t_0 = k_std_map_entries_304afdd2(a0.f_0);
t_1 = k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.verification.invariants.check_world");
let mut t_3: Tstd_Tuple2_cd5cfc42;
let mut x_7: Arc<String>;
let mut t_8: Tstrata_types_TenantId;
let mut x_9: Arc<String>;
let mut t_10: Tstrata_types_TenantId;
let mut t_11: u8;
let mut t_12: u8;
let mut r_16: Arc<Vec<Arc<String>>>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_19: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_21: u64;
let mut t_22: u64;
let mut x_61: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = t_3.f_0.f_0.clone();
t_8 = t_3.f_1.f_0.clone();
x_9 = t_8.f_0;
t_10 = t_3.f_1.f_0.clone();
t_11 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_3.f_0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_13 = __nm_cat(__nm_tf654309a95458506(), &*{x_9});
t_14 = __nm_cat(t_13, &*{" is stored under "});
t_15 = __nm_cat(t_14, &*{x_7.clone()});
r_16 = { let mut __t = t_2.f_1; let __v = t_15; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
} else {
r_16 = t_2.f_1;
}
x_17 = r_16;
t_18 = k_strata_verification_invariants_check_ten_4d769c2c(t_3.f_1);
t_19 = t_2.f_0;
t_21 = 0u64;
t_22 = (t_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.verification.invariants.check_world");
let mut t_20: Tstrata_verification_invariants_InvariantResult;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_29: u64;
let mut t_30: u64;
let mut x_32: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>;
let mut x_36: u8;
let mut r_60: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_18[__nm_ix(t_21)].clone();
t_27 = { let __c0 = x_7.clone(); (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_invariants_check_wor_2be0ea66_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_28 = Arc::new(Vec::<Arc<String>>::new());
t_29 = 0u64;
t_30 = (t_20.f_3.len() as u64);
'l_L_31: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
{ let __v = (&*(t_27.clone()))(t_20.f_3[__nm_ix(t_29)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_28, __v); }
t_29 = (t_29).wrapping_add(1u64);
}
x_32 = t_28;
t_35 = { let __c0 = t_20.f_0.clone(); (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> u8 { k_strata_verification_invariants_check_wor_2be0ea66_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>) };
x_36 = k_std_array_any_03769a73_u(t_35, t_19.clone());
if (x_36) != 0 {
let mut t_54: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>;
let mut t_55: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_56: u64;
let mut t_57: u64;
t_54 = { let __c0 = t_20.f_0; let __c1 = t_20.f_2; let __c2 = x_32; let __c3 = t_20.f_4; (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> Tstrata_verification_invariants_InvariantResult { k_strata_verification_invariants_check_wor_2be0ea66_l_37(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>) };
t_55 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_56 = 0u64;
t_57 = (t_19.len() as u64);
'l_L_58: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
{ let __v = (&*(t_54.clone()))(t_19[__nm_ix(t_56)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_55, __v); }
t_56 = (t_56).wrapping_add(1u64);
}
r_60 = t_55;
} else {
let mut t_59: Tstrata_verification_invariants_InvariantResult;
t_59 = Tstrata_verification_invariants_InvariantResult { f_0: t_20.f_0, f_1: t_20.f_1, f_2: t_20.f_2, f_3: x_32, f_4: t_20.f_4, f_5: t_20.f_5 };
r_60 = { let mut __t = t_19; let __v = t_59; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}
t_19 = r_60;
t_21 = (t_21).wrapping_add(1u64);
}
x_61 = t_19;
t_2 = Tstd_Tuple2_25b0533c { f_0: x_61, f_1: x_17 };
t_4 = (t_4).wrapping_add(1u64);
}
x_62 = t_2;
t_63 = k_strata_verification_invariants_result_b7e9dc69_u(__nm_t994e2c96b52da809(), __nm_t2926d71a1354aa2f(), x_62.f_1);
return { let mut __t = x_62.f_0; let __v = t_63; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}

fn k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804__nm_init() -> Tstd_Tuple2_25b0533c {
let mut t_0: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_25b0533c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804() -> Tstd_Tuple2_25b0533c { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804, k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804__nm_init)) }

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_24(mut cp_25: Arc<String>, mut a0: Arc<String>) -> Arc<String> {
let mut t_26: Arc<String>;
t_26 = __nm_cat(cp_25, &*{": "});
return __nm_cat(t_26, &*{a0});
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_33(mut cp_34: Arc<String>, mut a0: Tstrata_verification_invariants_InvariantResult) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_34});
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_37(mut cp_38: Arc<String>, mut cp_40: u8, mut cp_42: Arc<Vec<Arc<String>>>, mut cp_51: Big, mut a0: Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult {
let mut t_39: u8;
let mut r_53: Tstrata_verification_invariants_InvariantResult;
t_39 = __nm_seq(&*{a0.f_0.clone()}, &*{cp_38});
if (t_39) != 0 {
let mut t_41: u8;
let mut x_43: Arc<Vec<Arc<String>>>;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: u8;
let mut r_48: Big;
let mut t_49: Big;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_52: Big;
t_41 = ((a0.f_2) & (cp_40));
x_43 = k_std_array_concat_2da9cacc_u(a0.f_3, cp_42);
t_44 = Big::S(0i64);
t_45 = __nm_bofu((((x_43.len() as u64)) as u128));
t_46 = Big::S(20i64);
t_47 = __nm_blt(t_45, t_46);
if (t_47) != 0 {
r_48 = __nm_bofu((((x_43.len() as u64)) as u128));
} else {
r_48 = Big::S(20i64);
}
t_49 = __nm_bofu((((x_43.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (((__nm_blt(r_48.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), t_44.clone())) | (__nm_blt(__nm_bsub(t_49.clone(), t_44.clone()), r_48.clone())))))))) != 0 {
__nm_fail("strata.verification.invariants.check_world", &*{"array: out of bounds"});
} else {
}
t_50 = __nm_arr_slice("strata.verification.invariants.check_world", x_43, ((__nm_btos(t_44)) as u64), ((__nm_btos(r_48)) as u64));
t_52 = __nm_badd(a0.f_4, cp_51);
r_53 = Tstrata_verification_invariants_InvariantResult { f_0: a0.f_0, f_1: a0.f_1, f_2: t_41, f_3: t_50, f_4: t_52, f_5: a0.f_5 };
} else {
r_53 = a0;
}
return r_53;
}

pub fn k_strata_verification_invariants_result_b7e9dc69_u(mut a0: Arc<String>, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Tstrata_verification_invariants_InvariantResult {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_6: Big;
let mut t_7: Big;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Tstrata_verification_evidence_Class;
x_0 = __nm_bofu((((a2.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(x_0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = Big::S(20i64);
t_5 = __nm_blt(x_0.clone(), t_4);
if (t_5) != 0 {
r_6 = x_0.clone();
} else {
r_6 = Big::S(20i64);
}
t_7 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(r_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_3.clone()), r_6.clone())))))))) != 0 {
__nm_fail("strata.verification.invariants.result", &*{"array: out of bounds"});
} else {
}
t_8 = __nm_arr_slice("strata.verification.invariants.result", a2, ((__nm_btos(t_3)) as u64), ((__nm_btos(r_6)) as u64));
t_9 = __nm_c486e747ae589d275();
return Tstrata_verification_invariants_InvariantResult { f_0: a0, f_1: a1, f_2: t_2, f_3: t_8, f_4: x_0, f_5: t_9 };
}

struct __nm_Ks {
__nm_c0f2ba9c12fb64e54: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c486e747ae589d275: std::cell::RefCell<Option<Tstrata_verification_evidence_Class>>,
__nm_c77900374458a0d90: std::cell::RefCell<Option<Tstrata_types_Principal>>,
__nm_c7f3188641c83acb5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cbd20a4116759aed0: std::cell::RefCell<Option<Tstrata_types_Coverage>>,
__nm_cdc05058dfd2a35f1: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t0739c691837476fc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t266498f90678b906: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2926d71a1354aa2f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t435be0717f51e0c8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4f9e0b36de842d07: std::cell::RefCell<Option<Arc<String>>>,
__nm_t56e716b706c99fe2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t627e710a9741a130: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92e820615df0b02c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t994e2c96b52da809: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9e6128447fbd239d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9f24bf71ccaa1101: std::cell::RefCell<Option<Arc<String>>>,
__nm_tada33abf183c639b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1722781a8a58647: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb5811df5f3fef317: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc7b84007eabbf70: std::cell::RefCell<Option<Arc<String>>>,
__nm_te22559ca71399b8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_teed3e11bad0f0502: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf654309a95458506: std::cell::RefCell<Option<Arc<String>>>,
k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21: std::cell::RefCell<Option<Arc<Vec<Tstrata_verification_invariants_InvariantResult>>>>,
k_strata_verification_invariants_check_ten_4d769c2c_k688448b3: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3: std::cell::RefCell<Option<Tstd_Tuple5_53b93f5a>>,
k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804: std::cell::RefCell<Option<Tstd_Tuple2_25b0533c>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0f2ba9c12fb64e54: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c486e747ae589d275: std::cell::RefCell::new(None), __nm_c77900374458a0d90: std::cell::RefCell::new(None), __nm_c7f3188641c83acb5: std::cell::RefCell::new(None), __nm_cbd20a4116759aed0: std::cell::RefCell::new(None), __nm_cdc05058dfd2a35f1: std::cell::RefCell::new(None), __nm_t0739c691837476fc: std::cell::RefCell::new(None), __nm_t266498f90678b906: std::cell::RefCell::new(None), __nm_t2926d71a1354aa2f: std::cell::RefCell::new(None), __nm_t435be0717f51e0c8: std::cell::RefCell::new(None), __nm_t4f9e0b36de842d07: std::cell::RefCell::new(None), __nm_t56e716b706c99fe2: std::cell::RefCell::new(None), __nm_t627e710a9741a130: std::cell::RefCell::new(None), __nm_t92e820615df0b02c: std::cell::RefCell::new(None), __nm_t994e2c96b52da809: std::cell::RefCell::new(None), __nm_t9e6128447fbd239d: std::cell::RefCell::new(None), __nm_t9f24bf71ccaa1101: std::cell::RefCell::new(None), __nm_tada33abf183c639b: std::cell::RefCell::new(None), __nm_tb1722781a8a58647: std::cell::RefCell::new(None), __nm_tb5811df5f3fef317: std::cell::RefCell::new(None), __nm_tbc7b84007eabbf70: std::cell::RefCell::new(None), __nm_te22559ca71399b8f: std::cell::RefCell::new(None), __nm_teed3e11bad0f0502: std::cell::RefCell::new(None), __nm_tf654309a95458506: std::cell::RefCell::new(None), k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71: std::cell::RefCell::new(None), k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21: std::cell::RefCell::new(None), k_strata_verification_invariants_check_ten_4d769c2c_k688448b3: std::cell::RefCell::new(None), k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3: std::cell::RefCell::new(None), k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0f2ba9c12fb64e54() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c0f2ba9c12fb64e54, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c486e747ae589d275() -> Tstrata_verification_evidence_Class { __NM_KS.with(|k| __nm_kget(&k.__nm_c486e747ae589d275, || Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C1) })) }
#[inline]
fn __nm_c77900374458a0d90() -> Tstrata_types_Principal { __NM_KS.with(|k| __nm_kget(&k.__nm_c77900374458a0d90, || Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) })) }
#[inline]
fn __nm_c7f3188641c83acb5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c7f3188641c83acb5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) })) }
#[inline]
fn __nm_cbd20a4116759aed0() -> Tstrata_types_Coverage { __NM_KS.with(|k| __nm_kget(&k.__nm_cbd20a4116759aed0, || Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) })) }
#[inline]
fn __nm_cdc05058dfd2a35f1() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cdc05058dfd2a35f1, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) })) }
#[inline]
fn __nm_t0739c691837476fc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0739c691837476fc, || Arc::new(String::from("No two records share a value in a unique field")))) }
#[inline]
fn __nm_t266498f90678b906() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t266498f90678b906, || Arc::new(String::from("The tenant has an owner and every member holds only defined roles")))) }
#[inline]
fn __nm_t2926d71a1354aa2f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2926d71a1354aa2f, || Arc::new(String::from("Every tenant's state is stored under that tenant's id")))) }
#[inline]
fn __nm_t435be0717f51e0c8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t435be0717f51e0c8, || Arc::new(String::from("Every record has only known fields, of the right type, with required fields present and every constraint satisfied")))) }
#[inline]
fn __nm_t4f9e0b36de842d07() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4f9e0b36de842d07, || Arc::new(String::from("records_conform")))) }
#[inline]
fn __nm_t56e716b706c99fe2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t56e716b706c99fe2, || Arc::new(String::from("Every workflow field holds one of its workflow's states")))) }
#[inline]
fn __nm_t627e710a9741a130() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t627e710a9741a130, || Arc::new(String::from("references_resolve")))) }
#[inline]
fn __nm_t92e820615df0b02c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92e820615df0b02c, || Arc::new(String::from("membership")))) }
#[inline]
fn __nm_t994e2c96b52da809() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t994e2c96b52da809, || Arc::new(String::from("tenant_ownership")))) }
#[inline]
fn __nm_t9e6128447fbd239d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9e6128447fbd239d, || Arc::new(String::from("The schema refers only to things it defines")))) }
#[inline]
fn __nm_t9f24bf71ccaa1101() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9f24bf71ccaa1101, || Arc::new(String::from("schema_consistent")))) }
#[inline]
fn __nm_tada33abf183c639b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tada33abf183c639b, || Arc::new(String::from("the tenant has no owner")))) }
#[inline]
fn __nm_tb1722781a8a58647() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1722781a8a58647, || Arc::new(String::from("Every reference points at a record that exists")))) }
#[inline]
fn __nm_tb5811df5f3fef317() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb5811df5f3fef317, || Arc::new(String::from("records_placed")))) }
#[inline]
fn __nm_tbc7b84007eabbf70() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc7b84007eabbf70, || Arc::new(String::from("workflow_states")))) }
#[inline]
fn __nm_te22559ca71399b8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te22559ca71399b8f, || Arc::new(String::from("unique_fields")))) }
#[inline]
fn __nm_teed3e11bad0f0502() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teed3e11bad0f0502, || Arc::new(String::from("Every record is stored under its own object type and id, below the id counter")))) }
#[inline]
fn __nm_tf654309a95458506() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf654309a95458506, || Arc::new(String::from("tenant ")))) }

