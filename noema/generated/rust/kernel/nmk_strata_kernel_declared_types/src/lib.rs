#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_declared_types_TypeKind,
pub f_2: Arc<dyn Fn(Arc<str>) -> u8>,
}

impl Tstrata_kernel_declared_types_DeclaredType {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) }, f_2: (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>) } }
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

pub fn k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Arc<str>) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = a0.f_2.clone();
return (&*(t_0))(a1);
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e(mut a0: u8) -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_3: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_9: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_11: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_13: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_15: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_17: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_19: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_21: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_23: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_25: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_27: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_29: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_30: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_31: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_33: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_35: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_37: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_39: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_41: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_43: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_45: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_47: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_49: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_51: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_53: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_55: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_57: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_59: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_61: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_62: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_63: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_65: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_67: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_69: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_70: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_71: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_73: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_74: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_75: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_77: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_79: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_81: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_82: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_83: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_85: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_86: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_87: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_89: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_91: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_93: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_94: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_95: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_96: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_97: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_98: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_99: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_101: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_102: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_103: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_104: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_105: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_106: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_107: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_declared_types_DeclaredType>::new());
t_1 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_2 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_3 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("aggregate-kind"), f_1: t_1, f_2: t_2 };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_5 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_7 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("capability-name"), f_1: t_5, f_2: t_6 };
t_8 = { let mut __t = t_4; let __v = t_7; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_9 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_DigestP_acf69dd7(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_11 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("digest-period"), f_1: t_9, f_2: t_10 };
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_13 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Display_5635d1f5(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_15 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("display-name"), f_1: t_13, f_2: t_14 };
t_16 = { let mut __t = t_12; let __v = t_15; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_17 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
t_18 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Domain_45012ef4(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_19 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("domain"), f_1: t_17, f_2: t_18 };
t_20 = { let mut __t = t_16; let __v = t_19; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_21 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
t_22 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_EmailAd_55101658(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_23 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("email-address"), f_1: t_21, f_2: t_22 };
t_24 = { let mut __t = t_20; let __v = t_23; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_25 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_26 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_27 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("ledger-order"), f_1: t_25, f_2: t_26 };
t_28 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_29 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_30 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_31 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("ledger-period"), f_1: t_29, f_2: t_30 };
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_33 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_34 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_cb93af77(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_35 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("ledger-pool-name"), f_1: t_33, f_2: t_34 };
t_36 = { let mut __t = t_32; let __v = t_35; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_37 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_38 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_39 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("ledger-unit"), f_1: t_37, f_2: t_38 };
t_40 = { let mut __t = t_36; let __v = t_39; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_41 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_42 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Message_b9d39e28(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_43 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("message-category-id"), f_1: t_41, f_2: t_42 };
t_44 = { let mut __t = t_40; let __v = t_43; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_45 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_46 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Message_f6a1393d(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_47 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("message-category-purpose"), f_1: t_45, f_2: t_46 };
t_48 = { let mut __t = t_44; let __v = t_47; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_49 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_50 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Notific_8c60218f(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_51 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("notification-channel"), f_1: t_49, f_2: t_50 };
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_53 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_54 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Notific_c1e6d674(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_55 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("notification-mode"), f_1: t_53, f_2: t_54 };
t_56 = { let mut __t = t_52; let __v = t_55; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_57 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_58 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_59 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("object-action"), f_1: t_57, f_2: t_58 };
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_61 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_62 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_63 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("object-type-id"), f_1: t_61, f_2: t_62 };
t_64 = { let mut __t = t_60; let __v = t_63; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_65 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_66 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Persona_fff35ebf(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_67 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("personal-kind"), f_1: t_65, f_2: t_66 };
t_68 = { let mut __t = t_64; let __v = t_67; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_69 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_70 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Princip_703f2730(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_71 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("principal-id"), f_1: t_69, f_2: t_70 };
t_72 = { let mut __t = t_68; let __v = t_71; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_73 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_74 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Product_5ebed97a(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_75 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("product-id"), f_1: t_73, f_2: t_74 };
t_76 = { let mut __t = t_72; let __v = t_75; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_77 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_78 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Registr_e15be195(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_79 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("registration-mode"), f_1: t_77, f_2: t_78 };
t_80 = { let mut __t = t_76; let __v = t_79; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_81 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_82 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_RoleId_5a48a42b(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_83 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("role-id"), f_1: t_81, f_2: t_82 };
t_84 = { let mut __t = t_80; let __v = t_83; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_85 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
t_86 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_SendCha_dc60b219(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_87 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("send-channel"), f_1: t_85, f_2: t_86 };
t_88 = { let mut __t = t_84; let __v = t_87; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_89 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_90 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Setting_e79e50ce(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_91 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("setting-id"), f_1: t_89, f_2: t_90 };
t_92 = { let mut __t = t_88; let __v = t_91; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_93 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_94 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_TeamId_39487081(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_95 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("team-id"), f_1: t_93, f_2: t_94 };
t_96 = { let mut __t = t_92; let __v = t_95; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_97 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_98 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Templat_0ce7b77b(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_99 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("template-id"), f_1: t_97, f_2: t_98 };
t_100 = { let mut __t = t_96; let __v = t_99; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_101 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
t_102 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Url_4a415b4e(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_103 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("url"), f_1: t_101, f_2: t_102 };
t_104 = { let mut __t = t_100; let __v = t_103; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_105 = Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
t_106 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_107 = Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::<str>::from("workflow-id"), f_1: t_105, f_2: t_106 };
return { let mut __t = t_104; let __v = t_107; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239(mut a0: Tstrata_kernel_declared_types_TypeKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_declared_types_TypeKind::C0 => {
r_0 = Arc::<str>::from("enum");
}
__nm_Tstrata_kernel_declared_types_TypeKind::C1 => {
r_0 = Arc::<str>::from("id");
}
__nm_Tstrata_kernel_declared_types_TypeKind::C2 => {
r_0 = Arc::<str>::from("scalar");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_declared_types_lookup_5619b262(mut a0: Arc<str>) -> Tstd_Option_19fb4d02 {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_2: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_3: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut r_9: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut v_10: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut r_11: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) };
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
match &*__nm_s.v {
__nm_Tstd_Option_19fb4d02::C0 => {
t_7 = t_3.f_0.clone();
t_8 = __nm_seq(&*(t_7), &*(a0.clone()));
if (t_8) != 0 {
r_9 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(t_3)) };
} else {
r_9 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) };
}
r_11 = r_9;
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_10 = __f0.clone();
r_11 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_declared_types_names_c08aecaf(mut a0: u8) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = Arc::<str>::from("");
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.declared_types.names");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = __nm_bofu(((__nm_slen(&*(t_1.clone()))) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_11 = t_2.f_0.clone();
} else {
t_9 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", ")));
t_10 = t_2.f_0.clone();
r_11 = __nm_cat(&*(t_9), &*(t_10));
}
t_1 = r_11;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut v_21: i64 = 0i64;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: u8 = 0u8;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_43: i64 = 0i64;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut v_54: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_kernel_declared_types_TypeKind = Tstrata_kernel_declared_types_TypeKind::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut r_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_0 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_1 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(" is not a value of the ")));
t_3 = a0.f_1.clone();
t_4 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_3);
t_5 = __nm_cat(&*(t_2), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(" type ")));
t_7 = a0.f_0.clone();
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_12 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" is not a value of the ")));
t_14 = a0.f_1.clone();
t_15 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" type ")));
t_18 = a0.f_0.clone();
t_19 = __nm_cat(&*(t_17), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_23 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" is not a value of the ")));
t_25 = a0.f_1.clone();
t_26 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_25);
t_27 = __nm_cat(&*(t_24), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(" type ")));
t_29 = a0.f_0.clone();
t_30 = __nm_cat(&*(t_28), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_31)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_32 = __f0.clone();
t_33 = k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(a0.clone(), v_32.clone());
if (t_33) != 0 {
r_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_34 = k_strata_kernel_debug_str_366768f8(v_32);
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(" is not a value of the ")));
t_36 = a0.f_1.clone();
t_37 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_36);
t_38 = __nm_cat(&*(t_35), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" type ")));
t_40 = a0.f_0.clone();
t_41 = __nm_cat(&*(t_39), &*(t_40));
r_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_41)) };
}
r_76 = r_42;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_45 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" is not a value of the ")));
t_47 = a0.f_1.clone();
t_48 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_47);
t_49 = __nm_cat(&*(t_46), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" type ")));
t_51 = a0.f_0.clone();
t_52 = __nm_cat(&*(t_50), &*(t_51));
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_53)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_56 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" is not a value of the ")));
t_58 = a0.f_1.clone();
t_59 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_58);
t_60 = __nm_cat(&*(t_57), &*(t_59));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" type ")));
t_62 = a0.f_0.clone();
t_63 = __nm_cat(&*(t_61), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_64)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_67 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(" is not a value of the ")));
t_69 = a0.f_1.clone();
t_70 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(t_69);
t_71 = __nm_cat(&*(t_68), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" type ")));
t_73 = a0.f_0.clone();
t_74 = __nm_cat(&*(t_72), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", which takes text")));
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_75)) };
}
_ => {
__nm_trap();
}
}
}
return r_76;
}

