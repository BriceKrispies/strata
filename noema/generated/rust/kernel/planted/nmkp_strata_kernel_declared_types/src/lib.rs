#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_19fb4d02 {
C0,
C1(Tstrata_kernel_declared_types_DeclaredType),
}
#[derive(Clone)]
pub struct Tstd_Option_19fb4d02 { pub v: Arc<__nm_Tstd_Option_19fb4d02> }

impl Tstd_Option_19fb4d02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) } }
}

pub fn k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Arc<String>) -> u8 {
return (&*(a0.f_2))(a1);
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e(mut a0: u8) -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_4: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_9: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_14: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_19: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_24: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_29: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_34: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_39: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_44: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_49: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_53: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_54: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_59: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_64: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_68: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_69: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_74: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_79: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_83: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_84: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_89: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_93: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_94: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_98: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_99: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_103: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_104: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_109: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_110: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_113: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_114: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_118: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_119: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_123: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_124: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_128: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_129: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_133: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_134: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715();
t_1 = k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572();
t_2 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_3 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_4 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_1, f_1: t_2, f_2: t_3 };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_6 = k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0();
t_7 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_6, f_1: t_7, f_2: t_8 };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_11 = k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b();
t_12 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_DigestP_acf69dd7(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_14 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_11, f_1: t_12, f_2: t_13 };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_16 = k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e();
t_17 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_18 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Display_5635d1f5(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_19 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_16, f_1: t_17, f_2: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_21 = k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a();
t_22 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_23 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Domain_45012ef4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_24 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_21, f_1: t_22, f_2: t_23 };
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_26 = k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6();
t_27 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_EmailAd_55101658(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_29 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_26, f_1: t_27, f_2: t_28 };
t_30 = { let mut __t = t_25; let __v = t_29; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_31 = k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5();
t_32 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_33 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_34 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_31, f_1: t_32, f_2: t_33 };
t_35 = { let mut __t = t_30; let __v = t_34; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_36 = k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82();
t_37 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_38 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_39 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_36, f_1: t_37, f_2: t_38 };
t_40 = { let mut __t = t_35; let __v = t_39; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_41 = k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164();
t_42 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_cb93af77(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_44 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_41, f_1: t_42, f_2: t_43 };
t_45 = { let mut __t = t_40; let __v = t_44; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_46 = k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608();
t_47 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_48 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_49 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_46, f_1: t_47, f_2: t_48 };
t_50 = { let mut __t = t_45; let __v = t_49; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_51 = k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc();
t_52 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_53 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_b9d39e28(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_54 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_51, f_1: t_52, f_2: t_53 };
t_55 = { let mut __t = t_50; let __v = t_54; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_56 = k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112();
t_57 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_f6a1393d(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_59 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_56, f_1: t_57, f_2: t_58 };
t_60 = { let mut __t = t_55; let __v = t_59; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_61 = k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54();
t_62 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_8c60218f(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_64 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_61, f_1: t_62, f_2: t_63 };
t_65 = { let mut __t = t_60; let __v = t_64; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_66 = k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993();
t_67 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_68 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_c1e6d674(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_69 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_66, f_1: t_67, f_2: t_68 };
t_70 = { let mut __t = t_65; let __v = t_69; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_71 = k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a();
t_72 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_73 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_74 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_71, f_1: t_72, f_2: t_73 };
t_75 = { let mut __t = t_70; let __v = t_74; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_76 = k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584();
t_77 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_78 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_79 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_76, f_1: t_77, f_2: t_78 };
t_80 = { let mut __t = t_75; let __v = t_79; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_81 = k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b();
t_82 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Persona_fff35ebf(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_84 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_81, f_1: t_82, f_2: t_83 };
t_85 = { let mut __t = t_80; let __v = t_84; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_86 = k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e();
t_87 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_88 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Princip_703f2730(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_89 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_86, f_1: t_87, f_2: t_88 };
t_90 = { let mut __t = t_85; let __v = t_89; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_91 = k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d();
t_92 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_93 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Product_5ebed97a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_94 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_91, f_1: t_92, f_2: t_93 };
t_95 = { let mut __t = t_90; let __v = t_94; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_96 = k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5();
t_97 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_98 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Registr_e15be195(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_99 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_96, f_1: t_97, f_2: t_98 };
t_100 = { let mut __t = t_95; let __v = t_99; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_101 = k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb();
t_102 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_103 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_RoleId_5a48a42b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_104 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_101, f_1: t_102, f_2: t_103 };
t_105 = { let mut __t = t_100; let __v = t_104; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_106 = k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9();
t_107 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_108 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_SendCha_dc60b219(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_109 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_106, f_1: t_107, f_2: t_108 };
t_110 = { let mut __t = t_105; let __v = t_109; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_111 = k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9();
t_112 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_113 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Setting_e79e50ce(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_114 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_111, f_1: t_112, f_2: t_113 };
t_115 = { let mut __t = t_110; let __v = t_114; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_116 = k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0();
t_117 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_118 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_TeamId_39487081(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_119 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_116, f_1: t_117, f_2: t_118 };
t_120 = { let mut __t = t_115; let __v = t_119; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_121 = k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229();
t_122 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Templat_0ce7b77b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_124 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_121, f_1: t_122, f_2: t_123 };
t_125 = { let mut __t = t_120; let __v = t_124; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_126 = k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2();
t_127 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_128 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Url_4a415b4e(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_129 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_126, f_1: t_127, f_2: t_128 };
t_130 = { let mut __t = t_125; let __v = t_129; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_131 = k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53();
t_132 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_133 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_134 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_131, f_1: t_132, f_2: t_133 };
return { let mut __t = t_130; let __v = t_134; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
}

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(16599897532556290754u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483", k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate-kind"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572() -> Arc<String> { __nm_konst(18344278497293933751u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572", k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584__nm_init() -> Arc<String> {
return Arc::new(String::from("object-type-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584() -> Arc<String> { __nm_konst(9808481803953478182u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584", k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5__nm_init() -> Arc<String> {
return Arc::new(String::from("registration-mode"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5() -> Arc<String> { __nm_konst(11939996408737843848u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5", k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(2234648737581169817u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f", k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6__nm_init() -> Arc<String> {
return Arc::new(String::from("email-address"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6() -> Arc<String> { __nm_konst(2674775846670549317u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6", k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-unit"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608() -> Arc<String> { __nm_konst(13327787974206590663u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608", k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b__nm_init() -> Arc<String> {
return Arc::new(String::from("personal-kind"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b() -> Arc<String> { __nm_konst(16419195994045080208u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b", k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc__nm_init() -> Arc<String> {
return Arc::new(String::from("message-category-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc() -> Arc<String> { __nm_konst(7668736542332587960u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc", k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e__nm_init() -> Arc<String> {
return Arc::new(String::from("principal-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e() -> Arc<String> { __nm_konst(5842223920982226401u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e", k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9__nm_init() -> Arc<String> {
return Arc::new(String::from("send-channel"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9() -> Arc<String> { __nm_konst(1593361322857722906u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9", k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb__nm_init() -> Arc<String> {
return Arc::new(String::from("role-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb() -> Arc<String> { __nm_konst(10910903266417833401u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb", k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993__nm_init() -> Arc<String> {
return Arc::new(String::from("notification-mode"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993() -> Arc<String> { __nm_konst(2867276632989073232u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993", k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-pool-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164() -> Arc<String> { __nm_konst(949725298694054649u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164", k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e__nm_init() -> Arc<String> {
return Arc::new(String::from("display-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e() -> Arc<String> { __nm_konst(14417129285116846797u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e", k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-period"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82() -> Arc<String> { __nm_konst(6832414962317222867u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82", k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0__nm_init() -> Arc<String> {
return Arc::new(String::from("capability-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0() -> Arc<String> { __nm_konst(15936583495536232141u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0", k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54__nm_init() -> Arc<String> {
return Arc::new(String::from("notification-channel"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54() -> Arc<String> { __nm_konst(13629129999163074321u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54", k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d__nm_init() -> Arc<String> {
return Arc::new(String::from("product-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d() -> Arc<String> { __nm_konst(1294851517020516451u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d", k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112__nm_init() -> Arc<String> {
return Arc::new(String::from("message-category-purpose"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112() -> Arc<String> { __nm_konst(18193297159739444774u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112", k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a__nm_init() -> Arc<String> {
return Arc::new(String::from("object-action"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a() -> Arc<String> { __nm_konst(84168570845688336u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a", k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2__nm_init() -> Arc<String> {
return Arc::new(String::from("url"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2() -> Arc<String> { __nm_konst(7529706121527797007u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2", k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
return Arc::new(Vec::<Tstrata_kernel_declared_types_DeclaredType>::new());
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> { __nm_konst(16926034089516650120u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715", k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a__nm_init() -> Arc<String> {
return Arc::new(String::from("domain"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a() -> Arc<String> { __nm_konst(10671854813539697117u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a", k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-order"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5() -> Arc<String> { __nm_konst(18097223676107992079u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5", k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9() -> Arc<String> { __nm_konst(15338186720189907854u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9", k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b__nm_init() -> Arc<String> {
return Arc::new(String::from("digest-period"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b() -> Arc<String> { __nm_konst(2817147149830795631u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b", k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53() -> Arc<String> { __nm_konst(3866777550235103431u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53", k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(2407123503393573680u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8", k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0__nm_init() -> Arc<String> {
return Arc::new(String::from("team-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0() -> Arc<String> { __nm_konst(17024997200504421601u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0", k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229__nm_init() -> Arc<String> {
return Arc::new(String::from("template-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229() -> Arc<String> { __nm_konst(13345662752214333794u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229", k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229__nm_init) }

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239(mut a0: Tstrata_kernel_declared_types_TypeKind) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_declared_types_TypeKind::C0 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C1 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C2 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b() -> Arc<String> { __nm_konst(4156073904984106433u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b__nm_init) }

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f__nm_init() -> Arc<String> {
return Arc::new(String::from("enum"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f() -> Arc<String> { __nm_konst(16334927199027706720u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f__nm_init) }

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf__nm_init() -> Arc<String> {
return Arc::new(String::from("scalar"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf() -> Arc<String> { __nm_konst(2011350200597591186u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf__nm_init) }

pub fn k_strata_kernel_declared_types_lookup_5619b262(mut a0: Arc<String>) -> Tstd_Option_19fb4d02 {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_2: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_3: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut v_9: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut r_10: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.declared_types.lookup");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
t_7 = __nm_seq(&*{t_3.f_0.clone()}, &*{a0.clone()});
if (t_7) != 0 {
r_8 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(t_3)) };
} else {
r_8 = k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd();
}
r_10 = r_8;
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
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

fn k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd__nm_init() -> Tstd_Option_19fb4d02 {
return Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) };
}

pub fn k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd() -> Tstd_Option_19fb4d02 { __nm_konst(103760204133425362u64, "k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd", k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd__nm_init) }

pub fn k_strata_kernel_declared_types_names_c08aecaf(mut a0: u8) -> Arc<String> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.declared_types.names");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = __nm_bofu(((__nm_slen(&*{t_2.clone()})) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
r_12 = t_3.f_0;
} else {
t_10 = k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1();
t_11 = __nm_cat(t_2, &*{t_10});
r_12 = __nm_cat(t_11, &*{t_3.f_0});
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5() -> Arc<String> { __nm_konst(11777431194830809936u64, "k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5", k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5__nm_init) }

fn k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1() -> Arc<String> { __nm_konst(48564050535733671u64, "k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1", k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1__nm_init) }

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: i64 = 0i64;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut v_38: Arc<String> = Arc::new(String::new());
let mut t_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_49: i64 = 0i64;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut v_75: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_0 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_1 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{a0.f_0});
t_10 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_11 = __nm_cat(t_9, &*{t_10});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_14 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_cat(t_21, &*{a0.f_0});
t_23 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_24 = __nm_cat(t_22, &*{t_23});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_27 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = __nm_cat(t_34, &*{a0.f_0});
t_36 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_37 = __nm_cat(t_35, &*{t_36});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_38 = __f0.clone();
t_39 = k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(a0.clone(), v_38.clone());
if (t_39) != 0 {
r_48 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9();
} else {
t_40 = k_strata_kernel_debug_str_366768f8(v_38);
t_41 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = __nm_cat(t_46, &*{a0.f_0});
r_48 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_47)) };
}
r_88 = r_48;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_49 = __f0.clone();
t_50 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_51 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{a0.f_0});
t_60 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_61 = __nm_cat(t_59, &*{t_60});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_61)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_64 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_71, &*{a0.f_0});
t_73 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_74 = __nm_cat(t_72, &*{t_73});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_74)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_77 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = __nm_cat(t_84, &*{a0.f_0});
t_86 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_87 = __nm_cat(t_85, &*{t_86});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_87)) };
}
_ => {
__nm_trap();
}
}
}
return r_88;
}

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9() -> Tstd_Option_ac72a09a { __nm_konst(12528815962267680682u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5() -> Arc<String> { __nm_konst(3595207222257575410u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of the "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844() -> Arc<String> { __nm_konst(4160134337244719554u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da__nm_init() -> Arc<String> {
return Arc::new(String::from(" type "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da() -> Arc<String> { __nm_konst(13061710331869204501u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d__nm_init() -> Arc<String> {
return Arc::new(String::from(", which takes text"));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d() -> Arc<String> { __nm_konst(12412584339062334897u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d", k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d__nm_init) }

