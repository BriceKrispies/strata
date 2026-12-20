#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_str_cyc_1::*;
use nmkp_std_utf8::*;
use nmkp_strata_types::*;

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
if (a0) != 0 {
r_0 = Arc::<str>::from("true");
} else {
r_0 = Arc::<str>::from("false");
}
return r_0;
}

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u32 = 0u32;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_56: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Arc::<str>::from("");
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.str");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_56 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_6(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_57 = k_std_char_code_b1b749bb(t_2);
t_58 = (&*(t_56))(t_57);
t_1 = __nm_cat(&*(t_1), &*(t_58));
t_3 = (t_3).wrapping_add(1u64);
}
t_59 = __nm_cat(&*(Arc::<str>::from("\"")), &*(t_1));
return __nm_cat(&*(t_59), &*(Arc::<str>::from("\"")));
}

pub fn k_strata_kernel_debug_str_366768f8_l_27(mut a0: Big) -> Arc<str> {
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut r_35: Big = Big::default();
let mut t_36: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<str> = Arc::<str>::from("");
let mut slf: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_28 = Big::S(16i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
t_30 = Arc::new(Vec::<Big>::new());
t_31 = Big::S(10i64);
t_32 = __nm_blt(a0.clone(), t_31);
if (t_32) != 0 {
t_33 = Big::S(48i64);
r_35 = __nm_badd(a0, t_33);
} else {
t_34 = Big::S(87i64);
r_35 = __nm_badd(a0, t_34);
}
t_36 = { let mut __t = t_30; let __v = r_35; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_36);
} else {
t_37 = Big::S(16i64);
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*(Arc::<str>::from("division by zero")));
} else {
}
t_38 = __nm_bediv(a0.clone(), t_37);
t_39 = (&*(slf.clone()))(t_38);
t_40 = Big::S(16i64);
if (__nm_beq(t_40.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*(Arc::<str>::from("division by zero")));
} else {
}
t_41 = __nm_bemod(a0, t_40);
t_42 = (&*(slf))(t_41);
r_43 = __nm_cat(&*(t_39), &*(t_42));
}
return r_43;
}

