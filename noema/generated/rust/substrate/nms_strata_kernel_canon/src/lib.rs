#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_canon_canonical_json_57023ca2(mut a0: Tstrata_types_Json) -> Arc<str> {
return k_strata_kernel_canon_write_canonical_25f49973_u(a0, Arc::<str>::from(""));
}

pub fn k_strata_kernel_canon_hash_bytes_fa5251c7(mut a0: Arc<Vec<u8>>) -> Arc<str> {
return k_std_crypto_sha256_hex_cef905c1(a0);
}

pub fn k_strata_kernel_canon_hash_of_d98d0076(mut a0: Tstrata_types_Json) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_canon_canonical_json_57023ca2(a0);
t_1 = k_std_str_bytes_33c0a508(t_0);
return k_strata_kernel_canon_hash_bytes_fa5251c7(t_1);
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_9: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_23 = __nm_cat(&*(a1), &*(Arc::<str>::from("null")));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
if (v_0) != 0 {
r_1 = __nm_cat(&*(a1), &*(Arc::<str>::from("true")));
} else {
r_1 = __nm_cat(&*(a1), &*(Arc::<str>::from("false")));
}
r_23 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_2 = __f0.clone();
r_23 = __nm_cat(&*(a1), &*(v_2));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_3)) };
t_5 = k_strata_kernel_json_text_9f83c7e0(t_4);
r_23 = __nm_cat(&*(a1), &*(t_5));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_6 = __f0.clone();
t_7 = __nm_cat(&*(a1), &*(Arc::<str>::from("[")));
t_8 = Tstd_Tuple2_df812b3d { f_0: t_7, f_1: 1u8 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_6.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.canon.write_canonical");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_6[__nm_ix(t_11)].clone();
t_14 = t_9.f_1.clone();
if (t_14) != 0 {
r_16 = t_9.f_0.clone();
} else {
t_15 = t_9.f_0.clone();
r_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(",")));
}
t_17 = k_strata_kernel_canon_write_canonical_25f49973_u(t_10, r_16);
t_9 = Tstd_Tuple2_df812b3d { f_0: t_17, f_1: 0u8 };
t_11 = (t_11).wrapping_add(1u64);
}
x_18 = t_9;
t_19 = x_18.f_0.clone();
r_23 = __nm_cat(&*(t_19), &*(Arc::<str>::from("]")));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_20 = __f0.clone();
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_20)) };
t_22 = k_strata_kernel_json_text_9f83c7e0(t_21);
r_23 = __nm_cat(&*(a1), &*(t_22));
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

