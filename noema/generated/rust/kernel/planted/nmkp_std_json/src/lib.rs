#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;

#[derive(Clone)]
pub struct Tstd_Map_17adf611 {
pub f_0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>,
}

impl Tstd_Map_17adf611 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_17adf611 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_4103ea99 {
C0(Tstd_Tuple2_b83886f3),
C1(Tstd_Tuple2_b04ef307),
}
#[derive(Clone)]
pub struct Tstd_Result_4103ea99 { pub v: Arc<__nm_Tstd_Result_4103ea99> }

impl Tstd_Result_4103ea99 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(Tstd_Tuple2_b83886f3 { f_0: Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C0(0u64, Arc::new(String::new()))) }, f_1: Big::default() })) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_59df9e99 {
C0(Tstd_Tuple2_76d92a13),
C1(Tstd_Tuple2_b04ef307),
}
#[derive(Clone)]
pub struct Tstd_Result_59df9e99 { pub v: Arc<__nm_Tstd_Result_59df9e99> }

impl Tstd_Result_59df9e99 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(Tstd_Tuple2_76d92a13 { f_0: Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) }, f_1: Big::default() })) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_7473c82f {
C0(Tstd_Tuple2_686bac9e),
C1(Tstd_Tuple2_b04ef307),
}
#[derive(Clone)]
pub struct Tstd_Result_7473c82f { pub v: Arc<__nm_Tstd_Result_7473c82f> }

impl Tstd_Result_7473c82f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_7473c82f { v: Arc::new(__nm_Tstd_Result_7473c82f::C0(Tstd_Tuple2_686bac9e { f_0: Big::default(), f_1: Big::default() })) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_84f52bec {
C0(Tstd_json_Value),
C1(Tstd_json_Error),
}
#[derive(Clone)]
pub struct Tstd_Result_84f52bec { pub v: Arc<__nm_Tstd_Result_84f52bec> }

impl Tstd_Result_84f52bec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_84f52bec { v: Arc::new(__nm_Tstd_Result_84f52bec::C0(Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_ab83b3c2 {
C0(Tstd_Tuple2_c8ff83f8),
C1(Tstd_Tuple2_b04ef307),
}
#[derive(Clone)]
pub struct Tstd_Result_ab83b3c2 { pub v: Arc<__nm_Tstd_Result_ab83b3c2> }

impl Tstd_Result_ab83b3c2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_ab83b3c2 { v: Arc::new(__nm_Tstd_Result_ab83b3c2::C0(Tstd_Tuple2_c8ff83f8 { f_0: 0u8, f_1: Big::default() })) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Result_dcd1f413 {
C0(Tstd_Tuple2_4b9ecb9a),
C1(Tstd_Tuple2_b04ef307),
}
#[derive(Clone)]
pub struct Tstd_Result_dcd1f413 { pub v: Arc<__nm_Tstd_Result_dcd1f413> }

impl Tstd_Result_dcd1f413 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(Tstd_Tuple2_4b9ecb9a { f_0: Arc::new(String::new()), f_1: Big::default() })) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_1fa7a4d5 {
pub f_0: Arc<String>,
pub f_1: Tstd_json_Value,
}

impl Tstd_Tuple2_1fa7a4d5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_1fa7a4d5 { f_0: Arc::new(String::new()), f_1: Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_76d92a13 {
pub f_0: Tstd_json_Value,
pub f_1: Big,
}

impl Tstd_Tuple2_76d92a13 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_76d92a13 { f_0: Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b04ef307 {
pub f_0: Tstd_json_ErrorCode,
pub f_1: Big,
}

impl Tstd_Tuple2_b04ef307 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b04ef307 { f_0: Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C0) }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b83886f3 {
pub f_0: Tstd_json_Number,
pub f_1: Big,
}

impl Tstd_Tuple2_b83886f3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b83886f3 { f_0: Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C0(0u64, Arc::new(String::new()))) }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_json_Error {
pub f_0: Tstd_json_ErrorCode,
pub f_1: Big,
pub f_2: Big,
}

impl Tstd_json_Error {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_json_Error { f_0: Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C0) }, f_1: Big::default(), f_2: Big::default() } }
}

#[derive(Clone)]
pub enum __nm_Tstd_json_ErrorCode {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
C7,
C8,
C9,
C10,
C11,
C12,
C13,
C14,
C15,
C16,
C17,
C18,
}
#[derive(Clone)]
pub struct Tstd_json_ErrorCode { pub v: Arc<__nm_Tstd_json_ErrorCode> }

impl Tstd_json_ErrorCode {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_json_Number {
C0(u64, Arc<String>),
C1(i64, Arc<String>),
C2(f64, Arc<String>),
}
#[derive(Clone)]
pub struct Tstd_json_Number { pub v: Arc<__nm_Tstd_json_Number> }

impl Tstd_json_Number {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C0(0u64, Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_json_Value {
C0,
C1(u8),
C2(Tstd_json_Number),
C3(Arc<String>),
C4(Arc<Vec<Tstd_json_Value>>),
C5(Tstd_Map_17adf611),
}
#[derive(Clone)]
pub struct Tstd_json_Value { pub v: Arc<__nm_Tstd_json_Value> }

impl Tstd_json_Value {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) } }
}

pub fn k_std_array_bsearch_e0338539_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>, mut a3: Arc<String>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_df1d88d0_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_df1d88d0_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_1fa7a4d5| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_concat_655d6fb2_u(mut a0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>, mut a1: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>) -> Arc<Vec<Tstd_Tuple2_1fa7a4d5>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_insert_at_8377e331_u(mut a0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>, mut a1: Big, mut a2: Tstd_Tuple2_1fa7a4d5) -> Arc<Vec<Tstd_Tuple2_1fa7a4d5>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_655d6fb2_u(t_3, t_7);
}

pub fn k_std_fst_73c1741b(mut a0: Tstd_Tuple2_1fa7a4d5) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_json_array_439c3237_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big, mut a3: u8, mut a4: Arc<Vec<Tstd_json_Value>>) -> Tstd_Result_59df9e99 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Big = Big::default();
let mut t_15: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut t_22: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut v_23: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut t_24: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
let mut v_25: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_26: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut x_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut r_36: Big = Big::default();
let mut x_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_41: Big = Big::default();
let mut x_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut r_45: Big = Big::default();
let mut t_46: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_50: Big = Big::default();
let mut x_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut r_54: Big = Big::default();
let mut t_55: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_56: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut v_57: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut t_58: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
let mut v_59: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_60: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_61: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_62: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_63: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_64: Big = Big::default();
let mut x_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut r_68: Big = Big::default();
let mut t_69: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_70: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_71: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_72: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_73: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: u8 = 0u8;
let mut tcp_a4: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("std.json.array");
x_0 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), a1);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_3, x_0.clone())))) != 0 {
__nm_fail("std.json.array", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_0.clone())) as u64));
r_5 = __nm_bofu(((t_4) as u128));
} else {
r_5 = Big::S(-1i64);
}
x_6 = r_5;
t_7 = Big::S(-1i64);
t_8 = __nm_beq(x_6.clone(), t_7);
if (t_8) != 0 {
t_9 = k_std_json_array_439c3237_u_k2341f3d7();
t_10 = Big::S(1i64);
x_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_13 = __nm_blt(t_12, x_11.clone());
if (t_13) != 0 {
r_14 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_14 = x_11;
}
t_15 = Tstd_Tuple2_b04ef307 { f_0: t_9, f_1: r_14 };
r_73 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_15)) };
} else {
t_16 = Big::S(93i64);
t_17 = __nm_beq(x_6.clone(), t_16);
if (t_17) != 0 {
t_18 = Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C4(a4)) };
t_19 = Big::S(1i64);
t_20 = __nm_badd(x_0, t_19);
t_21 = Tstd_Tuple2_76d92a13 { f_0: t_18, f_1: t_20 };
r_72 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_21)) };
} else {
if (a3) != 0 {
t_22 = k_std_json_value_4256ee87_u(a0.clone(), x_0, a2.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_59df9e99::C0(__f0) => {
v_23 = __f0;
t_24 = { let mut __t = a4; let __v = v_23.f_0; __nm_push("std.json.array", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = v_23.f_1;
tcp_a2 = a2;
tcp_a3 = 0u8;
tcp_a4 = t_24;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
__nm_Tstd_Result_59df9e99::C1(__f0) => {
v_25 = __f0;
r_26 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_26;
} else {
t_27 = Big::S(44i64);
t_28 = __nm_beq(x_6, t_27);
if (t_28) != 0 {
t_29 = Big::S(1i64);
t_30 = __nm_badd(x_0, t_29);
x_31 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), t_30);
t_32 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_33 = __nm_blt(x_31.clone(), t_32);
if (t_33) != 0 {
t_34 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_31.clone(), Big::S(0i64))) | (__nm_ble(t_34, x_31.clone())))) != 0 {
__nm_fail("std.json.array", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_35 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_31.clone())) as u64));
r_36 = __nm_bofu(((t_35) as u128));
} else {
r_36 = Big::S(-1i64);
}
x_37 = r_36;
t_38 = Big::S(-1i64);
t_39 = __nm_beq(x_37.clone(), t_38);
if (t_39) != 0 {
t_40 = k_std_json_array_439c3237_u_kf23d3ed1();
t_41 = Big::S(1i64);
x_42 = __nm_badd(x_31, t_41);
t_43 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_44 = __nm_blt(t_43, x_42.clone());
if (t_44) != 0 {
r_45 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_45 = x_42;
}
t_46 = Tstd_Tuple2_b04ef307 { f_0: t_40, f_1: r_45 };
r_62 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_46)) };
} else {
t_47 = Big::S(93i64);
t_48 = __nm_beq(x_37, t_47);
if (t_48) != 0 {
t_49 = k_std_json_array_439c3237_u_k3e4d2248();
t_50 = Big::S(1i64);
x_51 = __nm_badd(x_31, t_50);
t_52 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_53 = __nm_blt(t_52, x_51.clone());
if (t_53) != 0 {
r_54 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_54 = x_51;
}
t_55 = Tstd_Tuple2_b04ef307 { f_0: t_49, f_1: r_54 };
r_61 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_55)) };
} else {
t_56 = k_std_json_value_4256ee87_u(a0.clone(), x_31, a2.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_59df9e99::C0(__f0) => {
v_57 = __f0;
t_58 = { let mut __t = a4; let __v = v_57.f_0; __nm_push("std.json.array", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = v_57.f_1;
tcp_a2 = a2;
tcp_a3 = 0u8;
tcp_a4 = t_58;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
__nm_Tstd_Result_59df9e99::C1(__f0) => {
v_59 = __f0;
r_60 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
r_62 = r_61;
}
r_70 = r_62;
} else {
t_63 = k_std_json_array_439c3237_u_k9ed8b269();
t_64 = Big::S(1i64);
x_65 = __nm_badd(x_0, t_64);
t_66 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_67 = __nm_blt(t_66, x_65.clone());
if (t_67) != 0 {
r_68 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_68 = x_65;
}
t_69 = Tstd_Tuple2_b04ef307 { f_0: t_63, f_1: r_68 };
r_70 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_69)) };
}
r_71 = r_70;
}
r_72 = r_71;
}
r_73 = r_72;
}
return r_73;
}
}

fn k_std_json_array_439c3237_u_k2341f3d7__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C0) };
}

pub fn k_std_json_array_439c3237_u_k2341f3d7() -> Tstd_json_ErrorCode { __nm_konst(10523430409526101842u64, "k_std_json_array_439c3237_u_k2341f3d7", k_std_json_array_439c3237_u_k2341f3d7__nm_init) }

fn k_std_json_array_439c3237_u_k3e4d2248__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C15) };
}

pub fn k_std_json_array_439c3237_u_k3e4d2248() -> Tstd_json_ErrorCode { __nm_konst(11035223053096955055u64, "k_std_json_array_439c3237_u_k3e4d2248", k_std_json_array_439c3237_u_k3e4d2248__nm_init) }

fn k_std_json_array_439c3237_u_k9ed8b269__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C5) };
}

pub fn k_std_json_array_439c3237_u_k9ed8b269() -> Tstd_json_ErrorCode { __nm_konst(8362131110236058989u64, "k_std_json_array_439c3237_u_k9ed8b269", k_std_json_array_439c3237_u_k9ed8b269__nm_init) }

fn k_std_json_array_439c3237_u_kf23d3ed1__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_array_439c3237_u_kf23d3ed1() -> Tstd_json_ErrorCode { __nm_konst(13379565238141566037u64, "k_std_json_array_439c3237_u_kf23d3ed1", k_std_json_array_439c3237_u_kf23d3ed1__nm_init) }

pub fn k_std_json_count_nl_fc551e50_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big, mut a3: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut r_9: Big = Big::default();
let mut r_10: Big = Big::default();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.count_nl");
t_0 = __nm_ble(a2.clone(), a1.clone());
if (t_0) != 0 {
r_10 = a3;
} else {
t_1 = Big::S(1i64);
t_2 = __nm_badd(a1.clone(), t_1);
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("std.json.count_nl", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1)) as u64));
t_5 = __nm_bofu(((t_4) as u128));
t_6 = Big::S(10i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
t_8 = Big::S(1i64);
r_9 = __nm_badd(a3, t_8);
} else {
r_9 = a3;
}
tcp_a0 = a0;
tcp_a1 = t_2;
tcp_a2 = a2;
tcp_a3 = r_9;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
return r_10;
}
}

pub fn k_std_json_decimal_go_f107a97b_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big, mut a5: Big, mut a6: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut r_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut r_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut r_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: f64 = 0.0f64;
let mut t_30: Big = Big::default();
let mut r_31: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut r_36: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_42: Big = Big::default();
let mut x_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut r_46: Big = Big::default();
let mut t_47: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_48: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_49: Big = Big::default();
let mut x_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: u8 = 0u8;
let mut r_53: Big = Big::default();
let mut t_54: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_55: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut r_60: Big = Big::default();
let mut x_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut r_65: u8 = 0u8;
let mut t_66: Big = Big::default();
let mut t_67: f64 = 0.0f64;
let mut t_68: Big = Big::default();
let mut r_69: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_70: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_71: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: u8 = 0u8;
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
let mut tcp_a6: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.decimal_go");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_blt(a6.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a6.clone(), Big::S(0i64))) | (__nm_ble(t_2, a6.clone())))) != 0 {
__nm_fail("std.json.decimal_go", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a6.clone())) as u64));
r_4 = __nm_bofu(((t_3) as u128));
} else {
r_4 = Big::S(-1i64);
}
x_5 = r_4;
t_6 = Big::S(48i64);
t_7 = __nm_ble(t_6, x_5.clone());
if (t_7) != 0 {
t_8 = Big::S(57i64);
r_9 = __nm_ble(x_5.clone(), t_8);
} else {
r_9 = 0u8;
}
if (r_9) != 0 {
t_10 = Big::S(10i64);
t_11 = __nm_bmul(a3.clone(), t_10);
t_12 = Big::S(48i64);
t_13 = __nm_bsub(x_5, t_12);
x_14 = __nm_badd(t_11, t_13);
t_15 = k_std_json_decimal_go_f107a97b_u_kcfa05336();
t_16 = __nm_blt(t_15, x_14.clone());
if (t_16) != 0 {
x_17 = k_std_json_skip_digits_c5ef814b_u(a0.clone(), a6);
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_19 = __nm_blt(x_17.clone(), t_18);
if (t_19) != 0 {
t_20 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_17.clone(), Big::S(0i64))) | (__nm_ble(t_20, x_17.clone())))) != 0 {
__nm_fail("std.json.decimal_go", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_21 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_17.clone())) as u64));
r_22 = __nm_bofu(((t_21) as u128));
} else {
r_22 = Big::S(-1i64);
}
x_23 = r_22;
t_24 = Big::S(101i64);
t_25 = __nm_beq(x_23.clone(), t_24);
if (t_25) != 0 {
r_27 = 1u8;
} else {
t_26 = Big::S(69i64);
r_27 = __nm_beq(x_23, t_26);
}
if (r_27) != 0 {
t_28 = __nm_badd(a4, a5);
r_31 = k_std_json_exponent_b877d0e1_u(a0, a1, a2, a3, t_28, x_17);
} else {
t_29 = __nm_btof64(a3);
t_30 = __nm_badd(a4, a5);
r_31 = k_std_json_scale_4b626cb2_u(a0, a1, a2, t_29, t_30, x_17);
}
r_36 = r_31;
} else {
t_32 = Big::S(1i64);
t_33 = __nm_bsub(a5, t_32);
t_34 = Big::S(1i64);
t_35 = __nm_badd(a6, t_34);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_14;
tcp_a4 = a4;
tcp_a5 = t_33;
tcp_a6 = t_35;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
r_71 = r_36;
} else {
t_37 = Big::S(0i64);
t_38 = __nm_beq(a5.clone(), t_37);
if (t_38) != 0 {
t_39 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_40 = __nm_blt(a6.clone(), t_39);
if (t_40) != 0 {
t_41 = k_std_json_decimal_go_f107a97b_u_k3f363875();
t_42 = Big::S(1i64);
x_43 = __nm_badd(a6, t_42);
t_44 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_45 = __nm_blt(t_44, x_43.clone());
if (t_45) != 0 {
r_46 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_46 = x_43;
}
t_47 = Tstd_Tuple2_b04ef307 { f_0: t_41, f_1: r_46 };
r_55 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_47)) };
} else {
t_48 = k_std_json_decimal_go_f107a97b_u_k41f6b59c();
t_49 = Big::S(1i64);
x_50 = __nm_badd(a6, t_49);
t_51 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_52 = __nm_blt(t_51, x_50.clone());
if (t_52) != 0 {
r_53 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_53 = x_50;
}
t_54 = Tstd_Tuple2_b04ef307 { f_0: t_48, f_1: r_53 };
r_55 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_54)) };
}
r_70 = r_55;
} else {
t_56 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_57 = __nm_blt(a6.clone(), t_56);
if (t_57) != 0 {
t_58 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a6.clone(), Big::S(0i64))) | (__nm_ble(t_58, a6.clone())))) != 0 {
__nm_fail("std.json.decimal_go", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_59 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a6.clone())) as u64));
r_60 = __nm_bofu(((t_59) as u128));
} else {
r_60 = Big::S(-1i64);
}
x_61 = r_60;
t_62 = Big::S(101i64);
t_63 = __nm_beq(x_61.clone(), t_62);
if (t_63) != 0 {
r_65 = 1u8;
} else {
t_64 = Big::S(69i64);
r_65 = __nm_beq(x_61, t_64);
}
if (r_65) != 0 {
t_66 = __nm_badd(a4, a5);
r_69 = k_std_json_exponent_b877d0e1_u(a0, a1, a2, a3, t_66, a6);
} else {
t_67 = __nm_btof64(a3);
t_68 = __nm_badd(a4, a5);
r_69 = k_std_json_scale_4b626cb2_u(a0, a1, a2, t_67, t_68, a6);
}
r_70 = r_69;
}
r_71 = r_70;
}
return r_71;
}
}

fn k_std_json_decimal_go_f107a97b_u_k3f363875__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C10) };
}

pub fn k_std_json_decimal_go_f107a97b_u_k3f363875() -> Tstd_json_ErrorCode { __nm_konst(7104956270877935388u64, "k_std_json_decimal_go_f107a97b_u_k3f363875", k_std_json_decimal_go_f107a97b_u_k3f363875__nm_init) }

fn k_std_json_decimal_go_f107a97b_u_k41f6b59c__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_decimal_go_f107a97b_u_k41f6b59c() -> Tstd_json_ErrorCode { __nm_konst(11007596191383516314u64, "k_std_json_decimal_go_f107a97b_u_k41f6b59c", k_std_json_decimal_go_f107a97b_u_k41f6b59c__nm_init) }

fn k_std_json_decimal_go_f107a97b_u_kcfa05336__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_std_json_decimal_go_f107a97b_u_kcfa05336() -> Big { __nm_konst(15914149274468665483u64, "k_std_json_decimal_go_f107a97b_u_kcfa05336", k_std_json_decimal_go_f107a97b_u_kcfa05336__nm_init) }

pub fn k_std_json_error_at_8d6f3a3b_u(mut a0: Arc<String>, mut a1: Tstd_json_ErrorCode, mut a2: Big) -> Tstd_json_Error {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
x_0 = k_std_json_line_start_285aa63d_u(a0.clone(), a2.clone());
t_1 = Big::S(1i64);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = k_std_json_count_nl_fc551e50_u(a0, t_2, x_0.clone(), t_3);
t_5 = __nm_badd(t_1, t_4);
t_6 = __nm_bsub(a2, x_0);
return Tstd_json_Error { f_0: a1, f_1: t_5, f_2: t_6 };
}

pub fn k_std_json_error_message_7ec923db(mut a0: Tstd_json_ErrorCode) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_ErrorCode::C0 => {
r_0 = k_std_json_error_message_7ec923db_k19b115cf();
}
__nm_Tstd_json_ErrorCode::C1 => {
r_0 = k_std_json_error_message_7ec923db_k62a9e8a6();
}
__nm_Tstd_json_ErrorCode::C2 => {
r_0 = k_std_json_error_message_7ec923db_kb681cc88();
}
__nm_Tstd_json_ErrorCode::C3 => {
r_0 = k_std_json_error_message_7ec923db_k75641695();
}
__nm_Tstd_json_ErrorCode::C4 => {
r_0 = k_std_json_error_message_7ec923db_k957c8b11();
}
__nm_Tstd_json_ErrorCode::C5 => {
r_0 = k_std_json_error_message_7ec923db_k60cd48c4();
}
__nm_Tstd_json_ErrorCode::C6 => {
r_0 = k_std_json_error_message_7ec923db_ka950eb3e();
}
__nm_Tstd_json_ErrorCode::C7 => {
r_0 = k_std_json_error_message_7ec923db_kf647f565();
}
__nm_Tstd_json_ErrorCode::C8 => {
r_0 = k_std_json_error_message_7ec923db_k2edf4864();
}
__nm_Tstd_json_ErrorCode::C9 => {
r_0 = k_std_json_error_message_7ec923db_kaab1ccfa();
}
__nm_Tstd_json_ErrorCode::C10 => {
r_0 = k_std_json_error_message_7ec923db_ked953314();
}
__nm_Tstd_json_ErrorCode::C11 => {
r_0 = k_std_json_error_message_7ec923db_k94ab53da();
}
__nm_Tstd_json_ErrorCode::C12 => {
r_0 = k_std_json_error_message_7ec923db_kc35983b5();
}
__nm_Tstd_json_ErrorCode::C13 => {
r_0 = k_std_json_error_message_7ec923db_k18e8588d();
}
__nm_Tstd_json_ErrorCode::C14 => {
r_0 = k_std_json_error_message_7ec923db_k6f5f7be5();
}
__nm_Tstd_json_ErrorCode::C15 => {
r_0 = k_std_json_error_message_7ec923db_k65094c97();
}
__nm_Tstd_json_ErrorCode::C16 => {
r_0 = k_std_json_error_message_7ec923db_k68e0498e();
}
__nm_Tstd_json_ErrorCode::C17 => {
r_0 = k_std_json_error_message_7ec923db_kcb396eca();
}
__nm_Tstd_json_ErrorCode::C18 => {
r_0 = k_std_json_error_message_7ec923db_k98ec1964();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_std_json_error_message_7ec923db_k18e8588d__nm_init() -> Arc<String> {
return Arc::new(String::from("key must be a string"));
}

pub fn k_std_json_error_message_7ec923db_k18e8588d() -> Arc<String> { __nm_konst(14354885015451031545u64, "k_std_json_error_message_7ec923db_k18e8588d", k_std_json_error_message_7ec923db_k18e8588d__nm_init) }

fn k_std_json_error_message_7ec923db_k19b115cf__nm_init() -> Arc<String> {
return Arc::new(String::from("EOF while parsing a list"));
}

pub fn k_std_json_error_message_7ec923db_k19b115cf() -> Arc<String> { __nm_konst(3304927001940080710u64, "k_std_json_error_message_7ec923db_k19b115cf", k_std_json_error_message_7ec923db_k19b115cf__nm_init) }

fn k_std_json_error_message_7ec923db_k2edf4864__nm_init() -> Arc<String> {
return Arc::new(String::from("expected value"));
}

pub fn k_std_json_error_message_7ec923db_k2edf4864() -> Arc<String> { __nm_konst(13083423075139817439u64, "k_std_json_error_message_7ec923db_k2edf4864", k_std_json_error_message_7ec923db_k2edf4864__nm_init) }

fn k_std_json_error_message_7ec923db_k60cd48c4__nm_init() -> Arc<String> {
return Arc::new(String::from("expected `,` or `]`"));
}

pub fn k_std_json_error_message_7ec923db_k60cd48c4() -> Arc<String> { __nm_konst(18433792618401082650u64, "k_std_json_error_message_7ec923db_k60cd48c4", k_std_json_error_message_7ec923db_k60cd48c4__nm_init) }

fn k_std_json_error_message_7ec923db_k62a9e8a6__nm_init() -> Arc<String> {
return Arc::new(String::from("EOF while parsing an object"));
}

pub fn k_std_json_error_message_7ec923db_k62a9e8a6() -> Arc<String> { __nm_konst(3921439753521260481u64, "k_std_json_error_message_7ec923db_k62a9e8a6", k_std_json_error_message_7ec923db_k62a9e8a6__nm_init) }

fn k_std_json_error_message_7ec923db_k65094c97__nm_init() -> Arc<String> {
return Arc::new(String::from("trailing comma"));
}

pub fn k_std_json_error_message_7ec923db_k65094c97() -> Arc<String> { __nm_konst(5367297479229716571u64, "k_std_json_error_message_7ec923db_k65094c97", k_std_json_error_message_7ec923db_k65094c97__nm_init) }

fn k_std_json_error_message_7ec923db_k68e0498e__nm_init() -> Arc<String> {
return Arc::new(String::from("trailing characters"));
}

pub fn k_std_json_error_message_7ec923db_k68e0498e() -> Arc<String> { __nm_konst(13754176019112543649u64, "k_std_json_error_message_7ec923db_k68e0498e", k_std_json_error_message_7ec923db_k68e0498e__nm_init) }

fn k_std_json_error_message_7ec923db_k6f5f7be5__nm_init() -> Arc<String> {
return Arc::new(String::from("lone leading surrogate in hex escape"));
}

pub fn k_std_json_error_message_7ec923db_k6f5f7be5() -> Arc<String> { __nm_konst(5712601788487364369u64, "k_std_json_error_message_7ec923db_k6f5f7be5", k_std_json_error_message_7ec923db_k6f5f7be5__nm_init) }

fn k_std_json_error_message_7ec923db_k75641695__nm_init() -> Arc<String> {
return Arc::new(String::from("EOF while parsing a value"));
}

pub fn k_std_json_error_message_7ec923db_k75641695() -> Arc<String> { __nm_konst(9457814536526491410u64, "k_std_json_error_message_7ec923db_k75641695", k_std_json_error_message_7ec923db_k75641695__nm_init) }

fn k_std_json_error_message_7ec923db_k94ab53da__nm_init() -> Arc<String> {
return Arc::new(String::from("number out of range"));
}

pub fn k_std_json_error_message_7ec923db_k94ab53da() -> Arc<String> { __nm_konst(12570930080145323944u64, "k_std_json_error_message_7ec923db_k94ab53da", k_std_json_error_message_7ec923db_k94ab53da__nm_init) }

fn k_std_json_error_message_7ec923db_k957c8b11__nm_init() -> Arc<String> {
return Arc::new(String::from("expected `:`"));
}

pub fn k_std_json_error_message_7ec923db_k957c8b11() -> Arc<String> { __nm_konst(14977642176394867531u64, "k_std_json_error_message_7ec923db_k957c8b11", k_std_json_error_message_7ec923db_k957c8b11__nm_init) }

fn k_std_json_error_message_7ec923db_k98ec1964__nm_init() -> Arc<String> {
return Arc::new(String::from("recursion limit exceeded"));
}

pub fn k_std_json_error_message_7ec923db_k98ec1964() -> Arc<String> { __nm_konst(12397699019943460405u64, "k_std_json_error_message_7ec923db_k98ec1964", k_std_json_error_message_7ec923db_k98ec1964__nm_init) }

fn k_std_json_error_message_7ec923db_ka950eb3e__nm_init() -> Arc<String> {
return Arc::new(String::from("expected `,` or `}`"));
}

pub fn k_std_json_error_message_7ec923db_ka950eb3e() -> Arc<String> { __nm_konst(18183527267739939084u64, "k_std_json_error_message_7ec923db_ka950eb3e", k_std_json_error_message_7ec923db_ka950eb3e__nm_init) }

fn k_std_json_error_message_7ec923db_kaab1ccfa__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid escape"));
}

pub fn k_std_json_error_message_7ec923db_kaab1ccfa() -> Arc<String> { __nm_konst(5177673194734901256u64, "k_std_json_error_message_7ec923db_kaab1ccfa", k_std_json_error_message_7ec923db_kaab1ccfa__nm_init) }

fn k_std_json_error_message_7ec923db_kb681cc88__nm_init() -> Arc<String> {
return Arc::new(String::from("EOF while parsing a string"));
}

pub fn k_std_json_error_message_7ec923db_kb681cc88() -> Arc<String> { __nm_konst(4760645336283302313u64, "k_std_json_error_message_7ec923db_kb681cc88", k_std_json_error_message_7ec923db_kb681cc88__nm_init) }

fn k_std_json_error_message_7ec923db_kc35983b5__nm_init() -> Arc<String> {
return Arc::new(String::from("control character (\\u0000-\\u001F) found while parsing a string"));
}

pub fn k_std_json_error_message_7ec923db_kc35983b5() -> Arc<String> { __nm_konst(8841650383109721366u64, "k_std_json_error_message_7ec923db_kc35983b5", k_std_json_error_message_7ec923db_kc35983b5__nm_init) }

fn k_std_json_error_message_7ec923db_kcb396eca__nm_init() -> Arc<String> {
return Arc::new(String::from("unexpected end of hex escape"));
}

pub fn k_std_json_error_message_7ec923db_kcb396eca() -> Arc<String> { __nm_konst(15637354078435734461u64, "k_std_json_error_message_7ec923db_kcb396eca", k_std_json_error_message_7ec923db_kcb396eca__nm_init) }

fn k_std_json_error_message_7ec923db_ked953314__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid number"));
}

pub fn k_std_json_error_message_7ec923db_ked953314() -> Arc<String> { __nm_konst(1378757638739663835u64, "k_std_json_error_message_7ec923db_ked953314", k_std_json_error_message_7ec923db_ked953314__nm_init) }

fn k_std_json_error_message_7ec923db_kf647f565__nm_init() -> Arc<String> {
return Arc::new(String::from("expected ident"));
}

pub fn k_std_json_error_message_7ec923db_kf647f565() -> Arc<String> { __nm_konst(15193724527820281877u64, "k_std_json_error_message_7ec923db_kf647f565", k_std_json_error_message_7ec923db_kf647f565__nm_init) }

pub fn k_std_json_error_text_30cf8c79(mut a0: Tstd_json_Error) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_std_json_error_message_7ec923db(a0.f_0);
t_1 = k_std_json_error_text_30cf8c79_k32eae1c4();
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = __nm_bdec(a0.f_1);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_std_json_error_text_30cf8c79_kb652dc44();
t_6 = __nm_bdec(a0.f_2);
t_7 = __nm_cat(t_5, &*{t_6});
return __nm_cat(t_4, &*{t_7});
}

fn k_std_json_error_text_30cf8c79_k32eae1c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" at line "));
}

pub fn k_std_json_error_text_30cf8c79_k32eae1c4() -> Arc<String> { __nm_konst(1255250543327948426u64, "k_std_json_error_text_30cf8c79_k32eae1c4", k_std_json_error_text_30cf8c79_k32eae1c4__nm_init) }

fn k_std_json_error_text_30cf8c79_kb652dc44__nm_init() -> Arc<String> {
return Arc::new(String::from(" column "));
}

pub fn k_std_json_error_text_30cf8c79_kb652dc44() -> Arc<String> { __nm_konst(12940504860872232031u64, "k_std_json_error_text_30cf8c79_kb652dc44", k_std_json_error_text_30cf8c79_kb652dc44__nm_init) }

pub fn k_std_json_escape_5cb82ead_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>) -> Tstd_Result_dcd1f413 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_3: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut t_51: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_52: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_53: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_54: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_55: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_56: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_57: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_58: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_59: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_60: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_61: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_62: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_ble(t_0, a1.clone());
if (t_1) != 0 {
t_2 = k_std_json_escape_5cb82ead_u_kd259da19();
t_3 = Tstd_Tuple2_b04ef307 { f_0: t_2, f_1: a1 };
r_62 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_3)) };
} else {
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_4, a1.clone())))) != 0 {
__nm_fail("std.json.escape", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
x_6 = __nm_bofu(((t_5) as u128));
t_7 = Big::S(1i64);
x_8 = __nm_badd(a1, t_7);
t_9 = Big::S(34i64);
t_10 = __nm_beq(x_6.clone(), t_9);
if (t_10) != 0 {
t_11 = k_std_json_escape_5cb82ead_u_kaeb614bd();
t_12 = __nm_cat(a2, &*{t_11});
t_13 = Tstd_Tuple2_4b9ecb9a { f_0: t_12, f_1: x_8 };
r_61 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_13)) };
} else {
t_14 = Big::S(92i64);
t_15 = __nm_beq(x_6.clone(), t_14);
if (t_15) != 0 {
t_16 = k_std_json_escape_5cb82ead_u_kafeaa5c5();
t_17 = __nm_cat(a2, &*{t_16});
t_18 = Tstd_Tuple2_4b9ecb9a { f_0: t_17, f_1: x_8 };
r_60 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_18)) };
} else {
t_19 = Big::S(47i64);
t_20 = __nm_beq(x_6.clone(), t_19);
if (t_20) != 0 {
t_21 = k_std_json_escape_5cb82ead_u_k00fba93e();
t_22 = __nm_cat(a2, &*{t_21});
t_23 = Tstd_Tuple2_4b9ecb9a { f_0: t_22, f_1: x_8 };
r_59 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_23)) };
} else {
t_24 = Big::S(98i64);
t_25 = __nm_beq(x_6.clone(), t_24);
if (t_25) != 0 {
t_26 = k_std_json_escape_5cb82ead_u_k6dc6f3c9();
t_27 = __nm_cat(a2, &*{t_26});
t_28 = Tstd_Tuple2_4b9ecb9a { f_0: t_27, f_1: x_8 };
r_58 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_28)) };
} else {
t_29 = Big::S(102i64);
t_30 = __nm_beq(x_6.clone(), t_29);
if (t_30) != 0 {
t_31 = k_std_json_escape_5cb82ead_u_kae825b6d();
t_32 = __nm_cat(a2, &*{t_31});
t_33 = Tstd_Tuple2_4b9ecb9a { f_0: t_32, f_1: x_8 };
r_57 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_33)) };
} else {
t_34 = Big::S(110i64);
t_35 = __nm_beq(x_6.clone(), t_34);
if (t_35) != 0 {
t_36 = k_std_json_escape_5cb82ead_u_k23284122();
t_37 = __nm_cat(a2, &*{t_36});
t_38 = Tstd_Tuple2_4b9ecb9a { f_0: t_37, f_1: x_8 };
r_56 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_38)) };
} else {
t_39 = Big::S(114i64);
t_40 = __nm_beq(x_6.clone(), t_39);
if (t_40) != 0 {
t_41 = k_std_json_escape_5cb82ead_u_k7dff8b21();
t_42 = __nm_cat(a2, &*{t_41});
t_43 = Tstd_Tuple2_4b9ecb9a { f_0: t_42, f_1: x_8 };
r_55 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_43)) };
} else {
t_44 = Big::S(116i64);
t_45 = __nm_beq(x_6.clone(), t_44);
if (t_45) != 0 {
t_46 = k_std_json_escape_5cb82ead_u_k1fc1b6ab();
t_47 = __nm_cat(a2, &*{t_46});
t_48 = Tstd_Tuple2_4b9ecb9a { f_0: t_47, f_1: x_8 };
r_54 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_48)) };
} else {
t_49 = Big::S(117i64);
t_50 = __nm_beq(x_6, t_49);
if (t_50) != 0 {
r_53 = k_std_json_unicode_5a604cfa_u(a0, x_8, a2);
} else {
t_51 = k_std_json_escape_5cb82ead_u_kf7b0a2e1();
t_52 = Tstd_Tuple2_b04ef307 { f_0: t_51, f_1: x_8 };
r_53 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_52)) };
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
r_58 = r_57;
}
r_59 = r_58;
}
r_60 = r_59;
}
r_61 = r_60;
}
r_62 = r_61;
}
return r_62;
}

fn k_std_json_escape_5cb82ead_u_k00fba93e__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_std_json_escape_5cb82ead_u_k00fba93e() -> Arc<String> { __nm_konst(4958491770198452148u64, "k_std_json_escape_5cb82ead_u_k00fba93e", k_std_json_escape_5cb82ead_u_k00fba93e__nm_init) }

fn k_std_json_escape_5cb82ead_u_k1fc1b6ab__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{9}"));
}

pub fn k_std_json_escape_5cb82ead_u_k1fc1b6ab() -> Arc<String> { __nm_konst(12087288617213113846u64, "k_std_json_escape_5cb82ead_u_k1fc1b6ab", k_std_json_escape_5cb82ead_u_k1fc1b6ab__nm_init) }

fn k_std_json_escape_5cb82ead_u_k23284122__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{a}"));
}

pub fn k_std_json_escape_5cb82ead_u_k23284122() -> Arc<String> { __nm_konst(11311093704632170023u64, "k_std_json_escape_5cb82ead_u_k23284122", k_std_json_escape_5cb82ead_u_k23284122__nm_init) }

fn k_std_json_escape_5cb82ead_u_k6dc6f3c9__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{8}"));
}

pub fn k_std_json_escape_5cb82ead_u_k6dc6f3c9() -> Arc<String> { __nm_konst(18127677857787719779u64, "k_std_json_escape_5cb82ead_u_k6dc6f3c9", k_std_json_escape_5cb82ead_u_k6dc6f3c9__nm_init) }

fn k_std_json_escape_5cb82ead_u_k7dff8b21__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{d}"));
}

pub fn k_std_json_escape_5cb82ead_u_k7dff8b21() -> Arc<String> { __nm_konst(15749117599888460242u64, "k_std_json_escape_5cb82ead_u_k7dff8b21", k_std_json_escape_5cb82ead_u_k7dff8b21__nm_init) }

fn k_std_json_escape_5cb82ead_u_kae825b6d__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{c}"));
}

pub fn k_std_json_escape_5cb82ead_u_kae825b6d() -> Arc<String> { __nm_konst(14466482117387378430u64, "k_std_json_escape_5cb82ead_u_kae825b6d", k_std_json_escape_5cb82ead_u_kae825b6d__nm_init) }

fn k_std_json_escape_5cb82ead_u_kaeb614bd__nm_init() -> Arc<String> {
return Arc::new(String::from("\""));
}

pub fn k_std_json_escape_5cb82ead_u_kaeb614bd() -> Arc<String> { __nm_konst(6814708374469708212u64, "k_std_json_escape_5cb82ead_u_kaeb614bd", k_std_json_escape_5cb82ead_u_kaeb614bd__nm_init) }

fn k_std_json_escape_5cb82ead_u_kafeaa5c5__nm_init() -> Arc<String> {
return Arc::new(String::from("\\"));
}

pub fn k_std_json_escape_5cb82ead_u_kafeaa5c5() -> Arc<String> { __nm_konst(8387246191000116656u64, "k_std_json_escape_5cb82ead_u_kafeaa5c5", k_std_json_escape_5cb82ead_u_kafeaa5c5__nm_init) }

fn k_std_json_escape_5cb82ead_u_kd259da19__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C2) };
}

pub fn k_std_json_escape_5cb82ead_u_kd259da19() -> Tstd_json_ErrorCode { __nm_konst(4009273419492564326u64, "k_std_json_escape_5cb82ead_u_kd259da19", k_std_json_escape_5cb82ead_u_kd259da19__nm_init) }

fn k_std_json_escape_5cb82ead_u_kf7b0a2e1__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C9) };
}

pub fn k_std_json_escape_5cb82ead_u_kf7b0a2e1() -> Tstd_json_ErrorCode { __nm_konst(15910886965547452294u64, "k_std_json_escape_5cb82ead_u_kf7b0a2e1", k_std_json_escape_5cb82ead_u_kf7b0a2e1__nm_init) }

pub fn k_std_json_exp_go_7911d790_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big, mut a5: u8, mut a6: Big, mut a7: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut r_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut t_23: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_24: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut x_25: Big = Big::default();
let mut r_26: f64 = 0.0f64;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_32: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut r_33: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_34: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_35: Big = Big::default();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut r_41: Big = Big::default();
let mut r_42: Big = Big::default();
let mut x_43: Big = Big::default();
let mut t_44: f64 = 0.0f64;
let mut r_45: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: u8 = 0u8;
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: u8 = 0u8;
let mut tcp_a6: Big = Big::default();
let mut tcp_a7: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.exp_go");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_blt(a7.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a7.clone(), Big::S(0i64))) | (__nm_ble(t_2, a7.clone())))) != 0 {
__nm_fail("std.json.exp_go", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a7.clone())) as u64));
r_4 = __nm_bofu(((t_3) as u128));
} else {
r_4 = Big::S(-1i64);
}
x_5 = r_4;
t_6 = Big::S(48i64);
t_7 = __nm_ble(t_6, x_5.clone());
if (t_7) != 0 {
t_8 = Big::S(57i64);
r_9 = __nm_ble(x_5.clone(), t_8);
} else {
r_9 = 0u8;
}
if (r_9) != 0 {
t_10 = Big::S(1i64);
x_11 = __nm_badd(a7, t_10);
t_12 = Big::S(10i64);
t_13 = __nm_bmul(a6, t_12);
t_14 = Big::S(48i64);
t_15 = __nm_bsub(x_5, t_14);
x_16 = __nm_badd(t_13, t_15);
t_17 = Big::S(2147483647i64);
t_18 = __nm_blt(t_17, x_16.clone());
if (t_18) != 0 {
t_19 = Big::S(0i64);
t_20 = __nm_beq(a3, t_19);
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_22 = a5;
} else {
r_22 = 0u8;
}
if (r_22) != 0 {
t_23 = k_std_json_exp_go_7911d790_u_k7a5b933c();
t_24 = Tstd_Tuple2_b04ef307 { f_0: t_23, f_1: x_11 };
r_33 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_24)) };
} else {
x_25 = k_std_json_skip_digits_c5ef814b_u(a0.clone(), x_11);
if (a2) != 0 {
r_26 = f64::from_bits(0u64);
} else {
r_26 = f64::from_bits(9223372036854775808u64);
}
t_27 = __nm_bsub(x_25.clone(), a1.clone());
t_28 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), a1.clone()), t_27.clone())))))))) != 0 {
__nm_fail("std.json.exp_go", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_29 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_27.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_29)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.exp_go", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_30 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_27)) as u64));
t_31 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C2(r_26, t_30)) };
t_32 = Tstd_Tuple2_b83886f3 { f_0: t_31, f_1: x_25 };
r_33 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_32)) };
}
r_34 = r_33;
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = x_16;
tcp_a7 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
continue 'l_tail;
}
r_45 = r_34;
} else {
if (a5) != 0 {
r_35 = __nm_badd(a4, a6);
} else {
r_35 = __nm_bsub(a4, a6);
}
x_36 = r_35;
t_37 = Big::S(2147483647i64);
t_38 = __nm_blt(t_37, x_36.clone());
if (t_38) != 0 {
r_42 = Big::S(2147483647i64);
} else {
t_39 = Big::S(-2147483648i64);
t_40 = __nm_blt(x_36.clone(), t_39);
if (t_40) != 0 {
r_41 = Big::S(-2147483648i64);
} else {
r_41 = x_36;
}
r_42 = r_41;
}
x_43 = r_42;
t_44 = __nm_btof64(a3);
r_45 = k_std_json_scale_4b626cb2_u(a0, a1, a2, t_44, x_43, a7);
}
return r_45;
}
}

fn k_std_json_exp_go_7911d790_u_k7a5b933c__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C11) };
}

pub fn k_std_json_exp_go_7911d790_u_k7a5b933c() -> Tstd_json_ErrorCode { __nm_konst(3482917064601242332u64, "k_std_json_exp_go_7911d790_u_k7a5b933c", k_std_json_exp_go_7911d790_u_k7a5b933c__nm_init) }

pub fn k_std_json_exponent_b877d0e1_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big, mut a5: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut r_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut x_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_21: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut x_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut r_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_37: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_38: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
t_0 = Big::S(1i64);
x_1 = __nm_badd(a5, t_0);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_1.clone())))) != 0 {
__nm_fail("std.json.exponent", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_1.clone())) as u64));
r_6 = __nm_bofu(((t_5) as u128));
} else {
r_6 = Big::S(-1i64);
}
x_7 = r_6;
t_8 = Big::S(43i64);
t_9 = __nm_beq(x_7.clone(), t_8);
if (t_9) != 0 {
r_11 = 1u8;
} else {
t_10 = Big::S(45i64);
r_11 = __nm_beq(x_7.clone(), t_10);
}
if (r_11) != 0 {
t_12 = Big::S(1i64);
r_13 = __nm_badd(x_1, t_12);
} else {
r_13 = x_1;
}
x_14 = r_13;
t_15 = Big::S(45i64);
t_16 = __nm_beq(x_7, t_15);
x_17 = ((t_16) ^ (1u8));
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_19 = __nm_ble(t_18, x_14.clone());
if (t_19) != 0 {
t_20 = k_std_json_exponent_b877d0e1_u_k47370f77();
t_21 = Tstd_Tuple2_b04ef307 { f_0: t_20, f_1: x_14 };
r_38 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_21)) };
} else {
t_22 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_14.clone(), Big::S(0i64))) | (__nm_ble(t_22, x_14.clone())))) != 0 {
__nm_fail("std.json.exponent", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_23 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_14.clone())) as u64));
x_24 = __nm_bofu(((t_23) as u128));
t_25 = Big::S(48i64);
t_26 = __nm_ble(t_25, x_24.clone());
if (t_26) != 0 {
t_27 = Big::S(57i64);
r_28 = __nm_ble(x_24.clone(), t_27);
} else {
r_28 = 0u8;
}
if (r_28) != 0 {
t_29 = Big::S(48i64);
t_30 = __nm_bsub(x_24, t_29);
t_31 = Big::S(1i64);
t_32 = __nm_badd(x_14, t_31);
r_37 = k_std_json_exp_go_7911d790_u(a0, a1, a2, a3, a4, x_17, t_30, t_32);
} else {
t_33 = k_std_json_exponent_b877d0e1_u_k05bb7394();
t_34 = Big::S(1i64);
t_35 = __nm_badd(x_14, t_34);
t_36 = Tstd_Tuple2_b04ef307 { f_0: t_33, f_1: t_35 };
r_37 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_36)) };
}
r_38 = r_37;
}
return r_38;
}

fn k_std_json_exponent_b877d0e1_u_k05bb7394__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C10) };
}

pub fn k_std_json_exponent_b877d0e1_u_k05bb7394() -> Tstd_json_ErrorCode { __nm_konst(12965704889099849902u64, "k_std_json_exponent_b877d0e1_u_k05bb7394", k_std_json_exponent_b877d0e1_u_k05bb7394__nm_init) }

fn k_std_json_exponent_b877d0e1_u_k47370f77__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_exponent_b877d0e1_u_k47370f77() -> Tstd_json_ErrorCode { __nm_konst(9685280337261816673u64, "k_std_json_exponent_b877d0e1_u_k47370f77", k_std_json_exponent_b877d0e1_u_k47370f77__nm_init) }

pub fn k_std_json_f64_text_d68158e4(mut a0: f64) -> Arc<String> {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: f64 = 0.0f64;
let mut r_3: u8 = 0u8;
let mut r_4: Arc<String> = Arc::new(String::new());
t_0 = { let __a = a0; let __b = a0; ((((__a == __a) & (__b == __b)) as u8) ^ 1) };
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = f64::from_bits((((((a0).to_bits()) as u64) & (9223372036854775807u64))) as u64);
r_3 = (((t_2) < (f64::from_bits(9218868437227405312u64))) as u8);
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
r_4 = k_std_f64_to_text_e02108a5(a0);
} else {
r_4 = k_std_json_f64_text_d68158e4_k0b7fa243();
}
return r_4;
}

fn k_std_json_f64_text_d68158e4_k0b7fa243__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_std_json_f64_text_d68158e4_k0b7fa243() -> Arc<String> { __nm_konst(12161802685294116331u64, "k_std_json_f64_text_d68158e4_k0b7fa243", k_std_json_f64_text_d68158e4_k0b7fa243__nm_init) }

pub fn k_std_json_hex4_1cd078c6_u(mut a0: Arc<String>, mut a1: Big) -> Tstd_Result_7473c82f {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut x_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut x_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut r_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut t_40: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Tstd_Tuple2_686bac9e = Tstd_Tuple2_686bac9e::__nm_zero();
let mut r_56: Tstd_Result_7473c82f = Tstd_Result_7473c82f::__nm_zero();
let mut r_57: Tstd_Result_7473c82f = Tstd_Result_7473c82f::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(4i64);
t_2 = __nm_badd(a1.clone(), t_1);
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
t_4 = k_std_json_hex4_1cd078c6_u_k26a3c27a();
t_5 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_6 = Tstd_Tuple2_b04ef307 { f_0: t_4, f_1: t_5 };
r_57 = Tstd_Result_7473c82f { v: Arc::new(__nm_Tstd_Result_7473c82f::C1(t_6)) };
} else {
t_7 = Big::S(0i64);
t_8 = __nm_badd(a1.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_8.clone())))) != 0 {
__nm_fail("std.json.hex4", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_10 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_8)) as u64));
t_11 = __nm_bofu(((t_10) as u128));
x_12 = k_std_json_hex_digit_82416c8c(t_11);
t_13 = Big::S(1i64);
t_14 = __nm_badd(a1.clone(), t_13);
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_14.clone())))) != 0 {
__nm_fail("std.json.hex4", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_16 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_14)) as u64));
t_17 = __nm_bofu(((t_16) as u128));
x_18 = k_std_json_hex_digit_82416c8c(t_17);
t_19 = Big::S(2i64);
t_20 = __nm_badd(a1.clone(), t_19);
t_21 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("std.json.hex4", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_22 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_20)) as u64));
t_23 = __nm_bofu(((t_22) as u128));
x_24 = k_std_json_hex_digit_82416c8c(t_23);
t_25 = Big::S(3i64);
t_26 = __nm_badd(a1.clone(), t_25);
t_27 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_ble(t_27, t_26.clone())))) != 0 {
__nm_fail("std.json.hex4", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_28 = __nm_sbat(&*{a0}, ((__nm_btos(t_26)) as u64));
t_29 = __nm_bofu(((t_28) as u128));
x_30 = k_std_json_hex_digit_82416c8c(t_29);
t_31 = Big::S(0i64);
t_32 = __nm_blt(x_12.clone(), t_31);
if (t_32) != 0 {
r_34 = 1u8;
} else {
t_33 = Big::S(0i64);
r_34 = __nm_blt(x_18.clone(), t_33);
}
if (r_34) != 0 {
r_39 = 1u8;
} else {
t_35 = Big::S(0i64);
t_36 = __nm_blt(x_24.clone(), t_35);
if (t_36) != 0 {
r_38 = 1u8;
} else {
t_37 = Big::S(0i64);
r_38 = __nm_blt(x_30.clone(), t_37);
}
r_39 = r_38;
}
if (r_39) != 0 {
t_40 = k_std_json_hex4_1cd078c6_u_k1592619a();
t_41 = Big::S(4i64);
t_42 = __nm_badd(a1, t_41);
t_43 = Tstd_Tuple2_b04ef307 { f_0: t_40, f_1: t_42 };
r_56 = Tstd_Result_7473c82f { v: Arc::new(__nm_Tstd_Result_7473c82f::C1(t_43)) };
} else {
t_44 = Big::S(16i64);
t_45 = __nm_bmul(x_12, t_44);
t_46 = __nm_badd(t_45, x_18);
t_47 = Big::S(16i64);
t_48 = __nm_bmul(t_46, t_47);
t_49 = __nm_badd(t_48, x_24);
t_50 = Big::S(16i64);
t_51 = __nm_bmul(t_49, t_50);
t_52 = __nm_badd(t_51, x_30);
t_53 = Big::S(4i64);
t_54 = __nm_badd(a1, t_53);
t_55 = Tstd_Tuple2_686bac9e { f_0: t_52, f_1: t_54 };
r_56 = Tstd_Result_7473c82f { v: Arc::new(__nm_Tstd_Result_7473c82f::C0(t_55)) };
}
r_57 = r_56;
}
return r_57;
}

fn k_std_json_hex4_1cd078c6_u_k1592619a__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C9) };
}

pub fn k_std_json_hex4_1cd078c6_u_k1592619a() -> Tstd_json_ErrorCode { __nm_konst(15036835261453257963u64, "k_std_json_hex4_1cd078c6_u_k1592619a", k_std_json_hex4_1cd078c6_u_k1592619a__nm_init) }

fn k_std_json_hex4_1cd078c6_u_k26a3c27a__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C2) };
}

pub fn k_std_json_hex4_1cd078c6_u_k26a3c27a() -> Tstd_json_ErrorCode { __nm_konst(15124809326792021370u64, "k_std_json_hex4_1cd078c6_u_k26a3c27a", k_std_json_hex4_1cd078c6_u_k26a3c27a__nm_init) }

pub fn k_std_json_hex_digit_82416c8c(mut a0: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut r_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut r_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut r_15: Big = Big::default();
let mut r_16: Big = Big::default();
let mut r_17: Big = Big::default();
t_0 = Big::S(48i64);
t_1 = __nm_ble(t_0, a0.clone());
if (t_1) != 0 {
t_2 = Big::S(57i64);
r_3 = __nm_ble(a0.clone(), t_2);
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
t_4 = Big::S(48i64);
r_17 = __nm_bsub(a0, t_4);
} else {
t_5 = Big::S(97i64);
t_6 = __nm_ble(t_5, a0.clone());
if (t_6) != 0 {
t_7 = Big::S(102i64);
r_8 = __nm_ble(a0.clone(), t_7);
} else {
r_8 = 0u8;
}
if (r_8) != 0 {
t_9 = Big::S(87i64);
r_16 = __nm_bsub(a0, t_9);
} else {
t_10 = Big::S(65i64);
t_11 = __nm_ble(t_10, a0.clone());
if (t_11) != 0 {
t_12 = Big::S(70i64);
r_13 = __nm_ble(a0.clone(), t_12);
} else {
r_13 = 0u8;
}
if (r_13) != 0 {
t_14 = Big::S(55i64);
r_15 = __nm_bsub(a0, t_14);
} else {
r_15 = Big::S(-1i64);
}
r_16 = r_15;
}
r_17 = r_16;
}
return r_17;
}

pub fn k_std_json_ident_aed089cb_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>, mut a3: Big) -> Tstd_Result_ab83b3c2 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Tuple2_c8ff83f8 = Tstd_Tuple2_c8ff83f8::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_6: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_22: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut r_23: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut r_24: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<String> = Arc::new(String::new());
let mut tcp_a3: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.ident");
t_0 = __nm_bofu(((__nm_sblen(&*{a2.clone()})) as u128));
t_1 = __nm_ble(t_0, a3.clone());
if (t_1) != 0 {
t_2 = Tstd_Tuple2_c8ff83f8 { f_0: 0u8, f_1: a1 };
r_24 = Tstd_Result_ab83b3c2 { v: Arc::new(__nm_Tstd_Result_ab83b3c2::C0(t_2)) };
} else {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = __nm_ble(t_3, a1.clone());
if (t_4) != 0 {
t_5 = k_std_json_ident_aed089cb_u_kb5412684();
t_6 = Tstd_Tuple2_b04ef307 { f_0: t_5, f_1: a1 };
r_23 = Tstd_Result_ab83b3c2 { v: Arc::new(__nm_Tstd_Result_ab83b3c2::C1(t_6)) };
} else {
t_7 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_7, a1.clone())))) != 0 {
__nm_fail("std.json.ident", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_8 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bofu(((__nm_sblen(&*{a2.clone()})) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_10, a3.clone())))) != 0 {
__nm_fail("std.json.ident", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_11 = __nm_sbat(&*{a2.clone()}, ((__nm_btos(a3.clone())) as u64));
t_12 = __nm_bofu(((t_11) as u128));
t_13 = __nm_beq(t_9, t_12);
if (t_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a1, t_14);
t_16 = Big::S(1i64);
t_17 = __nm_badd(a3, t_16);
tcp_a0 = a0;
tcp_a1 = t_15;
tcp_a2 = a2;
tcp_a3 = t_17;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_18 = k_std_json_ident_aed089cb_u_kfb23ecd4();
t_19 = Big::S(1i64);
t_20 = __nm_badd(a1, t_19);
t_21 = Tstd_Tuple2_b04ef307 { f_0: t_18, f_1: t_20 };
r_22 = Tstd_Result_ab83b3c2 { v: Arc::new(__nm_Tstd_Result_ab83b3c2::C1(t_21)) };
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}
}

