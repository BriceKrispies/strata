#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_int::*;
use nma_std_set::*;
use nma_strata_kernel_ledger_expiry::*;
use nma_strata_types::*;

pub fn k_strata_kernel_ledger_account_key_30bdee25(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return t_0.f_0.clone();
}

pub fn k_strata_kernel_ledger_empty_state_890defb4(mut a0: u8) -> Tstrata_types_LedgerState {
let mut t_0: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_1: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_2: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
t_0 = k_std_map_empty_d08444d2();
t_1 = k_std_map_empty_de3b46b4();
t_2 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
return Tstrata_types_LedgerState { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_is_account_limit_446384ee_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_0, a2);
t_2 = a0.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(v_3, a1);
}
_ => {
__nm_trap();
}
}
}
t_5 = a0.f_6.clone();
t_6 = k_strata_kernel_ledger_scope_text_dc8db58d(t_5);
t_7 = __nm_seq(&*(t_6), &*(a3));
t_8 = ((r_4) & (t_7));
return ((t_1) & (t_8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_LedgerNeed, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_5: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_8: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_11: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_20: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_21: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: u8 = 0u8;
let mut r_27: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_28: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_29: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_30: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_31: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_32: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_33: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_37: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_49: u8 = 0u8;
let mut t_50: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_73: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_77: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_78: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_79: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_80: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_81: u32 = 0u32;
let mut t_82: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_83: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_86: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_94: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut x_95: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_103: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut t_107: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_111: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_112: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_113: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_115: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_116: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_117: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_136: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_137: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_147: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_148: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_149: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_150: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_151: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_152: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_153: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_154: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_155: u32 = 0u32;
let mut v_156: u32 = 0u32;
let mut t_164: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_165: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_167: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_170: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_179: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_180: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_189: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_190: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_191: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_200: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_201: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_202: u64 = 0u64;
let mut t_203: u64 = 0u64;
let mut t_205: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_206: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_207: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_210: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_211: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_212: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_213: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_214: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_215: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_216: u64 = 0u64;
let mut t_217: u64 = 0u64;
let mut t_219: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_220: u8 = 0u8;
let mut r_221: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_222: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_223: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_224: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_225: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_226: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_227: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_228: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_231: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_232: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_233: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_234: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_235: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_236: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_237: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut t_241: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_242: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_243: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_244: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_245: u8 = 0u8;
let mut r_246: u8 = 0u8;
let mut r_247: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_248: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_249: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_250: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_251: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_252: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_253: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_254: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_257: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_258: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_259: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_260: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_261: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_262: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_263: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_264: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_265: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_266: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_267: u64 = 0u64;
let mut t_268: u64 = 0u64;
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: u8 = 0u8;
let mut r_272: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_273: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_274: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_275: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_276: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_277: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_278: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_279: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_280: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_281: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_282: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_285: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_286: u8 = 0u8;
let mut t_287: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_290: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_291: u64 = 0u64;
let mut t_292: u64 = 0u64;
let mut t_298: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_299: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_300: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_302: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_307: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_308: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_309: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_310: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_311: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_312: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_313: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_314: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_315: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_316: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_317: u64 = 0u64;
let mut t_318: u64 = 0u64;
let mut t_320: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_321: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_322: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_323: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_324: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_325: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_329: u8 = 0u8;
let mut t_330: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_331: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_332: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_333: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_334: u64 = 0u64;
let mut t_335: u64 = 0u64;
let mut t_341: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_342: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_343: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_344: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_345: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_350: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_351: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_352: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_353: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_354: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_355: i64 = 0i64;
let mut v_356: u32 = 0u32;
let mut t_357: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_358: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_359: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_360: Big = Big::default();
let mut x_361: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_362: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_363: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_364: u64 = 0u64;
let mut t_365: u64 = 0u64;
let mut t_367: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_368: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_369: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_372: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_ledger_account_key_30bdee25(v_0);
t_4 = k_std_map_get_e55d82a7_u(t_1, t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_11 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = a2.f_0.clone();
t_8 = v_5.f_0.clone();
t_9 = k_strata_kernel_ledger_account_key_30bdee25(t_8);
t_10 = k_std_map_insert_c33152ce_u(t_6, t_7, t_9, v_5);
r_11 = Tstrata_types_LedgerState { f_0: t_10, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_11;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_1.clone();
t_16 = k_strata_kernel_ledger_account_key_30bdee25(v_12);
t_17 = k_std_map_get_1c58c2e9_u(t_14, t_15, t_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_30 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_18 = __f0.clone();
t_19 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (v_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = v_18[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_25 = t_21.f_3.clone();
t_26 = __nm_seq(&*(t_25), &*(v_13.clone()));
if (t_26) != 0 {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_21)) };
} else {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_29 = r_27;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_28 = __f0.clone();
r_29 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_29;
t_22 = (t_22).wrapping_add(1u64);
}
r_30 = t_20;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
{ let __nm_s = x_31;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_78 = a2;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_0.clone();
x_34 = k_strata_kernel_ledger_account_key_30bdee25(t_33);
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = a2.f_1.clone();
t_37 = k_std_map_get_1c58c2e9_u(t_35, t_36, x_34.clone());
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_39 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_38 = __f0.clone();
r_39 = v_38;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a2.f_0.clone();
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = a2.f_1.clone();
t_48 = { let __c0 = v_32.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_49 = k_std_array_any_618d8fc9_u(t_48, x_40.clone());
if (t_49) != 0 {
r_75 = x_40;
} else {
t_50 = { let mut __t = x_40; let __v = v_32; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_51 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_50.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_50[__nm_ix(t_54)].clone();
t_62 = { let __c0 = t_53.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_63 = k_std_array_filter_b5f35768_u(t_62, t_52.clone());
t_64 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_65 = { let mut __t = t_64; let __v = t_53.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_66 = k_std_array_concat_da9859ec_u(t_63, t_65);
t_73 = { let __c0 = t_53; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_74 = k_std_array_filter_b5f35768_u(t_73, t_52);
t_52 = k_std_array_concat_da9859ec_u(t_66, t_74);
t_54 = (t_54).wrapping_add(1u64);
}
r_75 = t_52;
}
t_76 = k_std_map_insert_9dcaf6ae_u(t_42, t_43, x_34, r_75);
t_77 = a2.f_2.clone();
r_78 = Tstrata_types_LedgerState { f_0: t_41, f_1: t_76, f_2: t_77 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_78;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
t_82 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_83 = a0.f_1.clone();
t_84 = k_strata_kernel_ledger_account_key_30bdee25(v_79);
t_85 = k_std_map_get_1c58c2e9_u(t_82, t_83, t_84);
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_87 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_86 = __f0.clone();
r_87 = v_86;
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
t_94 = { let __c0 = v_80; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_89(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_95 = k_std_array_filter_b5f35768_u(t_94, x_88);
t_96 = Big::S(0i64);
t_97 = __nm_bofu((((x_95.len() as u64)) as u128));
t_98 = __nm_bofu(((v_81) as u128));
t_99 = k_std_int_min_dc475d91_u(t_97, t_98);
t_100 = __nm_bofu((((x_95.len() as u64)) as u128));
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (((__nm_blt(t_99.clone(), Big::S(0i64))) | (((__nm_blt(t_100.clone(), t_96.clone())) | (__nm_blt(__nm_bsub(t_100.clone(), t_96.clone()), t_99.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_101 = __nm_arr_slice("strata.kernel.ledger.partial", x_95, ((__nm_btos(t_96)) as u64), ((__nm_btos(t_99)) as u64));
t_102 = a2;
t_104 = 0u64;
t_105 = (t_101.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_101[__nm_ix(t_104)].clone();
t_107 = t_103.f_0.clone();
x_108 = k_strata_kernel_ledger_account_key_30bdee25(t_107);
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = t_102.f_1.clone();
t_111 = k_std_map_get_1c58c2e9_u(t_109, t_110, x_108.clone());
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_113 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_112 = __f0.clone();
r_113 = v_112;
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
t_115 = t_102.f_0.clone();
t_116 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_117 = t_102.f_1.clone();
t_122 = { let __c0 = t_103.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_118(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_123 = k_std_array_any_618d8fc9_u(t_122, x_114.clone());
if (t_123) != 0 {
r_149 = x_114;
} else {
t_124 = { let mut __t = x_114; let __v = t_103; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_125 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_126 = t_125;
t_128 = 0u64;
t_129 = (t_124.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = t_124[__nm_ix(t_128)].clone();
t_136 = { let __c0 = t_127.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_131(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_137 = k_std_array_filter_b5f35768_u(t_136, t_126.clone());
t_138 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_139 = { let mut __t = t_138; let __v = t_127.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_140 = k_std_array_concat_da9859ec_u(t_137, t_139);
t_147 = { let __c0 = t_127; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_141(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_148 = k_std_array_filter_b5f35768_u(t_147, t_126);
t_126 = k_std_array_concat_da9859ec_u(t_140, t_148);
t_128 = (t_128).wrapping_add(1u64);
}
r_149 = t_126;
}
t_150 = k_std_map_insert_9dcaf6ae_u(t_116, t_117, x_108, r_149);
t_151 = t_102.f_2.clone();
t_102 = Tstrata_types_LedgerState { f_0: t_115, f_1: t_150, f_2: t_151 };
t_104 = (t_104).wrapping_add(1u64);
}
r_372 = t_102;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
v_156 = __f4.clone();
t_164 = { let __c0 = v_152; let __c1 = v_153; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_157(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_165 = a0.f_0.clone();
t_166 = k_std_map_values_0d00efc3(t_165);
x_167 = k_std_array_filter_aa6cae92_u(t_164, t_166);
t_168 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_169 = t_168;
t_171 = 0u64;
t_172 = (x_167.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = x_167[__nm_ix(t_171)].clone();
t_179 = { let __c0 = v_154.clone(); let __c1 = t_170.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_174(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_180 = k_std_array_filter_aa6cae92_u(t_179, t_169.clone());
t_181 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_182 = { let mut __t = t_181; let __v = t_170.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_183 = k_std_array_concat_bc870d85_u(t_180, t_182);
t_189 = { let __c0 = v_154.clone(); let __c1 = t_170; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_184(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_190 = k_std_array_filter_aa6cae92_u(t_189, t_169);
t_169 = k_std_array_concat_bc870d85_u(t_183, t_190);
t_171 = (t_171).wrapping_add(1u64);
}
x_191 = t_169;
t_192 = Big::S(0i64);
t_193 = __nm_bofu((((x_191.len() as u64)) as u128));
t_194 = __nm_bofu(((v_155) as u128));
t_195 = __nm_bofu(((v_156) as u128));
t_196 = __nm_badd(t_194, t_195);
t_197 = k_std_int_min_dc475d91_u(t_193, t_196);
t_198 = __nm_bofu((((x_191.len() as u64)) as u128));
if (((__nm_blt(t_192.clone(), Big::S(0i64))) | (((__nm_blt(t_197.clone(), Big::S(0i64))) | (((__nm_blt(t_198.clone(), t_192.clone())) | (__nm_blt(__nm_bsub(t_198.clone(), t_192.clone()), t_197.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_199 = __nm_arr_slice("strata.kernel.ledger.partial", x_191, ((__nm_btos(t_192)) as u64), ((__nm_btos(t_197)) as u64));
t_200 = a2;
t_202 = 0u64;
t_203 = (t_199.len() as u64);
'l_L_204: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_202) >= (t_203)) as u8)) != 0 {
break 'l_L_204;
} else {
}
t_201 = t_199[__nm_ix(t_202)].clone();
t_205 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_206 = t_200.f_0.clone();
t_207 = t_201.f_0.clone();
t_208 = k_strata_kernel_ledger_account_key_30bdee25(t_207);
t_209 = k_std_map_insert_c33152ce_u(t_205, t_206, t_208, t_201);
t_200 = Tstrata_types_LedgerState { f_0: t_209, ..t_200 };
t_202 = (t_202).wrapping_add(1u64);
}
r_372 = t_200;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_210 = __f0.clone();
t_211 = a0.f_0.clone();
t_212 = k_std_map_values_0d00efc3(t_211);
t_213 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_214 = t_213;
t_216 = 0u64;
t_217 = (t_212.len() as u64);
'l_L_218: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_216) >= (t_217)) as u8)) != 0 {
break 'l_L_218;
} else {
}
t_215 = t_212[__nm_ix(t_216)].clone();
{ let __nm_s = t_214.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_219 = t_215.f_2.clone();
t_220 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_219, v_210.clone());
if (t_220) != 0 {
r_221 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_215)) };
} else {
r_221 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_223 = r_221;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_222 = __f0.clone();
r_223 = t_214;
}
_ => {
__nm_trap();
}
}
}
t_214 = r_223;
t_216 = (t_216).wrapping_add(1u64);
}
x_224 = t_214;
{ let __nm_s = x_224;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_231 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_227 = a2.f_0.clone();
t_228 = v_225.f_0.clone();
t_229 = k_strata_kernel_ledger_account_key_30bdee25(t_228);
t_230 = k_std_map_insert_c33152ce_u(t_226, t_227, t_229, v_225);
r_231 = Tstrata_types_LedgerState { f_0: t_230, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_231;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_232 = __f0.clone();
t_233 = a0.f_0.clone();
t_234 = k_std_map_values_0d00efc3(t_233);
t_235 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_236 = t_235;
t_238 = 0u64;
t_239 = (t_234.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = t_234[__nm_ix(t_238)].clone();
{ let __nm_s = t_236.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_241 = t_237.f_1.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_246 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_242 = __f0.clone();
{ let __nm_s = v_242;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_243 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_244 = __f0.clone();
r_245 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_244, v_232.clone());
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
}
_ => {
__nm_trap();
}
}
}
if (r_246) != 0 {
r_247 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_237)) };
} else {
r_247 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_249 = r_247;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_248 = __f0.clone();
r_249 = t_236;
}
_ => {
__nm_trap();
}
}
}
t_236 = r_249;
t_238 = (t_238).wrapping_add(1u64);
}
x_250 = t_236;
{ let __nm_s = x_250;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_257 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_251 = __f0.clone();
t_252 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_253 = a2.f_0.clone();
t_254 = v_251.f_0.clone();
t_255 = k_strata_kernel_ledger_account_key_30bdee25(t_254);
t_256 = k_std_map_insert_c33152ce_u(t_252, t_253, t_255, v_251);
r_257 = Tstrata_types_LedgerState { f_0: t_256, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_257;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
t_261 = a0.f_2.clone();
{ let __nm_s = t_261;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_263 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_262 = __f0.clone();
r_263 = v_262;
}
_ => {
__nm_trap();
}
}
}
t_264 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_265 = t_264;
t_267 = 0u64;
t_268 = (r_263.len() as u64);
'l_L_269: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_267) >= (t_268)) as u8)) != 0 {
break 'l_L_269;
} else {
}
t_266 = r_263[__nm_ix(t_267)].clone();
{ let __nm_s = t_265.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_270 = v_260.f_0.clone();
t_271 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_266.clone(), v_258.clone(), v_259.clone(), t_270);
if (t_271) != 0 {
r_272 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_266)) };
} else {
r_272 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_274 = r_272;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_273 = __f0.clone();
r_274 = t_265;
}
_ => {
__nm_trap();
}
}
}
t_265 = r_274;
t_267 = (t_267).wrapping_add(1u64);
}
x_275 = t_265;
{ let __nm_s = x_275;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_311 = a2;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_276 = __f0.clone();
t_277 = a2.f_2.clone();
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_279 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_278 = __f0.clone();
r_279 = v_278;
}
_ => {
__nm_trap();
}
}
}
x_280 = r_279;
t_281 = a2.f_0.clone();
t_282 = a2.f_1.clone();
t_285 = { let __c0 = v_276.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_283(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_286 = k_std_array_any_b535d3c4_u(t_285, x_280.clone());
if (t_286) != 0 {
r_309 = x_280;
} else {
t_287 = { let mut __t = x_280; let __v = v_276; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_288 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_289 = t_288;
t_291 = 0u64;
t_292 = (t_287.len() as u64);
'l_L_293: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_291) >= (t_292)) as u8)) != 0 {
break 'l_L_293;
} else {
}
t_290 = t_287[__nm_ix(t_291)].clone();
t_298 = { let __c0 = t_290.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_294(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_299 = k_std_array_filter_8eab7c17_u(t_298, t_289.clone());
t_300 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_301 = { let mut __t = t_300; let __v = t_290.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_302 = k_std_array_concat_006338b0_u(t_299, t_301);
t_307 = { let __c0 = t_290; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_303(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_308 = k_std_array_filter_8eab7c17_u(t_307, t_289);
t_289 = k_std_array_concat_006338b0_u(t_302, t_308);
t_291 = (t_291).wrapping_add(1u64);
}
r_309 = t_289;
}
t_310 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_309)) };
r_311 = Tstrata_types_LedgerState { f_0: t_281, f_1: t_282, f_2: t_310 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_311;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
t_312 = a0.f_2.clone();
{ let __nm_s = t_312;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_314 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_313 = __f0.clone();
r_314 = v_313;
}
_ => {
__nm_trap();
}
}
}
t_315 = a2;
t_317 = 0u64;
t_318 = (r_314.len() as u64);
'l_L_319: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_317) >= (t_318)) as u8)) != 0 {
break 'l_L_319;
} else {
}
t_316 = r_314[__nm_ix(t_317)].clone();
t_320 = t_315.f_2.clone();
{ let __nm_s = t_320;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_322 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_321 = __f0.clone();
r_322 = v_321;
}
_ => {
__nm_trap();
}
}
}
x_323 = r_322;
t_324 = t_315.f_0.clone();
t_325 = t_315.f_1.clone();
t_328 = { let __c0 = t_316.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_326(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_329 = k_std_array_any_b535d3c4_u(t_328, x_323.clone());
if (t_329) != 0 {
r_352 = x_323;
} else {
t_330 = { let mut __t = x_323; let __v = t_316; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_331 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_332 = t_331;
t_334 = 0u64;
t_335 = (t_330.len() as u64);
'l_L_336: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_334) >= (t_335)) as u8)) != 0 {
break 'l_L_336;
} else {
}
t_333 = t_330[__nm_ix(t_334)].clone();
t_341 = { let __c0 = t_333.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_337(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_342 = k_std_array_filter_8eab7c17_u(t_341, t_332.clone());
t_343 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_344 = { let mut __t = t_343; let __v = t_333.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_345 = k_std_array_concat_006338b0_u(t_342, t_344);
t_350 = { let __c0 = t_333; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_346(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_351 = k_std_array_filter_8eab7c17_u(t_350, t_332);
t_332 = k_std_array_concat_006338b0_u(t_345, t_351);
t_334 = (t_334).wrapping_add(1u64);
}
r_352 = t_332;
}
t_353 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_352)) };
t_315 = Tstrata_types_LedgerState { f_0: t_324, f_1: t_325, f_2: t_353 };
t_317 = (t_317).wrapping_add(1u64);
}
r_372 = t_315;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_354 = __f0.clone();
v_355 = __f1.clone();
v_356 = __f2.clone();
t_357 = a0.f_0.clone();
t_358 = k_std_map_values_0d00efc3(t_357);
t_359 = Tstrata_types_Timestamp { f_0: v_355 };
t_360 = __nm_bofu(((v_356) as u128));
x_361 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_358, v_354, t_359, t_360);
t_362 = a2;
t_364 = 0u64;
t_365 = (x_361.len() as u64);
'l_L_366: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_364) >= (t_365)) as u8)) != 0 {
break 'l_L_366;
} else {
}
t_363 = x_361[__nm_ix(t_364)].clone();
t_367 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_368 = t_362.f_0.clone();
t_369 = t_363.f_0.clone();
t_370 = k_strata_kernel_ledger_account_key_30bdee25(t_369);
t_371 = k_std_map_insert_c33152ce_u(t_367, t_368, t_370, t_363);
t_362 = Tstrata_types_LedgerState { f_0: t_371, ..t_362 };
t_364 = (t_364).wrapping_add(1u64);
}
r_372 = t_362;
}
_ => {
__nm_trap();
}
}
}
return r_372;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_118(mut cp_119: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_120: u64 = 0u64;
let mut t_121: u64 = 0u64;
t_120 = a0.f_1.clone();
t_121 = cp_119.f_1.clone();
return (((t_120) == (t_121)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_131(mut cp_132: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_135: u8 = 0u8;
t_133 = cp_132.f_1.clone();
t_134 = a0.f_1.clone();
t_135 = (((t_133) < (t_134)) as u8);
return ((t_135) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_141(mut cp_142: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
t_143 = cp_142.f_1.clone();
t_144 = a0.f_1.clone();
t_145 = (((t_143) < (t_144)) as u8);
t_146 = ((t_145) ^ (1u8));
return ((t_146) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_157(mut cp_159: Tstrata_types_LedgerUnit, mut cp_162: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_158: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_163: u8 = 0u8;
t_158 = a0.f_2.clone();
t_160 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_158, cp_159);
t_161 = a0.f_3.clone();
t_163 = k_strata_types_LedgerScope_eq_0e7e183a_u(t_161, cp_162);
return ((t_160) & (t_163));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_174(mut cp_175: Tstrata_types_LedgerOrder, mut cp_176: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_177: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_178: u8 = 0u8;
t_177 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_175, a0, cp_176);
{ let __nm_s = t_177;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_178 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_178 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_178 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_178;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_184(mut cp_185: Tstrata_types_LedgerOrder, mut cp_186: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_187: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_188: u8 = 0u8;
t_187 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_185, a0, cp_186);
{ let __nm_s = t_187;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_188 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_188 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_188 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_188) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_283(mut cp_284: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_284);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_294(mut cp_295: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_296: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_297: u8 = 0u8;
t_296 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_295);
{ let __nm_s = t_296;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_297 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_297 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_297 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_297;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_303(mut cp_304: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_305: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_306: u8 = 0u8;
t_305 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_304);
{ let __nm_s = t_305;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_306 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_306 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_306 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_306) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_326(mut cp_327: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_327);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_337(mut cp_338: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_339: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_340: u8 = 0u8;
t_339 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_338);
{ let __nm_s = t_339;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_340 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_340 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_340 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_340;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_346(mut cp_347: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_348: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_349: u8 = 0u8;
t_348 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_347);
{ let __nm_s = t_348;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_349 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_349 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_349 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_349) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_44(mut cp_45: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
t_46 = a0.f_1.clone();
t_47 = cp_45.f_1.clone();
return (((t_46) == (t_47)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_57(mut cp_58: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: u8 = 0u8;
t_59 = cp_58.f_1.clone();
t_60 = a0.f_1.clone();
t_61 = (((t_59) < (t_60)) as u8);
return ((t_61) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_67(mut cp_68: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
t_69 = cp_68.f_1.clone();
t_70 = a0.f_1.clone();
t_71 = (((t_69) < (t_70)) as u8);
t_72 = ((t_71) ^ (1u8));
return ((t_72) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_89(mut cp_90: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut r_93: u8 = 0u8;
{ let __nm_s = cp_90;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_93 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_91 = __f0.clone();
t_92 = a0.f_1.clone();
r_93 = (((v_91) < (t_92)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u(mut a0: Tstrata_types_LedgerOrder, mut a1: Tstrata_types_LedgerAccount, mut a2: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut t_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_1: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_7: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_10: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
t_0 = a2.f_4.clone();
t_1 = a1.f_4.clone();
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_0, t_1);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
t_2 = a1.f_4.clone();
t_3 = a2.f_4.clone();
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_2, t_3);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_6 = a1.f_1.clone();
t_7 = a2.f_1.clone();
t_8 = k_std_Option_cmp_cacbf1ff_u(t_5, t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = a1.f_0.clone();
t_10 = a2.f_0.clone();
r_11 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(t_9, t_10);
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2(mut a0: Tstd_Option_7f437f1b) -> Tstd_Option_7f437f1b {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_7: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_8: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_9: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut v_18: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_22: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_23: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_24: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut r_25: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_25 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_7 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofu((((v_2.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
} else {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(v_2)) };
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = v_0.f_0.clone();
t_10 = k_std_map_size_663f8673(t_9);
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = v_0.f_1.clone();
t_14 = k_std_map_size_6aef7dee(t_13);
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = ((t_12) & (t_16));
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_19 = 1u8;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_17) & (r_19));
if (t_20) != 0 {
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
} else {
t_21 = v_0.f_0.clone();
t_22 = v_0.f_1.clone();
t_23 = Tstrata_types_LedgerState { f_0: t_21, f_1: t_22, f_2: x_8 };
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_23)) };
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

