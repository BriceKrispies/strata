#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;

pub fn k_strata_kernel_canon_canonical_json_57023ca2(mut a0: Tstrata_types_Json) -> Arc<String> {
return k_strata_kernel_canon_write_canonical_25f49973_u(a0, __nm_t3776096e9733584b());
}

pub fn k_strata_kernel_canon_hash_bytes_fa5251c7(mut a0: Arc<Vec<u8>>) -> Arc<String> {
return k_std_crypto_sha256_hex_cef905c1(a0);
}

pub fn k_strata_kernel_canon_hash_of_d98d0076(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<u8>>;
t_0 = k_strata_kernel_canon_canonical_json_57023ca2(a0);
t_1 = k_std_str_bytes_33c0a508(t_0);
return k_strata_kernel_canon_hash_bytes_fa5251c7(t_1);
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Arc<String> {
let mut r_20: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_20 = __nm_cat(a1, &*{"null"});
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = __nm_cat(a1, &*{"true"});
} else {
r_1 = __nm_cat(a1, &*{"false"});
}
r_20 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_20 = __nm_cat(a1, &*{v_2});
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_3)) };
t_5 = k_strata_kernel_json_text_9f83c7e0(t_4);
r_20 = __nm_cat(a1, &*{t_5});
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_Json>>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df812b3d;
let mut t_9: Tstd_Tuple2_df812b3d;
let mut t_11: u64;
let mut t_12: u64;
let mut x_16: Tstd_Tuple2_df812b3d;
v_6 = __f0;
t_7 = __nm_cat(a1, &*{"["});
t_8 = Tstd_Tuple2_df812b3d { f_0: t_7, f_1: 1u8 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_6.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.canon.write_canonical");
let mut t_10: Tstrata_types_Json;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_6[__nm_ix(t_11)].clone();
if (t_9.f_1) != 0 {
r_14 = t_9.f_0;
} else {
r_14 = __nm_cat(t_9.f_0, &*{","});
}
t_15 = k_strata_kernel_canon_write_canonical_25f49973_u(t_10, r_14);
t_9 = Tstd_Tuple2_df812b3d { f_0: t_15, f_1: 0u8 };
t_11 = (t_11).wrapping_add(1u64);
}
x_16 = t_9;
r_20 = __nm_cat(x_16.f_0, &*{"]"});
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_17: Tstd_Map_3e2222ea;
let mut t_18: Tstrata_types_Json;
let mut t_19: Arc<String>;
v_17 = __f0;
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_17)) };
t_19 = k_strata_kernel_json_text_9f83c7e0(t_18);
r_20 = __nm_cat(a1, &*{t_19});
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

struct __nm_Ks {
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t3776096e9733584b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }

