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
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_19fb4d02 {
C0,
C1(Tstrata_kernel_declared_types_DeclaredType),
}
#[derive(Clone)]
pub struct Tstd_Option_19fb4d02 { pub v: Arc<__nm_Tstd_Option_19fb4d02> }

impl Tstd_Option_19fb4d02 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c3271bf6755458cfd() }
}

#[derive(Clone)]
pub struct Tstrata_kernel_declared_types_DeclaredType {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_declared_types_TypeKind,
pub f_2: Arc<dyn Fn(Arc<String>) -> u8>,
}

impl Tstrata_kernel_declared_types_DeclaredType {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) }, f_2: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_declared_types_TypeKind {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_declared_types_TypeKind { pub v: Arc<__nm_Tstrata_kernel_declared_types_TypeKind> }

impl Tstrata_kernel_declared_types_TypeKind {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c5e062afc9d4d41c0() }
}

pub fn k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Arc<String>) -> u8 {
return (&*(a0.f_2))(a1);
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e(mut a0: u8) -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Tstrata_kernel_declared_types_TypeKind;
let mut t_2: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_3: Tstrata_kernel_declared_types_DeclaredType;
let mut t_4: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_5: Tstrata_kernel_declared_types_TypeKind;
let mut t_6: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_7: Tstrata_kernel_declared_types_DeclaredType;
let mut t_8: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_9: Tstrata_kernel_declared_types_TypeKind;
let mut t_10: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_11: Tstrata_kernel_declared_types_DeclaredType;
let mut t_12: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_13: Tstrata_kernel_declared_types_TypeKind;
let mut t_14: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_15: Tstrata_kernel_declared_types_DeclaredType;
let mut t_16: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_17: Tstrata_kernel_declared_types_TypeKind;
let mut t_18: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_19: Tstrata_kernel_declared_types_DeclaredType;
let mut t_20: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_21: Tstrata_kernel_declared_types_TypeKind;
let mut t_22: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_23: Tstrata_kernel_declared_types_DeclaredType;
let mut t_24: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_25: Tstrata_kernel_declared_types_TypeKind;
let mut t_26: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_27: Tstrata_kernel_declared_types_DeclaredType;
let mut t_28: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_29: Tstrata_kernel_declared_types_TypeKind;
let mut t_30: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_31: Tstrata_kernel_declared_types_DeclaredType;
let mut t_32: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_33: Tstrata_kernel_declared_types_TypeKind;
let mut t_34: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_35: Tstrata_kernel_declared_types_DeclaredType;
let mut t_36: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_37: Tstrata_kernel_declared_types_TypeKind;
let mut t_38: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_39: Tstrata_kernel_declared_types_DeclaredType;
let mut t_40: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_41: Tstrata_kernel_declared_types_TypeKind;
let mut t_42: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_43: Tstrata_kernel_declared_types_DeclaredType;
let mut t_44: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_45: Tstrata_kernel_declared_types_TypeKind;
let mut t_46: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_47: Tstrata_kernel_declared_types_DeclaredType;
let mut t_48: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_49: Tstrata_kernel_declared_types_TypeKind;
let mut t_50: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_51: Tstrata_kernel_declared_types_DeclaredType;
let mut t_52: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_53: Tstrata_kernel_declared_types_TypeKind;
let mut t_54: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_55: Tstrata_kernel_declared_types_DeclaredType;
let mut t_56: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_57: Tstrata_kernel_declared_types_TypeKind;
let mut t_58: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_59: Tstrata_kernel_declared_types_DeclaredType;
let mut t_60: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_61: Tstrata_kernel_declared_types_TypeKind;
let mut t_62: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_63: Tstrata_kernel_declared_types_DeclaredType;
let mut t_64: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_65: Tstrata_kernel_declared_types_TypeKind;
let mut t_66: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_67: Tstrata_kernel_declared_types_DeclaredType;
let mut t_68: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_69: Tstrata_kernel_declared_types_TypeKind;
let mut t_70: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_71: Tstrata_kernel_declared_types_DeclaredType;
let mut t_72: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_73: Tstrata_kernel_declared_types_TypeKind;
let mut t_74: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_75: Tstrata_kernel_declared_types_DeclaredType;
let mut t_76: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_77: Tstrata_kernel_declared_types_TypeKind;
let mut t_78: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_79: Tstrata_kernel_declared_types_DeclaredType;
let mut t_80: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_81: Tstrata_kernel_declared_types_TypeKind;
let mut t_82: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_83: Tstrata_kernel_declared_types_DeclaredType;
let mut t_84: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_85: Tstrata_kernel_declared_types_TypeKind;
let mut t_86: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_87: Tstrata_kernel_declared_types_DeclaredType;
let mut t_88: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_89: Tstrata_kernel_declared_types_TypeKind;
let mut t_90: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_91: Tstrata_kernel_declared_types_DeclaredType;
let mut t_92: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_93: Tstrata_kernel_declared_types_TypeKind;
let mut t_94: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_95: Tstrata_kernel_declared_types_DeclaredType;
let mut t_96: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_97: Tstrata_kernel_declared_types_TypeKind;
let mut t_98: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_99: Tstrata_kernel_declared_types_DeclaredType;
let mut t_100: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_101: Tstrata_kernel_declared_types_TypeKind;
let mut t_102: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_103: Tstrata_kernel_declared_types_DeclaredType;
let mut t_104: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_105: Tstrata_kernel_declared_types_TypeKind;
let mut t_106: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_107: Tstrata_kernel_declared_types_DeclaredType;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715();
t_1 = __nm_c5e062afc9d4d41c0();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_3 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t4fac41ab3e54da67(), f_1: t_1, f_2: t_2 };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_5 = __nm_c87894ea555cd4d36();
t_6 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_7 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t988a15ee8bf320ca(), f_1: t_5, f_2: t_6 };
t_8 = { let mut __t = t_4; let __v = t_7; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_9 = __nm_c5e062afc9d4d41c0();
t_10 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_DigestP_acf69dd7(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_11 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_td4aed41e4d6de549(), f_1: t_9, f_2: t_10 };
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_13 = __nm_c84687c20a20c0d76();
t_14 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Display_5635d1f5(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_15 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t27f43c3e60935400(), f_1: t_13, f_2: t_14 };
t_16 = { let mut __t = t_12; let __v = t_15; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_17 = __nm_c84687c20a20c0d76();
t_18 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Domain_45012ef4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_19 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t36a3a392e7b7b191(), f_1: t_17, f_2: t_18 };
t_20 = { let mut __t = t_16; let __v = t_19; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_21 = __nm_c84687c20a20c0d76();
t_22 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_EmailAd_55101658(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_23 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tb9fb68997c2c8957(), f_1: t_21, f_2: t_22 };
t_24 = { let mut __t = t_20; let __v = t_23; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_25 = __nm_c5e062afc9d4d41c0();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_27 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t1ed9ad71172c21c7(), f_1: t_25, f_2: t_26 };
t_28 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_29 = __nm_c5e062afc9d4d41c0();
t_30 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_31 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t03b486ef42eb8b75(), f_1: t_29, f_2: t_30 };
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_33 = __nm_c87894ea555cd4d36();
t_34 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_cb93af77(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_35 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t87f0e3f2ef9fc17e(), f_1: t_33, f_2: t_34 };
t_36 = { let mut __t = t_32; let __v = t_35; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_37 = __nm_c87894ea555cd4d36();
t_38 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_39 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t8605c56e3988a4ea(), f_1: t_37, f_2: t_38 };
t_40 = { let mut __t = t_36; let __v = t_39; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_41 = __nm_c87894ea555cd4d36();
t_42 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_b9d39e28(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_43 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_td7a8c3f5fc6ec53f(), f_1: t_41, f_2: t_42 };
t_44 = { let mut __t = t_40; let __v = t_43; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_45 = __nm_c5e062afc9d4d41c0();
t_46 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_f6a1393d(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_47 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t54b229b567805c61(), f_1: t_45, f_2: t_46 };
t_48 = { let mut __t = t_44; let __v = t_47; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_49 = __nm_c5e062afc9d4d41c0();
t_50 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_8c60218f(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_51 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_te1afd45a3250114b(), f_1: t_49, f_2: t_50 };
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_53 = __nm_c5e062afc9d4d41c0();
t_54 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_c1e6d674(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_55 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t8db9df779d34cce8(), f_1: t_53, f_2: t_54 };
t_56 = { let mut __t = t_52; let __v = t_55; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_57 = __nm_c5e062afc9d4d41c0();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_59 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t83830deb11bb44f8(), f_1: t_57, f_2: t_58 };
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_61 = __nm_c87894ea555cd4d36();
t_62 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_63 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t39894d2441d20853(), f_1: t_61, f_2: t_62 };
t_64 = { let mut __t = t_60; let __v = t_63; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_65 = __nm_c5e062afc9d4d41c0();
t_66 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Persona_fff35ebf(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_67 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t9835d7d2e925914e(), f_1: t_65, f_2: t_66 };
t_68 = { let mut __t = t_64; let __v = t_67; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_69 = __nm_c87894ea555cd4d36();
t_70 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Princip_703f2730(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_71 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t20b5419c2f7e765f(), f_1: t_69, f_2: t_70 };
t_72 = { let mut __t = t_68; let __v = t_71; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_73 = __nm_c87894ea555cd4d36();
t_74 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Product_5ebed97a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_75 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_ta03223d1dc43cc18(), f_1: t_73, f_2: t_74 };
t_76 = { let mut __t = t_72; let __v = t_75; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_77 = __nm_c5e062afc9d4d41c0();
t_78 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Registr_e15be195(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_79 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tf1c7aa200b1e61b1(), f_1: t_77, f_2: t_78 };
t_80 = { let mut __t = t_76; let __v = t_79; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_81 = __nm_c87894ea555cd4d36();
t_82 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_RoleId_5a48a42b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_83 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tdc513e40cd016c62(), f_1: t_81, f_2: t_82 };
t_84 = { let mut __t = t_80; let __v = t_83; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_85 = __nm_c5e062afc9d4d41c0();
t_86 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_SendCha_dc60b219(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_87 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t5037bbc35bf2bbef(), f_1: t_85, f_2: t_86 };
t_88 = { let mut __t = t_84; let __v = t_87; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_89 = __nm_c87894ea555cd4d36();
t_90 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Setting_e79e50ce(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_91 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t38082337f78b3b8e(), f_1: t_89, f_2: t_90 };
t_92 = { let mut __t = t_88; let __v = t_91; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_93 = __nm_c87894ea555cd4d36();
t_94 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_TeamId_39487081(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_95 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_t55a9888356b762a6(), f_1: t_93, f_2: t_94 };
t_96 = { let mut __t = t_92; let __v = t_95; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_97 = __nm_c87894ea555cd4d36();
t_98 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Templat_0ce7b77b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_99 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tbe70a0b7d33dc1fd(), f_1: t_97, f_2: t_98 };
t_100 = { let mut __t = t_96; let __v = t_99; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_101 = __nm_c84687c20a20c0d76();
t_102 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Url_4a415b4e(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_103 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tf083bba3aad5e1fa(), f_1: t_101, f_2: t_102 };
t_104 = { let mut __t = t_100; let __v = t_103; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_105 = __nm_c87894ea555cd4d36();
t_106 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_107 = Tstrata_kernel_declared_types_DeclaredType { f_0: __nm_tb02edff85f6ac27f(), f_1: t_105, f_2: t_106 };
return { let mut __t = t_104; let __v = t_107; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
}

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
return Arc::new(Vec::<Tstrata_kernel_declared_types_DeclaredType>::new());
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715, k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init)) }

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239(mut a0: Tstrata_kernel_declared_types_TypeKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_declared_types_TypeKind::C0 => {
r_0 = __nm_t39e218d76a1165db();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C1 => {
r_0 = __nm_tfde4253a55b7c4de();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C2 => {
r_0 = __nm_t2b47abf59a5523e0();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_declared_types_lookup_5619b262(mut a0: Arc<String>) -> Tstd_Option_19fb4d02 {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Tstd_Option_19fb4d02;
let mut t_2: Tstd_Option_19fb4d02;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = __nm_c3271bf6755458cfd();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.declared_types.lookup");
let mut t_3: Tstrata_kernel_declared_types_DeclaredType;
let mut r_10: Tstd_Option_19fb4d02;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
let mut t_7: u8;
let mut r_8: Tstd_Option_19fb4d02;
t_7 = __nm_seq(&*{t_3.f_0.clone()}, &*{a0.clone()});
if (t_7) != 0 {
r_8 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(t_3)) };
} else {
r_8 = __nm_c3271bf6755458cfd();
}
r_10 = r_8;
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
let mut v_9: Tstrata_kernel_declared_types_DeclaredType;
v_9 = __f0;
r_10 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_declared_types_names_c08aecaf(mut a0: u8) -> Arc<String> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Arc<String>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = __nm_t3776096e9733584b();
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.declared_types.names");
let mut t_2: Tstrata_kernel_declared_types_DeclaredType;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_10: Arc<String>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = __nm_bofu(((__nm_slen(&*{t_1.clone()})) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_10 = t_2.f_0;
} else {
let mut t_9: Arc<String>;
t_9 = __nm_cat(t_1, &*{", "});
r_10 = __nm_cat(t_9, &*{t_2.f_0});
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut r_62: Tstd_Option_ac72a09a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_26: Arc<String>;
let mut t_27: u8;
let mut r_34: Tstd_Option_ac72a09a;
v_26 = __f0.clone();
t_27 = k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(a0.clone(), v_26.clone());
if (t_27) != 0 {
r_34 = __nm_ce976b50b3a22bcf2();
} else {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_28 = k_strata_kernel_debug_str_366768f8(v_26);
t_29 = __nm_cat(t_28, &*{" is not a value of the "});
t_30 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = __nm_cat(t_31, &*{" type "});
t_33 = __nm_cat(t_32, &*{a0.f_0});
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_33)) };
}
r_62 = r_34;
}
_ => {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_1 = __nm_cat(__nm_t8488a049f9c039d3(), &*{t_0});
t_2 = __nm_cat(t_1, &*{" is not a value of the "});
t_3 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{" type "});
t_6 = __nm_cat(t_5, &*{a0.f_0});
t_7 = __nm_cat(t_6, &*{", which takes text"});
r_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_7)) };
}
}
}
return r_62;
}

struct __nm_Ks {
__nm_c3271bf6755458cfd: std::cell::RefCell<Option<Tstd_Option_19fb4d02>>,
__nm_c5e062afc9d4d41c0: std::cell::RefCell<Option<Tstrata_kernel_declared_types_TypeKind>>,
__nm_c84687c20a20c0d76: std::cell::RefCell<Option<Tstrata_kernel_declared_types_TypeKind>>,
__nm_c87894ea555cd4d36: std::cell::RefCell<Option<Tstrata_kernel_declared_types_TypeKind>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t03b486ef42eb8b75: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1ed9ad71172c21c7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t20b5419c2f7e765f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t27f43c3e60935400: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b47abf59a5523e0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36a3a392e7b7b191: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t38082337f78b3b8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t39894d2441d20853: std::cell::RefCell<Option<Arc<String>>>,
__nm_t39e218d76a1165db: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fac41ab3e54da67: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5037bbc35bf2bbef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t54b229b567805c61: std::cell::RefCell<Option<Arc<String>>>,
__nm_t55a9888356b762a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t83830deb11bb44f8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8488a049f9c039d3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8605c56e3988a4ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87f0e3f2ef9fc17e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8db9df779d34cce8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9835d7d2e925914e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t988a15ee8bf320ca: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta03223d1dc43cc18: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb02edff85f6ac27f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9fb68997c2c8957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe70a0b7d33dc1fd: std::cell::RefCell<Option<Arc<String>>>,
__nm_td4aed41e4d6de549: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7a8c3f5fc6ec53f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc513e40cd016c62: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1afd45a3250114b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf083bba3aad5e1fa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf1c7aa200b1e61b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c3271bf6755458cfd: std::cell::RefCell::new(None), __nm_c5e062afc9d4d41c0: std::cell::RefCell::new(None), __nm_c84687c20a20c0d76: std::cell::RefCell::new(None), __nm_c87894ea555cd4d36: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t03b486ef42eb8b75: std::cell::RefCell::new(None), __nm_t1ed9ad71172c21c7: std::cell::RefCell::new(None), __nm_t20b5419c2f7e765f: std::cell::RefCell::new(None), __nm_t27f43c3e60935400: std::cell::RefCell::new(None), __nm_t2b47abf59a5523e0: std::cell::RefCell::new(None), __nm_t36a3a392e7b7b191: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t38082337f78b3b8e: std::cell::RefCell::new(None), __nm_t39894d2441d20853: std::cell::RefCell::new(None), __nm_t39e218d76a1165db: std::cell::RefCell::new(None), __nm_t4fac41ab3e54da67: std::cell::RefCell::new(None), __nm_t5037bbc35bf2bbef: std::cell::RefCell::new(None), __nm_t54b229b567805c61: std::cell::RefCell::new(None), __nm_t55a9888356b762a6: std::cell::RefCell::new(None), __nm_t83830deb11bb44f8: std::cell::RefCell::new(None), __nm_t8488a049f9c039d3: std::cell::RefCell::new(None), __nm_t8605c56e3988a4ea: std::cell::RefCell::new(None), __nm_t87f0e3f2ef9fc17e: std::cell::RefCell::new(None), __nm_t8db9df779d34cce8: std::cell::RefCell::new(None), __nm_t9835d7d2e925914e: std::cell::RefCell::new(None), __nm_t988a15ee8bf320ca: std::cell::RefCell::new(None), __nm_ta03223d1dc43cc18: std::cell::RefCell::new(None), __nm_tb02edff85f6ac27f: std::cell::RefCell::new(None), __nm_tb9fb68997c2c8957: std::cell::RefCell::new(None), __nm_tbe70a0b7d33dc1fd: std::cell::RefCell::new(None), __nm_td4aed41e4d6de549: std::cell::RefCell::new(None), __nm_td7a8c3f5fc6ec53f: std::cell::RefCell::new(None), __nm_tdc513e40cd016c62: std::cell::RefCell::new(None), __nm_te1afd45a3250114b: std::cell::RefCell::new(None), __nm_tf083bba3aad5e1fa: std::cell::RefCell::new(None), __nm_tf1c7aa200b1e61b1: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c3271bf6755458cfd() -> Tstd_Option_19fb4d02 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3271bf6755458cfd, || Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) })) }
#[inline]
fn __nm_c5e062afc9d4d41c0() -> Tstrata_kernel_declared_types_TypeKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c5e062afc9d4d41c0, || Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) })) }
#[inline]
fn __nm_c84687c20a20c0d76() -> Tstrata_kernel_declared_types_TypeKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c84687c20a20c0d76, || Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) })) }
#[inline]
fn __nm_c87894ea555cd4d36() -> Tstrata_kernel_declared_types_TypeKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c87894ea555cd4d36, || Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t03b486ef42eb8b75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03b486ef42eb8b75, || Arc::new(String::from("ledger-period")))) }
#[inline]
fn __nm_t1ed9ad71172c21c7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1ed9ad71172c21c7, || Arc::new(String::from("ledger-order")))) }
#[inline]
fn __nm_t20b5419c2f7e765f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t20b5419c2f7e765f, || Arc::new(String::from("principal-id")))) }
#[inline]
fn __nm_t27f43c3e60935400() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t27f43c3e60935400, || Arc::new(String::from("display-name")))) }
#[inline]
fn __nm_t2b47abf59a5523e0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b47abf59a5523e0, || Arc::new(String::from("scalar")))) }
#[inline]
fn __nm_t36a3a392e7b7b191() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36a3a392e7b7b191, || Arc::new(String::from("domain")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t38082337f78b3b8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t38082337f78b3b8e, || Arc::new(String::from("setting-id")))) }
#[inline]
fn __nm_t39894d2441d20853() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t39894d2441d20853, || Arc::new(String::from("object-type-id")))) }
#[inline]
fn __nm_t39e218d76a1165db() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t39e218d76a1165db, || Arc::new(String::from("enum")))) }
#[inline]
fn __nm_t4fac41ab3e54da67() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fac41ab3e54da67, || Arc::new(String::from("aggregate-kind")))) }
#[inline]
fn __nm_t5037bbc35bf2bbef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5037bbc35bf2bbef, || Arc::new(String::from("send-channel")))) }
#[inline]
fn __nm_t54b229b567805c61() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t54b229b567805c61, || Arc::new(String::from("message-category-purpose")))) }
#[inline]
fn __nm_t55a9888356b762a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t55a9888356b762a6, || Arc::new(String::from("team-id")))) }
#[inline]
fn __nm_t83830deb11bb44f8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t83830deb11bb44f8, || Arc::new(String::from("object-action")))) }
#[inline]
fn __nm_t8488a049f9c039d3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8488a049f9c039d3, || Arc::new(String::from("a ")))) }
#[inline]
fn __nm_t8605c56e3988a4ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8605c56e3988a4ea, || Arc::new(String::from("ledger-unit")))) }
#[inline]
fn __nm_t87f0e3f2ef9fc17e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87f0e3f2ef9fc17e, || Arc::new(String::from("ledger-pool-name")))) }
#[inline]
fn __nm_t8db9df779d34cce8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8db9df779d34cce8, || Arc::new(String::from("notification-mode")))) }
#[inline]
fn __nm_t9835d7d2e925914e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9835d7d2e925914e, || Arc::new(String::from("personal-kind")))) }
#[inline]
fn __nm_t988a15ee8bf320ca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t988a15ee8bf320ca, || Arc::new(String::from("capability-name")))) }
#[inline]
fn __nm_ta03223d1dc43cc18() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta03223d1dc43cc18, || Arc::new(String::from("product-id")))) }
#[inline]
fn __nm_tb02edff85f6ac27f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb02edff85f6ac27f, || Arc::new(String::from("workflow-id")))) }
#[inline]
fn __nm_tb9fb68997c2c8957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9fb68997c2c8957, || Arc::new(String::from("email-address")))) }
#[inline]
fn __nm_tbe70a0b7d33dc1fd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe70a0b7d33dc1fd, || Arc::new(String::from("template-id")))) }
#[inline]
fn __nm_td4aed41e4d6de549() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td4aed41e4d6de549, || Arc::new(String::from("digest-period")))) }
#[inline]
fn __nm_td7a8c3f5fc6ec53f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7a8c3f5fc6ec53f, || Arc::new(String::from("message-category-id")))) }
#[inline]
fn __nm_tdc513e40cd016c62() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc513e40cd016c62, || Arc::new(String::from("role-id")))) }
#[inline]
fn __nm_te1afd45a3250114b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1afd45a3250114b, || Arc::new(String::from("notification-channel")))) }
#[inline]
fn __nm_tf083bba3aad5e1fa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf083bba3aad5e1fa, || Arc::new(String::from("url")))) }
#[inline]
fn __nm_tf1c7aa200b1e61b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf1c7aa200b1e61b1, || Arc::new(String::from("registration-mode")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }

