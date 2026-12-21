#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_composite_MAX_COMPOSITE_FI_96d5a838(mut a0: u8) -> Big {
return Big::S(4i64);
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c(mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Result_bf6b37d9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstd_Tuple2_5a4c7d23 = Tstd_Tuple2_5a4c7d23::__nm_zero();
let mut t_21: Tstd_Tuple2_5a4c7d23 = Tstd_Tuple2_5a4c7d23::__nm_zero();
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_27: u8 = 0u8;
let mut r_28: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_30: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_33: Tstd_Tuple2_5a4c7d23 = Tstd_Tuple2_5a4c7d23::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_43: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
x_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(x_0.clone(), t_1);
if (t_2) != 0 {
t_3 = k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6();
t_4 = k_strata_kernel_composite_check_fields_3cb6f09c_k09fdec4b();
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_4);
r_43 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_5)) };
} else {
t_6 = k_strata_kernel_composite_MAX_COMPOSITE_FI_96d5a838(0u8);
t_7 = __nm_blt(t_6, x_0.clone());
if (t_7) != 0 {
t_8 = k_strata_kernel_composite_check_fields_3cb6f09c_kb8e805a3();
t_9 = k_strata_kernel_composite_check_fields_3cb6f09c_k22da8b17();
t_10 = __nm_bdec(x_0);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_composite_check_fields_3cb6f09c_k14e251ee();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_composite_MAX_COMPOSITE_FI_96d5a838(0u8);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_composite_check_fields_3cb6f09c_ka3ed1c73();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, t_18);
r_42 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_19)) };
} else {
t_20 = k_strata_kernel_composite_check_fields_3cb6f09c_k05122736();
t_21 = t_20;
t_23 = 0u64;
t_24 = (a0.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.composite.check_fields");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = a0[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_27 = k_std_set_has_f402d93c_u(t_26, t_21.f_1.clone(), t_22.clone());
{ let __nm_s = t_21.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
if (x_27) != 0 {
r_28 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_22.clone())) };
} else {
r_28 = k_strata_kernel_composite_check_fields_3cb6f09c_k5c9b9add();
}
r_30 = r_28;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_29 = __f0;
r_30 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = k_std_set_insert_7629e770_u(t_31, t_21.f_1, t_22);
t_21 = Tstd_Tuple2_5a4c7d23 { f_0: r_30, f_1: t_32 };
t_23 = (t_23).wrapping_add(1u64);
}
x_33 = t_21;
{ let __nm_s = x_33.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_41 = k_strata_kernel_composite_check_fields_3cb6f09c_k4ce2800b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_34 = __f0;
t_35 = k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6();
t_36 = k_strata_kernel_composite_check_fields_3cb6f09c_k28e25554();
t_37 = __nm_cat(t_36, &*{v_34.f_0});
t_38 = k_strata_kernel_composite_check_fields_3cb6f09c_ke063928e();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_intent_DomainError_new_996df661_u(t_35, t_39);
r_41 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
return r_43;
}

