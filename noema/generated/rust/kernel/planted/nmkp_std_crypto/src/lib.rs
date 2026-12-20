#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_int::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;

pub fn k_std_crypto_sha256_49443120(mut a0: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut x_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_12: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_28: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
x_0 = k_std_crypto_sha256_pad_abed9ce4(a0);
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((x_0.len() as u64)) as u128));
t_3 = Big::S(64i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_4 = __nm_bediv(t_2, t_3);
t_5 = k_std_array_range_b5e8a0dd_u(t_1, t_4);
t_6 = k_std_crypto_sha256_49443120_k8e1f1e5e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("std.crypto.sha256");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_7 = k_std_crypto_sha256_block_9116e492_u(t_7, x_0.clone(), t_8);
t_9 = (t_9).wrapping_add(1u64);
}
x_12 = t_7;
t_13 = Big::S(32i64);
t_28 = { let __c0 = x_12; (Arc::new(move |_a0: Big| -> u8 { k_std_crypto_sha256_49443120_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
return k_std_array_tabulate_bd59c5d5_u(t_13, t_28);
}

fn k_std_crypto_sha256_49443120_k8e1f1e5e__nm_init() -> Arc<Vec<u32>> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u32>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u32>::new());
t_1 = { let mut __t = t_0; let __v = 1779033703u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 3144134277u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 1013904242u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 2773480762u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = 1359893119u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = 2600822924u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = 528734635u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
return { let mut __t = t_7; let __v = 1541459225u32; __nm_push("std.crypto.sha256", &mut __t, __v); __t };
}

pub fn k_std_crypto_sha256_49443120_k8e1f1e5e() -> Arc<Vec<u32>> { __nm_konst(8880392499415808336u64, "k_std_crypto_sha256_49443120_k8e1f1e5e", k_std_crypto_sha256_49443120_k8e1f1e5e__nm_init) }

pub fn k_std_crypto_sha256_49443120_l_14(mut cp_15: Arc<Vec<u32>>, mut a0: Big) -> u8 {
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u32 = 0u32;
let mut t_27: u32 = 0u32;
t_16 = Big::S(4i64);
if (__nm_beq(t_16.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_17 = __nm_bediv(a0.clone(), t_16);
t_18 = __nm_bofu((((cp_15.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_17.clone())))) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_19 = {cp_15}[__nm_ix(((__nm_btos(t_17)) as u64))].clone();
t_20 = Big::S(3i64);
t_21 = Big::S(4i64);
if (__nm_beq(t_21.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_22 = __nm_bemod(a0, t_21);
t_23 = __nm_bsub(t_20, t_22);
t_24 = Big::S(8i64);
t_25 = __nm_bmul(t_23, t_24);
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_25.clone())))) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_26 = ((__nm_btos(t_25)) as u32);
if ((((t_26) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_27 = (t_19).wrapping_shr((t_26) as u32);
return ((t_27) as u8);
}

pub fn k_std_crypto_sha256_block_9116e492_u(mut a0: Arc<Vec<u32>>, mut a1: Arc<Vec<u8>>, mut a2: Big) -> Arc<Vec<u32>> {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: u32 = 0u32;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u32 = 0u32;
let mut t_19: u32 = 0u32;
let mut t_20: u32 = 0u32;
let mut t_21: u32 = 0u32;
let mut t_22: u32 = 0u32;
let mut t_23: u32 = 0u32;
let mut t_24: u32 = 0u32;
let mut t_25: u32 = 0u32;
let mut t_26: u32 = 0u32;
let mut t_27: u32 = 0u32;
let mut t_28: u32 = 0u32;
let mut t_29: u32 = 0u32;
let mut t_30: u32 = 0u32;
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u32 = 0u32;
let mut t_34: u32 = 0u32;
let mut t_35: u32 = 0u32;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u32 = 0u32;
let mut t_39: u32 = 0u32;
let mut t_40: u32 = 0u32;
let mut t_41: Big = Big::default();
let mut t_42: u32 = 0u32;
let mut t_43: u32 = 0u32;
let mut t_44: u32 = 0u32;
let mut t_45: Big = Big::default();
let mut t_46: u32 = 0u32;
let mut x_47: u32 = 0u32;
let mut t_48: u32 = 0u32;
let mut t_49: u32 = 0u32;
let mut t_50: u32 = 0u32;
let mut t_51: u32 = 0u32;
let mut t_52: u32 = 0u32;
let mut t_53: u32 = 0u32;
let mut t_54: u32 = 0u32;
let mut t_55: u32 = 0u32;
let mut t_56: u32 = 0u32;
let mut t_57: u32 = 0u32;
let mut t_58: u32 = 0u32;
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u32 = 0u32;
let mut t_62: u32 = 0u32;
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: u32 = 0u32;
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u32 = 0u32;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: u32 = 0u32;
let mut t_74: u32 = 0u32;
let mut t_75: u32 = 0u32;
let mut x_76: u32 = 0u32;
let mut t_77: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_78: u32 = 0u32;
let mut t_79: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u32 = 0u32;
let mut t_84: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u32 = 0u32;
let mut t_88: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: u32 = 0u32;
let mut t_92: u32 = 0u32;
let mut t_93: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: u32 = 0u32;
let mut t_98: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: u32 = 0u32;
let mut x_102: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_103: Big = Big::default();
let mut t_111: Arc<dyn Fn(Big) -> u32> = (Arc::new(|_p0: Big| -> u32 { __nm_trap() }) as Arc<dyn Fn(Big) -> u32>);
x_0 = k_std_crypto_sha256_schedule_c731fb30_u(a1, a2);
x_1 = k_std_crypto_sha256_k_c7c1ed65();
t_2 = Big::S(0i64);
t_3 = Big::S(64i64);
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = a0.clone();
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("std.crypto.sha256_block");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = Big::S(4i64);
t_11 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_12 = t_5[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
t_13 = Big::S(0i64);
t_14 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_15 = t_5[__nm_ix(((__nm_btos(t_13)) as u64))].clone();
t_16 = Big::S(7i64);
t_17 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_18 = t_5[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
if ((((6u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_19 = (x_12).wrapping_shr((6u32) as u32);
if ((((26u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_20 = (x_12).wrapping_shl((26u32) as u32);
t_21 = ((t_19) | (t_20));
if ((((11u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_22 = (x_12).wrapping_shr((11u32) as u32);
if ((((21u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_23 = (x_12).wrapping_shl((21u32) as u32);
t_24 = ((t_22) | (t_23));
t_25 = ((t_21) ^ (t_24));
if ((((25u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_26 = (x_12).wrapping_shr((25u32) as u32);
if ((((7u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_27 = (x_12).wrapping_shl((7u32) as u32);
t_28 = ((t_26) | (t_27));
t_29 = ((t_25) ^ (t_28));
t_30 = (t_18).wrapping_add(t_29);
t_31 = Big::S(5i64);
t_32 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_33 = t_5[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
t_34 = ((x_12) & (t_33));
t_35 = (!(x_12));
t_36 = Big::S(6i64);
t_37 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = t_5[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = ((t_35) & (t_38));
t_40 = ((t_34) ^ (t_39));
t_41 = __nm_bofu((((x_1.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_6.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_42 = x_1[__nm_ix(((__nm_btos(t_6.clone())) as u64))].clone();
t_43 = (t_40).wrapping_add(t_42);
t_44 = (t_30).wrapping_add(t_43);
t_45 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_6.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = x_0[__nm_ix(((__nm_btos(t_6)) as u64))].clone();
x_47 = (t_44).wrapping_add(t_46);
if ((((2u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_48 = (x_15).wrapping_shr((2u32) as u32);
if ((((30u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_49 = (x_15).wrapping_shl((30u32) as u32);
t_50 = ((t_48) | (t_49));
if ((((13u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_51 = (x_15).wrapping_shr((13u32) as u32);
if ((((19u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_52 = (x_15).wrapping_shl((19u32) as u32);
t_53 = ((t_51) | (t_52));
t_54 = ((t_50) ^ (t_53));
if ((((22u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_55 = (x_15).wrapping_shr((22u32) as u32);
if ((((10u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_56 = (x_15).wrapping_shl((10u32) as u32);
t_57 = ((t_55) | (t_56));
t_58 = ((t_54) ^ (t_57));
t_59 = Big::S(1i64);
t_60 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_61 = t_5[__nm_ix(((__nm_btos(t_59)) as u64))].clone();
t_62 = ((x_15) & (t_61));
t_63 = Big::S(2i64);
t_64 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_64, t_63.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_65 = t_5[__nm_ix(((__nm_btos(t_63)) as u64))].clone();
t_66 = ((x_15) & (t_65));
t_67 = ((t_62) ^ (t_66));
t_68 = Big::S(1i64);
t_69 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_68.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_70 = t_5[__nm_ix(((__nm_btos(t_68)) as u64))].clone();
t_71 = Big::S(2i64);
t_72 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_73 = t_5[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
t_74 = ((t_70) & (t_73));
t_75 = ((t_67) ^ (t_74));
x_76 = (t_58).wrapping_add(t_75);
t_77 = k_std_crypto_sha256_block_9116e492_u_kd64a4f10();
t_78 = (x_47).wrapping_add(x_76);
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_80 = { let mut __t = t_79; let __v = x_15; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_81 = Big::S(1i64);
t_82 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = t_5[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = { let mut __t = t_80; let __v = t_83; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_85 = Big::S(2i64);
t_86 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = t_5[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
t_88 = { let mut __t = t_84; let __v = t_87; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_89 = Big::S(3i64);
t_90 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_91 = t_5[__nm_ix(((__nm_btos(t_89)) as u64))].clone();
t_92 = (t_91).wrapping_add(x_47);
t_93 = { let mut __t = t_88; let __v = t_92; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_94 = { let mut __t = t_93; let __v = x_12; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_95 = Big::S(5i64);
t_96 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_ble(t_96, t_95.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_97 = t_5[__nm_ix(((__nm_btos(t_95)) as u64))].clone();
t_98 = { let mut __t = t_94; let __v = t_97; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_99 = Big::S(6i64);
t_100 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_99.clone(), Big::S(0i64))) | (__nm_ble(t_100, t_99.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_101 = {t_5}[__nm_ix(((__nm_btos(t_99)) as u64))].clone();
t_5 = { let mut __t = t_98; let __v = t_101; __nm_push("std.crypto.sha256_block", &mut __t, __v); __t };
t_7 = (t_7).wrapping_add(1u64);
}
x_102 = t_5;
t_103 = Big::S(8i64);
t_111 = { let __c0 = a0; let __c1 = x_102; (Arc::new(move |_a0: Big| -> u32 { k_std_crypto_sha256_block_9116e492_u_l_104(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u32>) };
return k_std_array_tabulate_c22c5a41_u(t_103, t_111);
}

fn k_std_crypto_sha256_block_9116e492_u_kd64a4f10__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_std_crypto_sha256_block_9116e492_u_kd64a4f10() -> Arc<Vec<u32>> { __nm_konst(9494245687803446307u64, "k_std_crypto_sha256_block_9116e492_u_kd64a4f10", k_std_crypto_sha256_block_9116e492_u_kd64a4f10__nm_init) }

pub fn k_std_crypto_sha256_block_9116e492_u_l_104(mut cp_105: Arc<Vec<u32>>, mut cp_108: Arc<Vec<u32>>, mut a0: Big) -> u32 {
let mut t_106: Big = Big::default();
let mut t_107: u32 = 0u32;
let mut t_109: Big = Big::default();
let mut t_110: u32 = 0u32;
t_106 = __nm_bofu((((cp_105.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_106, a0.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_107 = {cp_105}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_109 = __nm_bofu((((cp_108.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_109, a0.clone())))) != 0 {
__nm_fail("std.crypto.sha256_block", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_110 = {cp_108}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return (t_107).wrapping_add(t_110);
}

pub fn k_std_crypto_sha256_hex_cef905c1(mut a0: Arc<Vec<u8>>) -> Arc<String> {
let mut x_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_22: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
x_0 = k_std_crypto_sha256_49443120(a0);
t_1 = Big::S(64i64);
t_22 = { let __c0 = x_0; (Arc::new(move |_a0: Big| -> Big { k_std_crypto_sha256_hex_cef905c1_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_23 = k_std_array_tabulate_29d1614a_u(t_1, t_22);
return k_std_unicode_encode_7dd1ca56(t_23);
}

pub fn k_std_crypto_sha256_hex_cef905c1_l_2(mut cp_3: Arc<Vec<u8>>, mut a0: Big) -> Big {
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut r_21: Big = Big::default();
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_hex", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_5 = __nm_bediv(a0.clone(), t_4);
t_6 = __nm_bofu((((cp_3.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("std.crypto.sha256_hex", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = {cp_3}[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
x_8 = __nm_bofu(((t_7) as u128));
t_9 = Big::S(2i64);
if (__nm_beq(t_9.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_hex", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_10 = __nm_bemod(a0, t_9);
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
t_13 = Big::S(16i64);
if (__nm_beq(t_13.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_hex", &*{Arc::new(String::from("division by zero"))});
} else {
}
r_15 = __nm_bediv(x_8, t_13);
} else {
t_14 = Big::S(16i64);
if (__nm_beq(t_14.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_hex", &*{Arc::new(String::from("division by zero"))});
} else {
}
r_15 = __nm_bemod(x_8, t_14);
}
x_16 = r_15;
t_17 = Big::S(10i64);
t_18 = __nm_blt(x_16.clone(), t_17);
if (t_18) != 0 {
t_19 = Big::S(48i64);
r_21 = __nm_badd(x_16, t_19);
} else {
t_20 = Big::S(87i64);
r_21 = __nm_badd(x_16, t_20);
}
return r_21;
}

fn k_std_crypto_sha256_k_c7c1ed65__nm_init() -> Arc<Vec<u32>> {
return k_std_crypto_sha256_k_c7c1ed65_ka511b44b();
}

pub fn k_std_crypto_sha256_k_c7c1ed65() -> Arc<Vec<u32>> { __nm_konst(15293364147343305632u64, "k_std_crypto_sha256_k_c7c1ed65", k_std_crypto_sha256_k_c7c1ed65__nm_init) }

fn k_std_crypto_sha256_k_c7c1ed65_ka511b44b__nm_init() -> Arc<Vec<u32>> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<u32>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u32>::new());
t_1 = { let mut __t = t_0; let __v = 1116352408u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 1899447441u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 3049323471u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 3921009573u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = 961987163u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = 1508970993u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = 2453635748u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = 2870763221u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = 3624381080u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = 310598401u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = 607225278u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = 1426881987u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = 1925078388u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = 2162078206u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = 2614888103u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = 3248222580u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = 3835390401u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = 4022224774u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = 264347078u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = 604807628u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = 770255983u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = 1249150122u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = 1555081692u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_24 = { let mut __t = t_23; let __v = 1996064986u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_25 = { let mut __t = t_24; let __v = 2554220882u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = 2821834349u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = 2952996808u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = 3210313671u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = 3336571891u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = 3584528711u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = 113926993u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_32 = { let mut __t = t_31; let __v = 338241895u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = 666307205u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = 773529912u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = 1294757372u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = 1396182291u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_37 = { let mut __t = t_36; let __v = 1695183700u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = 1986661051u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = 2177026350u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = 2456956037u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_41 = { let mut __t = t_40; let __v = 2730485921u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_42 = { let mut __t = t_41; let __v = 2820302411u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = 3259730800u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = 3345764771u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_45 = { let mut __t = t_44; let __v = 3516065817u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_46 = { let mut __t = t_45; let __v = 3600352804u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = 4094571909u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = 275423344u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_49 = { let mut __t = t_48; let __v = 430227734u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_50 = { let mut __t = t_49; let __v = 506948616u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_51 = { let mut __t = t_50; let __v = 659060556u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_52 = { let mut __t = t_51; let __v = 883997877u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_53 = { let mut __t = t_52; let __v = 958139571u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = 1322822218u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_55 = { let mut __t = t_54; let __v = 1537002063u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_56 = { let mut __t = t_55; let __v = 1747873779u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_57 = { let mut __t = t_56; let __v = 1955562222u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_58 = { let mut __t = t_57; let __v = 2024104815u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_59 = { let mut __t = t_58; let __v = 2227730452u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_60 = { let mut __t = t_59; let __v = 2361852424u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_61 = { let mut __t = t_60; let __v = 2428436474u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = 2756734187u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
t_63 = { let mut __t = t_62; let __v = 3204031479u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
return { let mut __t = t_63; let __v = 3329325298u32; __nm_push("std.crypto.sha256_k", &mut __t, __v); __t };
}

pub fn k_std_crypto_sha256_k_c7c1ed65_ka511b44b() -> Arc<Vec<u32>> { __nm_konst(16962108619203523794u64, "k_std_crypto_sha256_k_c7c1ed65_ka511b44b", k_std_crypto_sha256_k_c7c1ed65_ka511b44b__nm_init) }

pub fn k_std_crypto_sha256_pad_abed9ce4(mut a0: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_32: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
x_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(8i64);
t_2 = __nm_badd(x_0.clone(), t_1);
t_3 = Big::S(64i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_pad", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_4 = __nm_bediv(t_2, t_3);
t_5 = Big::S(1i64);
t_6 = __nm_badd(t_4, t_5);
t_7 = Big::S(64i64);
x_8 = __nm_bmul(t_6, t_7);
t_32 = { let __c0 = x_0; let __c1 = a0; let __c2 = x_8.clone(); (Arc::new(move |_a0: Big| -> u8 { k_std_crypto_sha256_pad_abed9ce4_l_9(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
return k_std_array_tabulate_bd59c5d5_u(x_8, t_32);
}

pub fn k_std_crypto_sha256_pad_abed9ce4_l_9(mut cp_10: Big, mut cp_12: Arc<Vec<u8>>, mut cp_15: Big, mut a0: Big) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
t_11 = __nm_blt(a0.clone(), cp_10.clone());
if (t_11) != 0 {
t_13 = __nm_bofu((((cp_12.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_13, a0.clone())))) != 0 {
__nm_fail("std.crypto.sha256_pad", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_31 = {cp_12}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
} else {
t_14 = __nm_beq(a0.clone(), cp_10.clone());
if (t_14) != 0 {
r_30 = 128u8;
} else {
t_16 = Big::S(8i64);
t_17 = __nm_bsub(cp_15.clone(), t_16);
t_18 = __nm_blt(a0.clone(), t_17);
if (t_18) != 0 {
r_29 = 0u8;
} else {
t_19 = Big::S(8i64);
t_20 = __nm_bmul(cp_10, t_19);
t_21 = Big::S(256i64);
t_22 = Big::S(1i64);
t_23 = __nm_bsub(cp_15, t_22);
t_24 = __nm_bsub(t_23, a0);
t_25 = k_std_int_pow_4110ee14_u(t_21, t_24);
if (__nm_beq(t_25.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_pad", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_26 = __nm_bediv(t_20, t_25);
t_27 = Big::S(256i64);
if (__nm_beq(t_27.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.crypto.sha256_pad", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_28 = __nm_bemod(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_28.clone())))) != 0 {
__nm_fail("std.crypto.sha256_pad", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
r_29 = ((__nm_btos(t_28)) as u8);
}
r_30 = r_29;
}
r_31 = r_30;
}
return r_31;
}

pub fn k_std_crypto_sha256_schedule_c731fb30_u(mut a0: Arc<Vec<u8>>, mut a1: Big) -> Arc<Vec<u32>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u32 = 0u32;
let mut t_21: u32 = 0u32;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u32 = 0u32;
let mut t_27: u32 = 0u32;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: u32 = 0u32;
let mut t_33: u32 = 0u32;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u32 = 0u32;
let mut t_39: u32 = 0u32;
let mut t_40: u32 = 0u32;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut x_44: u32 = 0u32;
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut x_48: u32 = 0u32;
let mut t_49: u32 = 0u32;
let mut t_50: u32 = 0u32;
let mut t_51: u32 = 0u32;
let mut t_52: u32 = 0u32;
let mut t_53: u32 = 0u32;
let mut t_54: u32 = 0u32;
let mut t_55: u32 = 0u32;
let mut t_56: u32 = 0u32;
let mut t_57: u32 = 0u32;
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u32 = 0u32;
let mut t_62: u32 = 0u32;
let mut t_63: u32 = 0u32;
let mut t_64: u32 = 0u32;
let mut t_65: u32 = 0u32;
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: u32 = 0u32;
let mut t_69: u32 = 0u32;
let mut t_70: u32 = 0u32;
let mut t_71: u32 = 0u32;
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u32 = 0u32;
let mut t_76: u32 = 0u32;
let mut r_77: u32 = 0u32;
t_0 = Big::S(0i64);
t_1 = Big::S(64i64);
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_std_crypto_sha256_schedule_c731fb30_u_kc7f98a8e();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("std.crypto.sha256_schedule");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = Big::S(16i64);
t_10 = __nm_blt(t_5.clone(), t_9);
if (t_10) != 0 {
t_11 = Big::S(64i64);
t_12 = __nm_bmul(a1.clone(), t_11);
t_13 = Big::S(4i64);
t_14 = __nm_bmul(t_5, t_13);
x_15 = __nm_badd(t_12, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_badd(x_15.clone(), t_16);
t_18 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_17.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_19 = a0[__nm_ix(((__nm_btos(t_17)) as u64))].clone();
t_20 = ((t_19) as u32);
if ((((24u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_21 = (t_20).wrapping_shl((24u32) as u32);
t_22 = Big::S(1i64);
t_23 = __nm_badd(x_15.clone(), t_22);
t_24 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_25 = a0[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
t_26 = ((t_25) as u32);
if ((((16u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_27 = (t_26).wrapping_shl((16u32) as u32);
t_28 = Big::S(2i64);
t_29 = __nm_badd(x_15.clone(), t_28);
t_30 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_31 = a0[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_32 = ((t_31) as u32);
if ((((8u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_33 = (t_32).wrapping_shl((8u32) as u32);
t_34 = Big::S(3i64);
t_35 = __nm_badd(x_15, t_34);
t_36 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = a0[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
t_38 = ((t_37) as u32);
t_39 = ((t_33) | (t_38));
t_40 = ((t_27) | (t_39));
r_77 = ((t_21) | (t_40));
} else {
t_41 = Big::S(2i64);
t_42 = __nm_bsub(t_5.clone(), t_41);
t_43 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (__nm_ble(t_43, t_42.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_44 = t_4[__nm_ix(((__nm_btos(t_42)) as u64))].clone();
t_45 = Big::S(15i64);
t_46 = __nm_bsub(t_5.clone(), t_45);
t_47 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_48 = t_4[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
if ((((17u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_49 = (x_44).wrapping_shr((17u32) as u32);
if ((((15u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_50 = (x_44).wrapping_shl((15u32) as u32);
t_51 = ((t_49) | (t_50));
if ((((19u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_52 = (x_44).wrapping_shr((19u32) as u32);
if ((((13u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_53 = (x_44).wrapping_shl((13u32) as u32);
t_54 = ((t_52) | (t_53));
t_55 = ((t_51) ^ (t_54));
if ((((10u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_56 = (x_44).wrapping_shr((10u32) as u32);
t_57 = ((t_55) ^ (t_56));
t_58 = Big::S(7i64);
t_59 = __nm_bsub(t_5.clone(), t_58);
t_60 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_61 = t_4[__nm_ix(((__nm_btos(t_59)) as u64))].clone();
t_62 = (t_57).wrapping_add(t_61);
if ((((7u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_63 = (x_48).wrapping_shr((7u32) as u32);
if ((((25u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_64 = (x_48).wrapping_shl((25u32) as u32);
t_65 = ((t_63) | (t_64));
if ((((18u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_66 = (x_48).wrapping_shr((18u32) as u32);
if ((((14u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_67 = (x_48).wrapping_shl((14u32) as u32);
t_68 = ((t_66) | (t_67));
t_69 = ((t_65) ^ (t_68));
if ((((3u32) >= (32u32)) as u8)) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_70 = (x_48).wrapping_shr((3u32) as u32);
t_71 = ((t_69) ^ (t_70));
t_72 = Big::S(16i64);
t_73 = __nm_bsub(t_5, t_72);
t_74 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_73.clone())))) != 0 {
__nm_fail("std.crypto.sha256_schedule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_75 = t_4[__nm_ix(((__nm_btos(t_73)) as u64))].clone();
t_76 = (t_71).wrapping_add(t_75);
r_77 = (t_62).wrapping_add(t_76);
}
{ let __v = r_77; __nm_push("std.crypto.sha256_schedule", &mut t_4, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

fn k_std_crypto_sha256_schedule_c731fb30_u_kc7f98a8e__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_std_crypto_sha256_schedule_c731fb30_u_kc7f98a8e() -> Arc<Vec<u32>> { __nm_konst(5807948240824640750u64, "k_std_crypto_sha256_schedule_c731fb30_u_kc7f98a8e", k_std_crypto_sha256_schedule_c731fb30_u_kc7f98a8e__nm_init) }

