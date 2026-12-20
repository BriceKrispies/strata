#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmp_rt::*;
use nmp_std::*;

#[derive(Clone)]
pub enum __nm_Tstrata_protocol_api_ErrorCode {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
C7,
}
#[derive(Clone)]
pub struct Tstrata_protocol_api_ErrorCode { pub v: Arc<__nm_Tstrata_protocol_api_ErrorCode> }

impl Tstrata_protocol_api_ErrorCode {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_protocol_api_ErrorCode { v: Arc::new(__nm_Tstrata_protocol_api_ErrorCode::C0) } }
}

pub fn k_strata_protocol_api_ErrorCode_status_27390d7d(mut a0: Tstrata_protocol_api_ErrorCode) -> u16 {
let mut r_0: u16 = 0u16;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_protocol_api_ErrorCode::C0 => {
r_0 = 401u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C1 => {
r_0 = 403u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C2 => {
r_0 = 404u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C3 => {
r_0 = 409u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C4 => {
r_0 = 422u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C5 => {
r_0 = 429u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C6 => {
r_0 = 503u16;
}
__nm_Tstrata_protocol_api_ErrorCode::C7 => {
r_0 = 500u16;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_protocol_api_valid_correlation_8bab81c7(mut a0: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_27 = 0u8;
} else {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(64i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_protocol_api_valid_correlation_8bab81c7_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(a0, t_25);
} else {
r_26 = 0u8;
}
r_27 = r_26;
}
return r_27;
}

pub fn k_strata_protocol_api_valid_correlation_8bab81c7_l_6(mut a0: u32) -> u8 {
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_7 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_7) != 0 {
r_24 = 1u8;
} else {
t_8 = k_std_char_code_b1b749bb(a0);
t_9 = Big::S(95i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
r_23 = 1u8;
} else {
t_11 = k_std_char_code_b1b749bb(a0);
t_12 = Big::S(46i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_22 = 1u8;
} else {
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(58i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
r_21 = 1u8;
} else {
t_17 = k_std_char_code_b1b749bb(a0);
t_18 = Big::S(45i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
r_20 = 1u8;
} else {
r_20 = 0u8;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_protocol_api_valid_idempotency_ke_a6db8e5e(mut a0: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_9: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_10: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_12 = 0u8;
} else {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(128i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
t_9 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_protocol_api_valid_idempotency_ke_a6db8e5e_l_6(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_10 = k_std_str_bytes_33c0a508(a0);
r_11 = k_std_array_all_2c953a97_u(t_9, t_10);
} else {
r_11 = 0u8;
}
r_12 = r_11;
}
return r_12;
}

pub fn k_strata_protocol_api_valid_idempotency_ke_a6db8e5e_l_6(mut a0: u8) -> u8 {
let mut t_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_7 = (((a0) >= (33u8)) as u8);
if (t_7) != 0 {
r_8 = (((a0) <= (126u8)) as u8);
} else {
r_8 = 0u8;
}
return r_8;
}

