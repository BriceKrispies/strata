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
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63(mut a0: u8) -> Tstd_Map_32c06dab {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b();
return k_std_map_of_entries_6cbb4cd3_u(t_0, t_1);
}

fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_1: Tstrata_types_FieldId;
let mut t_2: Tstrata_types_FieldId;
let mut t_3: Tstrata_types_FieldType;
let mut t_4: Tstd_Option_28e54c83;
let mut t_5: Tstd_Option_28e54c83;
let mut t_6: Tstd_Option_d492c3dc;
let mut t_7: Tstd_Option_256324a5;
let mut t_8: Tstd_Option_28e54c83;
let mut t_9: Tstrata_types_FieldDef;
let mut t_10: Tstd_Tuple2_0a298ea2;
let mut t_11: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_12: Tstrata_types_FieldId;
let mut t_13: Tstrata_types_FieldId;
let mut t_14: Tstrata_types_FieldType;
let mut t_15: Tstd_Option_28e54c83;
let mut t_16: Tstd_Option_28e54c83;
let mut t_17: Tstd_Option_d492c3dc;
let mut t_18: Tstd_Option_256324a5;
let mut t_19: Tstd_Option_28e54c83;
let mut t_20: Tstrata_types_FieldDef;
let mut t_21: Tstd_Tuple2_0a298ea2;
let mut t_22: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_23: Tstrata_types_FieldId;
let mut t_24: Tstrata_types_FieldId;
let mut t_25: Tstrata_types_FieldType;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Tstd_Option_28e54c83;
let mut t_28: Tstd_Option_d492c3dc;
let mut t_29: Tstd_Option_256324a5;
let mut t_30: Tstd_Option_28e54c83;
let mut t_31: Tstrata_types_FieldDef;
let mut t_32: Tstd_Tuple2_0a298ea2;
let mut t_33: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_34: Tstrata_types_FieldId;
let mut t_35: Tstrata_types_FieldId;
let mut t_36: Tstrata_types_FieldType;
let mut t_37: Tstd_Option_28e54c83;
let mut t_38: Tstd_Option_28e54c83;
let mut t_39: Tstd_Option_d492c3dc;
let mut t_40: Tstd_Option_256324a5;
let mut t_41: Tstd_Option_28e54c83;
let mut t_42: Tstrata_types_FieldDef;
let mut t_43: Tstd_Tuple2_0a298ea2;
let mut t_44: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_45: Tstrata_types_FieldId;
let mut t_46: Tstrata_types_FieldId;
let mut t_47: Tstrata_types_FieldType;
let mut t_48: Tstd_Option_28e54c83;
let mut t_49: Tstd_Option_28e54c83;
let mut t_50: Tstd_Option_d492c3dc;
let mut t_51: Tstd_Option_256324a5;
let mut t_52: Tstd_Option_28e54c83;
let mut t_53: Tstrata_types_FieldDef;
let mut t_54: Tstd_Tuple2_0a298ea2;
let mut t_55: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_56: Tstrata_types_FieldId;
let mut t_57: Tstrata_types_FieldId;
let mut t_58: Tstrata_types_FieldType;
let mut t_59: Tstd_Option_28e54c83;
let mut t_60: Tstd_Option_28e54c83;
let mut t_61: Tstd_Option_d492c3dc;
let mut t_62: Tstd_Option_256324a5;
let mut t_63: Tstd_Option_28e54c83;
let mut t_64: Tstrata_types_FieldDef;
let mut t_65: Tstd_Tuple2_0a298ea2;
let mut t_66: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_67: Tstrata_types_FieldId;
let mut t_68: Tstrata_types_FieldId;
let mut t_69: Tstrata_types_FieldType;
let mut t_70: Tstd_Option_28e54c83;
let mut t_71: Tstd_Option_28e54c83;
let mut t_72: Tstd_Option_d492c3dc;
let mut t_73: Tstd_Option_256324a5;
let mut t_74: Tstd_Option_28e54c83;
let mut t_75: Tstrata_types_FieldDef;
let mut t_76: Tstd_Tuple2_0a298ea2;
let mut t_77: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_78: Tstrata_types_FieldId;
let mut t_79: Tstrata_types_FieldId;
let mut t_80: Tstrata_types_FieldType;
let mut t_81: Tstd_Option_28e54c83;
let mut t_82: Tstd_Option_28e54c83;
let mut t_83: Tstd_Option_d492c3dc;
let mut t_84: Tstd_Option_256324a5;
let mut t_85: Tstd_Option_28e54c83;
let mut t_86: Tstrata_types_FieldDef;
let mut t_87: Tstd_Tuple2_0a298ea2;
t_0 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
t_1 = Tstrata_types_FieldId { f_0: __nm_t1040e350f8141b2e() };
t_2 = Tstrata_types_FieldId { f_0: __nm_t1040e350f8141b2e() };
t_3 = __nm_c96f629b3518b08f7();
t_4 = __nm_c1cb97e7aea4839a7();
t_5 = __nm_c1cb97e7aea4839a7();
t_6 = __nm_cc5c4fd67eee07975();
t_7 = __nm_c0c70941ebc9111a9();
t_8 = __nm_c1cb97e7aea4839a7();
t_9 = Tstrata_types_FieldDef { f_0: t_2, f_1: __nm_t1040e350f8141b2e(), f_2: t_3, f_3: 0u8, f_4: 0u8, f_5: t_4, f_6: t_5, f_7: t_6, f_8: t_7, f_9: t_8 };
t_10 = Tstd_Tuple2_0a298ea2 { f_0: t_1, f_1: t_9 };
t_11 = { let mut __t = t_0; let __v = t_10; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_12 = Tstrata_types_FieldId { f_0: __nm_t214fb570cff5d0e6() };
t_13 = Tstrata_types_FieldId { f_0: __nm_t214fb570cff5d0e6() };
t_14 = __nm_c96f629b3518b08f7();
t_15 = __nm_c1cb97e7aea4839a7();
t_16 = __nm_c1cb97e7aea4839a7();
t_17 = __nm_cc5c4fd67eee07975();
t_18 = __nm_c0c70941ebc9111a9();
t_19 = __nm_c1cb97e7aea4839a7();
t_20 = Tstrata_types_FieldDef { f_0: t_13, f_1: __nm_t214fb570cff5d0e6(), f_2: t_14, f_3: 0u8, f_4: 0u8, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19 };
t_21 = Tstd_Tuple2_0a298ea2 { f_0: t_12, f_1: t_20 };
t_22 = { let mut __t = t_11; let __v = t_21; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_23 = Tstrata_types_FieldId { f_0: __nm_tdf174922d38a9e92() };
t_24 = Tstrata_types_FieldId { f_0: __nm_tdf174922d38a9e92() };
t_25 = __nm_c96f629b3518b08f7();
t_26 = __nm_c1cb97e7aea4839a7();
t_27 = __nm_c1cb97e7aea4839a7();
t_28 = __nm_cc5c4fd67eee07975();
t_29 = __nm_c0c70941ebc9111a9();
t_30 = __nm_c1cb97e7aea4839a7();
t_31 = Tstrata_types_FieldDef { f_0: t_24, f_1: __nm_tdf174922d38a9e92(), f_2: t_25, f_3: 0u8, f_4: 0u8, f_5: t_26, f_6: t_27, f_7: t_28, f_8: t_29, f_9: t_30 };
t_32 = Tstd_Tuple2_0a298ea2 { f_0: t_23, f_1: t_31 };
t_33 = { let mut __t = t_22; let __v = t_32; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_34 = Tstrata_types_FieldId { f_0: __nm_t75419ae57e4af79c() };
t_35 = Tstrata_types_FieldId { f_0: __nm_t75419ae57e4af79c() };
t_36 = __nm_c96f629b3518b08f7();
t_37 = __nm_c1cb97e7aea4839a7();
t_38 = __nm_c1cb97e7aea4839a7();
t_39 = __nm_cc5c4fd67eee07975();
t_40 = __nm_c0c70941ebc9111a9();
t_41 = __nm_c1cb97e7aea4839a7();
t_42 = Tstrata_types_FieldDef { f_0: t_35, f_1: __nm_t75419ae57e4af79c(), f_2: t_36, f_3: 0u8, f_4: 0u8, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41 };
t_43 = Tstd_Tuple2_0a298ea2 { f_0: t_34, f_1: t_42 };
t_44 = { let mut __t = t_33; let __v = t_43; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_45 = Tstrata_types_FieldId { f_0: __nm_tbc88312ff8400cb2() };
t_46 = Tstrata_types_FieldId { f_0: __nm_tbc88312ff8400cb2() };
t_47 = __nm_c17caf4bfbb899dae();
t_48 = __nm_c1cb97e7aea4839a7();
t_49 = __nm_c1cb97e7aea4839a7();
t_50 = __nm_cc5c4fd67eee07975();
t_51 = __nm_c0c70941ebc9111a9();
t_52 = __nm_c1cb97e7aea4839a7();
t_53 = Tstrata_types_FieldDef { f_0: t_46, f_1: __nm_tbc88312ff8400cb2(), f_2: t_47, f_3: 0u8, f_4: 0u8, f_5: t_48, f_6: t_49, f_7: t_50, f_8: t_51, f_9: t_52 };
t_54 = Tstd_Tuple2_0a298ea2 { f_0: t_45, f_1: t_53 };
t_55 = { let mut __t = t_44; let __v = t_54; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_56 = Tstrata_types_FieldId { f_0: __nm_t646173217113f18f() };
t_57 = Tstrata_types_FieldId { f_0: __nm_t646173217113f18f() };
t_58 = __nm_c96f629b3518b08f7();
t_59 = __nm_c1cb97e7aea4839a7();
t_60 = __nm_c1cb97e7aea4839a7();
t_61 = __nm_cc5c4fd67eee07975();
t_62 = __nm_c0c70941ebc9111a9();
t_63 = __nm_c1cb97e7aea4839a7();
t_64 = Tstrata_types_FieldDef { f_0: t_57, f_1: __nm_t646173217113f18f(), f_2: t_58, f_3: 0u8, f_4: 0u8, f_5: t_59, f_6: t_60, f_7: t_61, f_8: t_62, f_9: t_63 };
t_65 = Tstd_Tuple2_0a298ea2 { f_0: t_56, f_1: t_64 };
t_66 = { let mut __t = t_55; let __v = t_65; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_67 = Tstrata_types_FieldId { f_0: __nm_t48fc2138cd99ac03() };
t_68 = Tstrata_types_FieldId { f_0: __nm_t48fc2138cd99ac03() };
t_69 = __nm_c96f629b3518b08f7();
t_70 = __nm_c1cb97e7aea4839a7();
t_71 = __nm_c1cb97e7aea4839a7();
t_72 = __nm_cc5c4fd67eee07975();
t_73 = __nm_c0c70941ebc9111a9();
t_74 = __nm_c1cb97e7aea4839a7();
t_75 = Tstrata_types_FieldDef { f_0: t_68, f_1: __nm_t48fc2138cd99ac03(), f_2: t_69, f_3: 0u8, f_4: 0u8, f_5: t_70, f_6: t_71, f_7: t_72, f_8: t_73, f_9: t_74 };
t_76 = Tstd_Tuple2_0a298ea2 { f_0: t_67, f_1: t_75 };
t_77 = { let mut __t = t_66; let __v = t_76; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_78 = Tstrata_types_FieldId { f_0: __nm_tc817a3adc1156a35() };
t_79 = Tstrata_types_FieldId { f_0: __nm_tc817a3adc1156a35() };
t_80 = __nm_c38957d94985f9098();
t_81 = __nm_c1cb97e7aea4839a7();
t_82 = __nm_c1cb97e7aea4839a7();
t_83 = __nm_cc5c4fd67eee07975();
t_84 = __nm_c0c70941ebc9111a9();
t_85 = __nm_c1cb97e7aea4839a7();
t_86 = Tstrata_types_FieldDef { f_0: t_79, f_1: __nm_tc817a3adc1156a35(), f_2: t_80, f_3: 0u8, f_4: 0u8, f_5: t_81, f_6: t_82, f_7: t_83, f_8: t_84, f_9: t_85 };
t_87 = Tstd_Tuple2_0a298ea2 { f_0: t_78, f_1: t_86 };
return { let mut __t = t_77; let __v = t_87; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b, k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init)) }

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyDef, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_24: Arc<Vec<Arc<String>>>;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut v_1: Tstd_Option_1e37c2cf;
let mut t_2: Arc<Vec<Tstrata_types_Action>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_15: Arc<Vec<Arc<String>>>;
let mut r_23: Arc<Vec<Arc<String>>>;
v_1 = __f0;
t_2 = k_std_set_elements_39aac489(a1.f_3);
t_3 = a3;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger_policy.policy_problems");
let mut t_4: Tstrata_types_Action;
let mut t_8: Tstrata_types_Action;
let mut t_9: u8;
let mut r_14: Arc<Vec<Arc<String>>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_cd8553772cad69445();
t_9 = k_strata_types_Action_eq_8bce0108_u(t_4.clone(), t_8);
if (t_9) != 0 {
r_14 = t_3;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_10 = k_strata_kernel_debug_types_Action_c1269c7d(t_4);
t_11 = __nm_cat(t_10, &*{" does not fit the ledger, which policies only let be read"});
t_12 = __nm_cat(__nm_tf81c45ef686991da(), &*{t_11});
t_13 = __nm_cat(a2.clone(), &*{t_12});
r_14 = { let mut __t = t_3; let __v = t_13; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
x_15 = t_3;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_23 = x_15;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
let mut v_16: Tstrata_types_LedgerUnit;
let mut r_19: u8;
let mut r_22: Arc<Vec<Arc<String>>>;
v_16 = __f0;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_17: Tstrata_types_LedgerDeclarations;
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_19 = k_std_map_has_cccebae6_u(t_18, v_17.f_0, v_16.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_19) != 0 {
r_22 = x_15;
} else {
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_20 = __nm_cat(__nm_t053fc6f1457284a4(), &*{v_16.f_0});
t_21 = __nm_cat(a2, &*{t_20});
r_22 = { let mut __t = x_15; let __v = t_21; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
r_24 = a3;
}
}
}
return r_24;
}

struct __nm_Ks {
__nm_c0c70941ebc9111a9: std::cell::RefCell<Option<Tstd_Option_256324a5>>,
__nm_c17caf4bfbb899dae: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c38957d94985f9098: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c96f629b3518b08f7: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_cc5c4fd67eee07975: std::cell::RefCell<Option<Tstd_Option_d492c3dc>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_t053fc6f1457284a4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t214fb570cff5d0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48fc2138cd99ac03: std::cell::RefCell<Option<Arc<String>>>,
__nm_t646173217113f18f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75419ae57e4af79c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc88312ff8400cb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc817a3adc1156a35: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf174922d38a9e92: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf81c45ef686991da: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_0a298ea2>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0c70941ebc9111a9: std::cell::RefCell::new(None), __nm_c17caf4bfbb899dae: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c38957d94985f9098: std::cell::RefCell::new(None), __nm_c96f629b3518b08f7: std::cell::RefCell::new(None), __nm_cc5c4fd67eee07975: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_t053fc6f1457284a4: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t214fb570cff5d0e6: std::cell::RefCell::new(None), __nm_t48fc2138cd99ac03: std::cell::RefCell::new(None), __nm_t646173217113f18f: std::cell::RefCell::new(None), __nm_t75419ae57e4af79c: std::cell::RefCell::new(None), __nm_tbc88312ff8400cb2: std::cell::RefCell::new(None), __nm_tc817a3adc1156a35: std::cell::RefCell::new(None), __nm_tdf174922d38a9e92: std::cell::RefCell::new(None), __nm_tf81c45ef686991da: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0c70941ebc9111a9() -> Tstd_Option_256324a5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0c70941ebc9111a9, || Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) })) }
#[inline]
fn __nm_c17caf4bfbb899dae() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c17caf4bfbb899dae, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c38957d94985f9098() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c38957d94985f9098, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) })) }
#[inline]
fn __nm_c96f629b3518b08f7() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c96f629b3518b08f7, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) })) }
#[inline]
fn __nm_cc5c4fd67eee07975() -> Tstd_Option_d492c3dc { __NM_KS.with(|k| __nm_kget(&k.__nm_cc5c4fd67eee07975, || Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_t053fc6f1457284a4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t053fc6f1457284a4, || Arc::new(String::from(": unknown ledger unit ")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t214fb570cff5d0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t214fb570cff5d0e6, || Arc::new(String::from("pool")))) }
#[inline]
fn __nm_t48fc2138cd99ac03() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48fc2138cd99ac03, || Arc::new(String::from("caused_by")))) }
#[inline]
fn __nm_t646173217113f18f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t646173217113f18f, || Arc::new(String::from("reason")))) }
#[inline]
fn __nm_t75419ae57e4af79c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75419ae57e4af79c, || Arc::new(String::from("scope")))) }
#[inline]
fn __nm_tbc88312ff8400cb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc88312ff8400cb2, || Arc::new(String::from("amount")))) }
#[inline]
fn __nm_tc817a3adc1156a35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc817a3adc1156a35, || Arc::new(String::from("at")))) }
#[inline]
fn __nm_tdf174922d38a9e92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf174922d38a9e92, || Arc::new(String::from("unit")))) }
#[inline]
fn __nm_tf81c45ef686991da() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf81c45ef686991da, || Arc::new(String::from(": action ")))) }

