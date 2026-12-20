#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_canon_canonical_json_57023ca2(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_canon_canonical_json_57023ca2_k929c3a3f();
return k_strata_kernel_canon_write_canonical_25f49973_u(a0, t_0);
}

fn k_strata_kernel_canon_canonical_json_57023ca2_k929c3a3f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_canon_canonical_json_57023ca2_k929c3a3f() -> Arc<String> { __nm_konst(11443500945612674051u64, "k_strata_kernel_canon_canonical_json_57023ca2_k929c3a3f", k_strata_kernel_canon_canonical_json_57023ca2_k929c3a3f__nm_init) }

pub fn k_strata_kernel_canon_hash_bytes_fa5251c7(mut a0: Arc<Vec<u8>>) -> Arc<String> {
return k_std_crypto_sha256_hex_cef905c1(a0);
}

pub fn k_strata_kernel_canon_hash_of_d98d0076(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_canon_canonical_json_57023ca2(a0);
t_1 = k_std_str_bytes_33c0a508(t_0);
return k_strata_kernel_canon_hash_bytes_fa5251c7(t_1);
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut r_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_13: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut x_21: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut r_26: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_canon_write_canonical_25f49973_u_kcfef0556();
r_26 = __nm_cat(a1, &*{t_0});
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0;
if (v_1) != 0 {
t_2 = k_strata_kernel_canon_write_canonical_25f49973_u_k9a5e09b3();
r_4 = __nm_cat(a1, &*{t_2});
} else {
t_3 = k_strata_kernel_canon_write_canonical_25f49973_u_ka490c179();
r_4 = __nm_cat(a1, &*{t_3});
}
r_26 = r_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_5 = __f0;
r_26 = __nm_cat(a1, &*{v_5});
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_6 = __f0;
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_6)) };
t_8 = k_strata_kernel_json_text_9f83c7e0(t_7);
r_26 = __nm_cat(a1, &*{t_8});
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_canon_write_canonical_25f49973_u_kee46345e();
t_11 = __nm_cat(a1, &*{t_10});
t_12 = Tstd_Tuple2_df812b3d { f_0: t_11, f_1: 1u8 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (v_9.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.canon.write_canonical");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = v_9[__nm_ix(t_15)].clone();
if (t_13.f_1) != 0 {
r_19 = t_13.f_0;
} else {
t_18 = k_strata_kernel_canon_write_canonical_25f49973_u_k279181ac();
r_19 = __nm_cat(t_13.f_0, &*{t_18});
}
t_20 = k_strata_kernel_canon_write_canonical_25f49973_u(t_14, r_19);
t_13 = Tstd_Tuple2_df812b3d { f_0: t_20, f_1: 0u8 };
t_15 = (t_15).wrapping_add(1u64);
}
x_21 = t_13;
t_22 = k_strata_kernel_canon_write_canonical_25f49973_u_ke2edc28a();
r_26 = __nm_cat(x_21.f_0, &*{t_22});
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_23 = __f0;
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_23)) };
t_25 = k_strata_kernel_json_text_9f83c7e0(t_24);
r_26 = __nm_cat(a1, &*{t_25});
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_canon_write_canonical_25f49973_u_k279181ac__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_k279181ac() -> Arc<String> { __nm_konst(908657907797194977u64, "k_strata_kernel_canon_write_canonical_25f49973_u_k279181ac", k_strata_kernel_canon_write_canonical_25f49973_u_k279181ac__nm_init) }

fn k_strata_kernel_canon_write_canonical_25f49973_u_k9a5e09b3__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_k9a5e09b3() -> Arc<String> { __nm_konst(16443677918922558315u64, "k_strata_kernel_canon_write_canonical_25f49973_u_k9a5e09b3", k_strata_kernel_canon_write_canonical_25f49973_u_k9a5e09b3__nm_init) }

fn k_strata_kernel_canon_write_canonical_25f49973_u_ka490c179__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_ka490c179() -> Arc<String> { __nm_konst(2814071785060717925u64, "k_strata_kernel_canon_write_canonical_25f49973_u_ka490c179", k_strata_kernel_canon_write_canonical_25f49973_u_ka490c179__nm_init) }

fn k_strata_kernel_canon_write_canonical_25f49973_u_kcfef0556__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_kcfef0556() -> Arc<String> { __nm_konst(187589533837599390u64, "k_strata_kernel_canon_write_canonical_25f49973_u_kcfef0556", k_strata_kernel_canon_write_canonical_25f49973_u_kcfef0556__nm_init) }

fn k_strata_kernel_canon_write_canonical_25f49973_u_ke2edc28a__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_ke2edc28a() -> Arc<String> { __nm_konst(13668568556200020099u64, "k_strata_kernel_canon_write_canonical_25f49973_u_ke2edc28a", k_strata_kernel_canon_write_canonical_25f49973_u_ke2edc28a__nm_init) }

fn k_strata_kernel_canon_write_canonical_25f49973_u_kee46345e__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u_kee46345e() -> Arc<String> { __nm_konst(4229756670035280211u64, "k_strata_kernel_canon_write_canonical_25f49973_u_kee46345e", k_strata_kernel_canon_write_canonical_25f49973_u_kee46345e__nm_init) }