fn k_std_json_ident_aed089cb_u_kb5412684__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_ident_aed089cb_u_kb5412684() -> Tstd_json_ErrorCode { __nm_konst(10723246667501373033u64, "k_std_json_ident_aed089cb_u_kb5412684", k_std_json_ident_aed089cb_u_kb5412684__nm_init) }

fn k_std_json_ident_aed089cb_u_kfb23ecd4__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C7) };
}

pub fn k_std_json_ident_aed089cb_u_kfb23ecd4() -> Tstd_json_ErrorCode { __nm_konst(8759146066976017909u64, "k_std_json_ident_aed089cb_u_kfb23ecd4", k_std_json_ident_aed089cb_u_kfb23ecd4__nm_init) }

pub fn k_std_json_int_digits_463d7237_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut r_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_21: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: u8 = 0u8;
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.int_digits");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_blt(a4.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_2, a4.clone())))) != 0 {
__nm_fail("std.json.int_digits", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a4.clone())) as u64));
r_4 = __nm_bofu(((t_3) as u128));
} else {
r_4 = Big::S(-1i64);
}
x_5 = r_4;
t_6 = Big::S(48i64);
t_7 = __nm_ble(t_6, x_5.clone());
if (t_7) != 0 {
t_8 = Big::S(57i64);
r_9 = __nm_ble(x_5.clone(), t_8);
} else {
r_9 = 0u8;
}
if (r_9) != 0 {
t_10 = Big::S(10i64);
t_11 = __nm_bmul(a3.clone(), t_10);
t_12 = Big::S(48i64);
t_13 = __nm_bsub(x_5, t_12);
x_14 = __nm_badd(t_11, t_13);
t_15 = k_std_json_int_digits_463d7237_u_k39e6b428();
t_16 = __nm_blt(t_15, x_14.clone());
if (t_16) != 0 {
t_17 = Big::S(0i64);
r_20 = k_std_json_long_int_edb6cf86_u(a0, a1, a2, a3, a4, t_17);
} else {
t_18 = Big::S(1i64);
t_19 = __nm_badd(a4, t_18);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_14;
tcp_a4 = t_19;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_21 = r_20;
} else {
r_21 = k_std_json_number_eec4f347_u(a0, a1, a2, a3, a4);
}
return r_21;
}
}

fn k_std_json_int_digits_463d7237_u_k39e6b428__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_std_json_int_digits_463d7237_u_k39e6b428() -> Big { __nm_konst(9596938086574855685u64, "k_std_json_int_digits_463d7237_u_k39e6b428", k_std_json_int_digits_463d7237_u_k39e6b428__nm_init) }

pub fn k_std_json_integer_5cfbbba8_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_3: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut r_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut r_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut r_24: u8 = 0u8;
let mut t_25: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut r_30: Big = Big::default();
let mut t_31: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_32: Big = Big::default();
let mut r_33: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut r_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_41: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_42: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_43: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_44: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_ble(t_0, a3.clone());
if (t_1) != 0 {
t_2 = k_std_json_integer_5cfbbba8_u_k0df96473();
t_3 = Tstd_Tuple2_b04ef307 { f_0: t_2, f_1: a3 };
r_44 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_3)) };
} else {
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_4, a3.clone())))) != 0 {
__nm_fail("std.json.integer", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a3.clone())) as u64));
x_6 = __nm_bofu(((t_5) as u128));
t_7 = Big::S(1i64);
x_8 = __nm_badd(a3, t_7);
t_9 = Big::S(48i64);
t_10 = __nm_beq(x_6.clone(), t_9);
if (t_10) != 0 {
t_11 = Big::S(48i64);
t_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_13 = __nm_blt(x_8.clone(), t_12);
if (t_13) != 0 {
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_8.clone(), Big::S(0i64))) | (__nm_ble(t_14, x_8.clone())))) != 0 {
__nm_fail("std.json.integer", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_15 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_8.clone())) as u64));
r_16 = __nm_bofu(((t_15) as u128));
} else {
r_16 = Big::S(-1i64);
}
t_17 = __nm_ble(t_11, r_16);
if (t_17) != 0 {
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_19 = __nm_blt(x_8.clone(), t_18);
if (t_19) != 0 {
t_20 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_8.clone(), Big::S(0i64))) | (__nm_ble(t_20, x_8.clone())))) != 0 {
__nm_fail("std.json.integer", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_21 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_8.clone())) as u64));
r_22 = __nm_bofu(((t_21) as u128));
} else {
r_22 = Big::S(-1i64);
}
t_23 = Big::S(57i64);
r_24 = __nm_ble(r_22, t_23);
} else {
r_24 = 0u8;
}
if (r_24) != 0 {
t_25 = k_std_json_integer_5cfbbba8_u_k9290ef04();
t_26 = Big::S(1i64);
x_27 = __nm_badd(x_8, t_26);
t_28 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_29 = __nm_blt(t_28, x_27.clone());
if (t_29) != 0 {
r_30 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_30 = x_27;
}
t_31 = Tstd_Tuple2_b04ef307 { f_0: t_25, f_1: r_30 };
r_33 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_31)) };
} else {
t_32 = Big::S(0i64);
r_33 = k_std_json_number_eec4f347_u(a0, a1, a2, t_32, x_8);
}
r_43 = r_33;
} else {
t_34 = Big::S(48i64);
t_35 = __nm_ble(t_34, x_6.clone());
if (t_35) != 0 {
t_36 = Big::S(57i64);
r_37 = __nm_ble(x_6.clone(), t_36);
} else {
r_37 = 0u8;
}
if (r_37) != 0 {
t_38 = Big::S(48i64);
t_39 = __nm_bsub(x_6, t_38);
r_42 = k_std_json_int_digits_463d7237_u(a0, a1, a2, t_39, x_8);
} else {
t_40 = k_std_json_integer_5cfbbba8_u_k9290ef04();
t_41 = Tstd_Tuple2_b04ef307 { f_0: t_40, f_1: x_8 };
r_42 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_41)) };
}
r_43 = r_42;
}
r_44 = r_43;
}
return r_44;
}

fn k_std_json_integer_5cfbbba8_u_k0df96473__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_integer_5cfbbba8_u_k0df96473() -> Tstd_json_ErrorCode { __nm_konst(10255789701619529530u64, "k_std_json_integer_5cfbbba8_u_k0df96473", k_std_json_integer_5cfbbba8_u_k0df96473__nm_init) }

fn k_std_json_integer_5cfbbba8_u_k9290ef04__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C10) };
}

pub fn k_std_json_integer_5cfbbba8_u_k9290ef04() -> Tstd_json_ErrorCode { __nm_konst(4641087258055973483u64, "k_std_json_integer_5cfbbba8_u_k9290ef04", k_std_json_integer_5cfbbba8_u_k9290ef04__nm_init) }

pub fn k_std_json_line_start_285aa63d_u(mut a0: Arc<String>, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut r_12: Big = Big::default();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.line_start");
t_0 = Big::S(0i64);
t_1 = __nm_ble(a1.clone(), t_0);
if (t_1) != 0 {
r_12 = Big::S(0i64);
} else {
t_2 = Big::S(1i64);
t_3 = __nm_bsub(a1.clone(), t_2);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("std.json.line_start", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_3)) as u64));
t_6 = __nm_bofu(((t_5) as u128));
t_7 = Big::S(10i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_11 = a1;
} else {
t_9 = Big::S(1i64);
t_10 = __nm_bsub(a1, t_9);
tcp_a0 = a0;
tcp_a1 = t_10;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_12 = r_11;
}
return r_12;
}
}

pub fn k_std_json_long_int_edb6cf86_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big, mut a5: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut r_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut r_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut r_32: u8 = 0u8;
let mut t_33: f64 = 0.0f64;
let mut r_34: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_35: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_36: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: u8 = 0u8;
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.long_int");
t_0 = Big::S(48i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(a4.clone(), t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_3, a4.clone())))) != 0 {
__nm_fail("std.json.long_int", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a4.clone())) as u64));
r_5 = __nm_bofu(((t_4) as u128));
} else {
r_5 = Big::S(-1i64);
}
t_6 = __nm_ble(t_0, r_5);
if (t_6) != 0 {
t_7 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_8 = __nm_blt(a4.clone(), t_7);
if (t_8) != 0 {
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_9, a4.clone())))) != 0 {
__nm_fail("std.json.long_int", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_10 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a4.clone())) as u64));
r_11 = __nm_bofu(((t_10) as u128));
} else {
r_11 = Big::S(-1i64);
}
t_12 = Big::S(57i64);
r_13 = __nm_ble(r_11, t_12);
} else {
r_13 = 0u8;
}
if (r_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a4, t_14);
t_16 = Big::S(1i64);
t_17 = __nm_badd(a5, t_16);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_15;
tcp_a5 = t_17;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_19 = __nm_blt(a4.clone(), t_18);
if (t_19) != 0 {
t_20 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_20, a4.clone())))) != 0 {
__nm_fail("std.json.long_int", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_21 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a4.clone())) as u64));
r_22 = __nm_bofu(((t_21) as u128));
} else {
r_22 = Big::S(-1i64);
}
x_23 = r_22;
t_24 = Big::S(46i64);
t_25 = __nm_beq(x_23.clone(), t_24);
if (t_25) != 0 {
t_26 = Big::S(0i64);
t_27 = Big::S(1i64);
t_28 = __nm_badd(a4, t_27);
r_35 = k_std_json_decimal_go_f107a97b_u(a0, a1, a2, a3, a5, t_26, t_28);
} else {
t_29 = Big::S(101i64);
t_30 = __nm_beq(x_23.clone(), t_29);
if (t_30) != 0 {
r_32 = 1u8;
} else {
t_31 = Big::S(69i64);
r_32 = __nm_beq(x_23, t_31);
}
if (r_32) != 0 {
r_34 = k_std_json_exponent_b877d0e1_u(a0, a1, a2, a3, a5, a4);
} else {
t_33 = __nm_btof64(a3);
r_34 = k_std_json_scale_4b626cb2_u(a0, a1, a2, t_33, a5, a4);
}
r_35 = r_34;
}
r_36 = r_35;
}
return r_36;
}
}

pub fn k_std_json_member_9e579988_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big, mut a3: Tstd_Map_17adf611) -> Tstd_Result_59df9e99 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut v_4: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut r_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut v_17: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_17adf611 = Tstd_Map_17adf611::__nm_zero();
let mut v_20: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_21: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_25: Big = Big::default();
let mut x_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut r_29: Big = Big::default();
let mut t_30: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_31: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_32: Big = Big::default();
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut r_36: Big = Big::default();
let mut t_37: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_38: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_39: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut v_40: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_41: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
t_0 = Big::S(1i64);
t_1 = __nm_badd(a1, t_0);
t_2 = k_std_json_member_9e579988_u_kf72c0c3b();
t_3 = k_std_json_string_e1a1e89c_u(a0.clone(), t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_dcd1f413::C0(__f0) => {
v_4 = __f0;
x_5 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), v_4.f_1);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_7 = __nm_blt(x_5.clone(), t_6);
if (t_7) != 0 {
t_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_8, x_5.clone())))) != 0 {
__nm_fail("std.json.member", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_9 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_5.clone())) as u64));
r_10 = __nm_bofu(((t_9) as u128));
} else {
r_10 = Big::S(-1i64);
}
x_11 = r_10;
t_12 = Big::S(58i64);
t_13 = __nm_beq(x_11.clone(), t_12);
if (t_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(x_5, t_14);
t_16 = k_std_json_value_4256ee87_u(a0.clone(), t_15, a2.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_59df9e99::C0(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_std_map_insert_289993a4_u(t_18, a3, v_4.f_0, v_17.f_0);
r_21 = k_std_json_object_8e93915b_u(a0, v_17.f_1, a2, 0u8, t_19);
}
__nm_Tstd_Result_59df9e99::C1(__f0) => {
v_20 = __f0;
r_21 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_21;
} else {
t_22 = Big::S(-1i64);
t_23 = __nm_beq(x_11, t_22);
if (t_23) != 0 {
t_24 = k_std_json_member_9e579988_u_k10dadf6f();
t_25 = Big::S(1i64);
x_26 = __nm_badd(x_5, t_25);
t_27 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_28 = __nm_blt(t_27, x_26.clone());
if (t_28) != 0 {
r_29 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_29 = x_26;
}
t_30 = Tstd_Tuple2_b04ef307 { f_0: t_24, f_1: r_29 };
r_38 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_30)) };
} else {
t_31 = k_std_json_member_9e579988_u_k4b4b7c15();
t_32 = Big::S(1i64);
x_33 = __nm_badd(x_5, t_32);
t_34 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_35 = __nm_blt(t_34, x_33.clone());
if (t_35) != 0 {
r_36 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_36 = x_33;
}
t_37 = Tstd_Tuple2_b04ef307 { f_0: t_31, f_1: r_36 };
r_38 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_37)) };
}
r_39 = r_38;
}
r_41 = r_39;
}
__nm_Tstd_Result_dcd1f413::C1(__f0) => {
v_40 = __f0;
r_41 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

fn k_std_json_member_9e579988_u_k10dadf6f__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C1) };
}

pub fn k_std_json_member_9e579988_u_k10dadf6f() -> Tstd_json_ErrorCode { __nm_konst(9888952235528091286u64, "k_std_json_member_9e579988_u_k10dadf6f", k_std_json_member_9e579988_u_k10dadf6f__nm_init) }

fn k_std_json_member_9e579988_u_k4b4b7c15__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C4) };
}

pub fn k_std_json_member_9e579988_u_k4b4b7c15() -> Tstd_json_ErrorCode { __nm_konst(183335635474045538u64, "k_std_json_member_9e579988_u_k4b4b7c15", k_std_json_member_9e579988_u_k4b4b7c15__nm_init) }

fn k_std_json_member_9e579988_u_kf72c0c3b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_std_json_member_9e579988_u_kf72c0c3b() -> Arc<String> { __nm_konst(4817091250635752599u64, "k_std_json_member_9e579988_u_kf72c0c3b", k_std_json_member_9e579988_u_kf72c0c3b__nm_init) }

pub fn k_std_json_number_eec4f347_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: Big, mut a4: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u64 = 0u64;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_23: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut r_27: u8 = 0u8;
let mut t_28: f64 = 0.0f64;
let mut t_29: f64 = 0.0f64;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u64 = 0u64;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_35: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut t_36: Big = Big::default();
let mut t_37: i64 = 0i64;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u64 = 0u64;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_43: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut r_44: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_45: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_46: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_47: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_blt(a4.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_2, a4.clone())))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a4.clone())) as u64));
r_4 = __nm_bofu(((t_3) as u128));
} else {
r_4 = Big::S(-1i64);
}
x_5 = r_4;
t_6 = Big::S(46i64);
t_7 = __nm_beq(x_5.clone(), t_6);
if (t_7) != 0 {
t_8 = Big::S(0i64);
t_9 = Big::S(0i64);
t_10 = Big::S(1i64);
t_11 = __nm_badd(a4, t_10);
r_47 = k_std_json_decimal_go_f107a97b_u(a0, a1, a2, a3, t_8, t_9, t_11);
} else {
t_12 = Big::S(101i64);
t_13 = __nm_beq(x_5.clone(), t_12);
if (t_13) != 0 {
r_15 = 1u8;
} else {
t_14 = Big::S(69i64);
r_15 = __nm_beq(x_5, t_14);
}
if (r_15) != 0 {
t_16 = Big::S(0i64);
r_46 = k_std_json_exponent_b877d0e1_u(a0, a1, a2, a3, t_16, a4);
} else {
if (a2) != 0 {
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a3.clone())))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_17 = ((__nm_btos(a3)) as u64);
t_18 = __nm_bsub(a4.clone(), a1.clone());
t_19 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), a1.clone()), t_18.clone())))))))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_20 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_18.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_20)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_21 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_18)) as u64));
t_22 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C0(t_17, t_21)) };
t_23 = Tstd_Tuple2_b83886f3 { f_0: t_22, f_1: a4 };
r_45 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_23)) };
} else {
t_24 = Big::S(0i64);
t_25 = __nm_beq(a3.clone(), t_24);
if (t_25) != 0 {
r_27 = 1u8;
} else {
t_26 = k_std_json_number_eec4f347_u_k75ba7a65();
r_27 = __nm_blt(t_26, a3.clone());
}
if (r_27) != 0 {
t_28 = __nm_btof64(a3);
t_29 = f64::from_bits((((((t_28).to_bits()) as u64) ^ (9223372036854775808u64))) as u64);
t_30 = __nm_bsub(a4.clone(), a1.clone());
t_31 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), a1.clone()), t_30.clone())))))))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_32 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_33 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_30)) as u64));
t_34 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C2(t_29, t_33)) };
t_35 = Tstd_Tuple2_b83886f3 { f_0: t_34, f_1: a4 };
r_44 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_35)) };
} else {
t_36 = __nm_bneg(a3);
if (((__nm_blt(t_36.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_36.clone())))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_37 = ((__nm_btos(t_36)) as i64);
t_38 = __nm_bsub(a4.clone(), a1.clone());
t_39 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), a1.clone()), t_38.clone())))))))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_40 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_38.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.number", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_41 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_38)) as u64));
t_42 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C1(t_37, t_41)) };
t_43 = Tstd_Tuple2_b83886f3 { f_0: t_42, f_1: a4 };
r_44 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_43)) };
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
}
return r_47;
}

fn k_std_json_number_eec4f347_u_k75ba7a65__nm_init() -> Big {
return __nm_blit("9223372036854775808");
}

pub fn k_std_json_number_eec4f347_u_k75ba7a65() -> Big { __nm_konst(17549314748590634589u64, "k_std_json_number_eec4f347_u_k75ba7a65", k_std_json_number_eec4f347_u_k75ba7a65__nm_init) }