pub fn k_strata_kernel_debug_str_366768f8_l_6(mut a0: Big) -> Arc<str> {
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_44: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Arc<str> = Arc::<str>::from("");
t_7 = Big::S(0i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_55 = Arc::<str>::from("\\0");
} else {
t_9 = Big::S(9i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_54 = Arc::<str>::from("\\t");
} else {
t_11 = Big::S(10i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_53 = Arc::<str>::from("\\n");
} else {
t_13 = Big::S(13i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_52 = Arc::<str>::from("\\r");
} else {
t_15 = Big::S(92i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_51 = Arc::<str>::from("\\\\");
} else {
t_17 = Big::S(34i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
t_19 = Arc::new(Vec::<Big>::new());
t_20 = { let mut __t = t_19; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_21 = k_std_unicode_encode_7dd1ca56(t_20);
r_50 = __nm_cat(&*(Arc::<str>::from("\\")), &*(t_21));
} else {
t_22 = Big::S(32i64);
t_23 = __nm_blt(a0.clone(), t_22);
t_24 = Big::S(127i64);
t_25 = __nm_beq(a0.clone(), t_24);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
t_44 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_45 = (&*(t_44))(a0);
t_46 = __nm_cat(&*(Arc::<str>::from("\\u{")), &*(t_45));
r_49 = __nm_cat(&*(t_46), &*(Arc::<str>::from("}")));
} else {
t_47 = Arc::new(Vec::<Big>::new());
t_48 = { let mut __t = t_47; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_49 = k_std_unicode_encode_7dd1ca56(t_48);
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
}
r_55 = r_54;
}
return r_55;
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_0 = Arc::<str>::from("Read");
}
__nm_Tstrata_types_Action::C1 => {
r_0 = Arc::<str>::from("Create");
}
__nm_Tstrata_types_Action::C2 => {
r_0 = Arc::<str>::from("Update");
}
__nm_Tstrata_types_Action::C3 => {
r_0 = Arc::<str>::from("Delete");
}
__nm_Tstrata_types_Action::C4 => {
r_0 = Arc::<str>::from("Manage");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("FieldId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("IndexBound { ")), &*(Arc::<str>::from("value: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_Value_e585e563(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", inclusive: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_bool_a84b00b3(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("IndexPosition { ")), &*(Arc::<str>::from("value: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_Value_e585e563(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", id: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerAccountId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_14: u32 = 0u32;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_26: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_27: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_28: u32 = 0u32;
let mut v_29: u32 = 0u32;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_55: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_66: i64 = 0i64;
let mut v_67: u32 = 0u32;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut r_77: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Account { ")), &*(Arc::<str>::from("account: ")));
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_77 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("EntryByKey { ")), &*(Arc::<str>::from("account: ")));
t_7 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_4);
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", key: ")));
t_10 = k_strata_kernel_debug_str_366768f8(v_5);
t_11 = __nm_cat(&*(t_9), &*(t_10));
r_77 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("Entries { ")), &*(Arc::<str>::from("account: ")));
t_16 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_12);
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", after: ")));
t_19 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_20 = k_strata_kernel_debug_option_c8c442a3_u(t_19, v_13);
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", limit: ")));
t_23 = k_strata_kernel_debug_u32_b59a57a5(v_14);
t_24 = __nm_cat(&*(t_22), &*(t_23));
r_77 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
v_29 = __f4.clone();
t_30 = __nm_cat(&*(Arc::<str>::from("Ranked { ")), &*(Arc::<str>::from("unit: ")));
t_31 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_25);
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", scope: ")));
t_34 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_26);
t_35 = __nm_cat(&*(t_33), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", order: ")));
t_37 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_27);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", offset: ")));
t_40 = k_strata_kernel_debug_u32_b59a57a5(v_28);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", limit: ")));
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_29);
t_44 = __nm_cat(&*(t_42), &*(t_43));
r_77 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_45 = __f0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("UnitUsed { ")), &*(Arc::<str>::from("unit: ")));
t_47 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_45);
t_48 = __nm_cat(&*(t_46), &*(t_47));
r_77 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_49 = __f0.clone();
t_50 = __nm_cat(&*(Arc::<str>::from("PoolUsed { ")), &*(Arc::<str>::from("pool: ")));
t_51 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_49);
t_52 = __nm_cat(&*(t_50), &*(t_51));
r_77 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
t_56 = __nm_cat(&*(Arc::<str>::from("Limit { ")), &*(Arc::<str>::from("owner: ")));
t_57 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_53);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", unit: ")));
t_60 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_54);
t_61 = __nm_cat(&*(t_59), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", scope: ")));
t_63 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_55);
t_64 = __nm_cat(&*(t_62), &*(t_63));
r_77 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_77 = Arc::<str>::from("Limits");
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("Expiring { ")), &*(Arc::<str>::from("unit: ")));
t_69 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_65);
t_70 = __nm_cat(&*(t_68), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", cutoff: ")));
t_72 = k_strata_kernel_debug_i64_83d260ae(v_66);
t_73 = __nm_cat(&*(t_71), &*(t_72));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(", limit: ")));
t_75 = k_strata_kernel_debug_u32_b59a57a5(v_67);
t_76 = __nm_cat(&*(t_74), &*(t_75));
r_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = Arc::<str>::from("GreatestFirst");
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = Arc::<str>::from("LeastFirst");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<str> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Principal { ")), &*(Arc::<str>::from("principal: ")));
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_8 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Pool { ")), &*(Arc::<str>::from("pool: ")));
t_6 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerPoolName(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerScope(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerUnit(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ObjectTypeId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("PrincipalId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_u64_e56c4624(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("RecordId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Object(")), &*(t_1));
r_8 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = Arc::<str>::from("AnyObject");
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = Arc::<str>::from("Schema");
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = Arc::<str>::from("Members");
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("Ledger { ")), &*(Arc::<str>::from("unit: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<str> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>>) };
t_6 = k_strata_kernel_debug_option_1500d187_u(t_5, v_3);
t_7 = __nm_cat(&*(t_4), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_25: u32 = 0u32;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>>);
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_51: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_53: u8 = 0u8;
let mut v_54: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_55: u32 = 0u32;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>);
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: u8 = 0u8;
let mut v_83: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_84: u32 = 0u32;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>);
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut v_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut r_110: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("Record { ")), &*(Arc::<str>::from("object: ")));
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(&*(t_2), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", id: ")));
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_110 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
t_11 = __nm_cat(&*(Arc::<str>::from("ByField { ")), &*(Arc::<str>::from("object: ")));
t_12 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_8);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", field: ")));
t_15 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_9);
t_16 = __nm_cat(&*(t_14), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", value: ")));
t_18 = k_strata_kernel_debug_types_Value_e585e563(v_10);
t_19 = __nm_cat(&*(t_17), &*(t_18));
r_110 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_22 = __nm_cat(&*(Arc::<str>::from("AllOf(")), &*(t_21));
r_110 = __nm_cat(&*(t_22), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("PageOf { ")), &*(Arc::<str>::from("object: ")));
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", after: ")));
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<str> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>>) };
t_31 = k_strata_kernel_debug_option_0099c69c_u(t_30, v_24);
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", limit: ")));
t_34 = k_strata_kernel_debug_u32_b59a57a5(v_25);
t_35 = __nm_cat(&*(t_33), &*(t_34));
r_110 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = __nm_cat(&*(Arc::<str>::from("ByFields { ")), &*(Arc::<str>::from("object: ")));
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_36);
t_40 = __nm_cat(&*(t_38), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", fields: ")));
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_44 = k_strata_kernel_debug_map_44232892_u(t_42, t_43, v_37);
t_45 = __nm_cat(&*(t_41), &*(t_44));
r_110 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_46);
t_48 = __nm_cat(&*(Arc::<str>::from("Ledger(")), &*(t_47));
r_110 = __nm_cat(&*(t_48), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
v_53 = __f4.clone();
v_54 = __f5.clone();
v_55 = __f6.clone();
t_56 = __nm_cat(&*(Arc::<str>::from("IndexPage { ")), &*(Arc::<str>::from("object: ")));
t_57 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_49);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", field: ")));
t_60 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_50);
t_61 = __nm_cat(&*(t_59), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", lower: ")));
t_63 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_51);
t_64 = __nm_cat(&*(t_62), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(", upper: ")));
t_66 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_52);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", descending: ")));
t_69 = k_strata_kernel_debug_bool_a84b00b3(v_53);
t_70 = __nm_cat(&*(t_68), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", after: ")));
t_72 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<str> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>) };
t_73 = k_strata_kernel_debug_option_f6a40fe6_u(t_72, v_54);
t_74 = __nm_cat(&*(t_71), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", limit: ")));
t_76 = k_strata_kernel_debug_u32_b59a57a5(v_55);
t_77 = __nm_cat(&*(t_75), &*(t_76));
r_110 = __nm_cat(&*(t_77), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
v_80 = __f2.clone();
v_81 = __f3.clone();
v_82 = __f4.clone();
v_83 = __f5.clone();
v_84 = __f6.clone();
t_85 = __nm_cat(&*(Arc::<str>::from("PairPage { ")), &*(Arc::<str>::from("object: ")));
t_86 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_78);
t_87 = __nm_cat(&*(t_85), &*(t_86));
t_88 = __nm_cat(&*(t_87), &*(Arc::<str>::from(", field: ")));
t_89 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_79);
t_90 = __nm_cat(&*(t_88), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(", value: ")));
t_92 = k_strata_kernel_debug_types_Value_e585e563(v_80);
t_93 = __nm_cat(&*(t_91), &*(t_92));
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(", order: ")));
t_95 = k_strata_kernel_debug_str_366768f8(v_81);
t_96 = __nm_cat(&*(t_94), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(", descending: ")));
t_98 = k_strata_kernel_debug_bool_a84b00b3(v_82);
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", after: ")));
t_101 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<str> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>) };
t_102 = k_strata_kernel_debug_option_f6a40fe6_u(t_101, v_83);
t_103 = __nm_cat(&*(t_100), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(", limit: ")));
t_105 = k_strata_kernel_debug_u32_b59a57a5(v_84);
t_106 = __nm_cat(&*(t_104), &*(t_105));
r_110 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_kernel_debug_str_366768f8(v_107);
t_109 = __nm_cat(&*(Arc::<str>::from("Summary(")), &*(t_108));
r_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: i64 = 0i64;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_19 = Arc::<str>::from("Null");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Bool(")), &*(t_1));
r_19 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("Int(")), &*(t_4));
r_19 = __nm_cat(&*(t_5), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(&*(Arc::<str>::from("Str(")), &*(t_7));
r_19 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_debug_i64_83d260ae(v_9);
t_11 = __nm_cat(&*(Arc::<str>::from("Time(")), &*(t_10));
r_19 = __nm_cat(&*(t_11), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_12);
t_14 = __nm_cat(&*(Arc::<str>::from("Ref(")), &*(t_13));
r_19 = __nm_cat(&*(t_14), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_17 = k_strata_kernel_debug_array_0944478f_u(t_16, v_15);
t_18 = __nm_cat(&*(Arc::<str>::from("List(")), &*(t_17));
r_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

