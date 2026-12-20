#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_21: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = k_strata_kernel_json_str_a5e0b490(Arc::<str>::from("strata-ledger-entry"));
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(t_3);
t_5 = { let mut __t = t_2; let __v = t_4; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u64_08c95e84(t_6);
t_8 = { let mut __t = t_5; let __v = t_7; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(t_9);
t_11 = { let mut __t = t_8; let __v = t_10; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_12 = a0.f_3.clone();
t_13 = k_strata_kernel_json_str_a5e0b490(t_12);
t_14 = { let mut __t = t_11; let __v = t_13; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_15 = a0.f_4.clone();
t_16 = k_strata_kernel_json_str_a5e0b490(t_15);
t_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_18 = a0.f_6.clone();
t_19 = k_strata_kernel_json_types_Timestamp_85bf3549(t_18);
t_20 = { let mut __t = t_17; let __v = t_19; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_21 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_22 = a0.f_7.clone();
t_23 = k_strata_kernel_json_option_9f9e26de_u(t_21, t_22);
t_24 = { let mut __t = t_20; let __v = t_23; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_26 = a0.f_8.clone();
t_27 = k_strata_kernel_json_option_55ae1679_u(t_25, t_26);
t_28 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_29 = k_strata_kernel_json_str_a5e0b490(a1);
t_30 = { let mut __t = t_28; let __v = t_29; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_30)) };
return k_strata_kernel_canon_hash_of_d98d0076(t_31);
}

pub fn k_strata_kernel_ledger_chain_genesis_6cc281d7(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerAccountId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>);
let mut t_2: Tstd_Tuple2_d27bc0a9 = Tstd_Tuple2_d27bc0a9::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerAccountId_d0f590bd(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>) };
t_2 = Tstd_Tuple2_d27bc0a9 { f_0: Arc::<str>::from("strata-ledger-genesis"), f_1: a0 };
t_3 = k_strata_kernel_json_tuple2_2e263a6f_u(t_0, t_1, t_2);
return k_strata_kernel_canon_hash_of_d98d0076(t_3);
}

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d(mut a0: Tstd_Option_7f437f1b) -> Tstd_Map_b2ba5ea5 {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>);
let mut t_12: Arc<Vec<Tstd_Tuple2_9ec58984>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut r_16: Tstd_Map_b2ba5ea5 = Tstd_Map_b2ba5ea5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_16 = k_std_map_empty_9f156b34();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = v_0.f_0.clone();
t_3 = k_std_map_entries_220faf6d(t_2);
t_11 = { (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { k_strata_kernel_ledger_chain_heads_b1605b4d_l_4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>) };
t_12 = Arc::new(Vec::<Tstd_Tuple2_9ec58984>::new());
t_13 = 0u64;
t_14 = (t_3.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.ledger_chain.heads");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_3[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.ledger_chain.heads", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
r_16 = k_std_map_of_entries_301b10ef_u(t_1, t_12);
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d_l_4(mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Tuple2_0f71ec24 = Tstd_Tuple2_0f71ec24::__nm_zero();
t_5 = a0.f_0.clone();
t_6 = a0.f_1.clone();
t_7 = t_6.f_5.clone();
t_8 = a0.f_1.clone();
t_9 = t_8.f_9.clone();
t_10 = Tstd_Tuple2_0f71ec24 { f_0: t_7, f_1: t_9 };
return Tstd_Tuple2_9ec58984 { f_0: t_5, f_1: t_10 };
}

pub fn k_strata_kernel_ledger_chain_previous_of_a6667eca_u(mut a0: Tstd_Option_ddb9eb7d, mut a1: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_4 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_9.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_3 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_chain_seal_d53f28e4_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<str>) -> Tstrata_types_LedgerEntry {
let mut t_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_11: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_19: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = a0.f_2.clone();
t_3 = a0.f_3.clone();
t_4 = a0.f_4.clone();
t_5 = a0.f_5.clone();
t_6 = a0.f_6.clone();
t_7 = a0.f_7.clone();
t_8 = a0.f_8.clone();
t_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
x_11 = Tstrata_types_LedgerEntry { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10 };
t_12 = a0.f_0.clone();
t_13 = a0.f_1.clone();
t_14 = a0.f_2.clone();
t_15 = a0.f_3.clone();
t_16 = a0.f_4.clone();
t_17 = a0.f_5.clone();
t_18 = a0.f_6.clone();
t_19 = a0.f_7.clone();
t_20 = a0.f_8.clone();
t_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_22 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(x_11, a1);
t_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_22)) };
return Tstrata_types_LedgerEntry { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: t_16, f_5: t_17, f_6: t_18, f_7: t_19, f_8: t_20, f_9: t_21, f_10: t_23 };
}

