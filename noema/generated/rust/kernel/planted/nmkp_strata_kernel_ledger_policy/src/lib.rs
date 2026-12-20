#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63(mut a0: u8) -> Tstd_Map_32c06dab {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b();
return k_std_map_of_entries_6cbb4cd3_u(t_0, t_1);
}

fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_5: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_6: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_7: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_15: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_17: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_18: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_29: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_33: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_38: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_39: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_40: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_41: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_43: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_44: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_48: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_49: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_50: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_51: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_55: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_58: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_59: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_61: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_62: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_64: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_65: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_66: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_70: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_72: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_73: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_74: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_75: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_76: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_81: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_82: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_83: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_84: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_85: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_86: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_87: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
t_1 = Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
t_2 = Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
t_3 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_4 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_5 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_6 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_7 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_8 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_9 = Tstrata_types_FieldDef { f_0: t_2, f_1: Arc::new(String::from("owner")), f_2: t_3, f_3: 0u8, f_4: 0u8, f_5: t_4, f_6: t_5, f_7: t_6, f_8: t_7, f_9: t_8 };
t_10 = Tstd_Tuple2_0a298ea2 { f_0: t_1, f_1: t_9 };
t_11 = { let mut __t = t_0; let __v = t_10; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_12 = Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
t_13 = Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
t_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_15 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_16 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_17 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_18 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_19 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_20 = Tstrata_types_FieldDef { f_0: t_13, f_1: Arc::new(String::from("pool")), f_2: t_14, f_3: 0u8, f_4: 0u8, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19 };
t_21 = Tstd_Tuple2_0a298ea2 { f_0: t_12, f_1: t_20 };
t_22 = { let mut __t = t_11; let __v = t_21; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_23 = Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
t_24 = Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
t_25 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_26 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_27 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_28 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_29 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_30 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_31 = Tstrata_types_FieldDef { f_0: t_24, f_1: Arc::new(String::from("unit")), f_2: t_25, f_3: 0u8, f_4: 0u8, f_5: t_26, f_6: t_27, f_7: t_28, f_8: t_29, f_9: t_30 };
t_32 = Tstd_Tuple2_0a298ea2 { f_0: t_23, f_1: t_31 };
t_33 = { let mut __t = t_22; let __v = t_32; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_34 = Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
t_35 = Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
t_36 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_37 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_38 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_39 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_40 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_41 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_42 = Tstrata_types_FieldDef { f_0: t_35, f_1: Arc::new(String::from("scope")), f_2: t_36, f_3: 0u8, f_4: 0u8, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41 };
t_43 = Tstd_Tuple2_0a298ea2 { f_0: t_34, f_1: t_42 };
t_44 = { let mut __t = t_33; let __v = t_43; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_45 = Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
t_46 = Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
t_47 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
t_48 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_49 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_50 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_51 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_52 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_53 = Tstrata_types_FieldDef { f_0: t_46, f_1: Arc::new(String::from("amount")), f_2: t_47, f_3: 0u8, f_4: 0u8, f_5: t_48, f_6: t_49, f_7: t_50, f_8: t_51, f_9: t_52 };
t_54 = Tstd_Tuple2_0a298ea2 { f_0: t_45, f_1: t_53 };
t_55 = { let mut __t = t_44; let __v = t_54; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_56 = Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
t_57 = Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
t_58 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_59 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_60 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_61 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_62 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_63 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_64 = Tstrata_types_FieldDef { f_0: t_57, f_1: Arc::new(String::from("reason")), f_2: t_58, f_3: 0u8, f_4: 0u8, f_5: t_59, f_6: t_60, f_7: t_61, f_8: t_62, f_9: t_63 };
t_65 = Tstd_Tuple2_0a298ea2 { f_0: t_56, f_1: t_64 };
t_66 = { let mut __t = t_55; let __v = t_65; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_67 = Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
t_68 = Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
t_69 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_70 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_71 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_72 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_73 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_74 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_75 = Tstrata_types_FieldDef { f_0: t_68, f_1: Arc::new(String::from("caused_by")), f_2: t_69, f_3: 0u8, f_4: 0u8, f_5: t_70, f_6: t_71, f_7: t_72, f_8: t_73, f_9: t_74 };
t_76 = Tstd_Tuple2_0a298ea2 { f_0: t_67, f_1: t_75 };
t_77 = { let mut __t = t_66; let __v = t_76; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_78 = Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
t_79 = Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
t_80 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
t_81 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_82 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_83 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_84 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_85 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_86 = Tstrata_types_FieldDef { f_0: t_79, f_1: Arc::new(String::from("at")), f_2: t_80, f_3: 0u8, f_4: 0u8, f_5: t_81, f_6: t_82, f_7: t_83, f_8: t_84, f_9: t_85 };
t_87 = Tstd_Tuple2_0a298ea2 { f_0: t_78, f_1: t_86 };
return { let mut __t = t_77; let __v = t_87; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> { __nm_konst(17547828993538889204u64, "k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b", k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init) }

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyDef, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_19: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut r_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0;
r_27 = a3;
}
__nm_Tstrata_types_Resource::C1 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C2 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C3 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_1 = __f0;
t_2 = k_std_set_elements_39aac489(a1.f_3);
t_3 = a3;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger_policy.policy_problems");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0();
t_9 = k_strata_types_Action_eq_8bce0108_u(t_4.clone(), t_8);
if (t_9) != 0 {
r_16 = t_3;
} else {
t_10 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d();
t_11 = k_strata_kernel_debug_types_Action_c1269c7d(t_4);
t_12 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
t_15 = __nm_cat(a2.clone(), &*{t_14});
r_16 = { let mut __t = t_3; let __v = t_15; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
t_3 = r_16;
t_5 = (t_5).wrapping_add(1u64);
}
x_17 = t_3;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_26 = x_17;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
v_18 = __f0;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_21 = k_std_map_has_cccebae6_u(t_20, v_19.f_0, v_18.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
r_25 = x_17;
} else {
t_22 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca();
t_23 = __nm_cat(t_22, &*{v_18.f_0});
t_24 = __nm_cat(a2, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the ledger, which policies only let be read"));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0() -> Arc<String> { __nm_konst(10547254863310625618u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0() -> Tstrata_types_Action { __nm_konst(342233912115909685u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init() -> Arc<String> {
return Arc::new(String::from(": action "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d() -> Arc<String> { __nm_konst(8296131814199508021u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger unit "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca() -> Arc<String> { __nm_konst(2938632790035368494u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init) }