pub fn k_std_json_object_8e93915b_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big, mut a3: u8, mut a4: Tstd_Map_17adf611) -> Tstd_Result_59df9e99 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Big = Big::default();
let mut t_15: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_25: Big = Big::default();
let mut x_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut r_29: Big = Big::default();
let mut t_30: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_31: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut r_41: Big = Big::default();
let mut x_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_48: Big = Big::default();
let mut x_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut r_52: Big = Big::default();
let mut t_53: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_57: Big = Big::default();
let mut x_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut r_61: Big = Big::default();
let mut t_62: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_63: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_64: Big = Big::default();
let mut x_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut r_68: Big = Big::default();
let mut t_69: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_70: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_71: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_72: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_73: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_74: Big = Big::default();
let mut x_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut r_78: Big = Big::default();
let mut t_79: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_80: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_81: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_82: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_83: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
x_0 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), a1);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_3, x_0.clone())))) != 0 {
__nm_fail("std.json.object", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_0.clone())) as u64));
r_5 = __nm_bofu(((t_4) as u128));
} else {
r_5 = Big::S(-1i64);
}
x_6 = r_5;
t_7 = Big::S(-1i64);
t_8 = __nm_beq(x_6.clone(), t_7);
if (t_8) != 0 {
t_9 = k_std_json_object_8e93915b_u_k1499d04c();
t_10 = Big::S(1i64);
x_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_13 = __nm_blt(t_12, x_11.clone());
if (t_13) != 0 {
r_14 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_14 = x_11;
}
t_15 = Tstd_Tuple2_b04ef307 { f_0: t_9, f_1: r_14 };
r_83 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_15)) };
} else {
t_16 = Big::S(125i64);
t_17 = __nm_beq(x_6.clone(), t_16);
if (t_17) != 0 {
t_18 = Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C5(a4)) };
t_19 = Big::S(1i64);
t_20 = __nm_badd(x_0, t_19);
t_21 = Tstd_Tuple2_76d92a13 { f_0: t_18, f_1: t_20 };
r_82 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_21)) };
} else {
if (a3) != 0 {
t_22 = Big::S(34i64);
t_23 = __nm_beq(x_6, t_22);
if (t_23) != 0 {
r_31 = k_std_json_member_9e579988_u(a0, x_0, a2, a4);
} else {
t_24 = k_std_json_object_8e93915b_u_kcf53ff87();
t_25 = Big::S(1i64);
x_26 = __nm_badd(x_0, t_25);
t_27 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_28 = __nm_blt(t_27, x_26.clone());
if (t_28) != 0 {
r_29 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_29 = x_26;
}
t_30 = Tstd_Tuple2_b04ef307 { f_0: t_24, f_1: r_29 };
r_31 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_30)) };
}
r_81 = r_31;
} else {
t_32 = Big::S(44i64);
t_33 = __nm_beq(x_6, t_32);
if (t_33) != 0 {
t_34 = Big::S(1i64);
t_35 = __nm_badd(x_0, t_34);
x_36 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), t_35);
t_37 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_38 = __nm_blt(x_36.clone(), t_37);
if (t_38) != 0 {
t_39 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_36.clone(), Big::S(0i64))) | (__nm_ble(t_39, x_36.clone())))) != 0 {
__nm_fail("std.json.object", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_40 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_36.clone())) as u64));
r_41 = __nm_bofu(((t_40) as u128));
} else {
r_41 = Big::S(-1i64);
}
x_42 = r_41;
t_43 = Big::S(34i64);
t_44 = __nm_beq(x_42.clone(), t_43);
if (t_44) != 0 {
r_72 = k_std_json_member_9e579988_u(a0, x_36, a2, a4);
} else {
t_45 = Big::S(125i64);
t_46 = __nm_beq(x_42.clone(), t_45);
if (t_46) != 0 {
t_47 = k_std_json_object_8e93915b_u_kf2dba57a();
t_48 = Big::S(1i64);
x_49 = __nm_badd(x_36, t_48);
t_50 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_51 = __nm_blt(t_50, x_49.clone());
if (t_51) != 0 {
r_52 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_52 = x_49;
}
t_53 = Tstd_Tuple2_b04ef307 { f_0: t_47, f_1: r_52 };
r_71 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_53)) };
} else {
t_54 = Big::S(-1i64);
t_55 = __nm_beq(x_42, t_54);
if (t_55) != 0 {
t_56 = k_std_json_object_8e93915b_u_k0ba158c5();
t_57 = Big::S(1i64);
x_58 = __nm_badd(x_36, t_57);
t_59 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_60 = __nm_blt(t_59, x_58.clone());
if (t_60) != 0 {
r_61 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_61 = x_58;
}
t_62 = Tstd_Tuple2_b04ef307 { f_0: t_56, f_1: r_61 };
r_70 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_62)) };
} else {
t_63 = k_std_json_object_8e93915b_u_kcf53ff87();
t_64 = Big::S(1i64);
x_65 = __nm_badd(x_36, t_64);
t_66 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_67 = __nm_blt(t_66, x_65.clone());
if (t_67) != 0 {
r_68 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_68 = x_65;
}
t_69 = Tstd_Tuple2_b04ef307 { f_0: t_63, f_1: r_68 };
r_70 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_69)) };
}
r_71 = r_70;
}
r_72 = r_71;
}
r_80 = r_72;
} else {
t_73 = k_std_json_object_8e93915b_u_ke8bc30ba();
t_74 = Big::S(1i64);
x_75 = __nm_badd(x_0, t_74);
t_76 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_77 = __nm_blt(t_76, x_75.clone());
if (t_77) != 0 {
r_78 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_78 = x_75;
}
t_79 = Tstd_Tuple2_b04ef307 { f_0: t_73, f_1: r_78 };
r_80 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_79)) };
}
r_81 = r_80;
}
r_82 = r_81;
}
r_83 = r_82;
}
return r_83;
}

fn k_std_json_object_8e93915b_u_k0ba158c5__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_object_8e93915b_u_k0ba158c5() -> Tstd_json_ErrorCode { __nm_konst(13927968469595276325u64, "k_std_json_object_8e93915b_u_k0ba158c5", k_std_json_object_8e93915b_u_k0ba158c5__nm_init) }

fn k_std_json_object_8e93915b_u_k1499d04c__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C1) };
}

pub fn k_std_json_object_8e93915b_u_k1499d04c() -> Tstd_json_ErrorCode { __nm_konst(16879674607999543931u64, "k_std_json_object_8e93915b_u_k1499d04c", k_std_json_object_8e93915b_u_k1499d04c__nm_init) }

fn k_std_json_object_8e93915b_u_kcf53ff87__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C13) };
}

pub fn k_std_json_object_8e93915b_u_kcf53ff87() -> Tstd_json_ErrorCode { __nm_konst(16989783705040682484u64, "k_std_json_object_8e93915b_u_kcf53ff87", k_std_json_object_8e93915b_u_kcf53ff87__nm_init) }

fn k_std_json_object_8e93915b_u_ke8bc30ba__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C6) };
}

pub fn k_std_json_object_8e93915b_u_ke8bc30ba() -> Tstd_json_ErrorCode { __nm_konst(17633610207769963732u64, "k_std_json_object_8e93915b_u_ke8bc30ba", k_std_json_object_8e93915b_u_ke8bc30ba__nm_init) }

fn k_std_json_object_8e93915b_u_kf2dba57a__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C15) };
}

pub fn k_std_json_object_8e93915b_u_kf2dba57a() -> Tstd_json_ErrorCode { __nm_konst(13087959697309566635u64, "k_std_json_object_8e93915b_u_kf2dba57a", k_std_json_object_8e93915b_u_kf2dba57a__nm_init) }

