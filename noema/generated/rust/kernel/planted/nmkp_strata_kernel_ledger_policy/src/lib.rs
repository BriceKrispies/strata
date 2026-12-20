#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63(mut a0: u8) -> Tstd_Map_32c06dab {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_6: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_7: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_8: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_18: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_19: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_22: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_29: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_30: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_32: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_33: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_38: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_39: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_40: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_41: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_42: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_43: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_44: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_45: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_48: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_49: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_50: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_51: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_52: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_53: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_54: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_55: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_56: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_59: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_61: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_62: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_63: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_64: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_65: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_66: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_67: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_72: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_73: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_74: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_78: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_82: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_83: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_84: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_85: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_86: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_87: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_88: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_89: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
t_2 = Tstrata_types_FieldId { f_0: Arc::<str>::from("owner") };
t_3 = Tstrata_types_FieldId { f_0: Arc::<str>::from("owner") };
t_4 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_5 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_6 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_7 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_8 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_9 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_10 = Tstrata_types_FieldDef { f_0: t_3, f_1: Arc::<str>::from("owner"), f_2: t_4, f_3: 0u8, f_4: 0u8, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9 };
t_11 = Tstd_Tuple2_0a298ea2 { f_0: t_2, f_1: t_10 };
t_12 = { let mut __t = t_1; let __v = t_11; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_13 = Tstrata_types_FieldId { f_0: Arc::<str>::from("pool") };
t_14 = Tstrata_types_FieldId { f_0: Arc::<str>::from("pool") };
t_15 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_16 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_17 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_18 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_19 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_20 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_21 = Tstrata_types_FieldDef { f_0: t_14, f_1: Arc::<str>::from("pool"), f_2: t_15, f_3: 0u8, f_4: 0u8, f_5: t_16, f_6: t_17, f_7: t_18, f_8: t_19, f_9: t_20 };
t_22 = Tstd_Tuple2_0a298ea2 { f_0: t_13, f_1: t_21 };
t_23 = { let mut __t = t_12; let __v = t_22; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_24 = Tstrata_types_FieldId { f_0: Arc::<str>::from("unit") };
t_25 = Tstrata_types_FieldId { f_0: Arc::<str>::from("unit") };
t_26 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_27 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_28 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_29 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_30 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_31 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_32 = Tstrata_types_FieldDef { f_0: t_25, f_1: Arc::<str>::from("unit"), f_2: t_26, f_3: 0u8, f_4: 0u8, f_5: t_27, f_6: t_28, f_7: t_29, f_8: t_30, f_9: t_31 };
t_33 = Tstd_Tuple2_0a298ea2 { f_0: t_24, f_1: t_32 };
t_34 = { let mut __t = t_23; let __v = t_33; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_35 = Tstrata_types_FieldId { f_0: Arc::<str>::from("scope") };
t_36 = Tstrata_types_FieldId { f_0: Arc::<str>::from("scope") };
t_37 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_38 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_39 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_40 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_41 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_42 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_43 = Tstrata_types_FieldDef { f_0: t_36, f_1: Arc::<str>::from("scope"), f_2: t_37, f_3: 0u8, f_4: 0u8, f_5: t_38, f_6: t_39, f_7: t_40, f_8: t_41, f_9: t_42 };
t_44 = Tstd_Tuple2_0a298ea2 { f_0: t_35, f_1: t_43 };
t_45 = { let mut __t = t_34; let __v = t_44; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_46 = Tstrata_types_FieldId { f_0: Arc::<str>::from("amount") };
t_47 = Tstrata_types_FieldId { f_0: Arc::<str>::from("amount") };
t_48 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
t_49 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_50 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_51 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_52 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_53 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_54 = Tstrata_types_FieldDef { f_0: t_47, f_1: Arc::<str>::from("amount"), f_2: t_48, f_3: 0u8, f_4: 0u8, f_5: t_49, f_6: t_50, f_7: t_51, f_8: t_52, f_9: t_53 };
t_55 = Tstd_Tuple2_0a298ea2 { f_0: t_46, f_1: t_54 };
t_56 = { let mut __t = t_45; let __v = t_55; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_57 = Tstrata_types_FieldId { f_0: Arc::<str>::from("reason") };
t_58 = Tstrata_types_FieldId { f_0: Arc::<str>::from("reason") };
t_59 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_60 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_61 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_62 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_63 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_64 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_65 = Tstrata_types_FieldDef { f_0: t_58, f_1: Arc::<str>::from("reason"), f_2: t_59, f_3: 0u8, f_4: 0u8, f_5: t_60, f_6: t_61, f_7: t_62, f_8: t_63, f_9: t_64 };
t_66 = Tstd_Tuple2_0a298ea2 { f_0: t_57, f_1: t_65 };
t_67 = { let mut __t = t_56; let __v = t_66; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_68 = Tstrata_types_FieldId { f_0: Arc::<str>::from("caused_by") };
t_69 = Tstrata_types_FieldId { f_0: Arc::<str>::from("caused_by") };
t_70 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_71 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_72 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_73 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_74 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_75 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_76 = Tstrata_types_FieldDef { f_0: t_69, f_1: Arc::<str>::from("caused_by"), f_2: t_70, f_3: 0u8, f_4: 0u8, f_5: t_71, f_6: t_72, f_7: t_73, f_8: t_74, f_9: t_75 };
t_77 = Tstd_Tuple2_0a298ea2 { f_0: t_68, f_1: t_76 };
t_78 = { let mut __t = t_67; let __v = t_77; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_79 = Tstrata_types_FieldId { f_0: Arc::<str>::from("at") };
t_80 = Tstrata_types_FieldId { f_0: Arc::<str>::from("at") };
t_81 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
t_82 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_83 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_84 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_85 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_86 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_87 = Tstrata_types_FieldDef { f_0: t_80, f_1: Arc::<str>::from("at"), f_2: t_81, f_3: 0u8, f_4: 0u8, f_5: t_82, f_6: t_83, f_7: t_84, f_8: t_85, f_9: t_86 };
t_88 = Tstd_Tuple2_0a298ea2 { f_0: t_79, f_1: t_87 };
t_89 = { let mut __t = t_78; let __v = t_88; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
return k_std_map_of_entries_6cbb4cd3_u(t_0, t_89);
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyDef, mut a2: Arc<str>, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_3: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_19: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_20: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a1.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
r_29 = a3;
}
__nm_Tstrata_types_Resource::C1 => {
r_29 = a3;
}
__nm_Tstrata_types_Resource::C2 => {
r_29 = a3;
}
__nm_Tstrata_types_Resource::C3 => {
r_29 = a3;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_2 = __f0.clone();
t_3 = a1.f_3.clone();
t_4 = k_std_set_elements_39aac489(t_3);
t_5 = a3;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger_policy.policy_problems");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_11 = k_strata_types_Action_eq_8bce0108_u(t_6.clone(), t_10);
if (t_11) != 0 {
r_16 = t_5;
} else {
t_12 = k_strata_kernel_debug_types_Action_c1269c7d(t_6);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" does not fit the ledger, which policies only let be read")));
t_14 = __nm_cat(&*(Arc::<str>::from(": action ")), &*(t_13));
t_15 = __nm_cat(&*(a2.clone()), &*(t_14));
r_16 = { let mut __t = t_5; let __v = t_15; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
t_5 = r_16;
t_7 = (t_7).wrapping_add(1u64);
}
x_17 = t_5;
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_28 = x_17;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
v_18 = __f0.clone();
t_19 = a0.f_15.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_22 = v_20.f_0.clone();
r_23 = k_std_map_has_cccebae6_u(t_21, t_22, v_18.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
r_27 = x_17;
} else {
t_24 = v_18.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from(": unknown ledger unit ")), &*(t_24));
t_26 = __nm_cat(&*(a2), &*(t_25));
r_27 = { let mut __t = x_17; let __v = t_26; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