fn k_strata_kernel_composite_check_fields_3cb6f09c_k05122736__nm_init() -> Tstd_Tuple2_5a4c7d23 {
let mut t_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_1 = k_std_set_empty_2e508217();
return Tstd_Tuple2_5a4c7d23 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k05122736() -> Tstd_Tuple2_5a4c7d23 { __nm_konst(12888644451704984025u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k05122736", k_strata_kernel_composite_check_fields_3cb6f09c_k05122736__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k09fdec4b__nm_init() -> Arc<String> {
return Arc::new(String::from("a composite index names at least one field"));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k09fdec4b() -> Arc<String> { __nm_konst(1877771890216828544u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k09fdec4b", k_strata_kernel_composite_check_fields_3cb6f09c_k09fdec4b__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k14e251ee__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields is more than the "));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k14e251ee() -> Arc<String> { __nm_konst(7814431545302577181u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k14e251ee", k_strata_kernel_composite_check_fields_3cb6f09c_k14e251ee__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6() -> Tstrata_types_ErrorKind { __nm_konst(13600961682878834152u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6", k_strata_kernel_composite_check_fields_3cb6f09c_k1dd4fcd6__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k22da8b17__nm_init() -> Arc<String> {
return Arc::new(String::from("a composite index of "));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k22da8b17() -> Arc<String> { __nm_konst(13822459293942719635u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k22da8b17", k_strata_kernel_composite_check_fields_3cb6f09c_k22da8b17__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k28e25554__nm_init() -> Arc<String> {
return Arc::new(String::from("a composite index names "));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k28e25554() -> Arc<String> { __nm_konst(1487379667367910967u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k28e25554", k_strata_kernel_composite_check_fields_3cb6f09c_k28e25554__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k4ce2800b__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k4ce2800b() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(7954458982802178446u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k4ce2800b", k_strata_kernel_composite_check_fields_3cb6f09c_k4ce2800b__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_k5c9b9add__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_k5c9b9add() -> Tstd_Option_e67dac91 { __nm_konst(13209491528785095371u64, "k_strata_kernel_composite_check_fields_3cb6f09c_k5c9b9add", k_strata_kernel_composite_check_fields_3cb6f09c_k5c9b9add__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_ka3ed1c73__nm_init() -> Arc<String> {
return Arc::new(String::from(" allowed"));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_ka3ed1c73() -> Arc<String> { __nm_konst(17186876179071852659u64, "k_strata_kernel_composite_check_fields_3cb6f09c_ka3ed1c73", k_strata_kernel_composite_check_fields_3cb6f09c_ka3ed1c73__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_kb8e805a3__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_kb8e805a3() -> Tstrata_types_ErrorKind { __nm_konst(1966942176382822062u64, "k_strata_kernel_composite_check_fields_3cb6f09c_kb8e805a3", k_strata_kernel_composite_check_fields_3cb6f09c_kb8e805a3__nm_init) }

fn k_strata_kernel_composite_check_fields_3cb6f09c_ke063928e__nm_init() -> Arc<String> {
return Arc::new(String::from(" twice"));
}

pub fn k_strata_kernel_composite_check_fields_3cb6f09c_ke063928e() -> Arc<String> { __nm_konst(7066559783483814226u64, "k_strata_kernel_composite_check_fields_3cb6f09c_ke063928e", k_strata_kernel_composite_check_fields_3cb6f09c_ke063928e__nm_init) }

pub fn k_strata_kernel_composite_component_0284a2fd_u(mut a0: Tstrata_types_Value, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: u8 = 0u8;
let mut x_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_2: u8 = 0u8;
let mut r_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_4: i64 = 0i64;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_8: i64 = 0i64;
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_26: Big = Big::default();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_44: u8 = 0u8;
let mut t_45: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_49: u8 = 0u8;
let mut v_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_57: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_composite_rank_2493b706(a0.clone());
x_1 = { let mut __t = a1; let __v = t_0; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_58 = x_1;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0;
if (v_2) != 0 {
r_3 = { let mut __t = x_1; let __v = 1u8; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
} else {
r_3 = { let mut __t = x_1; let __v = 0u8; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
}
r_58 = r_3;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_4 = __f0;
r_58 = k_strata_kernel_composite_signed_c7ea6b47_u(v_4, x_1);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_composite_fold_35332b8d(v_5);
t_7 = k_std_str_bytes_33c0a508(t_6);
r_58 = k_strata_kernel_composite_escaped_814f5a8e_u(t_7, x_1);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_8 = __f0;
r_58 = k_strata_kernel_composite_signed_c7ea6b47_u(v_8, x_1);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_9 = __f0;
x_10 = v_9.f_0;
t_11 = Big::S(56i64);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_12 = ((__nm_btos(t_11)) as u64);
if ((((t_12) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_13 = (x_10).wrapping_shr((t_12) as u32);
t_14 = ((t_13) as u8);
t_15 = { let mut __t = x_1; let __v = t_14; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_16 = Big::S(48i64);
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_17 = ((__nm_btos(t_16)) as u64);
if ((((t_17) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_18 = (x_10).wrapping_shr((t_17) as u32);
t_19 = ((t_18) as u8);
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_21 = Big::S(40i64);
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_21.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_22 = ((__nm_btos(t_21)) as u64);
if ((((t_22) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_23 = (x_10).wrapping_shr((t_22) as u32);
t_24 = ((t_23) as u8);
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_26 = Big::S(32i64);
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_26.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_27 = ((__nm_btos(t_26)) as u64);
if ((((t_27) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_28 = (x_10).wrapping_shr((t_27) as u32);
t_29 = ((t_28) as u8);
t_30 = { let mut __t = t_25; let __v = t_29; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_31 = Big::S(24i64);
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_31.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_32 = ((__nm_btos(t_31)) as u64);
if ((((t_32) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_33 = (x_10).wrapping_shr((t_32) as u32);
t_34 = ((t_33) as u8);
t_35 = { let mut __t = t_30; let __v = t_34; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_36 = Big::S(16i64);
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_36.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_37 = ((__nm_btos(t_36)) as u64);
if ((((t_37) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_38 = (x_10).wrapping_shr((t_37) as u32);
t_39 = ((t_38) as u8);
t_40 = { let mut __t = t_35; let __v = t_39; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_41 = Big::S(8i64);
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_41.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_42 = ((__nm_btos(t_41)) as u64);
if ((((t_42) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_43 = (x_10).wrapping_shr((t_42) as u32);
t_44 = ((t_43) as u8);
t_45 = { let mut __t = t_40; let __v = t_44; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_46 = Big::S(0i64);
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_46.clone())))) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_47 = ((__nm_btos(t_46)) as u64);
if ((((t_47) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.component", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_48 = (x_10).wrapping_shr((t_47) as u32);
t_49 = ((t_48) as u8);
r_58 = { let mut __t = t_45; let __v = t_49; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_50 = __f0;
t_51 = x_1;
t_53 = 0u64;
t_54 = (v_50.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.composite.component");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = v_50[__nm_ix(t_53)].clone();
t_56 = { let mut __t = t_51; let __v = 1u8; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
t_51 = k_strata_kernel_composite_component_0284a2fd_u(t_52, t_56);
t_53 = (t_53).wrapping_add(1u64);
}
x_57 = t_51;
r_58 = { let mut __t = x_57; let __v = 0u8; __nm_push("strata.kernel.composite.component", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_58;
}

pub fn k_strata_kernel_composite_escaped_814f5a8e_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = a1;
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.composite.escaped");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = (((t_1) == (0u8)) as u8);
if (t_5) != 0 {
t_6 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.composite.escaped", &mut __t, __v); __t };
r_7 = { let mut __t = t_6; let __v = 255u8; __nm_push("strata.kernel.composite.escaped", &mut __t, __v); __t };
} else {
r_7 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.composite.escaped", &mut __t, __v); __t };
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = { let mut __t = x_8; let __v = 0u8; __nm_push("strata.kernel.composite.escaped", &mut __t, __v); __t };
return { let mut __t = t_9; let __v = 1u8; __nm_push("strata.kernel.composite.escaped", &mut __t, __v); __t };
}

pub fn k_strata_kernel_composite_fold_35332b8d(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(u32) -> Big> = (Arc::new(|_p0: u32| -> Big { __nm_trap() }) as Arc<dyn Fn(u32) -> Big>);
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
t_0 = k_std_str_chars_34ebed42(a0);
t_3 = { (Arc::new(move |_a0: u32| -> Big { k_strata_kernel_composite_fold_35332b8d_l_1(_a0) }) as Arc<dyn Fn(u32) -> Big>) };
t_4 = Arc::new(Vec::<Big>::new());
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.composite.fold");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(t_3.clone()))(t_0[__nm_ix(t_5)].clone()); __nm_push("strata.kernel.composite.fold", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
return k_std_unicode_encode_7dd1ca56(t_4);
}

pub fn k_strata_kernel_composite_fold_35332b8d_l_1(mut a0: u32) -> Big {
let mut t_2: u32 = 0u32;
t_2 = k_strata_kernel_composite_fold_char_f994ba0d(a0);
return k_std_char_code_b1b749bb(t_2);
}

pub fn k_strata_kernel_composite_fold_char_f994ba0d(mut a0: u32) -> u32 {
let mut x_0: u32 = 0u32;
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_101: Arc<dyn Fn(Big) -> u32> = (Arc::new(|_p0: Big| -> u32 { __nm_trap() }) as Arc<dyn Fn(Big) -> u32>);
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut x_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: u8 = 0u8;
let mut t_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: u32 = 0u32;
let mut r_112: u32 = 0u32;
x_0 = a0;
x_1 = k_strata_kernel_composite_fold_char_f994ba0d_k9d854da8();
x_101 = { let __c0 = x_1; (Arc::new(move |_a0: Big| -> u32 { k_strata_kernel_composite_fold_char_f994ba0d_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u32>) };
t_102 = Big::S(0i64);
t_103 = Big::S(1484i64);
x_104 = k_strata_kernel_composite_fold_char_loop0_5692f4d3_u(x_101.clone(), x_0, t_102, t_103);
t_105 = Big::S(0i64);
t_106 = __nm_blt(x_104.clone(), t_105);
if (t_106) != 0 {
r_112 = a0;
} else {
t_107 = Big::S(12i64);
t_108 = __nm_bmul(x_104, t_107);
t_109 = Big::S(6i64);
t_110 = __nm_badd(t_108, t_109);
t_111 = (&*(x_101))(t_110);
if ((((((t_111) >= (55296u32)) as u8)) & ((((((t_111) <= (57343u32)) as u8)) | ((((t_111) > (1114111u32)) as u8)))))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("char: not a Unicode scalar value"))});
} else {
}
r_112 = t_111;
}
return r_112;
}

fn k_strata_kernel_composite_fold_char_f994ba0d_k9d854da8__nm_init() -> Arc<String> {
return Arc::new(String::from("00004100006100004200006200004300006300004400006400004500006500004600006600004700006700004800006800004900006900004a00006a00004b00006b00004c00006c00004d00006d00004e00006e00004f00006f00005000007000005100007100005200007200005300007300005400007400005500007500005600007600005700007700005800007800005900007900005a00007a0000b50003bc0000c00000e00000c10000e10000c20000e20000c30000e30000c40000e40000c50000e50000c60000e60000c70000e70000c80000e80000c90000e90000ca0000ea0000cb0000eb0000cc0000ec0000cd0000ed0000ce0000ee0000cf0000ef0000d00000f00000d10000f10000d20000f20000d30000f30000d40000f40000d50000f50000d60000f60000d80000f80000d90000f90000da0000fa0000db0000fb0000dc0000fc0000dd0000fd0000de0000fe00010000010100010200010300010400010500010600010700010800010900010a00010b00010c00010d00010e00010f00011000011100011200011300011400011500011600011700011800011900011a00011b00011c00011d00011e00011f00012000012100012200012300012400012500012600012700012800012900012a00012b00012c00012d00012e00012f00013200013300013400013500013600013700013900013a00013b00013c00013d00013e00013f00014000014100014200014300014400014500014600014700014800014a00014b00014c00014d00014e00014f00015000015100015200015300015400015500015600015700015800015900015a00015b00015c00015d00015e00015f00016000016100016200016300016400016500016600016700016800016900016a00016b00016c00016d00016e00016f0001700001710001720001730001740001750001760001770001780000ff00017900017a00017b00017c00017d00017e00017f00007300018100025300018200018300018400018500018600025400018700018800018900025600018a00025700018b00018c00018e0001dd00018f00025900019000025b00019100019200019300026000019400026300019600026900019700026800019800019900019c00026f00019d00027200019f0002750001a00001a10001a20001a30001a40001a50001a60002800001a70001a80001a90002830001ac0001ad0001ae0002880001af0001b00001b100028a0001b200028b0001b30001b40001b50001b60001b70002920001b80001b90001bc0001bd0001c40001c60001c50001c60001c70001c90001c80001c90001ca0001cc0001cb0001cc0001cd0001ce0001cf0001d00001d10001d20001d30001d40001d50001d60001d70001d80001d90001da0001db0001dc0001de0001df0001e00001e10001e20001e30001e40001e50001e60001e70001e80001e90001ea0001eb0001ec0001ed0001ee0001ef0001f10001f30001f20001f30001f40001f50001f60001950001f70001bf0001f80001f90001fa0001fb0001fc0001fd0001fe0001ff00020000020100020200020300020400020500020600020700020800020900020a00020b00020c00020d00020e00020f00021000021100021200021300021400021500021600021700021800021900021a00021b00021c00021d00021e00021f00022000019e00022200022300022400022500022600022700022800022900022a00022b00022c00022d00022e00022f00023000023100023200023300023a002c6500023b00023c00023d00019a00023e002c6600024100024200024300018000024400028900024500028c00024600024700024800024900024a00024b00024c00024d00024e00024f0003450003b900037000037100037200037300037600037700037f0003f30003860003ac0003880003ad0003890003ae00038a0003af00038c0003cc00038e0003cd00038f0003ce0003910003b10003920003b20003930003b30003940003b40003950003b50003960003b60003970003b70003980003b80003990003b900039a0003ba00039b0003bb00039c0003bc00039d0003bd00039e0003be00039f0003bf0003a00003c00003a10003c10003a30003c30003a40003c40003a50003c50003a60003c60003a70003c70003a80003c80003a90003c90003aa0003ca0003ab0003cb0003c20003c30003cf0003d70003d00003b20003d10003b80003d50003c60003d60003c00003d80003d90003da0003db0003dc0003dd0003de0003df0003e00003e10003e20003e30003e40003e50003e60003e70003e80003e90003ea0003eb0003ec0003ed0003ee0003ef0003f00003ba0003f10003c10003f40003b80003f50003b50003f70003f80003f90003f20003fa0003fb0003fd00037b0003fe00037c0003ff00037d00040000045000040100045100040200045200040300045300040400045400040500045500040600045600040700045700040800045800040900045900040a00045a00040b00045b00040c00045c00040d00045d00040e00045e00040f00045f00041000043000041100043100041200043200041300043300041400043400041500043500041600043600041700043700041800043800041900043900041a00043a00041b00043b00041c00043c00041d00043d00041e00043e00041f00043f00042000044000042100044100042200044200042300044300042400044400042500044500042600044600042700044700042800044800042900044900042a00044a00042b00044b00042c00044c00042d00044d00042e00044e00042f00044f00046000046100046200046300046400046500046600046700046800046900046a00046b00046c00046d00046e00046f00047000047100047200047300047400047500047600047700047800047900047a00047b00047c00047d00047e00047f00048000048100048a00048b00048c00048d00048e00048f00049000049100049200049300049400049500049600049700049800049900049a00049b00049c00049d00049e00049f0004a00004a10004a20004a30004a40004a50004a60004a70004a80004a90004aa0004ab0004ac0004ad0004ae0004af0004b00004b10004b20004b30004b40004b50004b60004b70004b80004b90004ba0004bb0004bc0004bd0004be0004bf0004c00004cf0004c10004c20004c30004c40004c50004c60004c70004c80004c90004ca0004cb0004cc0004cd0004ce0004d00004d10004d20004d30004d40004d50004d60004d70004d80004d90004da0004db0004dc0004dd0004de0004df0004e00004e10004e20004e30004e40004e50004e60004e70004e80004e90004ea0004eb0004ec0004ed0004ee0004ef0004f00004f10004f20004f30004f40004f50004f60004f70004f80004f90004fa0004fb0004fc0004fd0004fe0004ff00050000050100050200050300050400050500050600050700050800050900050a00050b00050c00050d00050e00050f00051000051100051200051300051400051500051600051700051800051900051a00051b00051c00051d00051e00051f00052000052100052200052300052400052500052600052700052800052900052a00052b00052c00052d00052e00052f00053100056100053200056200053300056300053400056400053500056500053600056600053700056700053800056800053900056900053a00056a00053b00056b00053c00056c00053d00056d00053e00056e00053f00056f00054000057000054100057100054200057200054300057300054400057400054500057500054600057600054700057700054800057800054900057900054a00057a00054b00057b00054c00057c00054d00057d00054e00057e00054f00057f0005500005800005510005810005520005820005530005830005540005840005550005850005560005860010a0002d000010a1002d010010a2002d020010a3002d030010a4002d040010a5002d050010a6002d060010a7002d070010a8002d080010a9002d090010aa002d0a0010ab002d0b0010ac002d0c0010ad002d0d0010ae002d0e0010af002d0f0010b0002d100010b1002d110010b2002d120010b3002d130010b4002d140010b5002d150010b6002d160010b7002d170010b8002d180010b9002d190010ba002d1a0010bb002d1b0010bc002d1c0010bd002d1d0010be002d1e0010bf002d1f0010c0002d200010c1002d210010c2002d220010c3002d230010c4002d240010c5002d250010c7002d270010cd002d2d0013f80013f00013f90013f10013fa0013f20013fb0013f30013fc0013f40013fd0013f5001c80000432001c81000434001c8200043e001c83000441001c84000442001c85000442001c8600044a001c87000463001c8800a64b001c89001c8a001c900010d0001c910010d1001c920010d2001c930010d3001c940010d4001c950010d5001c960010d6001c970010d7001c980010d8001c990010d9001c9a0010da001c9b0010db001c9c0010dc001c9d0010dd001c9e0010de001c9f0010df001ca00010e0001ca10010e1001ca20010e2001ca30010e3001ca40010e4001ca50010e5001ca60010e6001ca70010e7001ca80010e8001ca90010e9001caa0010ea001cab0010eb001cac0010ec001cad0010ed001cae0010ee001caf0010ef001cb00010f0001cb10010f1001cb20010f2001cb30010f3001cb40010f4001cb50010f5001cb60010f6001cb70010f7001cb80010f8001cb90010f9001cba0010fa001cbd0010fd001cbe0010fe001cbf0010ff001e00001e01001e02001e03001e04001e05001e06001e07001e08001e09001e0a001e0b001e0c001e0d001e0e001e0f001e10001e11001e12001e13001e14001e15001e16001e17001e18001e19001e1a001e1b001e1c001e1d001e1e001e1f001e20001e21001e22001e23001e24001e25001e26001e27001e28001e29001e2a001e2b001e2c001e2d001e2e001e2f001e30001e31001e32001e33001e34001e35001e36001e37001e38001e39001e3a001e3b001e3c001e3d001e3e001e3f001e40001e41001e42001e43001e44001e45001e46001e47001e48001e49001e4a001e4b001e4c001e4d001e4e001e4f001e50001e51001e52001e53001e54001e55001e56001e57001e58001e59001e5a001e5b001e5c001e5d001e5e001e5f001e60001e61001e62001e63001e64001e65001e66001e67001e68001e69001e6a001e6b001e6c001e6d001e6e001e6f001e70001e71001e72001e73001e74001e75001e76001e77001e78001e79001e7a001e7b001e7c001e7d001e7e001e7f001e80001e81001e82001e83001e84001e85001e86001e87001e88001e89001e8a001e8b001e8c001e8d001e8e001e8f001e90001e91001e92001e93001e94001e95001e9b001e61001e9e0000df001ea0001ea1001ea2001ea3001ea4001ea5001ea6001ea7001ea8001ea9001eaa001eab001eac001ead001eae001eaf001eb0001eb1001eb2001eb3001eb4001eb5001eb6001eb7001eb8001eb9001eba001ebb001ebc001ebd001ebe001ebf001ec0001ec1001ec2001ec3001ec4001ec5001ec6001ec7001ec8001ec9001eca001ecb001ecc001ecd001ece001ecf001ed0001ed1001ed2001ed3001ed4001ed5001ed6001ed7001ed8001ed9001eda001edb001edc001edd001ede001edf001ee0001ee1001ee2001ee3001ee4001ee5001ee6001ee7001ee8001ee9001eea001eeb001eec001eed001eee001eef001ef0001ef1001ef2001ef3001ef4001ef5001ef6001ef7001ef8001ef9001efa001efb001efc001efd001efe001eff001f08001f00001f09001f01001f0a001f02001f0b001f03001f0c001f04001f0d001f05001f0e001f06001f0f001f07001f18001f10001f19001f11001f1a001f12001f1b001f13001f1c001f14001f1d001f15001f28001f20001f29001f21001f2a001f22001f2b001f23001f2c001f24001f2d001f25001f2e001f26001f2f001f27001f38001f30001f39001f31001f3a001f32001f3b001f33001f3c001f34001f3d001f35001f3e001f36001f3f001f37001f48001f40001f49001f41001f4a001f42001f4b001f43001f4c001f44001f4d001f45001f59001f51001f5b001f53001f5d001f55001f5f001f57001f68001f60001f69001f61001f6a001f62001f6b001f63001f6c001f64001f6d001f65001f6e001f66001f6f001f67001f88001f80001f89001f81001f8a001f82001f8b001f83001f8c001f84001f8d001f85001f8e001f86001f8f001f87001f98001f90001f99001f91001f9a001f92001f9b001f93001f9c001f94001f9d001f95001f9e001f96001f9f001f97001fa8001fa0001fa9001fa1001faa001fa2001fab001fa3001fac001fa4001fad001fa5001fae001fa6001faf001fa7001fb8001fb0001fb9001fb1001fba001f70001fbb001f71001fbc001fb3001fbe0003b9001fc8001f72001fc9001f73001fca001f74001fcb001f75001fcc001fc3001fd3000390001fd8001fd0001fd9001fd1001fda001f76001fdb001f77001fe30003b0001fe8001fe0001fe9001fe1001fea001f7a001feb001f7b001fec001fe5001ff8001f78001ff9001f79001ffa001f7c001ffb001f7d001ffc001ff30021260003c900212a00006b00212b0000e500213200214e00216000217000216100217100216200217200216300217300216400217400216500217500216600217600216700217700216800217800216900217900216a00217a00216b00217b00216c00217c00216d00217d00216e00217e00216f00217f0021830021840024b60024d00024b70024d10024b80024d20024b90024d30024ba0024d40024bb0024d50024bc0024d60024bd0024d70024be0024d80024bf0024d90024c00024da0024c10024db0024c20024dc0024c30024dd0024c40024de0024c50024df0024c60024e00024c70024e10024c80024e20024c90024e30024ca0024e40024cb0024e50024cc0024e60024cd0024e70024ce0024e80024cf0024e9002c00002c30002c01002c31002c02002c32002c03002c33002c04002c34002c05002c35002c06002c36002c07002c37002c08002c38002c09002c39002c0a002c3a002c0b002c3b002c0c002c3c002c0d002c3d002c0e002c3e002c0f002c3f002c10002c40002c11002c41002c12002c42002c13002c43002c14002c44002c15002c45002c16002c46002c17002c47002c18002c48002c19002c49002c1a002c4a002c1b002c4b002c1c002c4c002c1d002c4d002c1e002c4e002c1f002c4f002c20002c50002c21002c51002c22002c52002c23002c53002c24002c54002c25002c55002c26002c56002c27002c57002c28002c58002c29002c59002c2a002c5a002c2b002c5b002c2c002c5c002c2d002c5d002c2e002c5e002c2f002c5f002c60002c61002c6200026b002c63001d7d002c6400027d002c67002c68002c69002c6a002c6b002c6c002c6d000251002c6e000271002c6f000250002c70000252002c72002c73002c75002c76002c7e00023f002c7f000240002c80002c81002c82002c83002c84002c85002c86002c87002c88002c89002c8a002c8b002c8c002c8d002c8e002c8f002c90002c91002c92002c93002c94002c95002c96002c97002c98002c99002c9a002c9b002c9c002c9d002c9e002c9f002ca0002ca1002ca2002ca3002ca4002ca5002ca6002ca7002ca8002ca9002caa002cab002cac002cad002cae002caf002cb0002cb1002cb2002cb3002cb4002cb5002cb6002cb7002cb8002cb9002cba002cbb002cbc002cbd002cbe002cbf002cc0002cc1002cc2002cc3002cc4002cc5002cc6002cc7002cc8002cc9002cca002ccb002ccc002ccd002cce002ccf002cd0002cd1002cd2002cd3002cd4002cd5002cd6002cd7002cd8002cd9002cda002cdb002cdc002cdd002cde002cdf002ce0002ce1002ce2002ce3002ceb002cec002ced002cee002cf2002cf300a64000a64100a64200a64300a64400a64500a64600a64700a64800a64900a64a00a64b00a64c00a64d00a64e00a64f00a65000a65100a65200a65300a65400a65500a65600a65700a65800a65900a65a00a65b00a65c00a65d00a65e00a65f00a66000a66100a66200a66300a66400a66500a66600a66700a66800a66900a66a00a66b00a66c00a66d00a68000a68100a68200a68300a68400a68500a68600a68700a68800a68900a68a00a68b00a68c00a68d00a68e00a68f00a69000a69100a69200a69300a69400a69500a69600a69700a69800a69900a69a00a69b00a72200a72300a72400a72500a72600a72700a72800a72900a72a00a72b00a72c00a72d00a72e00a72f00a73200a73300a73400a73500a73600a73700a73800a73900a73a00a73b00a73c00a73d00a73e00a73f00a74000a74100a74200a74300a74400a74500a74600a74700a74800a74900a74a00a74b00a74c00a74d00a74e00a74f00a75000a75100a75200a75300a75400a75500a75600a75700a75800a75900a75a00a75b00a75c00a75d00a75e00a75f00a76000a76100a76200a76300a76400a76500a76600a76700a76800a76900a76a00a76b00a76c00a76d00a76e00a76f00a77900a77a00a77b00a77c00a77d001d7900a77e00a77f00a78000a78100a78200a78300a78400a78500a78600a78700a78b00a78c00a78d00026500a79000a79100a79200a79300a79600a79700a79800a79900a79a00a79b00a79c00a79d00a79e00a79f00a7a000a7a100a7a200a7a300a7a400a7a500a7a600a7a700a7a800a7a900a7aa00026600a7ab00025c00a7ac00026100a7ad00026c00a7ae00026a00a7b000029e00a7b100028700a7b200029d00a7b300ab5300a7b400a7b500a7b600a7b700a7b800a7b900a7ba00a7bb00a7bc00a7bd00a7be00a7bf00a7c000a7c100a7c200a7c300a7c400a79400a7c500028200a7c6001d8e00a7c700a7c800a7c900a7ca00a7cb00026400a7cc00a7cd00a7d000a7d100a7d600a7d700a7d800a7d900a7da00a7db00a7dc00019b00a7f500a7f600ab700013a000ab710013a100ab720013a200ab730013a300ab740013a400ab750013a500ab760013a600ab770013a700ab780013a800ab790013a900ab7a0013aa00ab7b0013ab00ab7c0013ac00ab7d0013ad00ab7e0013ae00ab7f0013af00ab800013b000ab810013b100ab820013b200ab830013b300ab840013b400ab850013b500ab860013b600ab870013b700ab880013b800ab890013b900ab8a0013ba00ab8b0013bb00ab8c0013bc00ab8d0013bd00ab8e0013be00ab8f0013bf00ab900013c000ab910013c100ab920013c200ab930013c300ab940013c400ab950013c500ab960013c600ab970013c700ab980013c800ab990013c900ab9a0013ca00ab9b0013cb00ab9c0013cc00ab9d0013cd00ab9e0013ce00ab9f0013cf00aba00013d000aba10013d100aba20013d200aba30013d300aba40013d400aba50013d500aba60013d600aba70013d700aba80013d800aba90013d900abaa0013da00abab0013db00abac0013dc00abad0013dd00abae0013de00abaf0013df00abb00013e000abb10013e100abb20013e200abb30013e300abb40013e400abb50013e500abb60013e600abb70013e700abb80013e800abb90013e900abba0013ea00abbb0013eb00abbc0013ec00abbd0013ed00abbe0013ee00abbf0013ef00fb0500fb0600ff2100ff4100ff2200ff4200ff2300ff4300ff2400ff4400ff2500ff4500ff2600ff4600ff2700ff4700ff2800ff4800ff2900ff4900ff2a00ff4a00ff2b00ff4b00ff2c00ff4c00ff2d00ff4d00ff2e00ff4e00ff2f00ff4f00ff3000ff5000ff3100ff5100ff3200ff5200ff3300ff5300ff3400ff5400ff3500ff5500ff3600ff5600ff3700ff5700ff3800ff5800ff3900ff5900ff3a00ff5a01040001042801040101042901040201042a01040301042b01040401042c01040501042d01040601042e01040701042f01040801043001040901043101040a01043201040b01043301040c01043401040d01043501040e01043601040f01043701041001043801041101043901041201043a01041301043b01041401043c01041501043d01041601043e01041701043f01041801044001041901044101041a01044201041b01044301041c01044401041d01044501041e01044601041f01044701042001044801042101044901042201044a01042301044b01042401044c01042501044d01042601044e01042701044f0104b00104d80104b10104d90104b20104da0104b30104db0104b40104dc0104b50104dd0104b60104de0104b70104df0104b80104e00104b90104e10104ba0104e20104bb0104e30104bc0104e40104bd0104e50104be0104e60104bf0104e70104c00104e80104c10104e90104c20104ea0104c30104eb0104c40104ec0104c50104ed0104c60104ee0104c70104ef0104c80104f00104c90104f10104ca0104f20104cb0104f30104cc0104f40104cd0104f50104ce0104f60104cf0104f70104d00104f80104d10104f90104d20104fa0104d30104fb01057001059701057101059801057201059901057301059a01057401059b01057501059c01057601059d01057701059e01057801059f0105790105a001057a0105a101057c0105a301057d0105a401057e0105a501057f0105a60105800105a70105810105a80105820105a90105830105aa0105840105ab0105850105ac0105860105ad0105870105ae0105880105af0105890105b001058a0105b101058c0105b301058d0105b401058e0105b501058f0105b60105900105b70105910105b80105920105b90105940105bb0105950105bc010c80010cc0010c81010cc1010c82010cc2010c83010cc3010c84010cc4010c85010cc5010c86010cc6010c87010cc7010c88010cc8010c89010cc9010c8a010cca010c8b010ccb010c8c010ccc010c8d010ccd010c8e010cce010c8f010ccf010c90010cd0010c91010cd1010c92010cd2010c93010cd3010c94010cd4010c95010cd5010c96010cd6010c97010cd7010c98010cd8010c99010cd9010c9a010cda010c9b010cdb010c9c010cdc010c9d010cdd010c9e010cde010c9f010cdf010ca0010ce0010ca1010ce1010ca2010ce2010ca3010ce3010ca4010ce4010ca5010ce5010ca6010ce6010ca7010ce7010ca8010ce8010ca9010ce9010caa010cea010cab010ceb010cac010cec010cad010ced010cae010cee010caf010cef010cb0010cf0010cb1010cf1010cb2010cf2010d50010d70010d51010d71010d52010d72010d53010d73010d54010d74010d55010d75010d56010d76010d57010d77010d58010d78010d59010d79010d5a010d7a010d5b010d7b010d5c010d7c010d5d010d7d010d5e010d7e010d5f010d7f010d60010d80010d61010d81010d62010d82010d63010d83010d64010d84010d65010d850118a00118c00118a10118c10118a20118c20118a30118c30118a40118c40118a50118c50118a60118c60118a70118c70118a80118c80118a90118c90118aa0118ca0118ab0118cb0118ac0118cc0118ad0118cd0118ae0118ce0118af0118cf0118b00118d00118b10118d10118b20118d20118b30118d30118b40118d40118b50118d50118b60118d60118b70118d70118b80118d80118b90118d90118ba0118da0118bb0118db0118bc0118dc0118bd0118dd0118be0118de0118bf0118df016e40016e60016e41016e61016e42016e62016e43016e63016e44016e64016e45016e65016e46016e66016e47016e67016e48016e68016e49016e69016e4a016e6a016e4b016e6b016e4c016e6c016e4d016e6d016e4e016e6e016e4f016e6f016e50016e70016e51016e71016e52016e72016e53016e73016e54016e74016e55016e75016e56016e76016e57016e77016e58016e78016e59016e79016e5a016e7a016e5b016e7b016e5c016e7c016e5d016e7d016e5e016e7e016e5f016e7f01e90001e92201e90101e92301e90201e92401e90301e92501e90401e92601e90501e92701e90601e92801e90701e92901e90801e92a01e90901e92b01e90a01e92c01e90b01e92d01e90c01e92e01e90d01e92f01e90e01e93001e90f01e93101e91001e93201e91101e93301e91201e93401e91301e93501e91401e93601e91501e93701e91601e93801e91701e93901e91801e93a01e91901e93b01e91a01e93c01e91b01e93d01e91c01e93e01e91d01e93f01e91e01e94001e91f01e94101e92001e94201e92101e943"));
}

pub fn k_strata_kernel_composite_fold_char_f994ba0d_k9d854da8() -> Arc<String> { __nm_konst(14611598683702550176u64, "k_strata_kernel_composite_fold_char_f994ba0d_k9d854da8", k_strata_kernel_composite_fold_char_f994ba0d_k9d854da8__nm_init) }

pub fn k_strata_kernel_composite_fold_char_f994ba0d_l_2(mut cp_3: Arc<String>, mut a0: Big) -> u32 {
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut x_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut t_16: u32 = 0u32;
let mut t_17: Big = Big::default();
let mut t_18: u32 = 0u32;
let mut t_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
let mut t_32: u32 = 0u32;
let mut t_33: u32 = 0u32;
let mut t_34: Big = Big::default();
let mut t_35: u32 = 0u32;
let mut t_36: u32 = 0u32;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut x_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
let mut t_49: u32 = 0u32;
let mut t_50: u32 = 0u32;
let mut t_51: Big = Big::default();
let mut t_52: u32 = 0u32;
let mut t_53: u32 = 0u32;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut x_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: Big = Big::default();
let mut t_69: u32 = 0u32;
let mut t_70: u32 = 0u32;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut x_74: u8 = 0u8;
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut r_82: u8 = 0u8;
let mut t_83: u32 = 0u32;
let mut t_84: u32 = 0u32;
let mut t_85: Big = Big::default();
let mut t_86: u32 = 0u32;
let mut t_87: u32 = 0u32;
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut x_91: u8 = 0u8;
let mut t_92: Big = Big::default();
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: Big = Big::default();
let mut t_96: u8 = 0u8;
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut r_99: u8 = 0u8;
let mut t_100: u32 = 0u32;
t_4 = Big::S(0i64);
t_5 = __nm_badd(a0.clone(), t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_7 = __nm_sbat(&*{cp_3.clone()}, ((__nm_btos(t_5)) as u64));
t_8 = Big::S(58i64);
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as u8);
t_10 = (((x_7) < (t_9)) as u8);
if (t_10) != 0 {
t_11 = Big::S(48i64);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_12 = ((__nm_btos(t_11)) as u8);
r_15 = (x_7).wrapping_sub(t_12);
} else {
t_13 = Big::S(87i64);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as u8);
r_15 = (x_7).wrapping_sub(t_14);
}
t_16 = ((r_15) as u32);
t_17 = Big::S(16i64);
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as u32);
t_19 = (t_16).wrapping_mul(t_18);
t_20 = Big::S(1i64);
t_21 = __nm_badd(a0.clone(), t_20);
t_22 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_23 = __nm_sbat(&*{cp_3.clone()}, ((__nm_btos(t_21)) as u64));
t_24 = Big::S(58i64);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_25 = ((__nm_btos(t_24)) as u8);
t_26 = (((x_23) < (t_25)) as u8);
if (t_26) != 0 {
t_27 = Big::S(48i64);
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_27.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_28 = ((__nm_btos(t_27)) as u8);
r_31 = (x_23).wrapping_sub(t_28);
} else {
t_29 = Big::S(87i64);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_30 = ((__nm_btos(t_29)) as u8);
r_31 = (x_23).wrapping_sub(t_30);
}
t_32 = ((r_31) as u32);
t_33 = (t_19).wrapping_add(t_32);
t_34 = Big::S(16i64);
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_35 = ((__nm_btos(t_34)) as u32);
t_36 = (t_33).wrapping_mul(t_35);
t_37 = Big::S(2i64);
t_38 = __nm_badd(a0.clone(), t_37);
t_39 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_40 = __nm_sbat(&*{cp_3.clone()}, ((__nm_btos(t_38)) as u64));
t_41 = Big::S(58i64);
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_41.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_42 = ((__nm_btos(t_41)) as u8);
t_43 = (((x_40) < (t_42)) as u8);
if (t_43) != 0 {
t_44 = Big::S(48i64);
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_44.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_45 = ((__nm_btos(t_44)) as u8);
r_48 = (x_40).wrapping_sub(t_45);
} else {
t_46 = Big::S(87i64);
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_46.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_47 = ((__nm_btos(t_46)) as u8);
r_48 = (x_40).wrapping_sub(t_47);
}
t_49 = ((r_48) as u32);
t_50 = (t_36).wrapping_add(t_49);
t_51 = Big::S(16i64);
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_51.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_52 = ((__nm_btos(t_51)) as u32);
t_53 = (t_50).wrapping_mul(t_52);
t_54 = Big::S(3i64);
t_55 = __nm_badd(a0.clone(), t_54);
t_56 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_55.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_57 = __nm_sbat(&*{cp_3.clone()}, ((__nm_btos(t_55)) as u64));
t_58 = Big::S(58i64);
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_58.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_59 = ((__nm_btos(t_58)) as u8);
t_60 = (((x_57) < (t_59)) as u8);
if (t_60) != 0 {
t_61 = Big::S(48i64);
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_61.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_62 = ((__nm_btos(t_61)) as u8);
r_65 = (x_57).wrapping_sub(t_62);
} else {
t_63 = Big::S(87i64);
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_63.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_64 = ((__nm_btos(t_63)) as u8);
r_65 = (x_57).wrapping_sub(t_64);
}
t_66 = ((r_65) as u32);
t_67 = (t_53).wrapping_add(t_66);
t_68 = Big::S(16i64);
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_68.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_69 = ((__nm_btos(t_68)) as u32);
t_70 = (t_67).wrapping_mul(t_69);
t_71 = Big::S(4i64);
t_72 = __nm_badd(a0.clone(), t_71);
t_73 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_ble(t_73, t_72.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_74 = __nm_sbat(&*{cp_3.clone()}, ((__nm_btos(t_72)) as u64));
t_75 = Big::S(58i64);
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_75.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_76 = ((__nm_btos(t_75)) as u8);
t_77 = (((x_74) < (t_76)) as u8);
if (t_77) != 0 {
t_78 = Big::S(48i64);
if (((__nm_blt(t_78.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_78.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_79 = ((__nm_btos(t_78)) as u8);
r_82 = (x_74).wrapping_sub(t_79);
} else {
t_80 = Big::S(87i64);
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_80.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_81 = ((__nm_btos(t_80)) as u8);
r_82 = (x_74).wrapping_sub(t_81);
}
t_83 = ((r_82) as u32);
t_84 = (t_70).wrapping_add(t_83);
t_85 = Big::S(16i64);
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_85.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_86 = ((__nm_btos(t_85)) as u32);
t_87 = (t_84).wrapping_mul(t_86);
t_88 = Big::S(5i64);
t_89 = __nm_badd(a0, t_88);
t_90 = __nm_bofu(((__nm_sblen(&*{cp_3.clone()})) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_91 = __nm_sbat(&*{cp_3}, ((__nm_btos(t_89)) as u64));
t_92 = Big::S(58i64);
if (((__nm_blt(t_92.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_92.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_93 = ((__nm_btos(t_92)) as u8);
t_94 = (((x_91) < (t_93)) as u8);
if (t_94) != 0 {
t_95 = Big::S(48i64);
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_95.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_96 = ((__nm_btos(t_95)) as u8);
r_99 = (x_91).wrapping_sub(t_96);
} else {
t_97 = Big::S(87i64);
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_97.clone())))) != 0 {
__nm_fail("strata.kernel.composite.fold_char", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_98 = ((__nm_btos(t_97)) as u8);
r_99 = (x_91).wrapping_sub(t_98);
}
t_100 = ((r_99) as u32);
return (t_87).wrapping_add(t_100);
}

pub fn k_strata_kernel_composite_fold_char_loop0_5692f4d3_u(mut a0: Arc<dyn Fn(Big) -> u32>, mut a1: u32, mut a2: Big, mut a3: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: u32 = 0u32;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut r_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Big) -> u32> = (Arc::new(|_p0: Big| -> u32 { __nm_trap() }) as Arc<dyn Fn(Big) -> u32>);
let mut tcp_a1: u32 = 0u32;
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.kernel.composite.fold_char/loop0");
t_0 = __nm_blt(a2.clone(), a3.clone());
if (t_0) != 0 {
t_1 = __nm_badd(a2.clone(), a3.clone());
t_2 = Big::S(2i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.composite.fold_char/loop0", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_3 = __nm_bediv(t_1, t_2);
t_4 = Big::S(12i64);
t_5 = __nm_bmul(x_3.clone(), t_4);
x_6 = (&*(a0.clone()))(t_5);
t_7 = (((x_6) == (a1)) as u8);
if (t_7) != 0 {
r_12 = x_3;
} else {
t_8 = (((x_6) < (a1)) as u8);
if (t_8) != 0 {
t_9 = Big::S(1i64);
t_10 = __nm_badd(x_3, t_9);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_10;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
r_12 = r_11;
}
r_15 = r_12;
} else {
t_13 = Big::S(0i64);
t_14 = Big::S(1i64);
r_15 = __nm_bsub(t_13, t_14);
}
return r_15;
}
}

pub fn k_strata_kernel_composite_key_b379e0fa(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_d710a7be {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut r_10: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
t_0 = k_strata_kernel_composite_key_b379e0fa_kc49c06c8();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.composite.key");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_1 = k_strata_kernel_composite_component_0284a2fd_u(t_2, t_1);
t_3 = (t_3).wrapping_add(1u64);
}
x_6 = t_1;
t_7 = __nm_bofu((((x_6.len() as u64)) as u128));
t_8 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_9 = __nm_ble(t_7, t_8);
if (t_9) != 0 {
r_10 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(x_6)) };
} else {
r_10 = k_strata_kernel_composite_key_b379e0fa_k37f5ed1c();
}
return r_10;
}

fn k_strata_kernel_composite_key_b379e0fa_k37f5ed1c__nm_init() -> Tstd_Option_d710a7be {
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}

pub fn k_strata_kernel_composite_key_b379e0fa_k37f5ed1c() -> Tstd_Option_d710a7be { __nm_konst(7696541604852592954u64, "k_strata_kernel_composite_key_b379e0fa_k37f5ed1c", k_strata_kernel_composite_key_b379e0fa_k37f5ed1c__nm_init) }

fn k_strata_kernel_composite_key_b379e0fa_kc49c06c8__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_strata_kernel_composite_key_b379e0fa_kc49c06c8() -> Arc<Vec<u8>> { __nm_konst(13700756832545637100u64, "k_strata_kernel_composite_key_b379e0fa_kc49c06c8", k_strata_kernel_composite_key_b379e0fa_kc49c06c8__nm_init) }

pub fn k_strata_kernel_composite_prefix_end_8c47e146(mut a0: Arc<Vec<u8>>) -> Tstd_Option_d710a7be {
let mut t_0: Tstd_Tuple2_d8b64d21 = Tstd_Tuple2_d8b64d21::__nm_zero();
let mut t_1: Tstd_Tuple2_d8b64d21 = Tstd_Tuple2_d8b64d21::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Tuple2_d8b64d21 = Tstd_Tuple2_d8b64d21::__nm_zero();
let mut x_9: Tstd_Tuple2_d8b64d21 = Tstd_Tuple2_d8b64d21::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut x_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_21: u8 = 0u8;
let mut t_22: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_23: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
t_0 = k_strata_kernel_composite_prefix_end_8c47e146_k8102e4dd();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.composite.prefix_end");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
x_6 = { let mut __t = t_1.f_0; let __v = t_2; __nm_push("strata.kernel.composite.prefix_end", &mut __t, __v); __t };
t_7 = (((t_2) < (255u8)) as u8);
if (t_7) != 0 {
r_8 = Tstd_Tuple2_d8b64d21 { f_0: x_6.clone(), f_1: x_6.clone() };
} else {
r_8 = Tstd_Tuple2_d8b64d21 { f_0: x_6, f_1: t_1.f_1 };
}
t_1 = r_8;
t_3 = (t_3).wrapping_add(1u64);
}
x_9 = t_1;
t_10 = __nm_bofu((((x_9.f_1.len() as u64)) as u128));
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
r_23 = k_strata_kernel_composite_prefix_end_8c47e146_kac64e6ee();
} else {
t_13 = __nm_bofu((((x_9.f_1.len() as u64)) as u128));
t_14 = Big::S(1i64);
x_15 = __nm_bsub(t_13, t_14);
t_16 = __nm_bofu((((x_9.f_1.len() as u64)) as u128));
if (((__nm_blt(x_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, x_15.clone())))) != 0 {
__nm_fail("strata.kernel.composite.prefix_end", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_17 = x_9.f_1[__nm_ix(((__nm_btos(x_15.clone())) as u64))].clone();
t_18 = Big::S(0i64);
t_19 = __nm_bofu((((x_9.f_1.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(x_15.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), t_18.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), t_18.clone()), x_15.clone())))))))) != 0 {
__nm_fail("strata.kernel.composite.prefix_end", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = __nm_arr_slice("strata.kernel.composite.prefix_end", x_9.f_1, ((__nm_btos(t_18)) as u64), ((__nm_btos(x_15)) as u64));
t_21 = (x_17).wrapping_add(1u8);
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.composite.prefix_end", &mut __t, __v); __t };
r_23 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_22)) };
}
return r_23;
}

fn k_strata_kernel_composite_prefix_end_8c47e146_k8102e4dd__nm_init() -> Tstd_Tuple2_d8b64d21 {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u8>::new());
t_1 = Arc::new(Vec::<u8>::new());
return Tstd_Tuple2_d8b64d21 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_composite_prefix_end_8c47e146_k8102e4dd() -> Tstd_Tuple2_d8b64d21 { __nm_konst(2071907007381696075u64, "k_strata_kernel_composite_prefix_end_8c47e146_k8102e4dd", k_strata_kernel_composite_prefix_end_8c47e146_k8102e4dd__nm_init) }

fn k_strata_kernel_composite_prefix_end_8c47e146_kac64e6ee__nm_init() -> Tstd_Option_d710a7be {
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}

pub fn k_strata_kernel_composite_prefix_end_8c47e146_kac64e6ee() -> Tstd_Option_d710a7be { __nm_konst(6458114432937716388u64, "k_strata_kernel_composite_prefix_end_8c47e146_kac64e6ee", k_strata_kernel_composite_prefix_end_8c47e146_kac64e6ee__nm_init) }

pub fn k_strata_kernel_composite_rank_2493b706(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = 2u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = 3u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = 4u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = 5u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = 6u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_composite_signed_c7ea6b47_u(mut a0: i64, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
let mut x_2: u64 = 0u64;
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut x_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut x_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut x_17: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut x_22: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_23: Big = Big::default();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut x_27: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut x_32: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_36: u8 = 0u8;
let mut x_37: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut x_42: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = ((a0) as u64);
t_1 = k_strata_kernel_composite_signed_c7ea6b47_u_kf197f545();
x_2 = ((t_0) ^ (t_1));
t_3 = Big::S(56i64);
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as u64);
if ((((t_4) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_5 = (x_2).wrapping_shr((t_4) as u32);
t_6 = ((t_5) as u8);
x_7 = { let mut __t = a1; let __v = t_6; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_8 = Big::S(48i64);
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as u64);
if ((((t_9) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_10 = (x_2).wrapping_shr((t_9) as u32);
t_11 = ((t_10) as u8);
x_12 = { let mut __t = x_7; let __v = t_11; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_13 = Big::S(40i64);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as u64);
if ((((t_14) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_15 = (x_2).wrapping_shr((t_14) as u32);
t_16 = ((t_15) as u8);
x_17 = { let mut __t = x_12; let __v = t_16; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_18 = Big::S(32i64);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_19 = ((__nm_btos(t_18)) as u64);
if ((((t_19) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_20 = (x_2).wrapping_shr((t_19) as u32);
t_21 = ((t_20) as u8);
x_22 = { let mut __t = x_17; let __v = t_21; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_23 = Big::S(24i64);
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_23.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_24 = ((__nm_btos(t_23)) as u64);
if ((((t_24) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_25 = (x_2).wrapping_shr((t_24) as u32);
t_26 = ((t_25) as u8);
x_27 = { let mut __t = x_22; let __v = t_26; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_28 = Big::S(16i64);
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_29 = ((__nm_btos(t_28)) as u64);
if ((((t_29) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_30 = (x_2).wrapping_shr((t_29) as u32);
t_31 = ((t_30) as u8);
x_32 = { let mut __t = x_27; let __v = t_31; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_33 = Big::S(8i64);
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_34 = ((__nm_btos(t_33)) as u64);
if ((((t_34) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_35 = (x_2).wrapping_shr((t_34) as u32);
t_36 = ((t_35) as u8);
x_37 = { let mut __t = x_32; let __v = t_36; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
t_38 = Big::S(0i64);
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_38.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_39 = ((__nm_btos(t_38)) as u64);
if ((((t_39) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_40 = (x_2).wrapping_shr((t_39) as u32);
t_41 = ((t_40) as u8);
x_42 = { let mut __t = x_37; let __v = t_41; __nm_push("strata.kernel.composite.signed", &mut __t, __v); __t };
return x_42;
}

fn k_strata_kernel_composite_signed_c7ea6b47_u_kf197f545__nm_init() -> u64 {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.composite.signed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
return ((__nm_btos(t_0)) as u64);
}

pub fn k_strata_kernel_composite_signed_c7ea6b47_u_kf197f545() -> u64 { __nm_konst(15751261425554855969u64, "k_strata_kernel_composite_signed_c7ea6b47_u_kf197f545", k_strata_kernel_composite_signed_c7ea6b47_u_kf197f545__nm_init) }

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d710a7be> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_d710a7be { k_strata_kernel_composite_string_prefix_cc39bc6b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_d710a7be>) };
}

fn k_strata_kernel_composite_string_prefix_cc39bc6b_k714c1cd2__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::new()))) };
}

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_k714c1cd2() -> Tstrata_types_Value { __nm_konst(16590798501325605981u64, "k_strata_kernel_composite_string_prefix_cc39bc6b_k714c1cd2", k_strata_kernel_composite_string_prefix_cc39bc6b_k714c1cd2__nm_init) }

fn k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc__nm_init() -> Tstd_Option_d710a7be {
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc() -> Tstd_Option_d710a7be { __nm_konst(3144179132904747690u64, "k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc", k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc__nm_init) }

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_l_0(mut cp_1: Arc<Vec<Tstrata_types_Value>>, mut a0: Arc<String>) -> Tstd_Option_d710a7be {
let mut t_2: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut v_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: u8 = 0u8;
let mut x_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut r_21: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut r_22: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
t_2 = k_strata_kernel_composite_key_b379e0fa(cp_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_22 = k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_composite_string_prefix_cc39bc6b_k714c1cd2();
t_5 = k_strata_kernel_composite_rank_2493b706(t_4);
x_6 = { let mut __t = v_3; let __v = t_5; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
t_7 = k_strata_kernel_composite_fold_35332b8d(a0);
t_8 = k_std_str_bytes_33c0a508(t_7);
t_9 = x_6;
t_11 = 0u64;
t_12 = (t_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.composite.string_prefix");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
t_14 = (((t_10) == (0u8)) as u8);
if (t_14) != 0 {
t_15 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
r_16 = { let mut __t = t_15; let __v = 255u8; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
} else {
r_16 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
}
t_9 = r_16;
t_11 = (t_11).wrapping_add(1u64);
}
x_17 = t_9;
t_18 = __nm_bofu((((x_17.len() as u64)) as u128));
t_19 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_20 = __nm_ble(t_18, t_19);
if (t_20) != 0 {
r_21 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(x_17)) };
} else {
r_21 = k_strata_kernel_composite_string_prefix_cc39bc6b_kbc6b0ccc();
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_u(mut a0: Arc<Vec<Tstrata_types_Value>>, mut a1: Arc<String>) -> Tstd_Option_d710a7be {
let mut t_0: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut v_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut x_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_8: u8 = 0u8;
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut r_20: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
t_0 = k_strata_kernel_composite_key_b379e0fa(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_20 = k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_composite_string_prefix_cc39bc6b_u_k9c1590dc();
t_3 = k_strata_kernel_composite_rank_2493b706(t_2);
x_4 = { let mut __t = v_1; let __v = t_3; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
t_5 = k_strata_kernel_composite_fold_35332b8d(a1);
t_6 = k_std_str_bytes_33c0a508(t_5);
t_7 = x_4;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.composite.string_prefix");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = (((t_8) == (0u8)) as u8);
if (t_12) != 0 {
t_13 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
r_14 = { let mut __t = t_13; let __v = 255u8; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
} else {
r_14 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.composite.string_prefix", &mut __t, __v); __t };
}
t_7 = r_14;
t_9 = (t_9).wrapping_add(1u64);
}
x_15 = t_7;
t_16 = __nm_bofu((((x_15.len() as u64)) as u128));
t_17 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_18 = __nm_ble(t_16, t_17);
if (t_18) != 0 {
r_19 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(x_15)) };
} else {
r_19 = k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc();
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc__nm_init() -> Tstd_Option_d710a7be {
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc() -> Tstd_Option_d710a7be { __nm_konst(15601294300889251480u64, "k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc", k_strata_kernel_composite_string_prefix_cc39bc6b_u_k8a7228bc__nm_init) }

fn k_strata_kernel_composite_string_prefix_cc39bc6b_u_k9c1590dc__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::new()))) };
}

pub fn k_strata_kernel_composite_string_prefix_cc39bc6b_u_k9c1590dc() -> Tstrata_types_Value { __nm_konst(12663406483700275214u64, "k_strata_kernel_composite_string_prefix_cc39bc6b_u_k9c1590dc", k_strata_kernel_composite_string_prefix_cc39bc6b_u_k9c1590dc__nm_init) }