pub fn k_std_json_parse_885eab89(mut a0: Arc<String>) -> Tstd_Result_84f52bec {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut v_3: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut r_12: Big = Big::default();
let mut t_13: Tstd_json_Error = Tstd_json_Error::__nm_zero();
let mut r_14: Tstd_Result_84f52bec = Tstd_Result_84f52bec::__nm_zero();
let mut v_15: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_16: Tstd_json_Error = Tstd_json_Error::__nm_zero();
let mut r_17: Tstd_Result_84f52bec = Tstd_Result_84f52bec::__nm_zero();
t_0 = Big::S(0i64);
t_1 = Big::S(128i64);
t_2 = k_std_json_value_4256ee87_u(a0.clone(), t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_59df9e99::C0(__f0) => {
v_3 = __f0;
x_4 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), v_3.f_1);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_6 = __nm_blt(x_4.clone(), t_5);
if (t_6) != 0 {
t_7 = k_std_json_parse_885eab89_kfa49d635();
t_8 = Big::S(1i64);
x_9 = __nm_badd(x_4, t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = __nm_blt(t_10, x_9.clone());
if (t_11) != 0 {
r_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
} else {
r_12 = x_9;
}
t_13 = k_std_json_error_at_8d6f3a3b_u(a0, t_7, r_12);
r_14 = Tstd_Result_84f52bec { v: Arc::new(__nm_Tstd_Result_84f52bec::C1(t_13)) };
} else {
r_14 = Tstd_Result_84f52bec { v: Arc::new(__nm_Tstd_Result_84f52bec::C0(v_3.f_0)) };
}
r_17 = r_14;
}
__nm_Tstd_Result_59df9e99::C1(__f0) => {
v_15 = __f0;
t_16 = k_std_json_error_at_8d6f3a3b_u(a0, v_15.f_0, v_15.f_1);
r_17 = Tstd_Result_84f52bec { v: Arc::new(__nm_Tstd_Result_84f52bec::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_std_json_parse_885eab89_kfa49d635__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C16) };
}

pub fn k_std_json_parse_885eab89_kfa49d635() -> Tstd_json_ErrorCode { __nm_konst(13550755259998521453u64, "k_std_json_parse_885eab89_kfa49d635", k_std_json_parse_885eab89_kfa49d635__nm_init) }

fn k_std_json_pow10_70f40ad6__nm_init() -> Arc<Vec<f64>> {
return k_std_json_pow10_70f40ad6_k6c5cf859();
}

pub fn k_std_json_pow10_70f40ad6() -> Arc<Vec<f64>> { __nm_konst(13123085225208554431u64, "k_std_json_pow10_70f40ad6", k_std_json_pow10_70f40ad6__nm_init) }

fn k_std_json_pow10_70f40ad6_k6c5cf859__nm_init() -> Arc<Vec<f64>> {
let mut t_0: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_96: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_97: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_101: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_102: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_106: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_109: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_111: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_112: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_115: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_116: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_120: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_121: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_124: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_146: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_147: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_148: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_151: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_156: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_157: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_158: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_159: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_161: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_162: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_165: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_166: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_167: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_172: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_174: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_175: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_176: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_178: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_179: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_180: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_189: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_190: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_192: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_194: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_195: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_196: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_197: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_198: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_199: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_200: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_201: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_202: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_204: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_205: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_206: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_208: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_209: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_210: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_211: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_212: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_213: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_214: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_215: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_216: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_217: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_219: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_220: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_221: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_222: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_223: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_224: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_225: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_227: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_228: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_229: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_230: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_231: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_234: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_235: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_237: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_238: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_239: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_240: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_241: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_242: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_243: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_244: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_245: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_246: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_248: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_249: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_250: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_252: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_253: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_254: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_255: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_256: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_257: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_258: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_260: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_261: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_262: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_263: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_264: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_265: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_266: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_267: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_268: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_269: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_270: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_271: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_274: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_275: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_276: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_279: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_280: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_281: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_282: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_283: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_284: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_286: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_287: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_291: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_295: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_296: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_297: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_298: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_299: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_300: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_302: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_303: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_304: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_305: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_306: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_307: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_308: Arc<Vec<f64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<f64>::new());
t_1 = { let mut __t = t_0; let __v = f64::from_bits(4607182418800017408u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = f64::from_bits(4621819117588971520u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = f64::from_bits(4636737291354636288u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = f64::from_bits(4652007308841189376u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = f64::from_bits(4666723172467343360u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = f64::from_bits(4681608360884174848u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = f64::from_bits(4696837146684686336u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = f64::from_bits(4711630319722168320u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = f64::from_bits(4726483295884279808u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = f64::from_bits(4741671816366391296u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = f64::from_bits(4756540486875873280u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = f64::from_bits(4771362005757984768u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = f64::from_bits(4786511204640096256u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = f64::from_bits(4801453603149578240u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = f64::from_bits(4816244402031689728u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = f64::from_bits(4831355200913801216u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = f64::from_bits(4846369599423283200u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = f64::from_bits(4861130398305394688u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = f64::from_bits(4876203697187506176u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = f64::from_bits(4891288408196988160u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = f64::from_bits(4906019910204099648u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = f64::from_bits(4921056587992461136u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = f64::from_bits(4936209963552724370u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_24 = { let mut __t = t_23; let __v = f64::from_bits(4950912855330343670u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_25 = { let mut __t = t_24; let __v = f64::from_bits(4965913770331839924u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = f64::from_bits(4981134201117475473u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = f64::from_bits(4995809153217856309u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = f64::from_bits(5010775143622804482u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = f64::from_bits(5026061058026967681u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = f64::from_bits(5040708725286295329u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = f64::from_bits(5055640609639927018u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_32 = { let mut __t = t_31; let __v = f64::from_bits(5070927765361438756u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = f64::from_bits(5085611494797045271u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = f64::from_bits(5100510072459938204u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = f64::from_bits(5115755594818026499u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = f64::from_bits(5130517386810051970u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_37 = { let mut __t = t_36; let __v = f64::from_bits(5145383438407770339u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = f64::from_bits(5160588303184390427u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = f64::from_bits(5175426328141668785u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = f64::from_bits(5190260616003865117u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_41 = { let mut __t = t_40; let __v = f64::from_bits(5205425776111082661u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_42 = { let mut __t = t_41; let __v = f64::from_bits(5220338247323490791u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = f64::from_bits(5235141515912716385u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = f64::from_bits(5250267901928720505u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_45 = { let mut __t = t_44; let __v = f64::from_bits(5265253074562153804u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_46 = { let mut __t = t_45; let __v = f64::from_bits(5280026050892618910u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = f64::from_bits(5295114571585172422u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = f64::from_bits(5310170741700075612u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_49 = { let mut __t = t_48; let __v = f64::from_bits(5324914135746594931u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_50 = { let mut __t = t_49; let __v = f64::from_bits(5339965678584216207u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_51 = { let mut __t = t_50; let __v = f64::from_bits(5355091182177117338u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_52 = { let mut __t = t_51; let __v = f64::from_bits(5369805687274470848u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_53 = { let mut __t = t_52; let __v = f64::from_bits(5384821118925634864u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = f64::from_bits(5400014330993143358u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_55 = { let mut __t = t_54; let __v = f64::from_bits(5414700624226077134u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_56 = { let mut __t = t_55; let __v = f64::from_bits(5429680791046716481u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_57 = { let mut __t = t_56; let __v = f64::from_bits(5444940124671458729u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_58 = { let mut __t = t_57; let __v = f64::from_bits(5459598867255545107u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_59 = { let mut __t = t_58; let __v = f64::from_bits(5474544595765125207u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_60 = { let mut __t = t_59; let __v = f64::from_bits(5489849056681572461u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_61 = { let mut __t = t_60; let __v = f64::from_bits(5504500338876674884u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = f64::from_bits(5519412436223111189u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_63 = { let mut __t = t_62; let __v = f64::from_bits(5534674858185628699u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_64 = { let mut __t = t_63; let __v = f64::from_bits(5549404963419349393u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_65 = { let mut __t = t_64; let __v = f64::from_bits(5564284217833028085u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_66 = { let mut __t = t_65; let __v = f64::from_bits(5579505586129598578u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_67 = { let mut __t = t_66; let __v = f64::from_bits(5594312666986969927u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_68 = { let mut __t = t_67; let __v = f64::from_bits(5609159848224127513u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_69 = { let mut __t = t_68; let __v = f64::from_bits(5624341125050046623u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_70 = { let mut __t = t_69; let __v = f64::from_bits(5639223377414889316u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_71 = { let mut __t = t_70; let __v = f64::from_bits(5654039237190600509u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_72 = { let mut __t = t_71; let __v = f64::from_bits(5669181362189711628u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_73 = { let mut __t = t_72; let __v = f64::from_bits(5684137024229819303u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_74 = { let mut __t = t_73; let __v = f64::from_bits(5698922296640836753u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_75 = { let mut __t = t_74; let __v = f64::from_bits(5714026187434080693u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_76 = { let mut __t = t_75; let __v = f64::from_bits(5729053538610189329u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_77 = { let mut __t = t_76; let __v = f64::from_bits(5743808940547873046u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_78 = { let mut __t = t_77; let __v = f64::from_bits(5758875493249449819u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_79 = { let mut __t = t_78; let __v = f64::from_bits(5773972853347434393u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_80 = { let mut __t = t_79; let __v = f64::from_bits(5788699084901003135u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_81 = { let mut __t = t_80; let __v = f64::from_bits(5803729174622436191u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_82 = { let mut __t = t_81; let __v = f64::from_bits(5818894902808190235u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_83 = { let mut __t = t_82; let __v = f64::from_bits(5833592647658521698u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_84 = { let mut __t = t_83; let __v = f64::from_bits(5848587129000908155u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_85 = { let mut __t = t_84; let __v = f64::from_bits(5863819622897374573u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_86 = { let mut __t = t_85; let __v = f64::from_bits(5878489548701575880u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_87 = { let mut __t = t_86; let __v = f64::from_bits(5893449256236299642u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_88 = { let mut __t = t_87; let __v = f64::from_bits(5908746951022133612u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_89 = { let mut __t = t_88; let __v = f64::from_bits(5923389709789098439u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_90 = { let mut __t = t_89; let __v = f64::from_bits(5938315458527276601u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_91 = { let mut __t = t_90; let __v = f64::from_bits(5953594944729471431u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_92 = { let mut __t = t_91; let __v = f64::from_bits(5968293054513797149u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_93 = { let mut __t = t_92; let __v = f64::from_bits(5983185640364723748u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_94 = { let mut __t = t_93; let __v = f64::from_bits(5998423672957854125u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_95 = { let mut __t = t_94; let __v = f64::from_bits(6013199508259175692u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_96 = { let mut __t = t_95; let __v = f64::from_bits(6028059708478020687u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_97 = { let mut __t = t_96; let __v = f64::from_bits(6043257259031049059u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_98 = { let mut __t = t_97; let __v = f64::from_bits(6058108998157561886u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_99 = { let mut __t = t_98; let __v = f64::from_bits(6072937571782577189u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_100 = { let mut __t = t_99; let __v = f64::from_bits(6088095589093318446u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_101 = { let mut __t = t_100; let __v = f64::from_bits(6103021453049119613u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_102 = { let mut __t = t_101; let __v = f64::from_bits(6117819141328598108u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_103 = { let mut __t = t_102; let __v = f64::from_bits(6132938551957418355u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_104 = { let mut __t = t_103; let __v = f64::from_bits(6147936803441821416u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_105 = { let mut __t = t_104; let __v = f64::from_bits(6162704330251049122u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_106 = { let mut __t = t_105; let __v = f64::from_bits(6177786039042055882u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_107 = { let mut __t = t_106; let __v = f64::from_bits(6192854981472359231u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_108 = { let mut __t = t_107; let __v = f64::from_bits(6207593053720795150u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_109 = { let mut __t = t_108; let __v = f64::from_bits(6222637944310812178u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_110 = { let mut __t = t_109; let __v = f64::from_bits(6237775920867971275u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_111 = { let mut __t = t_110; let __v = f64::from_bits(6252485228896883966u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_112 = { let mut __t = t_111; let __v = f64::from_bits(6267494164212496957u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_113 = { let mut __t = t_112; let __v = f64::from_bits(6282699556909163622u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_114 = { let mut __t = t_113; let __v = f64::from_bits(6297380774879948160u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_115 = { let mut __t = t_114; let __v = f64::from_bits(6312354597622900960u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_116 = { let mut __t = t_115; let __v = f64::from_bits(6327625826393305484u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_117 = { let mut __t = t_116; let __v = f64::from_bits(6342279612666699247u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_118 = { let mut __t = t_117; let __v = f64::from_bits(6357219145787913579u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_119 = { let mut __t = t_118; let __v = f64::from_bits(6372515862468903621u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_120 = { let mut __t = t_119; let __v = f64::from_bits(6387181665105488315u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_121 = { let mut __t = t_120; let __v = f64::from_bits(6402087712267973674u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_122 = { let mut __t = t_121; let __v = f64::from_bits(6417342571500552501u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_123 = { let mut __t = t_122; let __v = f64::from_bits(6432086856852908225u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_124 = { let mut __t = t_123; let __v = f64::from_bits(6446960202883822321u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_125 = { let mut __t = t_124; let __v = f64::from_bits(6462174185701937069u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_126 = { let mut __t = t_125; let __v = f64::from_bits(6476995114331412940u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_127 = { let mut __t = t_126; let __v = f64::from_bits(6491836525663526975u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_128 = { let mut __t = t_127; let __v = f64::from_bits(6507010590108141647u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_129 = { let mut __t = t_128; let __v = f64::from_bits(6521906365687930162u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_130 = { let mut __t = t_129; let __v = f64::from_bits(6536716590790747262u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_131 = { let mut __t = t_130; let __v = f64::from_bits(6551851672448740766u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_132 = { let mut __t = t_131; let __v = f64::from_bits(6566820540753443970u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_133 = { let mut __t = t_132; let __v = f64::from_bits(6581600310554213283u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_134 = { let mut __t = t_133; let __v = f64::from_bits(6596697323084647052u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_135 = { let mut __t = t_134; let __v = f64::from_bits(6611737571003524759u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_136 = { let mut __t = t_135; let __v = f64::from_bits(6626487599298388029u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_137 = { let mut __t = t_136; let __v = f64::from_bits(6641547434946439245u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_138 = { let mut __t = t_137; let __v = f64::from_bits(6656657389519784240u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_139 = { let mut __t = t_138; let __v = f64::from_bits(6671378373375286140u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_140 = { let mut __t = t_139; let __v = f64::from_bits(6686401903474135643u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_141 = { let mut __t = t_140; let __v = f64::from_bits(6701579930952233849u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_142 = { let mut __t = t_141; let __v = f64::from_bits(6716272551097421911u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_143 = { let mut __t = t_142; let __v = f64::from_bits(6731260626558379117u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_144 = { let mut __t = t_143; let __v = f64::from_bits(6746505131482525380u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_145 = { let mut __t = t_144; let __v = f64::from_bits(6761170052691860085u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_146 = { let mut __t = t_145; let __v = f64::from_bits(6776123504483000594u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_147 = { let mut __t = t_146; let __v = f64::from_bits(6791432928788053163u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_148 = { let mut __t = t_147; let __v = f64::from_bits(6806070800255343574u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_149 = { let mut __t = t_148; let __v = f64::from_bits(6820990439868928716u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_150 = { let mut __t = t_149; let __v = f64::from_bits(6836262289665382271u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_151 = { let mut __t = t_150; let __v = f64::from_bits(6850974717710472879u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_152 = { let mut __t = t_151; let __v = f64::from_bits(6865861337619414107u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_153 = { let mut __t = t_152; let __v = f64::from_bits(6881091912785062770u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_154 = { let mut __t = t_153; let __v = f64::from_bits(6895881730762912551u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_155 = { let mut __t = t_154; let __v = f64::from_bits(6910736104866537457u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_156 = { let mut __t = t_155; let __v = f64::from_bits(6925926372775540717u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_157 = { let mut __t = t_156; let __v = f64::from_bits(6940791766859600628u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_158 = { let mut __t = t_157; let __v = f64::from_bits(6955614650918971313u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_159 = { let mut __t = t_158; let __v = f64::from_bits(6970765556272656797u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_160 = { let mut __t = t_159; let __v = f64::from_bits(6985704755147937538u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_161 = { let mut __t = t_160; let __v = f64::from_bits(7000496887210966211u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_162 = { let mut __t = t_161; let __v = f64::from_bits(7015609352569224180u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_163 = { let mut __t = t_162; let __v = f64::from_bits(7030620626435931512u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_164 = { let mut __t = t_163; let __v = f64::from_bits(7045382727252532438u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_165 = { let mut __t = t_164; let __v = f64::from_bits(7060457653552755724u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_166 = { let mut __t = t_165; let __v = f64::from_bits(7075539313153278087u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_167 = { let mut __t = t_166; let __v = f64::from_bits(7090272086580789417u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_168 = { let mut __t = t_167; let __v = f64::from_bits(7105310353644650708u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_169 = { let mut __t = t_168; let __v = f64::from_bits(7120460749313351812u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_170 = { let mut __t = t_169; let __v = f64::from_bits(7135164882712455333u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_171 = { let mut __t = t_170; let __v = f64::from_bits(7150167349740806863u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_172 = { let mut __t = t_171; let __v = f64::from_bits(7165384870476088769u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_173 = { let mut __t = t_172; let __v = f64::from_bits(7180061035097450290u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_174 = { let mut __t = t_173; let __v = f64::from_bits(7195028541153624318u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_175 = { let mut __t = t_174; let __v = f64::from_bits(7210311613711739039u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_176 = { let mut __t = t_175; let __v = f64::from_bits(7224960465073586886u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_177 = { let mut __t = t_176; let __v = f64::from_bits(7239893829555368824u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_178 = { let mut __t = t_177; let __v = f64::from_bits(7255182835437068374u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_179 = { let mut __t = t_178; let __v = f64::from_bits(7269863095822322742u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_180 = { let mut __t = t_179; let __v = f64::from_bits(7284763118922862403u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_181 = { let mut __t = t_180; let __v = f64::from_bits(7300010448078009108u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_182 = { let mut __t = t_181; let __v = f64::from_bits(7314768852325550060u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_183 = { let mut __t = t_182; let __v = f64::from_bits(7329636315483470312u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_184 = { let mut __t = t_183; let __v = f64::from_bits(7344842944710342753u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_185 = { let mut __t = t_184; let __v = f64::from_bits(7359677661323397949u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_186 = { let mut __t = t_185; let __v = f64::from_bits(7374513327662353932u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_187 = { let mut __t = t_186; let __v = f64::from_bits(7389680210865521039u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_188 = { let mut __t = t_187; let __v = f64::from_bits(7404589451273023737u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_189 = { let mut __t = t_188; let __v = f64::from_bits(7419394066030959928u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_190 = { let mut __t = t_189; let __v = f64::from_bits(7434522134757852294u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_191 = { let mut __t = t_190; let __v = f64::from_bits(7449504152308370132u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_192 = { let mut __t = t_191; let __v = f64::from_bits(7464278443256716681u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_193 = { let mut __t = t_192; let __v = f64::from_bits(7479368607221621995u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_194 = { let mut __t = t_193; let __v = f64::from_bits(7494421696200865555u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_195 = { let mut __t = t_194; let __v = f64::from_bits(7509166374053909719u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_196 = { let mut __t = t_195; let __v = f64::from_bits(7524219521649687053u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_197 = { let mut __t = t_196; let __v = f64::from_bits(7539342016321045576u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_198 = { let mut __t = t_197; let __v = f64::from_bits(7554057775135708506u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_199 = { let mut __t = t_198; let __v = f64::from_bits(7569074773933509297u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_200 = { let mut __t = t_199; let __v = f64::from_bits(7584265047601073839u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_201 = { let mut __t = t_200; let __v = f64::from_bits(7598952565167317594u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_202 = { let mut __t = t_201; let __v = f64::from_bits(7613934262404594417u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_203 = { let mut __t = t_202; let __v = f64::from_bits(7629190726498141398u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_204 = { let mut __t = t_203; let __v = f64::from_bits(7643850664720225804u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_205 = { let mut __t = t_204; let __v = f64::from_bits(7658797887777303439u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_206 = { let mut __t = t_205; let __v = f64::from_bits(7674104216878122611u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_207 = { let mut __t = t_206; let __v = f64::from_bits(7688751996227527688u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_208 = { let mut __t = t_207; let __v = f64::from_bits(7703665553093004554u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_209 = { let mut __t = t_208; let __v = f64::from_bits(7718929799454322764u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_210 = { let mut __t = t_209; let __v = f64::from_bits(7733656483940292144u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_211 = { let mut __t = t_210; let __v = f64::from_bits(7748537163665533883u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_212 = { let mut __t = t_211; let __v = f64::from_bits(7763760313601558186u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_213 = { let mut __t = t_212; let __v = f64::from_bits(7778564053884953642u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_214 = { let mut __t = t_213; let __v = f64::from_bits(7793412627027934517u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_215 = { let mut __t = t_214; let __v = f64::from_bits(7808595643736132738u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_216 = { let mut __t = t_215; let __v = f64::from_bits(7823474633821702097u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_217 = { let mut __t = t_216; let __v = f64::from_bits(7838291852880443846u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_218 = { let mut __t = t_217; let __v = f64::from_bits(7853435676983343159u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_219 = { let mut __t = t_218; let __v = f64::from_bits(7868388153203847971u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_220 = { let mut __t = t_219; let __v = f64::from_bits(7883174753039699947u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_221 = { let mut __t = t_220; let __v = f64::from_bits(7898280303113987046u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_222 = { let mut __t = t_221; let __v = f64::from_bits(7913304543138139760u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_223 = { let mut __t = t_222; let __v = f64::from_bits(7928061241389138444u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_224 = { let mut __t = t_223; let __v = f64::from_bits(7943129414482358927u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_225 = { let mut __t = t_224; let __v = f64::from_bits(7958223736346011545u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_226 = { let mut __t = t_225; let __v = f64::from_bits(7972951233830551935u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_227 = { let mut __t = t_226; let __v = f64::from_bits(7987982905965699551u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_228 = { let mut __t = t_227; let __v = f64::from_bits(8003145667125738796u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_229 = { let mut __t = t_228; let __v = f64::from_bits(8017844648236784758u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_230 = { let mut __t = t_229; let __v = f64::from_bits(8032840674905064340u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_231 = { let mut __t = t_230; let __v = f64::from_bits(8048070271315481149u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_232 = { let mut __t = t_231; let __v = f64::from_bits(8062741404405536460u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_233 = { let mut __t = t_232; let __v = f64::from_bits(8077702621047577727u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_234 = { let mut __t = t_233; let __v = f64::from_bits(8092997486257191375u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_235 = { let mut __t = t_234; let __v = f64::from_bits(8107641424014248003u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_236 = { let mut __t = t_235; let __v = f64::from_bits(8122568646490040916u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_237 = { let mut __t = t_236; let __v = f64::from_bits(8137849974864254185u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_238 = { let mut __t = t_237; let __v = f64::from_bits(8152544630576045329u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_239 = { let mut __t = t_238; let __v = f64::from_bits(8167438655623861334u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_240 = { let mut __t = t_239; let __v = f64::from_bits(8182678487213103467u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_241 = { let mut __t = t_240; let __v = f64::from_bits(8197450949396715491u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_242 = { let mut __t = t_241; let __v = f64::from_bits(8212312555081272796u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_243 = { let mut __t = t_242; let __v = f64::from_bits(8227511862466441555u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_244 = { let mut __t = t_243; let __v = f64::from_bits(8242360307532691156u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_245 = { let mut __t = t_244; let __v = f64::from_bits(8257190253682816137u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_246 = { let mut __t = t_245; let __v = f64::from_bits(8272349986649944491u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_247 = { let mut __t = t_246; let __v = f64::from_bits(8287272633750019851u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_248 = { let mut __t = t_247; let __v = f64::from_bits(8302071662386050765u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_249 = { let mut __t = t_248; let __v = f64::from_bits(8317192748460561537u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_250 = { let mut __t = t_249; let __v = f64::from_bits(8332187858484294864u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_251 = { let mut __t = t_250; let __v = f64::from_bits(8346956694235468292u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_252 = { let mut __t = t_251; let __v = f64::from_bits(8362040039203907206u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_253 = { let mut __t = t_252; let __v = f64::from_bits(8377105913801525268u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_254 = { let mut __t = t_253; let __v = f64::from_bits(8391845264313580056u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_255 = { let mut __t = t_254; let __v = f64::from_bits(8406891752733120670u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_256 = { let mut __t = t_255; let __v = f64::from_bits(8422026733359923043u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_257 = { let mut __t = t_256; let __v = f64::from_bits(8436737289693151036u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_258 = { let mut __t = t_257; let __v = f64::from_bits(8451747785389158155u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_259 = { let mut __t = t_258; let __v = f64::from_bits(8466950252372585831u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_260 = { let mut __t = t_259; let __v = f64::from_bits(8481632689390553280u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_261 = { let mut __t = t_260; let __v = f64::from_bits(8496608035942484721u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_262 = { let mut __t = t_261; let __v = f64::from_bits(8511876407571054294u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_263 = { let mut __t = t_262; let __v = f64::from_bits(8526531384320212620u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_264 = { let mut __t = t_263; let __v = f64::from_bits(8541472405536132655u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_265 = { let mut __t = t_264; let __v = f64::from_bits(8556770982335504827u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_266 = { let mut __t = t_265; let __v = f64::from_bits(8571433297250123029u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_267 = { let mut __t = t_266; let __v = f64::from_bits(8586340797630094426u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_268 = { let mut __t = t_267; let __v = f64::from_bits(8601597473384530800u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_269 = { let mut __t = t_268; let __v = f64::from_bits(8616338352758403622u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_270 = { let mut __t = t_269; let __v = f64::from_bits(8631213117947018928u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_271 = { let mut __t = t_270; let __v = f64::from_bits(8646428874712260188u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_272 = { let mut __t = t_271; let __v = f64::from_bits(8661246477190873849u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_273 = { let mut __t = t_272; let __v = f64::from_bits(8676089274419180472u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_274 = { let mut __t = t_273; let __v = f64::from_bits(8691265071234035877u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_275 = { let mut __t = t_274; let __v = f64::from_bits(8706157598619623015u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_276 = { let mut __t = t_275; let __v = f64::from_bits(8720969177136690689u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_277 = { let mut __t = t_276; let __v = f64::from_bits(8736105950562497410u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_278 = { let mut __t = t_277; let __v = f64::from_bits(8751071646802550833u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_279 = { let mut __t = t_278; let __v = f64::from_bits(8765852738296924221u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_280 = { let mut __t = t_279; let __v = f64::from_bits(8780951402944363085u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_281 = { let mut __t = t_280; let __v = f64::from_bits(8795988553143856240u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_282 = { let mut __t = t_281; let __v = f64::from_bits(8810739872155129740u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_283 = { let mut __t = t_282; let __v = f64::from_bits(8825801321198693743u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_284 = { let mut __t = t_283; let __v = f64::from_bits(8840908250655452261u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_285 = { let mut __t = t_284; let __v = f64::from_bits(8855630494976198527u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_286 = { let mut __t = t_285; let __v = f64::from_bits(8870655600656603486u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_287 = { let mut __t = t_286; let __v = f64::from_bits(8885830673919285211u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_288 = { let mut __t = t_287; let __v = f64::from_bits(8900524524987563474u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_289 = { let mut __t = t_288; let __v = f64::from_bits(8915514139102383430u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_290 = { let mut __t = t_289; let __v = f64::from_bits(8930755759050537036u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_291 = { let mut __t = t_290; let __v = f64::from_bits(8945421882333202015u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_292 = { let mut __t = t_291; let __v = f64::from_bits(8960376836716005366u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_293 = { let mut __t = t_292; let __v = f64::from_bits(8975683443661690106u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_294 = { let mut __t = t_293; let __v = f64::from_bits(8990322489028717112u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_295 = { let mut __t = t_294; let __v = f64::from_bits(9005243596016972999u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_296 = { let mut __t = t_295; let __v = f64::from_bits(9020517280031764984u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_297 = { let mut __t = t_296; let __v = f64::from_bits(9035226268917471035u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_298 = { let mut __t = t_297; let __v = f64::from_bits(9050114321809489162u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_299 = { let mut __t = t_298; let __v = f64::from_bits(9065346688203983948u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_300 = { let mut __t = t_299; let __v = f64::from_bits(9080133147627747248u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_301 = { let mut __t = t_300; let __v = f64::from_bits(9094988921128908188u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_302 = { let mut __t = t_301; let __v = f64::from_bits(9110180938284831491u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_303 = { let mut __t = t_302; let __v = f64::from_bits(9125043052530916322u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_304 = { let mut __t = t_303; let __v = f64::from_bits(9139867303189443290u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_305 = { let mut __t = t_304; let __v = f64::from_bits(9155019916792074128u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_306 = { let mut __t = t_305; let __v = f64::from_bits(9169955912700582330u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_307 = { let mut __t = t_306; let __v = f64::from_bits(9184749379333099561u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
t_308 = { let mut __t = t_307; let __v = f64::from_bits(9199863512903218227u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
return { let mut __t = t_308; let __v = f64::from_bits(9214871658872686752u64); __nm_push("std.json.pow10", &mut __t, __v); __t };
}

pub fn k_std_json_pow10_70f40ad6_k6c5cf859() -> Arc<Vec<f64>> { __nm_konst(9752135789823879807u64, "k_std_json_pow10_70f40ad6_k6c5cf859", k_std_json_pow10_70f40ad6_k6c5cf859__nm_init) }

pub fn k_std_json_scale_4b626cb2_u(mut a0: Arc<String>, mut a1: Big, mut a2: u8, mut a3: f64, mut a4: Big, mut a5: Big) -> Tstd_Result_4103ea99 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut r_8: u8 = 0u8;
let mut t_9: Arc<Vec<f64>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut x_11: f64 = 0.0f64;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut x_14: f64 = 0.0f64;
let mut t_15: f64 = 0.0f64;
let mut t_16: u8 = 0u8;
let mut t_17: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_18: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_19: f64 = 0.0f64;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_25: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut r_26: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_27: f64 = 0.0f64;
let mut r_28: f64 = 0.0f64;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_34: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut r_35: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut t_36: u8 = 0u8;
let mut r_37: f64 = 0.0f64;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u64 = 0u64;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut t_43: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_47: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_48: f64 = 0.0f64;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut r_51: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_52: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut r_53: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: u8 = 0u8;
let mut tcp_a3: f64 = 0.0f64;
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.scale");
t_0 = Big::S(0i64);
t_1 = __nm_blt(a4.clone(), t_0);
if (t_1) != 0 {
r_2 = __nm_bneg(a4.clone());
} else {
r_2 = a4.clone();
}
x_3 = r_2;
t_4 = Big::S(-2147483648i64);
t_5 = __nm_beq(a4.clone(), t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = Big::S(308i64);
r_8 = __nm_ble(x_3.clone(), t_7);
} else {
r_8 = 0u8;
}
if (r_8) != 0 {
t_9 = k_std_json_pow10_70f40ad6();
t_10 = __nm_bofu((((t_9.len() as u64)) as u128));
if (((__nm_blt(x_3.clone(), Big::S(0i64))) | (__nm_ble(t_10, x_3.clone())))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_11 = {t_9}[__nm_ix(((__nm_btos(x_3)) as u64))].clone();
t_12 = Big::S(0i64);
t_13 = __nm_ble(t_12, a4);
if (t_13) != 0 {
x_14 = (if ({ let __a = a3; let __b = a3; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((a3).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = x_11; let __b = x_11; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((x_11).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = ((a3) * (x_11)); let __b = ((a3) * (x_11)); ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits(18444492273895866368u64) } else { ((a3) * (x_11)) }) }) });
t_15 = f64::from_bits((((((x_14).to_bits()) as u64) & (9223372036854775807u64))) as u64);
t_16 = (((t_15) == (f64::from_bits(9218868437227405312u64))) as u8);
if (t_16) != 0 {
t_17 = k_std_json_scale_4b626cb2_u_kb552fb06();
t_18 = Tstd_Tuple2_b04ef307 { f_0: t_17, f_1: a5 };
r_26 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_18)) };
} else {
if (a2) != 0 {
r_19 = x_14;
} else {
r_19 = f64::from_bits((((((x_14).to_bits()) as u64) ^ (9223372036854775808u64))) as u64);
}
t_20 = __nm_bsub(a5.clone(), a1.clone());
t_21 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), a1.clone()), t_20.clone())))))))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_22 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_20.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_23 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_20)) as u64));
t_24 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C2(r_19, t_23)) };
t_25 = Tstd_Tuple2_b83886f3 { f_0: t_24, f_1: a5 };
r_26 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_25)) };
}
r_35 = r_26;
} else {
if (a2) != 0 {
r_28 = (if ({ let __a = a3; let __b = a3; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((a3).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = x_11; let __b = x_11; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((x_11).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = ((a3) / (x_11)); let __b = ((a3) / (x_11)); ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits(18444492273895866368u64) } else { ((a3) / (x_11)) }) }) });
} else {
t_27 = (if ({ let __a = a3; let __b = a3; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((a3).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = x_11; let __b = x_11; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((x_11).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = ((a3) / (x_11)); let __b = ((a3) / (x_11)); ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits(18444492273895866368u64) } else { ((a3) / (x_11)) }) }) });
r_28 = f64::from_bits((((((t_27).to_bits()) as u64) ^ (9223372036854775808u64))) as u64);
}
t_29 = __nm_bsub(a5.clone(), a1.clone());
t_30 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), a1.clone()), t_29.clone())))))))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_31 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_29.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_31)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_32 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_29)) as u64));
t_33 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C2(r_28, t_32)) };
t_34 = Tstd_Tuple2_b83886f3 { f_0: t_33, f_1: a5 };
r_35 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_34)) };
}
r_53 = r_35;
} else {
t_36 = (((a3) == (f64::from_bits(0u64))) as u8);
if (t_36) != 0 {
if (a2) != 0 {
r_37 = a3;
} else {
r_37 = f64::from_bits((((((a3).to_bits()) as u64) ^ (9223372036854775808u64))) as u64);
}
t_38 = __nm_bsub(a5.clone(), a1.clone());
t_39 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), a1.clone()), t_38.clone())))))))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_40 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_38.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.scale", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_41 = __nm_sslice(&*{a0}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_38)) as u64));
t_42 = Tstd_json_Number { v: Arc::new(__nm_Tstd_json_Number::C2(r_37, t_41)) };
t_43 = Tstd_Tuple2_b83886f3 { f_0: t_42, f_1: a5 };
r_52 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C0(t_43)) };
} else {
t_44 = Big::S(0i64);
t_45 = __nm_ble(t_44, a4.clone());
if (t_45) != 0 {
t_46 = k_std_json_scale_4b626cb2_u_kb552fb06();
t_47 = Tstd_Tuple2_b04ef307 { f_0: t_46, f_1: a5 };
r_51 = Tstd_Result_4103ea99 { v: Arc::new(__nm_Tstd_Result_4103ea99::C1(t_47)) };
} else {
t_48 = (if ({ let __a = a3; let __b = a3; ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((a3).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = f64::from_bits(9214871658872686752u64); let __b = f64::from_bits(9214871658872686752u64); ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits((((((f64::from_bits(9214871658872686752u64)).to_bits()) as u64) | (2251799813685248u64))) as u64) } else { (if ({ let __a = ((a3) / (f64::from_bits(9214871658872686752u64))); let __b = ((a3) / (f64::from_bits(9214871658872686752u64))); ((((__a == __a) & (__b == __b)) as u8) ^ 1) }) != 0 { f64::from_bits(18444492273895866368u64) } else { ((a3) / (f64::from_bits(9214871658872686752u64))) }) }) });
t_49 = Big::S(308i64);
t_50 = __nm_badd(a4, t_49);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_48;
tcp_a4 = t_50;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
r_52 = r_51;
}
r_53 = r_52;
}
return r_53;
}
}

fn k_std_json_scale_4b626cb2_u_kb552fb06__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C11) };
}

pub fn k_std_json_scale_4b626cb2_u_kb552fb06() -> Tstd_json_ErrorCode { __nm_konst(17833899271162762642u64, "k_std_json_scale_4b626cb2_u_kb552fb06", k_std_json_scale_4b626cb2_u_kb552fb06__nm_init) }

pub fn k_std_json_skip_digits_c5ef814b_u(mut a0: Arc<String>, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut r_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: Big = Big::default();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.skip_digits");
t_0 = Big::S(48i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(a1.clone(), t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("std.json.skip_digits", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
r_5 = __nm_bofu(((t_4) as u128));
} else {
r_5 = Big::S(-1i64);
}
t_6 = __nm_ble(t_0, r_5);
if (t_6) != 0 {
t_7 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_8 = __nm_blt(a1.clone(), t_7);
if (t_8) != 0 {
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("std.json.skip_digits", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_10 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
r_11 = __nm_bofu(((t_10) as u128));
} else {
r_11 = Big::S(-1i64);
}
t_12 = Big::S(57i64);
r_13 = __nm_ble(r_11, t_12);
} else {
r_13 = 0u8;
}
if (r_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a1, t_14);
tcp_a0 = a0;
tcp_a1 = t_15;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_16 = a1;
}
return r_16;
}
}

pub fn k_std_json_skip_ws_d3b06f26_u(mut a0: Arc<String>, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut r_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: Big = Big::default();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.skip_ws");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a1.clone())))) != 0 {
__nm_fail("std.json.skip_ws", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
r_4 = __nm_bofu(((t_3) as u128));
} else {
r_4 = Big::S(-1i64);
}
x_5 = r_4;
t_6 = Big::S(32i64);
t_7 = __nm_beq(x_5.clone(), t_6);
if (t_7) != 0 {
r_9 = 1u8;
} else {
t_8 = Big::S(10i64);
r_9 = __nm_beq(x_5.clone(), t_8);
}
if (r_9) != 0 {
r_14 = 1u8;
} else {
t_10 = Big::S(9i64);
t_11 = __nm_beq(x_5.clone(), t_10);
if (t_11) != 0 {
r_13 = 1u8;
} else {
t_12 = Big::S(13i64);
r_13 = __nm_beq(x_5, t_12);
}
r_14 = r_13;
}
if (r_14) != 0 {
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_17 = a1;
}
return r_17;
}
}

pub fn k_std_json_str_scan_60ef3291_u(mut a0: Arc<String>, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut r_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut r_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
'l_tail: loop {
__nm_tick("std.json.str_scan");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_ble(t_0, a1.clone());
if (t_1) != 0 {
r_14 = a1;
} else {
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a1.clone())))) != 0 {
__nm_fail("std.json.str_scan", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
x_4 = __nm_bofu(((t_3) as u128));
t_5 = Big::S(34i64);
t_6 = __nm_beq(x_4.clone(), t_5);
if (t_6) != 0 {
r_8 = 1u8;
} else {
t_7 = Big::S(92i64);
r_8 = __nm_beq(x_4.clone(), t_7);
}
if (r_8) != 0 {
r_10 = 1u8;
} else {
t_9 = Big::S(32i64);
r_10 = __nm_blt(x_4, t_9);
}
if (r_10) != 0 {
r_13 = a1;
} else {
t_11 = Big::S(1i64);
t_12 = __nm_badd(a1, t_11);
tcp_a0 = a0;
tcp_a1 = t_12;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_json_string_e1a1e89c_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>) -> Tstd_Result_dcd1f413 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_4: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut v_23: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut v_24: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_25: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut t_26: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_30: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_31: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_32: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<String> = Arc::new(String::new());
'l_tail: loop {
__nm_tick("std.json.string");
x_0 = k_std_json_str_scan_60ef3291_u(a0.clone(), a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_json_string_e1a1e89c_u_k7941a8a6();
t_4 = Tstd_Tuple2_b04ef307 { f_0: t_3, f_1: x_0 };
r_32 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_4)) };
} else {
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_0.clone())))) != 0 {
__nm_fail("std.json.string", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_6 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_0.clone())) as u64));
x_7 = __nm_bofu(((t_6) as u128));
t_8 = __nm_bsub(x_0.clone(), a1.clone());
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), a1.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.json.string", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_10 = (((__nm_btos(a1.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.json.string", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_11 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(a1)) as u64), ((__nm_btos(t_8)) as u64));
x_12 = __nm_cat(a2, &*{t_11});
t_13 = Big::S(34i64);
t_14 = __nm_beq(x_7.clone(), t_13);
if (t_14) != 0 {
t_15 = Big::S(1i64);
t_16 = __nm_badd(x_0, t_15);
t_17 = Tstd_Tuple2_4b9ecb9a { f_0: x_12, f_1: t_16 };
r_31 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_17)) };
} else {
t_18 = Big::S(92i64);
t_19 = __nm_beq(x_7, t_18);
if (t_19) != 0 {
t_20 = Big::S(1i64);
t_21 = __nm_badd(x_0, t_20);
t_22 = k_std_json_escape_5cb82ead_u(a0.clone(), t_21, x_12);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_dcd1f413::C0(__f0) => {
v_23 = __f0;
tcp_a0 = a0;
tcp_a1 = v_23.f_1;
tcp_a2 = v_23.f_0;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Result_dcd1f413::C1(__f0) => {
v_24 = __f0;
r_25 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_25;
} else {
t_26 = k_std_json_string_e1a1e89c_u_k5bebbe95();
t_27 = Big::S(1i64);
t_28 = __nm_badd(x_0, t_27);
t_29 = Tstd_Tuple2_b04ef307 { f_0: t_26, f_1: t_28 };
r_30 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_29)) };
}
r_31 = r_30;
}
r_32 = r_31;
}
return r_32;
}
}

fn k_std_json_string_e1a1e89c_u_k5bebbe95__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C12) };
}

pub fn k_std_json_string_e1a1e89c_u_k5bebbe95() -> Tstd_json_ErrorCode { __nm_konst(5201474558807046220u64, "k_std_json_string_e1a1e89c_u_k5bebbe95", k_std_json_string_e1a1e89c_u_k5bebbe95__nm_init) }

fn k_std_json_string_e1a1e89c_u_k7941a8a6__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C2) };
}

pub fn k_std_json_string_e1a1e89c_u_k7941a8a6() -> Tstd_json_ErrorCode { __nm_konst(17536289818954162435u64, "k_std_json_string_e1a1e89c_u_k7941a8a6", k_std_json_string_e1a1e89c_u_k7941a8a6__nm_init) }

pub fn k_std_json_unicode_5a604cfa_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>) -> Tstd_Result_dcd1f413 {
let mut t_0: Tstd_Result_7473c82f = Tstd_Result_7473c82f::__nm_zero();
let mut v_1: Tstd_Tuple2_686bac9e = Tstd_Tuple2_686bac9e::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut r_5: u8 = 0u8;
let mut t_6: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_7: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut r_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_21: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Result_7473c82f = Tstd_Result_7473c82f::__nm_zero();
let mut v_55: Tstd_Tuple2_686bac9e = Tstd_Tuple2_686bac9e::__nm_zero();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut r_59: u8 = 0u8;
let mut t_60: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_74: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_75: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_76: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut v_77: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_78: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_79: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_80: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_81: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_82: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_83: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut r_84: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut v_85: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_86: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
t_0 = k_std_json_hex4_1cd078c6_u(a0.clone(), a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_7473c82f::C0(__f0) => {
v_1 = __f0;
t_2 = Big::S(56320i64);
t_3 = __nm_ble(t_2, v_1.f_0.clone());
if (t_3) != 0 {
t_4 = Big::S(57343i64);
r_5 = __nm_ble(v_1.f_0.clone(), t_4);
} else {
r_5 = 0u8;
}
if (r_5) != 0 {
t_6 = k_std_json_unicode_5a604cfa_u_k1b29609f();
t_7 = Tstd_Tuple2_b04ef307 { f_0: t_6, f_1: v_1.f_1 };
r_84 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_7)) };
} else {
t_8 = Big::S(55296i64);
t_9 = __nm_ble(t_8, v_1.f_0.clone());
if (t_9) != 0 {
t_10 = Big::S(56319i64);
r_11 = __nm_ble(v_1.f_0.clone(), t_10);
} else {
r_11 = 0u8;
}
t_12 = ((r_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_std_json_unicode_5a604cfa_u_ke374bd78();
t_14 = { let mut __t = t_13; let __v = v_1.f_0; __nm_push("std.json.unicode", &mut __t, __v); __t };
t_15 = k_std_unicode_encode_7dd1ca56(t_14);
t_16 = __nm_cat(a2, &*{t_15});
t_17 = Tstd_Tuple2_4b9ecb9a { f_0: t_16, f_1: v_1.f_1 };
r_83 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_17)) };
} else {
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_19 = __nm_ble(t_18, v_1.f_1.clone());
if (t_19) != 0 {
t_20 = k_std_json_unicode_5a604cfa_u_k84480675();
t_21 = Tstd_Tuple2_b04ef307 { f_0: t_20, f_1: v_1.f_1 };
r_82 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_21)) };
} else {
t_22 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(v_1.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_22, v_1.f_1.clone())))) != 0 {
__nm_fail("std.json.unicode", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_23 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(v_1.f_1.clone())) as u64));
t_24 = __nm_bofu(((t_23) as u128));
t_25 = Big::S(92i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = k_std_json_unicode_5a604cfa_u_k3c4c193a();
t_29 = Big::S(1i64);
t_30 = __nm_badd(v_1.f_1, t_29);
t_31 = Tstd_Tuple2_b04ef307 { f_0: t_28, f_1: t_30 };
r_81 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_31)) };
} else {
t_32 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_33 = Big::S(1i64);
t_34 = __nm_badd(v_1.f_1.clone(), t_33);
t_35 = __nm_ble(t_32, t_34);
if (t_35) != 0 {
t_36 = k_std_json_unicode_5a604cfa_u_k84480675();
t_37 = Big::S(1i64);
t_38 = __nm_badd(v_1.f_1, t_37);
t_39 = Tstd_Tuple2_b04ef307 { f_0: t_36, f_1: t_38 };
r_80 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_39)) };
} else {
t_40 = Big::S(1i64);
t_41 = __nm_badd(v_1.f_1.clone(), t_40);
t_42 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("std.json.unicode", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_43 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_41)) as u64));
t_44 = __nm_bofu(((t_43) as u128));
t_45 = Big::S(117i64);
t_46 = __nm_beq(t_44, t_45);
t_47 = ((t_46) ^ (1u8));
if (t_47) != 0 {
t_48 = k_std_json_unicode_5a604cfa_u_k3c4c193a();
t_49 = Big::S(2i64);
t_50 = __nm_badd(v_1.f_1, t_49);
t_51 = Tstd_Tuple2_b04ef307 { f_0: t_48, f_1: t_50 };
r_79 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_51)) };
} else {
t_52 = Big::S(2i64);
t_53 = __nm_badd(v_1.f_1, t_52);
t_54 = k_std_json_hex4_1cd078c6_u(a0, t_53);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_7473c82f::C0(__f0) => {
v_55 = __f0;
t_56 = Big::S(56320i64);
t_57 = __nm_ble(t_56, v_55.f_0.clone());
if (t_57) != 0 {
t_58 = Big::S(57343i64);
r_59 = __nm_ble(v_55.f_0.clone(), t_58);
} else {
r_59 = 0u8;
}
if (r_59) != 0 {
t_60 = k_std_json_unicode_5a604cfa_u_ke374bd78();
t_61 = Big::S(55296i64);
t_62 = __nm_bsub(v_1.f_0, t_61);
t_63 = Big::S(1024i64);
t_64 = __nm_bmul(t_62, t_63);
t_65 = Big::S(56320i64);
t_66 = __nm_bsub(v_55.f_0, t_65);
t_67 = __nm_badd(t_64, t_66);
t_68 = Big::S(65536i64);
t_69 = __nm_badd(t_67, t_68);
t_70 = { let mut __t = t_60; let __v = t_69; __nm_push("std.json.unicode", &mut __t, __v); __t };
t_71 = k_std_unicode_encode_7dd1ca56(t_70);
t_72 = __nm_cat(a2, &*{t_71});
t_73 = Tstd_Tuple2_4b9ecb9a { f_0: t_72, f_1: v_55.f_1 };
r_76 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C0(t_73)) };
} else {
t_74 = k_std_json_unicode_5a604cfa_u_k1b29609f();
t_75 = Tstd_Tuple2_b04ef307 { f_0: t_74, f_1: v_55.f_1 };
r_76 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(t_75)) };
}
r_78 = r_76;
}
__nm_Tstd_Result_7473c82f::C1(__f0) => {
v_77 = __f0;
r_78 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
r_80 = r_79;
}
r_81 = r_80;
}
r_82 = r_81;
}
r_83 = r_82;
}
r_84 = r_83;
}
r_86 = r_84;
}
__nm_Tstd_Result_7473c82f::C1(__f0) => {
v_85 = __f0;
r_86 = Tstd_Result_dcd1f413 { v: Arc::new(__nm_Tstd_Result_dcd1f413::C1(v_85)) };
}
_ => {
__nm_trap();
}
}
}
return r_86;
}

fn k_std_json_unicode_5a604cfa_u_k1b29609f__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C14) };
}

pub fn k_std_json_unicode_5a604cfa_u_k1b29609f() -> Tstd_json_ErrorCode { __nm_konst(5529550457669255762u64, "k_std_json_unicode_5a604cfa_u_k1b29609f", k_std_json_unicode_5a604cfa_u_k1b29609f__nm_init) }

fn k_std_json_unicode_5a604cfa_u_k3c4c193a__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C17) };
}

pub fn k_std_json_unicode_5a604cfa_u_k3c4c193a() -> Tstd_json_ErrorCode { __nm_konst(14773579054034269941u64, "k_std_json_unicode_5a604cfa_u_k3c4c193a", k_std_json_unicode_5a604cfa_u_k3c4c193a__nm_init) }

fn k_std_json_unicode_5a604cfa_u_k84480675__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C2) };
}

pub fn k_std_json_unicode_5a604cfa_u_k84480675() -> Tstd_json_ErrorCode { __nm_konst(3923060058356551905u64, "k_std_json_unicode_5a604cfa_u_k84480675", k_std_json_unicode_5a604cfa_u_k84480675__nm_init) }

fn k_std_json_unicode_5a604cfa_u_ke374bd78__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_std_json_unicode_5a604cfa_u_ke374bd78() -> Arc<Vec<Big>> { __nm_konst(3500336085576603485u64, "k_std_json_unicode_5a604cfa_u_ke374bd78", k_std_json_unicode_5a604cfa_u_ke374bd78__nm_init) }

pub fn k_std_json_value_4256ee87_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big) -> Tstd_Result_59df9e99 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Big = Big::default();
let mut t_15: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut v_23: Tstd_Tuple2_c8ff83f8 = Tstd_Tuple2_c8ff83f8::__nm_zero();
let mut t_24: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_25: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_26: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_27: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Big = Big::default();
let mut t_34: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut v_35: Tstd_Tuple2_c8ff83f8 = Tstd_Tuple2_c8ff83f8::__nm_zero();
let mut t_36: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_37: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_38: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_39: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Big = Big::default();
let mut t_46: Tstd_Result_ab83b3c2 = Tstd_Result_ab83b3c2::__nm_zero();
let mut v_47: Tstd_Tuple2_c8ff83f8 = Tstd_Tuple2_c8ff83f8::__nm_zero();
let mut t_48: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_49: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_50: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_51: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut v_57: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut t_58: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_59: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_60: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_61: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut r_65: u8 = 0u8;
let mut t_66: Tstd_Result_4103ea99 = Tstd_Result_4103ea99::__nm_zero();
let mut v_67: Tstd_Tuple2_b83886f3 = Tstd_Tuple2_b83886f3::__nm_zero();
let mut t_68: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_69: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_70: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_71: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstd_Result_dcd1f413 = Tstd_Result_dcd1f413::__nm_zero();
let mut v_78: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_79: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_80: Tstd_Tuple2_76d92a13 = Tstd_Tuple2_76d92a13::__nm_zero();
let mut v_81: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_82: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_83: Big = Big::default();
let mut t_84: u8 = 0u8;
let mut t_85: Big = Big::default();
let mut t_86: u8 = 0u8;
let mut t_87: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_88: Big = Big::default();
let mut x_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut r_92: Big = Big::default();
let mut t_93: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
let mut r_99: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_105: Big = Big::default();
let mut x_106: Big = Big::default();
let mut t_107: Big = Big::default();
let mut t_108: u8 = 0u8;
let mut r_109: Big = Big::default();
let mut t_110: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: Tstd_Map_17adf611 = Tstd_Map_17adf611::__nm_zero();
let mut r_116: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut t_117: Tstd_json_ErrorCode = Tstd_json_ErrorCode::__nm_zero();
let mut t_118: Big = Big::default();
let mut x_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut t_121: u8 = 0u8;
let mut r_122: Big = Big::default();
let mut t_123: Tstd_Tuple2_b04ef307 = Tstd_Tuple2_b04ef307::__nm_zero();
let mut r_124: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_125: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_126: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_127: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_128: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_129: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_130: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_131: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
let mut r_132: Tstd_Result_59df9e99 = Tstd_Result_59df9e99::__nm_zero();
x_0 = k_std_json_skip_ws_d3b06f26_u(a0.clone(), a1);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_3, x_0.clone())))) != 0 {
__nm_fail("std.json.value", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_4 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(x_0.clone())) as u64));
r_5 = __nm_bofu(((t_4) as u128));
} else {
r_5 = Big::S(-1i64);
}
x_6 = r_5;
t_7 = Big::S(-1i64);
t_8 = __nm_beq(x_6.clone(), t_7);
if (t_8) != 0 {
t_9 = k_std_json_value_4256ee87_u_k0b08b14f();
t_10 = Big::S(1i64);
x_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_13 = __nm_blt(t_12, x_11.clone());
if (t_13) != 0 {
r_14 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_14 = x_11;
}
t_15 = Tstd_Tuple2_b04ef307 { f_0: t_9, f_1: r_14 };
r_132 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_15)) };
} else {
t_16 = Big::S(110i64);
t_17 = __nm_beq(x_6.clone(), t_16);
if (t_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_badd(x_0, t_18);
t_20 = k_std_json_value_4256ee87_u_k6fb541e1();
t_21 = Big::S(0i64);
t_22 = k_std_json_ident_aed089cb_u(a0, t_19, t_20, t_21);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_ab83b3c2::C0(__f0) => {
v_23 = __f0;
t_24 = k_std_json_value_4256ee87_u_kee0aee7d();
t_25 = Tstd_Tuple2_76d92a13 { f_0: t_24, f_1: v_23.f_1 };
r_27 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_25)) };
}
__nm_Tstd_Result_ab83b3c2::C1(__f0) => {
v_26 = __f0;
r_27 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_27;
} else {
t_28 = Big::S(116i64);
t_29 = __nm_beq(x_6.clone(), t_28);
if (t_29) != 0 {
t_30 = Big::S(1i64);
t_31 = __nm_badd(x_0, t_30);
t_32 = k_std_json_value_4256ee87_u_k729f0c2d();
t_33 = Big::S(0i64);
t_34 = k_std_json_ident_aed089cb_u(a0, t_31, t_32, t_33);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_ab83b3c2::C0(__f0) => {
v_35 = __f0;
t_36 = k_std_json_value_4256ee87_u_k754b1abe();
t_37 = Tstd_Tuple2_76d92a13 { f_0: t_36, f_1: v_35.f_1 };
r_39 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_37)) };
}
__nm_Tstd_Result_ab83b3c2::C1(__f0) => {
v_38 = __f0;
r_39 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_39;
} else {
t_40 = Big::S(102i64);
t_41 = __nm_beq(x_6.clone(), t_40);
if (t_41) != 0 {
t_42 = Big::S(1i64);
t_43 = __nm_badd(x_0, t_42);
t_44 = k_std_json_value_4256ee87_u_k1eecb50d();
t_45 = Big::S(0i64);
t_46 = k_std_json_ident_aed089cb_u(a0, t_43, t_44, t_45);
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_ab83b3c2::C0(__f0) => {
v_47 = __f0;
t_48 = k_std_json_value_4256ee87_u_k54c40ec2();
t_49 = Tstd_Tuple2_76d92a13 { f_0: t_48, f_1: v_47.f_1 };
r_51 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_49)) };
}
__nm_Tstd_Result_ab83b3c2::C1(__f0) => {
v_50 = __f0;
r_51 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_51;
} else {
t_52 = Big::S(45i64);
t_53 = __nm_beq(x_6.clone(), t_52);
if (t_53) != 0 {
t_54 = Big::S(1i64);
t_55 = __nm_badd(x_0.clone(), t_54);
t_56 = k_std_json_integer_5cfbbba8_u(a0, x_0, 0u8, t_55);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_4103ea99::C0(__f0) => {
v_57 = __f0;
t_58 = Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C2(v_57.f_0)) };
t_59 = Tstd_Tuple2_76d92a13 { f_0: t_58, f_1: v_57.f_1 };
r_61 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_59)) };
}
__nm_Tstd_Result_4103ea99::C1(__f0) => {
v_60 = __f0;
r_61 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_61;
} else {
t_62 = Big::S(48i64);
t_63 = __nm_ble(t_62, x_6.clone());
if (t_63) != 0 {
t_64 = Big::S(57i64);
r_65 = __nm_ble(x_6.clone(), t_64);
} else {
r_65 = 0u8;
}
if (r_65) != 0 {
t_66 = k_std_json_integer_5cfbbba8_u(a0, x_0.clone(), 1u8, x_0.clone());
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_4103ea99::C0(__f0) => {
v_67 = __f0;
t_68 = Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C2(v_67.f_0)) };
t_69 = Tstd_Tuple2_76d92a13 { f_0: t_68, f_1: v_67.f_1 };
r_71 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_69)) };
}
__nm_Tstd_Result_4103ea99::C1(__f0) => {
v_70 = __f0;
r_71 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_71;
} else {
t_72 = Big::S(34i64);
t_73 = __nm_beq(x_6.clone(), t_72);
if (t_73) != 0 {
t_74 = Big::S(1i64);
t_75 = __nm_badd(x_0, t_74);
t_76 = k_std_json_value_4256ee87_u_kf59312bd();
t_77 = k_std_json_string_e1a1e89c_u(a0, t_75, t_76);
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_dcd1f413::C0(__f0) => {
v_78 = __f0;
t_79 = Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C3(v_78.f_0)) };
t_80 = Tstd_Tuple2_76d92a13 { f_0: t_79, f_1: v_78.f_1 };
r_82 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C0(t_80)) };
}
__nm_Tstd_Result_dcd1f413::C1(__f0) => {
v_81 = __f0;
r_82 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_126 = r_82;
} else {
t_83 = Big::S(91i64);
t_84 = __nm_beq(x_6.clone(), t_83);
if (t_84) != 0 {
t_85 = Big::S(1i64);
t_86 = __nm_beq(a2.clone(), t_85);
if (t_86) != 0 {
t_87 = k_std_json_value_4256ee87_u_k5edae835();
t_88 = Big::S(1i64);
x_89 = __nm_badd(x_0, t_88);
t_90 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_91 = __nm_blt(t_90, x_89.clone());
if (t_91) != 0 {
r_92 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_92 = x_89;
}
t_93 = Tstd_Tuple2_b04ef307 { f_0: t_87, f_1: r_92 };
r_99 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_93)) };
} else {
t_94 = Big::S(1i64);
t_95 = __nm_badd(x_0, t_94);
t_96 = Big::S(1i64);
t_97 = __nm_bsub(a2, t_96);
t_98 = k_std_json_value_4256ee87_u_k15f418c1();
r_99 = k_std_json_array_439c3237_u(a0, t_95, t_97, 1u8, t_98);
}
r_125 = r_99;
} else {
t_100 = Big::S(123i64);
t_101 = __nm_beq(x_6, t_100);
if (t_101) != 0 {
t_102 = Big::S(1i64);
t_103 = __nm_beq(a2.clone(), t_102);
if (t_103) != 0 {
t_104 = k_std_json_value_4256ee87_u_k5edae835();
t_105 = Big::S(1i64);
x_106 = __nm_badd(x_0, t_105);
t_107 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_108 = __nm_blt(t_107, x_106.clone());
if (t_108) != 0 {
r_109 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_109 = x_106;
}
t_110 = Tstd_Tuple2_b04ef307 { f_0: t_104, f_1: r_109 };
r_116 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_110)) };
} else {
t_111 = Big::S(1i64);
t_112 = __nm_badd(x_0, t_111);
t_113 = Big::S(1i64);
t_114 = __nm_bsub(a2, t_113);
t_115 = k_std_map_empty_2fbc6047();
r_116 = k_std_json_object_8e93915b_u(a0, t_112, t_114, 1u8, t_115);
}
r_124 = r_116;
} else {
t_117 = k_std_json_value_4256ee87_u_k76690ba7();
t_118 = Big::S(1i64);
x_119 = __nm_badd(x_0, t_118);
t_120 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_121 = __nm_blt(t_120, x_119.clone());
if (t_121) != 0 {
r_122 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
} else {
r_122 = x_119;
}
t_123 = Tstd_Tuple2_b04ef307 { f_0: t_117, f_1: r_122 };
r_124 = Tstd_Result_59df9e99 { v: Arc::new(__nm_Tstd_Result_59df9e99::C1(t_123)) };
}
r_125 = r_124;
}
r_126 = r_125;
}
r_127 = r_126;
}
r_128 = r_127;
}
r_129 = r_128;
}
r_130 = r_129;
}
r_131 = r_130;
}
r_132 = r_131;
}
return r_132;
}

fn k_std_json_value_4256ee87_u_k0b08b14f__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C3) };
}

pub fn k_std_json_value_4256ee87_u_k0b08b14f() -> Tstd_json_ErrorCode { __nm_konst(17627000856335379506u64, "k_std_json_value_4256ee87_u_k0b08b14f", k_std_json_value_4256ee87_u_k0b08b14f__nm_init) }

fn k_std_json_value_4256ee87_u_k15f418c1__nm_init() -> Arc<Vec<Tstd_json_Value>> {
return Arc::new(Vec::<Tstd_json_Value>::new());
}

pub fn k_std_json_value_4256ee87_u_k15f418c1() -> Arc<Vec<Tstd_json_Value>> { __nm_konst(16775661511614780536u64, "k_std_json_value_4256ee87_u_k15f418c1", k_std_json_value_4256ee87_u_k15f418c1__nm_init) }

fn k_std_json_value_4256ee87_u_k1eecb50d__nm_init() -> Arc<String> {
return Arc::new(String::from("alse"));
}

pub fn k_std_json_value_4256ee87_u_k1eecb50d() -> Arc<String> { __nm_konst(9117226276236325252u64, "k_std_json_value_4256ee87_u_k1eecb50d", k_std_json_value_4256ee87_u_k1eecb50d__nm_init) }

fn k_std_json_value_4256ee87_u_k54c40ec2__nm_init() -> Tstd_json_Value {
return Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C1(0u8)) };
}

pub fn k_std_json_value_4256ee87_u_k54c40ec2() -> Tstd_json_Value { __nm_konst(18016173324157318884u64, "k_std_json_value_4256ee87_u_k54c40ec2", k_std_json_value_4256ee87_u_k54c40ec2__nm_init) }

fn k_std_json_value_4256ee87_u_k5edae835__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C18) };
}

pub fn k_std_json_value_4256ee87_u_k5edae835() -> Tstd_json_ErrorCode { __nm_konst(8329178562379158319u64, "k_std_json_value_4256ee87_u_k5edae835", k_std_json_value_4256ee87_u_k5edae835__nm_init) }

fn k_std_json_value_4256ee87_u_k6fb541e1__nm_init() -> Arc<String> {
return Arc::new(String::from("ull"));
}

pub fn k_std_json_value_4256ee87_u_k6fb541e1() -> Arc<String> { __nm_konst(3391835977246935166u64, "k_std_json_value_4256ee87_u_k6fb541e1", k_std_json_value_4256ee87_u_k6fb541e1__nm_init) }

fn k_std_json_value_4256ee87_u_k729f0c2d__nm_init() -> Arc<String> {
return Arc::new(String::from("rue"));
}

pub fn k_std_json_value_4256ee87_u_k729f0c2d() -> Arc<String> { __nm_konst(9660688894911863159u64, "k_std_json_value_4256ee87_u_k729f0c2d", k_std_json_value_4256ee87_u_k729f0c2d__nm_init) }

fn k_std_json_value_4256ee87_u_k754b1abe__nm_init() -> Tstd_json_Value {
return Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C1(1u8)) };
}

pub fn k_std_json_value_4256ee87_u_k754b1abe() -> Tstd_json_Value { __nm_konst(10008594288708102664u64, "k_std_json_value_4256ee87_u_k754b1abe", k_std_json_value_4256ee87_u_k754b1abe__nm_init) }

fn k_std_json_value_4256ee87_u_k76690ba7__nm_init() -> Tstd_json_ErrorCode {
return Tstd_json_ErrorCode { v: Arc::new(__nm_Tstd_json_ErrorCode::C8) };
}

pub fn k_std_json_value_4256ee87_u_k76690ba7() -> Tstd_json_ErrorCode { __nm_konst(5486664387376717613u64, "k_std_json_value_4256ee87_u_k76690ba7", k_std_json_value_4256ee87_u_k76690ba7__nm_init) }

fn k_std_json_value_4256ee87_u_kee0aee7d__nm_init() -> Tstd_json_Value {
return Tstd_json_Value { v: Arc::new(__nm_Tstd_json_Value::C0) };
}

pub fn k_std_json_value_4256ee87_u_kee0aee7d() -> Tstd_json_Value { __nm_konst(5146945234799529468u64, "k_std_json_value_4256ee87_u_kee0aee7d", k_std_json_value_4256ee87_u_kee0aee7d__nm_init) }

fn k_std_json_value_4256ee87_u_kf59312bd__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_std_json_value_4256ee87_u_kf59312bd() -> Arc<String> { __nm_konst(790109973466503955u64, "k_std_json_value_4256ee87_u_kf59312bd", k_std_json_value_4256ee87_u_kf59312bd__nm_init) }

fn k_std_map_empty_2fbc6047__nm_init() -> Tstd_Map_17adf611 {
return k_std_map_empty_2fbc6047_k4f44f951();
}

pub fn k_std_map_empty_2fbc6047() -> Tstd_Map_17adf611 { __nm_konst(15152013123044854173u64, "k_std_map_empty_2fbc6047", k_std_map_empty_2fbc6047__nm_init) }

fn k_std_map_empty_2fbc6047_k4f44f951__nm_init() -> Tstd_Map_17adf611 {
let mut t_0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_1fa7a4d5>::new());
return Tstd_Map_17adf611 { f_0: t_0 };
}

pub fn k_std_map_empty_2fbc6047_k4f44f951() -> Tstd_Map_17adf611 { __nm_konst(5235108817645178127u64, "k_std_map_empty_2fbc6047_k4f44f951", k_std_map_empty_2fbc6047_k4f44f951__nm_init) }

pub fn k_std_map_entries_aac2429e(mut a0: Tstd_Map_17adf611) -> Arc<Vec<Tstd_Tuple2_1fa7a4d5>> {
return a0.f_0;
}

pub fn k_std_map_insert_289993a4_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_17adf611, mut a2: Arc<String>, mut a3: Tstd_json_Value) -> Tstd_Map_17adf611 {
let mut x_0: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_aac2429e(a1.clone());
x_1 = k_std_map_search_d090356a_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_1fa7a4d5 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_1fa7a4d5 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_8377e331_u(x_0, t_8, t_9);
}
return Tstd_Map_17adf611 { f_0: r_10 };
}

pub fn k_std_map_search_d090356a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_17adf611, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_1fa7a4d5| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_1fa7a4d5| -> Arc<String> { k_std_fst_73c1741b(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_1fa7a4d5) -> Arc<String>>) };
t_1 = k_std_map_entries_aac2429e(a1);
return k_std_array_bsearch_e0338539_u(a0, t_0, t_1, a2);
}

