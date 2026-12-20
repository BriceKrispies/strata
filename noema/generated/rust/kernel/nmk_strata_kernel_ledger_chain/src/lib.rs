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
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545();
t_1 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c();
t_2 = k_strata_kernel_json_str_a5e0b490(t_1);
t_3 = { let mut __t = t_0; let __v = t_2; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_4 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(a0.f_0);
t_5 = { let mut __t = t_3; let __v = t_4; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_6 = k_strata_kernel_json_u64_08c95e84(a0.f_1);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_8 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_10 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_12 = k_strata_kernel_json_str_a5e0b490(a0.f_4);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_6);
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_16 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_17 = k_strata_kernel_json_option_9f9e26de_u(t_16, a0.f_7);
t_18 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_option_55ae1679_u(t_19, a0.f_8);
t_21 = { let mut __t = t_18; let __v = t_20; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_22 = k_strata_kernel_json_str_a5e0b490(a1);
t_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_23)) };
return k_strata_kernel_canon_hash_of_d98d0076(t_24);
}

fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(12482451345118988769u64, "k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545", k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545__nm_init) }

fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-entry"));
}

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c() -> Arc<String> { __nm_konst(15294585332224914473u64, "k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c", k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c__nm_init) }

pub fn k_strata_kernel_ledger_chain_genesis_6cc281d7(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerAccountId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Tuple2_d27bc0a9 = Tstd_Tuple2_d27bc0a9::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerAccountId_d0f590bd(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5();
t_3 = Tstd_Tuple2_d27bc0a9 { f_0: t_2, f_1: a0 };
t_4 = k_strata_kernel_json_tuple2_2e263a6f_u(t_0, t_1, t_3);
return k_strata_kernel_canon_hash_of_d98d0076(t_4);
}

fn k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-genesis"));
}

pub fn k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5() -> Arc<String> { __nm_konst(5710410194542044586u64, "k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5", k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5__nm_init) }

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d(mut a0: Tstd_Option_7f437f1b) -> Tstd_Map_b2ba5ea5 {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>);
let mut t_8: Arc<Vec<Tstd_Tuple2_9ec58984>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut r_12: Tstd_Map_b2ba5ea5 = Tstd_Map_b2ba5ea5::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_12 = k_std_map_empty_9f156b34();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_entries_220faf6d(v_0.f_0);
t_7 = { (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { k_strata_kernel_ledger_chain_heads_b1605b4d_l_3(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>) };
t_8 = Arc::new(Vec::<Tstd_Tuple2_9ec58984>::new());
t_9 = 0u64;
t_10 = (t_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.ledger_chain.heads");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(t_2[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.ledger_chain.heads", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = k_std_map_of_entries_301b10ef_u(t_1, t_8);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d_l_3(mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984 {
let mut t_4: u64 = 0u64;
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Tstd_Tuple2_0f71ec24 = Tstd_Tuple2_0f71ec24::__nm_zero();
t_4 = a0.f_1.f_5.clone();
t_5 = a0.f_1.f_9;
t_6 = Tstd_Tuple2_0f71ec24 { f_0: t_4, f_1: t_5 };
return Tstd_Tuple2_9ec58984 { f_0: a0.f_0, f_1: t_6 };
}

pub fn k_strata_kernel_ledger_chain_previous_of_a6667eca_u(mut a0: Tstd_Option_ddb9eb7d, mut a1: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: Arc<String> = Arc::new(String::new());
let mut r_3: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_3 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_2 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_ledger_chain_seal_d53f28e4_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<String>) -> Tstrata_types_LedgerEntry {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_2: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_1 = k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8();
x_2 = Tstrata_types_LedgerEntry { f_0: a0.f_0.clone(), f_1: a0.f_1.clone(), f_2: a0.f_2.clone(), f_3: a0.f_3.clone(), f_4: a0.f_4.clone(), f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7.clone(), f_8: a0.f_8.clone(), f_9: t_0, f_10: t_1 };
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(x_2, a1);
t_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
return Tstrata_types_LedgerEntry { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_3, f_10: t_5 };
}

fn k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8() -> Tstd_Option_ac72a09a { __nm_konst(9855162357150099868u64, "k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8", k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8__nm_init) }

