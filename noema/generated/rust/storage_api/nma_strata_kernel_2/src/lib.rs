#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_strata_kernel_1::*;
use nma_strata_types::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_cb0ad4a2 {
pub f_0: Tstd_Set_434a496e,
pub f_1: Tstrata_kernel_query_plan_Collector,
}

impl Tstd_Tuple2_cb0ad4a2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_cb0ad4a2 { f_0: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) }, f_1: Tstrata_kernel_query_plan_Collector { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) } } } }
}

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_limits_MAX_TREE_NODES_e851182a(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e, mut a4: Tstd_Option_28e54c83) -> Tstrata_kernel_query_plan_Collector {
let mut r_2: Tstd_Set_284063f7;
let mut x_3: Tstd_Set_284063f7;
let mut t_4: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_5: Tstd_Set_284063f7;
let mut t_7: u64;
let mut t_8: u64;
let mut x_23: Tstd_Set_284063f7;
let mut r_54: Tstd_Set_284063f7;
let mut x_55: Tstd_Set_284063f7;
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_c840c1c2;
let mut r_67: Tstd_Set_284063f7;
let mut x_68: Tstd_Set_284063f7;
let mut t_69: Tstd_Set_434a496e;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_2 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstd_Set_284063f7;
v_0 = __f0;
t_1 = k_std_set_empty_f00da84b();
r_2 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_0, t_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = k_std_map_values_8f64977d(a0.f_6.clone());
t_5 = x_3;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_6: Tstrata_types_PolicyDef;
let mut r_12: u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_14: u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_16: Tstrata_types_Action;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_22: Tstd_Set_284063f7;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_10: Tstrata_types_ObjectTypeId;
v_10 = __f0;
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_10, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 1u8;
}
_ => {
r_12 = 0u8;
}
}
}
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_14 = k_std_set_has_4580e789_u(t_13, a3.clone(), t_6.f_1);
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8();
t_17 = k_std_set_has_996aac9e_u(t_15, t_6.f_3, t_16);
t_18 = ((t_14) & (t_17));
t_19 = ((r_12) & (t_18));
if (t_19) != 0 {
let mut r_21: Tstd_Set_284063f7;
{ let __nm_s = t_6.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_21 = t_5;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_20: Tstrata_types_Expr;
v_20 = __f0;
r_21 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_20, t_5);
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
} else {
r_22 = t_5;
}
t_5 = r_22;
t_7 = (t_7).wrapping_add(1u64);
}
x_23 = t_5;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_24: Tstrata_types_PrincipalId;
let mut t_27: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_29: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_30: Tstd_Set_284063f7;
let mut t_32: u64;
let mut t_33: u64;
v_24 = __f0;
t_27 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_28 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_24);
t_29 = k_std_array_filter_718768e5_u(t_27, t_28);
t_30 = x_23;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_31: Tstrata_types_ScopedRole;
let mut x_35: Tstd_Set_284063f7;
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_37: Tstd_Set_284063f7;
let mut t_39: u64;
let mut t_40: u64;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
x_35 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_31.f_3, t_30);
t_36 = k_std_map_values_8f64977d(a0.f_6.clone());
t_37 = x_35;
t_39 = 0u64;
t_40 = (t_36.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_38: Tstrata_types_PolicyDef;
let mut r_44: u8;
let mut t_45: u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_47: Tstrata_types_Action;
let mut t_48: u8;
let mut t_49: u8;
let mut t_50: u8;
let mut r_53: Tstd_Set_284063f7;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
{ let __nm_s = t_38.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_42: Tstrata_types_ObjectTypeId;
v_42 = __f0;
r_44 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_42, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_44 = 1u8;
}
_ => {
r_44 = 0u8;
}
}
}
t_45 = k_strata_types_RoleId_eq_72a603d0_u(t_38.f_1, t_31.f_1.clone());
t_46 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8();
t_48 = k_std_set_has_996aac9e_u(t_46, t_38.f_3, t_47);
t_49 = ((t_45) & (t_48));
t_50 = ((r_44) & (t_49));
if (t_50) != 0 {
let mut r_52: Tstd_Set_284063f7;
{ let __nm_s = t_38.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = t_37;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_51: Tstrata_types_Expr;
v_51 = __f0;
r_52 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_51, t_37);
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = t_37;
}
t_37 = r_53;
t_39 = (t_39).wrapping_add(1u64);
}
t_30 = t_37;
t_32 = (t_32).wrapping_add(1u64);
}
r_54 = t_30;
}
_ => {
r_54 = x_23;
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_72d7be2b_u(t_56, a0.f_1, a1);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_67 = x_55;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_58: Tstrata_types_ObjectTypeDef;
let mut t_59: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_60: Tstd_Set_284063f7;
let mut t_62: u64;
let mut t_63: u64;
v_58 = __f0;
t_59 = k_std_map_values_e3472a93(v_58.f_2);
t_60 = x_55;
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_61: Tstrata_types_FieldDef;
let mut r_66: Tstd_Set_284063f7;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_59[__nm_ix(t_62)].clone();
{ let __nm_s = t_61.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = t_60;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_65: Tstrata_types_Expr;
v_65 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_65, t_60);
}
_ => {
__nm_trap();
}
}
}
t_60 = r_66;
t_62 = (t_62).wrapping_add(1u64);
}
r_67 = t_60;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = k_std_set_empty_e303dcfe();
return Tstrata_kernel_query_plan_Collector { f_0: x_68, f_1: t_69 };
}

fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8() -> Tstrata_types_Action { __nm_konst(11275791177937349052u64, "k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8", k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8__nm_init) }

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_26);
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_TreeDef, mut a3: Tstd_Option_05b8896e, mut a4: u32) -> Tstd_Tuple2_17d1bb08 {
let mut r_8: Tstrata_types_Result_48a6c641;
let mut r_135: Tstd_Tuple2_17d1bb08;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
r_8 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017();
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_0: Tstrata_types_PageCursor;
let mut r_7: Tstrata_types_Result_48a6c641;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_3: u32;
let mut t_4: Big;
v_3 = __f0;
t_4 = __nm_bofu(((v_3) as u128));
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_4)) };
}
_ => {
let mut t_2: Tstrata_types_DomainError;
t_2 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_2)) };
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_48a6c641::C0(__f0) => {
let mut v_9: Big;
v_9 = __f0;
r_135 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_o0(a0, a2, a1, a4, v_9);
}
__nm_Tstrata_types_Result_48a6c641::C1(__f0) => {
let mut v_133: Tstrata_types_DomainError;
let mut t_134: Tstrata_types_Result_05a9ac21;
v_133 = __f0;
t_134 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_133)) };
r_135 = Tstd_Tuple2_17d1bb08 { f_0: t_134, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_135;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_o0(mut a0: Tstrata_kernel_query_plan_Reader, mut a2: Tstrata_types_TreeDef, mut a1: Tstrata_types_QueryDef, mut a4: u32, mut v_9: Big) -> Tstd_Tuple2_17d1bb08 {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_c822ccc5;
let mut r_132: Tstd_Tuple2_17d1bb08;
let mut r_135: Tstd_Tuple2_17d1bb08;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_ede6dc89_u(t_10, a0.f_3.clone(), a2.f_1.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_12: Tstrata_types_Result_05a9ac21;
t_12 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_132 = Tstd_Tuple2_17d1bb08 { f_0: t_12, f_1: a0 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_13: Tstrata_types_Value;
let mut r_131: Tstd_Tuple2_17d1bb08;
v_13 = __f0;
{ let __nm_s = v_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
let mut t_14: Tstrata_types_Result_05a9ac21;
t_14 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_14, f_1: a0 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_55: Tstrata_types_RecordId;
let mut t_56: Tstrata_types_Result_b389dc1d;
let mut r_120: Tstd_Tuple2_17d1bb08;
v_55 = __f0.clone();
t_56 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.f_0.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_57: Tstrata_types_FieldId;
let mut t_58: Tstrata_types_Result_0fb4ac60;
let mut r_114: Tstd_Tuple2_17d1bb08;
v_57 = __f0;
t_58 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.f_0.clone(), a1.f_1.clone(), v_55.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_59: Tstd_Option_f8e46209;
let mut r_111: Tstd_Tuple2_17d1bb08;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_60: Tstrata_types_Result_05a9ac21;
t_60 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_111 = Tstd_Tuple2_17d1bb08 { f_0: t_60, f_1: a0 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_61: Tstrata_types_Record;
let mut t_62: Tstd_Tuple2_ce3ae208;
let mut r_110: Tstd_Tuple2_17d1bb08;
v_61 = __f0;
t_62 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a0, v_61);
{ let __nm_s = t_62.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_63: u8;
let mut r_107: Tstd_Tuple2_17d1bb08;
v_63 = __f0;
if (v_63) != 0 {
let mut t_64: u8;
let mut r_72: Tstd_Tuple2_59943b88;
let mut r_105: Tstd_Tuple2_17d1bb08;
t_64 = (((a2.f_2.clone()) == (0u32)) as u8);
if (t_64) != 0 {
let mut t_65: Tstrata_types_Result_7c8f0d18;
t_65 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1();
r_72 = Tstd_Tuple2_59943b88 { f_0: t_65, f_1: t_62.f_1 };
} else {
let mut t_66: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_67: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_68: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_69: Tstd_Set_bfa29576;
let mut t_70: Tstd_Set_bfa29576;
let mut t_71: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
t_66 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12();
t_67 = { let mut __t = t_66; let __v = v_55.clone(); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut __t, __v); __t };
t_68 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_69 = k_std_set_empty_dda9c184();
t_70 = k_std_set_insert_52a42234_u(t_68, t_69, v_55);
t_71 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec();
r_72 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(v_57, a2.f_2, a2.f_0, a1.f_2, a1.f_1, 1u32, t_67, t_70, t_71, t_62.f_1);
}
{ let __nm_s = r_72.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7c8f0d18::C0(__f0) => {
let mut v_73: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut x_74: Big;
let mut t_75: Big;
let mut t_76: Big;
let mut x_77: Big;
let mut x_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut x_81: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut t_83: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>;
let mut t_84: Arc<Vec<Tstrata_types_Record>>;
let mut t_85: u64;
let mut t_86: u64;
let mut x_88: Arc<Vec<Tstrata_types_Record>>;
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>;
let mut t_91: Arc<Vec<u32>>;
let mut t_92: u64;
let mut t_93: u64;
let mut x_95: Arc<Vec<u32>>;
let mut t_96: u8;
let mut r_99: Tstd_Option_05b8896e;
let mut x_100: Tstd_Option_05b8896e;
let mut t_101: Tstd_Tuple3_e033cffc;
let mut t_102: Tstrata_types_Result_05a9ac21;
v_73 = __f0;
x_74 = __nm_bofu((((v_73.len() as u64)) as u128));
t_75 = __nm_bofu(((a4) as u128));
t_76 = __nm_badd(v_9.clone(), t_75);
x_77 = k_std_int_min_dc475d91_u(x_74.clone(), t_76);
x_78 = k_std_int_min_dc475d91_u(v_9, x_74.clone());
t_79 = __nm_bsub(x_77.clone(), x_78.clone());
t_80 = __nm_bofu((((v_73.len() as u64)) as u128));
if (((__nm_blt(x_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), x_78.clone())) | (__nm_blt(__nm_bsub(t_80.clone(), x_78.clone()), t_79.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_81 = __nm_arr_slice("strata.kernel.query_plan.Reader.descendants", v_73, ((__nm_btos(x_78)) as u64), ((__nm_btos(t_79)) as u64));
t_83 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_82(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>) };
t_84 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_85 = 0u64;
t_86 = (x_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
{ let __v = (&*(t_83.clone()))(x_81[__nm_ix(t_85)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_84, __v); }
t_85 = (t_85).wrapping_add(1u64);
}
x_88 = t_84;
t_90 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> u32 { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_89(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>) };
t_91 = Arc::new(Vec::<u32>::new());
t_92 = 0u64;
t_93 = (x_81.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
{ let __v = (&*(t_90.clone()))(x_81[__nm_ix(t_92)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_91, __v); }
t_92 = (t_92).wrapping_add(1u64);
}
x_95 = t_91;
t_96 = __nm_blt(x_77.clone(), x_74);
if (t_96) != 0 {
let mut t_97: u32;
let mut t_98: Tstrata_types_PageCursor;
if (((__nm_blt(x_77.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_77.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_97 = ((__nm_btos(x_77)) as u32);
t_98 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_97)) };
r_99 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_98)) };
} else {
r_99 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db();
}
x_100 = r_99;
t_101 = Tstd_Tuple3_e033cffc { f_0: x_88, f_1: x_95, f_2: x_100 };
t_102 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_101)) };
r_105 = Tstd_Tuple2_17d1bb08 { f_0: t_102, f_1: r_72.f_1 };
}
__nm_Tstrata_types_Result_7c8f0d18::C1(__f0) => {
let mut v_103: Tstrata_types_DomainError;
let mut t_104: Tstrata_types_Result_05a9ac21;
v_103 = __f0;
t_104 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_103)) };
r_105 = Tstd_Tuple2_17d1bb08 { f_0: t_104, f_1: r_72.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
} else {
let mut t_106: Tstrata_types_Result_05a9ac21;
t_106 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_107 = Tstd_Tuple2_17d1bb08 { f_0: t_106, f_1: t_62.f_1 };
}
r_110 = r_107;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_108: Tstrata_types_DomainError;
let mut t_109: Tstrata_types_Result_05a9ac21;
v_108 = __f0;
t_109 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_108)) };
r_110 = Tstd_Tuple2_17d1bb08 { f_0: t_109, f_1: t_62.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_111;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_112: Tstrata_types_DomainError;
let mut t_113: Tstrata_types_Result_05a9ac21;
v_112 = __f0;
t_113 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_112)) };
r_114 = Tstd_Tuple2_17d1bb08 { f_0: t_113, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_114;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_115: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_116: Tstrata_types_ErrorKind;
let mut t_117: Arc<String>;
let mut t_118: Tstrata_types_DomainError;
let mut t_119: Tstrata_types_Result_05a9ac21;
v_115 = __f0;
t_116 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_117 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_115);
t_118 = k_strata_kernel_intent_DomainError_new_996df661_u(t_116, t_117);
t_119 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_118)) };
r_120 = Tstd_Tuple2_17d1bb08 { f_0: t_119, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_120;
}
_ => {
let mut t_16: Tstrata_types_ErrorKind;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
let mut t_24: Tstrata_types_Result_05a9ac21;
t_16 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_17 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_18 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_19 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(a2.f_1, &*{t_20});
t_22 = __nm_cat(t_17, &*{t_21});
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_22);
t_24 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_23)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_24, f_1: a0 };
}
}
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_135 = r_132;
return r_135;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(mut a0: Tstrata_types_FieldId, mut a1: u32, mut a2: Arc<String>, mut a3: Tstd_Option_28e54c83, mut a4: Tstrata_types_ObjectTypeId, mut a5: u32, mut a6: Arc<Vec<Tstrata_types_RecordId>>, mut a7: Tstd_Set_bfa29576, mut a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>, mut a9: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_59943b88 {
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_0: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_1: Tstd_Tuple3_1269ca4c;
let mut t_2: Tstrata_types_Result_9e232d0a;
let mut t_3: Tstd_Tuple2_0c6e025a;
let mut t_4: Tstd_Tuple2_0c6e025a;
let mut t_6: u64;
let mut t_7: u64;
let mut r_129: Tstd_Tuple2_59943b88;
t_0 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7();
t_1 = Tstd_Tuple3_1269ca4c { f_0: a7, f_1: a8, f_2: t_0 };
t_2 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_1)) };
t_3 = Tstd_Tuple2_0c6e025a { f_0: t_2, f_1: a9 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a6.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_5: Tstrata_types_RecordId;
let mut r_63: Tstd_Tuple2_0c6e025a;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a6[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
r_63 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o0(t_4, a4.clone(), a0.clone(), t_5, a2.clone(), a3.clone(), a5);
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
r_63 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_63;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut v_64: Tstd_Tuple3_1269ca4c;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: u8;
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: u8;
let mut t_71: u8;
let mut r_126: Tstd_Tuple2_59943b88;
v_64 = __f0.clone();
t_65 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_66 = __nm_bofu((((v_64.f_1.len() as u64)) as u128));
t_67 = __nm_blt(t_65, t_66);
t_68 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_69 = k_std_set_size_df07b284(v_64.f_0.clone());
t_70 = __nm_blt(t_68, t_69);
t_71 = ((t_67) | (t_70));
if (t_71) != 0 {
let mut t_72: Tstrata_types_ErrorKind;
let mut t_73: Arc<String>;
let mut t_74: Big;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_DomainError;
let mut t_80: Tstrata_types_Result_7c8f0d18;
t_72 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e();
t_73 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b();
t_74 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_75 = __nm_bdec(t_74);
t_76 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = __nm_cat(t_73, &*{t_77});
t_79 = k_strata_kernel_intent_DomainError_new_996df661_u(t_72, t_78);
t_80 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(t_79)) };
r_126 = Tstd_Tuple2_59943b88 { f_0: t_80, f_1: t_4.f_1 };
} else {
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: u8;
let mut r_125: Tstd_Tuple2_59943b88;
t_81 = __nm_bofu((((v_64.f_2.len() as u64)) as u128));
t_82 = Big::S(0i64);
t_83 = __nm_beq(t_81, t_82);
if (t_83) != 0 {
let mut t_84: Tstrata_types_Result_7c8f0d18;
t_84 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_64.f_1)) };
r_125 = Tstd_Tuple2_59943b88 { f_0: t_84, f_1: t_4.f_1 };
} else {
let mut t_85: u8;
let mut r_124: Tstd_Tuple2_59943b88;
t_85 = (((a5) == (a1)) as u8);
if (t_85) != 0 {
r_124 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o1(v_64, t_4, a4, a0, a2, a1);
} else {
let mut t_123: u32;
let mut tcp_a0: Tstrata_types_FieldId;
let mut tcp_a1: u32;
let mut tcp_a2: Arc<String>;
let mut tcp_a3: Tstd_Option_28e54c83;
let mut tcp_a4: Tstrata_types_ObjectTypeId;
let mut tcp_a5: u32;
let mut tcp_a6: Arc<Vec<Tstrata_types_RecordId>>;
let mut tcp_a7: Tstd_Set_bfa29576;
let mut tcp_a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut tcp_a9: Tstrata_kernel_query_plan_Reader;
t_123 = (a5).wrapping_add(1u32);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_123;
tcp_a6 = v_64.f_2;
tcp_a7 = v_64.f_0;
tcp_a8 = v_64.f_1;
tcp_a9 = t_4.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
continue 'l_tail;
}
r_125 = r_124;
}
r_126 = r_125;
}
r_129 = r_126;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
let mut v_127: Tstrata_types_DomainError;
let mut t_128: Tstrata_types_Result_7c8f0d18;
v_127 = __f0.clone();
t_128 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_127)) };
r_129 = Tstd_Tuple2_59943b88 { f_0: t_128, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_129;
}
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o1(mut v_64: Tstd_Tuple3_1269ca4c, mut t_4: Tstd_Tuple2_0c6e025a, mut a4: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId, mut a2: Arc<String>, mut a1: u32) -> Tstd_Tuple2_59943b88 {
let mut t_86: Tstd_Tuple3_1269ca4c;
let mut t_87: Tstrata_types_Result_9e232d0a;
let mut t_88: Tstd_Tuple2_0c6e025a;
let mut t_89: Tstd_Tuple2_0c6e025a;
let mut t_91: u64;
let mut t_92: u64;
let mut r_122: Tstd_Tuple2_59943b88;
let mut r_124: Tstd_Tuple2_59943b88;
t_86 = Tstd_Tuple3_1269ca4c { f_0: v_64.f_0, f_1: v_64.f_1.clone(), f_2: v_64.f_2.clone() };
t_87 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_86)) };
t_88 = Tstd_Tuple2_0c6e025a { f_0: t_87, f_1: t_4.f_1 };
t_89 = t_88;
t_91 = 0u64;
t_92 = (v_64.f_2.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_90: Tstrata_types_RecordId;
let mut r_117: Tstd_Tuple2_0c6e025a;
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = v_64.f_2[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut t_95: Tstrata_types_Result_ead41353;
let mut r_115: Tstd_Tuple2_0c6e025a;
t_95 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_89.f_1.clone(), a4.clone(), a0.clone(), t_90, a2.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_96: Arc<Vec<Tstrata_types_Record>>;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: u8;
let mut r_112: Tstd_Tuple2_0c6e025a;
v_96 = __f0;
t_97 = __nm_bofu(((({v_96}.len() as u64)) as u128));
t_98 = Big::S(0i64);
t_99 = __nm_beq(t_97, t_98);
if (t_99) != 0 {
r_112 = t_89;
} else {
let mut t_100: Tstrata_types_ErrorKind;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Big;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
let mut t_111: Tstrata_types_Result_9e232d0a;
t_100 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e();
t_101 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c();
t_102 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb();
t_103 = __nm_bofu(((a1) as u128));
t_104 = __nm_bdec(t_103);
t_105 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = __nm_cat(t_102, &*{t_106});
t_108 = __nm_cat(a2.clone(), &*{t_107});
t_109 = __nm_cat(t_101, &*{t_108});
t_110 = k_strata_kernel_intent_DomainError_new_996df661_u(t_100, t_109);
t_111 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_110)) };
r_112 = Tstd_Tuple2_0c6e025a { f_0: t_111, f_1: t_89.f_1 };
}
r_115 = r_112;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_113: Tstrata_types_DomainError;
let mut t_114: Tstrata_types_Result_9e232d0a;
v_113 = __f0;
t_114 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_113)) };
r_115 = Tstd_Tuple2_0c6e025a { f_0: t_114, f_1: t_89.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
r_117 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_117;
t_91 = (t_91).wrapping_add(1u64);
}
{ let __nm_s = t_89.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut t_119: Tstrata_types_Result_7c8f0d18;
t_119 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_64.f_1)) };
r_122 = Tstd_Tuple2_59943b88 { f_0: t_119, f_1: t_89.f_1 };
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
let mut v_120: Tstrata_types_DomainError;
let mut t_121: Tstrata_types_Result_7c8f0d18;
v_120 = __f0;
t_121 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_120)) };
r_122 = Tstd_Tuple2_59943b88 { f_0: t_121, f_1: t_89.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
return r_124;
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut r_66: Tstd_Set_284063f7;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_4: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_4 = __f1;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_66 = k_std_set_insert_9d1a40e7_u(t_6, a1, v_4);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_9: Tstrata_types_Expr;
v_9 = __f0;
tcp_a0 = v_9;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Expr>>;
v_10 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u_o0(a1, v_10);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_16: Arc<Vec<Tstrata_types_Expr>>;
v_16 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u_o1(a1, v_16);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_23: Tstrata_types_Expr;
let mut v_24: Tstrata_types_Expr;
let mut x_25: Tstd_Set_284063f7;
v_23 = __f1;
v_24 = __f2;
x_25 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_23, a1);
tcp_a0 = v_24;
tcp_a1 = x_25;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_26: Tstrata_types_Expr;
let mut v_27: Tstrata_types_Expr;
let mut x_28: Tstd_Set_284063f7;
v_26 = __f0;
v_27 = __f1;
x_28 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_26, a1);
tcp_a0 = v_27;
tcp_a1 = x_28;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_29: Tstrata_types_Expr;
v_29 = __f0;
tcp_a0 = v_29;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_30: Tstrata_types_Expr;
v_30 = __f0;
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_31: Tstrata_types_Expr;
v_31 = __f0;
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_32: Tstrata_types_Expr;
let mut v_33: Tstrata_types_Expr;
let mut x_34: Tstd_Set_284063f7;
v_32 = __f0;
v_33 = __f1;
x_34 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_32, a1);
tcp_a0 = v_33;
tcp_a1 = x_34;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_35: Tstrata_types_Expr;
let mut v_36: Tstrata_types_Expr;
let mut x_37: Tstd_Set_284063f7;
v_35 = __f0;
v_36 = __f1;
x_37 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_35, a1);
tcp_a0 = v_36;
tcp_a1 = x_37;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_38: Tstrata_types_Expr;
v_38 = __f0;
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_39: Tstrata_types_Expr;
v_39 = __f0;
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_40: Tstrata_types_Expr;
v_40 = __f0;
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_41: Tstrata_types_Expr;
let mut v_42: Tstrata_types_Expr;
let mut v_43: Tstrata_types_Expr;
let mut v_44: Tstrata_types_Expr;
let mut x_45: Tstd_Set_284063f7;
let mut x_46: Tstd_Set_284063f7;
let mut x_47: Tstd_Set_284063f7;
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
v_44 = __f3;
x_45 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_41, a1);
x_46 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_42, x_45);
x_47 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_43, x_46);
tcp_a0 = v_44;
tcp_a1 = x_47;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_48: Tstrata_types_Expr;
let mut v_49: Tstrata_types_Expr;
let mut v_50: Tstrata_types_Expr;
let mut x_51: Tstd_Set_284063f7;
let mut x_52: Tstd_Set_284063f7;
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
x_51 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_48, a1);
x_52 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_49, x_51);
tcp_a0 = v_50;
tcp_a1 = x_52;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_54: Tstrata_types_Expr;
let mut v_55: Tstrata_types_Expr;
let mut x_56: Tstd_Set_284063f7;
v_54 = __f1;
v_55 = __f2;
x_56 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_54, a1);
tcp_a0 = v_55;
tcp_a1 = x_56;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_57: Tstrata_types_Expr;
let mut v_58: Tstrata_types_Expr;
let mut x_59: Tstd_Set_284063f7;
v_57 = __f0;
v_58 = __f1;
x_59 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_57, a1);
tcp_a0 = v_58;
tcp_a1 = x_59;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_61: Tstrata_types_Expr;
v_61 = __f1;
tcp_a0 = v_61;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_62: Tstrata_types_Expr;
let mut v_63: Tstrata_types_Expr;
let mut x_64: Tstd_Set_284063f7;
v_62 = __f0;
v_63 = __f1;
x_64 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_62, a1);
tcp_a0 = v_63;
tcp_a1 = x_64;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_65: Tstrata_types_Expr;
v_65 = __f0;
tcp_a0 = v_65;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
r_66 = a1;
}
}
}
return r_66;
}
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u_o0(mut a1: Tstd_Set_284063f7, mut v_10: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Set_284063f7 {
let mut t_11: Tstd_Set_284063f7;
let mut t_13: u64;
let mut t_14: u64;
let mut r_66: Tstd_Set_284063f7;
t_11 = a1;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut t_12: Tstrata_types_Expr;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_12, t_11);
t_13 = (t_13).wrapping_add(1u64);
}
r_66 = t_11;
return r_66;
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u_o1(mut a1: Tstd_Set_284063f7, mut v_16: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Set_284063f7 {
let mut t_17: Tstd_Set_284063f7;
let mut t_19: u64;
let mut t_20: u64;
let mut r_66: Tstd_Set_284063f7;
t_17 = a1;
t_19 = 0u64;
t_20 = (v_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut t_18: Tstrata_types_Expr;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = v_16[__nm_ix(t_19)].clone();
t_17 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_18, t_17);
t_19 = (t_19).wrapping_add(1u64);
}
r_66 = t_17;
return r_66;
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Result_3de91a2c {
let mut r_3: u32;
let mut x_4: u32;
let mut x_5: u32;
let mut t_6: u8;
let mut r_22: Tstrata_types_Result_3de91a2c;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut r_1: u32;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(0u8);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_0: u32;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_1;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_2: u32;
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
x_5 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_6 = (((x_4) == (0u32)) as u8);
if (t_6) != 0 {
r_22 = k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28();
} else {
let mut t_7: u8;
let mut r_21: Tstrata_types_Result_3de91a2c;
t_7 = (((x_4) > (x_5)) as u8);
if (t_7) != 0 {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Big;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<Vec<Tstrata_types_Check>>;
let mut t_19: Tstd_Option_d7d56b19;
let mut t_20: Tstrata_types_DomainError;
t_8 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604();
t_9 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55();
t_10 = __nm_bofu(((x_4) as u128));
t_11 = __nm_bdec(t_10);
t_12 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda();
t_13 = __nm_bofu(((x_5) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = __nm_cat(t_11, &*{t_15});
t_17 = __nm_cat(t_9, &*{t_16});
t_18 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b();
t_19 = k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791();
t_20 = Tstrata_types_DomainError { f_0: t_8, f_1: t_17, f_2: t_18, f_3: t_19 };
r_21 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_20)) };
} else {
r_21 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_4)) };
}
r_22 = r_21;
}
return r_22;
}

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda__nm_init() -> Arc<String> {
return Arc::new(String::from(" is more than the maximum of "));
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda() -> Arc<String> { __nm_konst(3770209674759957596u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda", k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604() -> Tstrata_types_ErrorKind { __nm_konst(8853676687821361662u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604", k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(13385729165650650107u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b", k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55__nm_init() -> Arc<String> {
return Arc::new(String::from("a page size of "));
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55() -> Arc<String> { __nm_konst(1185510506968759130u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55", k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init() -> Tstrata_types_Result_3de91a2c {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstd_Option_d7d56b19;
let mut t_3: Tstrata_types_DomainError;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_3 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("a page size is at least 1")), f_2: t_1, f_3: t_2 };
return Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_3)) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28() -> Tstrata_types_Result_3de91a2c { __nm_konst(869814466953220077u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28", k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791() -> Tstd_Option_d7d56b19 { __nm_konst(6285891996735242427u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791", k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791__nm_init) }

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_84: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_84 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: u8;
let mut r_83: Arc<Vec<Tstrata_types_StateNeed>>;
v_0 = __f0;
t_1 = k_strata_types_TenantId_eq_dc38ce95_u(v_0.f_0.clone(), a2.f_0.clone());
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_3 = ((t_1) & (t_2));
if (t_3) != 0 {
let mut x_4: Tstrata_types_TenantSchema;
let mut r_82: Arc<Vec<Tstrata_types_StateNeed>>;
x_4 = v_0.f_5.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_5: Tstrata_types_QueryId;
let mut v_6: Tstd_Map_7ba94ddd;
let mut v_7: Tstd_Option_e029f5cd;
let mut v_8: Tstd_Option_05b8896e;
let mut x_9: Tstd_Map_83000ed9;
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_deb6976a;
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>>;
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
v_8 = __f3;
x_9 = x_4.f_8.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_44a7418e_u(t_10, x_9, v_5.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_36 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_12: Tstrata_types_QueryDef;
let mut t_13: Tstd_Set_a4e5261e;
let mut x_14: Tstrata_kernel_query_plan_Collector;
let mut x_15: Tstrata_kernel_query_plan_QueryPlan;
let mut t_16: Tstrata_kernel_rules_Lookup;
let mut t_17: Tstd_Option_ff2f1b3a;
let mut t_18: Tstd_Option_4d2b4fbd;
let mut t_19: Tstd_Tuple2_ffa61582;
let mut r_21: Tstrata_kernel_query_plan_Collector;
let mut x_22: Tstrata_kernel_query_plan_Collector;
let mut r_32: Tstd_Set_434a496e;
let mut x_33: Tstd_Set_434a496e;
let mut t_34: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_35: Tstd_Set_434a496e;
v_12 = __f0;
t_13 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
x_14 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_4.clone(), v_12.f_1.clone(), a2.f_1.clone(), t_13, v_12.f_2.clone());
x_15 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_4, v_12, a3);
t_16 = Tstrata_kernel_rules_Lookup { f_0: v_0, f_1: a0.f_2 };
t_17 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(x_14.clone())) };
t_18 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(x_15)) };
t_19 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(t_16, v_5, v_6, v_7, v_8, a2, t_17, t_18);
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_21 = x_14;
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
let mut v_20: Tstrata_kernel_query_plan_Collector;
v_20 = __f0;
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = t_19.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
r_32 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
let mut v_24: Tstrata_types_DomainError;
let mut r_31: Tstd_Set_434a496e;
v_24 = __f0;
{ let __nm_s = v_24.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_31 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_25: Tstrata_types_StateNeed;
let mut t_26: Tstrata_types_ErrorKind;
let mut t_27: u8;
let mut r_30: Tstd_Set_434a496e;
v_25 = __f0;
t_26 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84();
t_27 = k_strata_types_ErrorKind_eq_2f326402_u(v_24.f_0, t_26);
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_434a496e;
t_28 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_29 = k_std_set_empty_e303dcfe();
r_30 = k_std_set_insert_cc1161f9_u(t_28, t_29, v_25);
} else {
r_30 = k_std_set_empty_e303dcfe();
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
x_33 = r_32;
t_34 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_35 = k_std_set_union_14dbc0a2_u(t_34, x_33, x_22.f_1);
r_36 = k_std_set_elements_51b64cf8(t_35);
}
_ => {
__nm_trap();
}
}
}
r_82 = r_36;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_37: Tstrata_types_ObjectTypeId;
let mut v_38: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_45: Tstd_Set_434a496e;
let mut t_46: Tstd_Set_a4e5261e;
let mut t_47: Tstd_Option_28e54c83;
let mut t_48: Tstrata_kernel_query_plan_Collector;
let mut t_49: Tstd_Tuple2_cb0ad4a2;
let mut t_50: Tstd_Tuple2_cb0ad4a2;
let mut t_52: u64;
let mut t_53: u64;
let mut t_79: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_80: Tstd_Set_434a496e;
let mut t_81: Tstd_Set_434a496e;
v_37 = __f0;
v_38 = __f1;
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((v_38.len() as u64)) as u128));
t_41 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_42 = k_std_int_min_dc475d91_u(t_40, t_41);
t_43 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_39.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_39.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.read_missing_with_stats", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_44 = __nm_arr_slice("strata.kernel.query_plan.read_missing_with_stats", v_38, ((__nm_btos(t_39)) as u64), ((__nm_btos(t_42)) as u64));
t_45 = k_std_set_empty_e303dcfe();
t_46 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
t_47 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54();
t_48 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_4, v_37.clone(), a2.f_1.clone(), t_46, t_47);
t_49 = Tstd_Tuple2_cb0ad4a2 { f_0: t_45, f_1: t_48 };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_44.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.query_plan.read_missing_with_stats");
let mut t_51: Tstrata_types_RecordId;
let mut t_55: Tstrata_kernel_rules_Lookup;
let mut t_56: Tstrata_types_Result_0fb4ac60;
let mut r_78: Tstd_Tuple2_cb0ad4a2;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_44[__nm_ix(t_52)].clone();
t_55 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_56 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_55, v_37.clone(), t_51);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_57: Tstd_Option_f8e46209;
let mut r_73: Tstd_Tuple2_cb0ad4a2;
v_57 = __f0;
{ let __nm_s = v_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_73 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_50.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_58: Tstrata_types_Record;
let mut t_59: Tstrata_kernel_rules_Lookup;
let mut x_60: Tstrata_types_Result_c4a3b3f7;
let mut t_61: u8;
let mut r_68: u8;
let mut t_69: u8;
let mut r_72: Tstd_Tuple2_cb0ad4a2;
v_58 = __f0;
t_59 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
x_60 = k_strata_kernel_read_visible_in_a16c2a52_u(t_59, a2.f_1.clone(), v_58.clone(), a2.f_3.clone());
t_61 = k_strata_kernel_query_plan_lacks_3150abfd(x_60.clone());
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_62: u8;
let mut r_66: u8;
v_62 = __f0;
if (v_62) != 0 {
let mut t_63: Tstrata_kernel_rules_Lookup;
let mut t_64: Tstd_Set_a4e5261e;
let mut t_65: Tstrata_types_Result_41d419d2;
t_63 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_64 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
t_65 = k_strata_kernel_read_redact_690b229f_u(t_63, a2.f_1.clone(), t_64, a2.f_3.clone(), v_58.clone());
r_66 = k_strata_kernel_query_plan_lacks_62abb673(t_65);
} else {
r_66 = 0u8;
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_69 = ((t_61) | (r_68));
if (t_69) != 0 {
let mut t_70: Tstrata_kernel_rules_Lookup;
let mut t_71: Tstrata_kernel_query_plan_Collector;
t_70 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_71 = k_strata_kernel_query_plan_Collector_note_83fba374_u(t_50.f_1, t_70, v_58);
r_72 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_71 };
} else {
r_72 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_50.f_1 };
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_73;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_74: Tstrata_types_DomainError;
let mut r_77: Tstd_Set_434a496e;
v_74 = __f0;
{ let __nm_s = v_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_77 = t_50.f_0;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_75: Tstrata_types_StateNeed;
let mut t_76: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
v_75 = __f0;
t_76 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_77 = k_std_set_insert_cc1161f9_u(t_76, t_50.f_0, v_75);
}
_ => {
__nm_trap();
}
}
}
r_78 = Tstd_Tuple2_cb0ad4a2 { f_0: r_77, f_1: t_50.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_50 = r_78;
t_52 = (t_52).wrapping_add(1u64);
}
t_79 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_80 = t_50.f_1.f_1;
t_81 = k_std_set_union_14dbc0a2_u(t_79, t_50.f_0, t_80);
r_82 = k_std_set_elements_51b64cf8(t_81);
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
} else {
r_83 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
return r_84;
}

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54() -> Tstd_Option_28e54c83 { __nm_konst(2119705810515842483u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54__nm_init) }

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84() -> Tstrata_types_ErrorKind { __nm_konst(4104810220933569004u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84__nm_init) }

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(4890726856198488233u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init) }

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_deb6976a;
let mut r_5: Tstd_Option_4d2b4fbd;
let mut x_6: Tstd_Option_4d2b4fbd;
let mut t_7: Tstd_Option_ff2f1b3a;
let mut t_8: Tstd_Tuple2_ffa61582;
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_5 = k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_3: Tstrata_types_QueryDef;
let mut t_4: Tstrata_kernel_query_plan_QueryPlan;
v_3 = __f0;
t_4 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_0, v_3, a6);
r_5 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099();
t_8 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(a0, a1, a2, a3, a4, a5, t_7, x_6);
return t_8.f_0;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd) -> Tstd_Tuple2_ffa61582 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_deb6976a;
let mut r_150: Tstd_Tuple2_ffa61582;
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_DomainError;
let mut t_7: Tstrata_types_Result_65680078;
t_3 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317();
t_4 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e();
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_5);
t_7 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_6)) };
r_150 = Tstd_Tuple2_ffa61582 { f_0: t_7, f_1: a6 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_8: Tstrata_types_QueryDef;
v_8 = __f0;
r_150 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o0(a2, v_8, a3, a5, a0, a6, a7, x_0, a4, a1);
}
_ => {
__nm_trap();
}
}
}
return r_150;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o0(mut a2: Tstd_Map_7ba94ddd, mut v_8: Tstrata_types_QueryDef, mut a3: Tstd_Option_e029f5cd, mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Tstd_Option_ac72a09a;
let mut t_11: Tstd_Option_ac72a09a;
let mut t_13: u64;
let mut t_14: u64;
let mut x_22: Tstd_Option_ac72a09a;
let mut r_149: Tstd_Tuple2_ffa61582;
let mut r_150: Tstd_Tuple2_ffa61582;
t_9 = k_std_map_keys_28cb092c(a2.clone());
t_10 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.read_named_with");
let mut t_12: Arc<String>;
let mut r_21: Tstd_Option_ac72a09a;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: u8;
let mut t_18: u8;
let mut r_19: Tstd_Option_ac72a09a;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_d3ea80de_u(t_16, v_8.f_3.clone(), t_12.clone());
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_19 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e();
}
r_21 = r_19;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_21 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_21;
t_13 = (t_13).wrapping_add(1u64);
}
x_22 = t_11;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_149 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o1(v_8, a3, a5, a0, a2, a6, a7, x_0, a4, a1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_140: Arc<String>;
let mut t_141: Tstrata_types_ErrorKind;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstrata_types_DomainError;
let mut t_148: Tstrata_types_Result_65680078;
v_140 = __f0;
t_141 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e();
t_142 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950();
t_143 = __nm_cat(t_142, &*{a1.f_0});
t_144 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = __nm_cat(t_145, &*{v_140});
t_147 = k_strata_kernel_intent_DomainError_new_996df661_u(t_141, t_146);
t_148 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_147)) };
r_149 = Tstd_Tuple2_ffa61582 { f_0: t_148, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
return r_150;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o1(mut v_8: Tstrata_types_QueryDef, mut a3: Tstd_Option_e029f5cd, mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut x_23: Tstrata_types_Result_3de91a2c;
let mut r_139: Tstd_Tuple2_ffa61582;
let mut r_149: Tstd_Tuple2_ffa61582;
x_23 = k_strata_kernel_query_plan_page_size_57a74bdd_u(v_8.clone(), a3);
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_24: u32;
v_24 = __f0;
r_139 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o2(a5, a0, a2, a6, v_8, a7, x_0, a4, v_24, a1);
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_137: Tstrata_types_DomainError;
let mut t_138: Tstrata_types_Result_65680078;
v_137 = __f0;
t_138 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_137)) };
r_139 = Tstd_Tuple2_ffa61582 { f_0: t_138, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_139;
return r_149;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o2(mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_ff2f1b3a, mut v_8: Tstrata_types_QueryDef, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut v_24: u32, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut x_25: Tstrata_types_Principal;
let mut x_26: Tstd_Set_a4e5261e;
let mut x_27: Tstrata_kernel_query_plan_Reader;
let mut r_136: Tstd_Tuple2_ffa61582;
let mut r_139: Tstd_Tuple2_ffa61582;
x_25 = a5.f_1.clone();
x_26 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_25.clone());
x_27 = Tstrata_kernel_query_plan_Reader { f_0: a0.clone(), f_1: a5, f_2: x_26, f_3: a2.clone(), f_4: a6 };
{ let __nm_s = v_8.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
let mut r_29: Tstrata_kernel_query_plan_QueryPlan;
let mut x_30: Tstrata_kernel_query_plan_QueryPlan;
let mut r_112: Tstd_Tuple2_00b809ce;
let mut x_113: Tstd_Tuple2_00b809ce;
let mut r_123: Tstd_Tuple2_ffa61582;
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
r_29 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_0.clone(), v_8.clone());
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
let mut v_28: Tstrata_kernel_query_plan_QueryPlan;
v_28 = __f0;
r_29 = v_28;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
let mut r_42: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_31: Tstd_Option_9c2dd50d;
t_31 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364();
r_42 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_27, v_8, t_31, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_32: Tstrata_types_PageCursor;
let mut r_41: Tstd_Tuple2_00b809ce;
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut v_33: Tstrata_types_RecordId;
let mut t_34: Tstd_Option_9c2dd50d;
v_33 = __f0;
t_34 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_33)) };
r_41 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_27, v_8, t_34, v_24);
}
_ => {
let mut t_36: Tstrata_types_DomainError;
let mut t_37: Tstrata_types_Result_b82adcc2;
t_36 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_37 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_36)) };
r_41 = Tstd_Tuple2_00b809ce { f_0: t_37, f_1: x_27 };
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
r_112 = r_42;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_43: Tstrata_kernel_query_plan_IndexPlan;
let mut r_98: Tstd_Tuple2_00b809ce;
v_43 = __f0;
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_44: Tstd_Option_661ee55f;
let mut t_45: Tstrata_kernel_query_plan_Resolved;
let mut r_59: Tstd_Tuple2_00b809ce;
t_44 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_25)) };
t_45 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_43.clone(), a2, t_44);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_52: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_48: Big;
t_48 = Big::S(0i64);
r_52 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_48, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut t_50: Tstrata_types_DomainError;
let mut t_51: Tstrata_types_Result_b82adcc2;
t_50 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_51 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_50)) };
r_52 = Tstd_Tuple2_00b809ce { f_0: t_51, f_1: x_27 };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_52;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_53: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_54: Tstd_Option_9f82d4c6;
let mut r_58: Tstd_Tuple2_00b809ce;
v_53 = __f0;
t_54 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_43.f_2.clone(), a4);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
let mut t_55: Tstrata_types_DomainError;
let mut t_56: Tstrata_types_Result_b82adcc2;
t_55 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_56 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_55)) };
r_58 = Tstd_Tuple2_00b809ce { f_0: t_56, f_1: x_27 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_57: Tstrata_kernel_query_plan_Start;
v_57 = __f0;
r_58 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_27, v_8, a1, v_43, v_53, v_57, v_24);
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
let mut t_46: Tstrata_types_Result_b82adcc2;
t_46 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_59 = Tstd_Tuple2_00b809ce { f_0: t_46, f_1: x_27 };
}
}
}
r_98 = r_59;
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_60: Tstrata_types_PageCursor;
let mut r_97: Tstd_Tuple2_00b809ce;
v_60 = __f0.clone();
{ let __nm_s = v_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_78: u32;
let mut t_79: Big;
v_78 = __f0;
t_79 = __nm_bofu(((v_78) as u128));
r_97 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_79, v_24);
}
_ => {
let mut t_62: Tstd_Option_661ee55f;
let mut t_63: Tstrata_kernel_query_plan_Resolved;
let mut r_77: Tstd_Tuple2_00b809ce;
t_62 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_25)) };
t_63 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_43.clone(), a2, t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_70: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_66: Big;
t_66 = Big::S(0i64);
r_70 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_66, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut t_68: Tstrata_types_DomainError;
let mut t_69: Tstrata_types_Result_b82adcc2;
t_68 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_69 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_68)) };
r_70 = Tstd_Tuple2_00b809ce { f_0: t_69, f_1: x_27 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_70;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_71: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_72: Tstd_Option_9f82d4c6;
let mut r_76: Tstd_Tuple2_00b809ce;
v_71 = __f0;
t_72 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_43.f_2.clone(), a4);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
let mut t_73: Tstrata_types_DomainError;
let mut t_74: Tstrata_types_Result_b82adcc2;
t_73 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_74 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_73)) };
r_76 = Tstd_Tuple2_00b809ce { f_0: t_74, f_1: x_27 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_75: Tstrata_kernel_query_plan_Start;
v_75 = __f0;
r_76 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_27, v_8, a1, v_43, v_71, v_75, v_24);
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_64: Tstrata_types_Result_b82adcc2;
t_64 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_77 = Tstd_Tuple2_00b809ce { f_0: t_64, f_1: x_27 };
}
}
}
r_97 = r_77;
}
}
}
r_98 = r_97;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_98;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut r_111: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_100: Big;
t_100 = Big::S(0i64);
r_111 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_100, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_101: Tstrata_types_PageCursor;
let mut r_110: Tstd_Tuple2_00b809ce;
v_101 = __f0;
{ let __nm_s = v_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_105: u32;
let mut t_106: Big;
v_105 = __f0;
t_106 = __nm_bofu(((v_105) as u128));
r_110 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_106, v_24);
}
_ => {
let mut t_103: Tstrata_types_DomainError;
let mut t_104: Tstrata_types_Result_b82adcc2;
t_103 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_104 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_103)) };
r_110 = Tstd_Tuple2_00b809ce { f_0: t_104, f_1: x_27 };
}
}
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
{ let __nm_s = x_113.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b82adcc2::C0(__f0) => {
let mut v_114: Tstd_Tuple2_40a9dfb6;
let mut t_115: Tstrata_types_StateRevision;
let mut t_116: Tstd_Option_bef930c9;
let mut t_117: Tstrata_types_ReadResult;
let mut t_118: Tstrata_types_Result_65680078;
let mut t_119: Tstd_Option_ff2f1b3a;
v_114 = __f0;
t_115 = a0.f_0.f_2;
t_116 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf();
t_117 = Tstrata_types_ReadResult { f_0: v_114.f_0, f_1: t_115, f_2: x_0.f_0, f_3: v_114.f_1, f_4: t_116 };
t_118 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_117)) };
t_119 = x_113.f_1.f_4;
r_123 = Tstd_Tuple2_ffa61582 { f_0: t_118, f_1: t_119 };
}
__nm_Tstrata_types_Result_b82adcc2::C1(__f0) => {
let mut v_120: Tstrata_types_DomainError;
let mut t_121: Tstrata_types_Result_65680078;
let mut t_122: Tstd_Option_ff2f1b3a;
v_120 = __f0;
t_121 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_120)) };
t_122 = x_113.f_1.f_4;
r_123 = Tstd_Tuple2_ffa61582 { f_0: t_121, f_1: t_122 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_123;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_124: Tstrata_types_TreeDef;
let mut x_125: Tstd_Tuple2_17d1bb08;
let mut r_135: Tstd_Tuple2_ffa61582;
v_124 = __f0.clone();
x_125 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(x_27, v_8, v_124, a4, v_24);
{ let __nm_s = x_125.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a9ac21::C0(__f0) => {
let mut v_126: Tstd_Tuple3_e033cffc;
let mut t_127: Tstrata_types_StateRevision;
let mut t_128: Tstd_Option_bef930c9;
let mut t_129: Tstrata_types_ReadResult;
let mut t_130: Tstrata_types_Result_65680078;
let mut t_131: Tstd_Option_ff2f1b3a;
v_126 = __f0;
t_127 = a0.f_0.f_2;
t_128 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C1(v_126.f_1)) };
t_129 = Tstrata_types_ReadResult { f_0: v_126.f_0, f_1: t_127, f_2: x_0.f_0, f_3: v_126.f_2, f_4: t_128 };
t_130 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_129)) };
t_131 = x_125.f_1.f_4;
r_135 = Tstd_Tuple2_ffa61582 { f_0: t_130, f_1: t_131 };
}
__nm_Tstrata_types_Result_05a9ac21::C1(__f0) => {
let mut v_132: Tstrata_types_DomainError;
let mut t_133: Tstrata_types_Result_65680078;
let mut t_134: Tstd_Option_ff2f1b3a;
v_132 = __f0;
t_133 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_132)) };
t_134 = x_125.f_1.f_4;
r_135 = Tstd_Tuple2_ffa61582 { f_0: t_133, f_1: t_134 };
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
r_139 = r_136;
return r_139;
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_90: Tstrata_types_Result_65680078;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_DomainError;
t_2 = k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04();
t_3 = k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4();
t_4 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, t_3);
r_90 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_4)) };
} else {
let mut r_89: Tstrata_types_Result_65680078;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_5 = k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb();
t_6 = k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_89 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_8: Tstrata_types_TenantState;
let mut t_9: u8;
let mut r_88: Tstrata_types_Result_65680078;
v_8 = __f0;
t_9 = k_strata_types_TenantId_eq_dc38ce95_u(v_8.f_0.clone(), a2.f_0.clone());
if (t_9) != 0 {
let mut x_10: Tstrata_kernel_rules_Lookup;
let mut r_84: Tstrata_types_Result_65680078;
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8.clone(), f_1: a0.f_2 };
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_11: Tstrata_types_QueryId;
let mut v_12: Tstd_Map_7ba94ddd;
let mut v_13: Tstd_Option_e029f5cd;
let mut v_14: Tstd_Option_05b8896e;
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
r_84 = k_strata_kernel_query_plan_read_named_7b252a27_u(x_10, v_11, v_12, v_13, v_14, a2, a3);
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_15: Tstrata_types_ObjectTypeId;
let mut v_16: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_83: Tstrata_types_Result_65680078;
v_15 = __f0;
v_16 = __f1;
t_17 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_18 = __nm_bofu((((v_16.len() as u64)) as u128));
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
t_20 = k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1();
t_21 = __nm_bofu(((({v_16}.len() as u64)) as u128));
t_22 = __nm_bdec(t_21);
t_23 = k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_27);
r_83 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_28)) };
} else {
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_30: Tstd_Map_8000f1a8;
let mut t_31: u8;
let mut r_82: Tstrata_types_Result_65680078;
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_30 = v_8.f_5.f_1.clone();
t_31 = k_std_map_has_603daa88_u(t_29, t_30, v_15.clone());
if (t_31) != 0 {
let mut t_32: Tstrata_types_Result_ead41353;
let mut t_33: Tstrata_types_Result_ead41353;
let mut t_35: u64;
let mut t_36: u64;
let mut r_77: Tstrata_types_Result_65680078;
t_32 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_33 = t_32;
t_35 = 0u64;
t_36 = (v_16.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.read.read_with_stats");
let mut t_34: Tstrata_types_RecordId;
let mut r_52: Tstrata_types_Result_ead41353;
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = v_16[__nm_ix(t_35)].clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_38: Arc<Vec<Tstrata_types_Record>>;
let mut t_39: Tstrata_types_Result_0fb4ac60;
let mut r_50: Tstrata_types_Result_ead41353;
v_38 = __f0;
t_39 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_10.clone(), v_15.clone(), t_34);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_40: Tstd_Option_f8e46209;
let mut r_48: Tstrata_types_Result_ead41353;
v_40 = __f0;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_48 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_38)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_41: Tstrata_types_Record;
let mut t_42: Tstrata_types_Result_c4a3b3f7;
let mut r_47: Tstrata_types_Result_ead41353;
v_41 = __f0;
t_42 = k_strata_kernel_read_visible_in_a16c2a52_u(x_10.clone(), a2.f_1.clone(), v_41.clone(), a2.f_3.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_43: u8;
let mut r_45: Tstrata_types_Result_ead41353;
v_43 = __f0;
if (v_43) != 0 {
let mut t_44: Arc<Vec<Tstrata_types_Record>>;
t_44 = { let mut __t = v_38; let __v = v_41; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_45 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_44)) };
} else {
r_45 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_38)) };
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_46: Tstrata_types_DomainError;
v_46 = __f0;
r_47 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_49: Tstrata_types_DomainError;
v_49 = __f0;
r_50 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_51: Tstrata_types_DomainError;
v_51 = __f0;
r_52 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
t_33 = r_52;
t_35 = (t_35).wrapping_add(1u64);
}
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_53: Arc<Vec<Tstrata_types_Record>>;
let mut t_54: Tstrata_types_Result_ead41353;
let mut t_55: Tstrata_types_Result_ead41353;
let mut t_57: u64;
let mut t_58: u64;
let mut r_75: Tstrata_types_Result_65680078;
v_53 = __f0;
t_54 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_55 = t_54;
t_57 = 0u64;
t_58 = (v_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.read.read_with_stats");
let mut t_56: Tstrata_types_Record;
let mut r_68: Tstrata_types_Result_ead41353;
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = v_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_60: Arc<Vec<Tstrata_types_Record>>;
let mut t_61: Tstd_Set_a4e5261e;
let mut t_62: Tstrata_types_Result_41d419d2;
let mut r_66: Tstrata_types_Result_ead41353;
v_60 = __f0;
t_61 = k_strata_kernel_rules_roles_of_b70b3808_u(v_8.clone(), a2.f_1.clone());
t_62 = k_strata_kernel_read_redact_690b229f_u(x_10.clone(), a2.f_1.clone(), t_61, a2.f_3.clone(), t_56);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_63: Tstrata_types_Record;
let mut t_64: Arc<Vec<Tstrata_types_Record>>;
v_63 = __f0;
t_64 = { let mut __t = v_60; let __v = v_63; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_64)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_65: Tstrata_types_DomainError;
v_65 = __f0;
r_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_67: Tstrata_types_DomainError;
v_67 = __f0;
r_68 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
t_55 = r_68;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_69: Arc<Vec<Tstrata_types_Record>>;
let mut t_70: Tstrata_types_SchemaVersion;
let mut t_71: Tstd_Option_05b8896e;
let mut t_72: Tstd_Option_bef930c9;
let mut t_73: Tstrata_types_ReadResult;
v_69 = __f0;
t_70 = v_8.f_5.f_0;
t_71 = k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99();
t_72 = k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7();
t_73 = Tstrata_types_ReadResult { f_0: v_69, f_1: v_8.f_2, f_2: t_70, f_3: t_71, f_4: t_72 };
r_75 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_73)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_74: Tstrata_types_DomainError;
v_74 = __f0;
r_75 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_74)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_75;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_76: Tstrata_types_DomainError;
v_76 = __f0;
r_77 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_77;
} else {
let mut t_78: Tstrata_types_ErrorKind;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Tstrata_types_DomainError;
t_78 = k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812();
t_79 = k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9();
t_80 = __nm_cat(t_79, &*{v_15.f_0});
t_81 = k_strata_kernel_intent_DomainError_new_996df661_u(t_78, t_80);
r_82 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_81)) };
}
r_83 = r_82;
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_84;
} else {
let mut t_85: Tstrata_types_ErrorKind;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_DomainError;
t_85 = k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb();
t_86 = k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b();
t_87 = k_strata_kernel_intent_DomainError_new_996df661_u(t_85, t_86);
r_88 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_87)) };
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
return r_90;
}

