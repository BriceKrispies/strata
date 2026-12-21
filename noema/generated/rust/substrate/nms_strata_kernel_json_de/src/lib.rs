#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_array_0fe1d799_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_68a988c6 {
let mut r_24: Tstrata_types_Result_68a988c6;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_68a988c6;
let mut t_9: Tstrata_types_Result_68a988c6;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_0fe1d799_u_k368d8d5e();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_68a988c6;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_15: Tstrata_types_Result_825d0997;
let mut r_19: Tstrata_types_Result_68a988c6;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_825d0997::C0(__f0) => {
let mut v_16: Tstrata_types_WorkflowTransition;
let mut t_17: Arc<Vec<Tstrata_types_WorkflowTransition>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_17)) };
}
__nm_Tstrata_types_Result_825d0997::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_0fe1d799_u_k6e16225f();
r_24 = k_strata_kernel_json_de_invalid_194d7587_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_0fe1d799_u_k6e16225f__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_0fe1d799_u_k6e16225f() -> Arc<String> { __nm_konst(4967186394997270228u64, "k_strata_kernel_json_de_array_0fe1d799_u_k6e16225f", k_strata_kernel_json_de_array_0fe1d799_u_k6e16225f__nm_init) }

pub fn k_strata_kernel_json_de_array_22885ad2_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5712cd0c>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_8a61d177 {
let mut r_24: Tstrata_types_Result_8a61d177;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_8a61d177;
let mut t_9: Tstrata_types_Result_8a61d177;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_22885ad2_u_k20432609();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_8a61d177;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a61d177::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_15: Tstrata_types_Result_5712cd0c;
let mut r_19: Tstrata_types_Result_8a61d177;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5712cd0c::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationLeg;
let mut t_17: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C0(t_17)) };
}
__nm_Tstrata_types_Result_5712cd0c::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_8a61d177::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_22885ad2_u_k1b7fc33a();
r_24 = k_strata_kernel_json_de_invalid_3e1a0fce_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_22885ad2_u_k1b7fc33a__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_22885ad2_u_k1b7fc33a() -> Arc<String> { __nm_konst(14971913500483622373u64, "k_strata_kernel_json_de_array_22885ad2_u_k1b7fc33a", k_strata_kernel_json_de_array_22885ad2_u_k1b7fc33a__nm_init) }

pub fn k_strata_kernel_json_de_array_2fea14b7_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0debdeea {
let mut r_24: Tstrata_types_Result_0debdeea;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_0debdeea;
let mut t_9: Tstrata_types_Result_0debdeea;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_2fea14b7_u_k96926d07();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_0debdeea;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_15: Tstrata_types_Result_063e37ad;
let mut r_19: Tstrata_types_Result_0debdeea;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_063e37ad::C0(__f0) => {
let mut v_16: Tstrata_types_OrderKey;
let mut t_17: Arc<Vec<Tstrata_types_OrderKey>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_17)) };
}
__nm_Tstrata_types_Result_063e37ad::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_2fea14b7_u_kffee5f68();
r_24 = k_strata_kernel_json_de_invalid_1ce789b8_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_2fea14b7_u_kffee5f68__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_2fea14b7_u_kffee5f68() -> Arc<String> { __nm_konst(12593250018784843160u64, "k_strata_kernel_json_de_array_2fea14b7_u_kffee5f68", k_strata_kernel_json_de_array_2fea14b7_u_kffee5f68__nm_init) }

pub fn k_strata_kernel_json_de_array_3146d2bc_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_bae4eb4a {
let mut r_24: Tstrata_types_Result_bae4eb4a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_bae4eb4a;
let mut t_9: Tstrata_types_Result_bae4eb4a;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_3146d2bc_u_k87c31fe1();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_bae4eb4a;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bae4eb4a::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_15: Tstrata_types_Result_3ca6d467;
let mut r_19: Tstrata_types_Result_bae4eb4a;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3ca6d467::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectAction;
let mut t_17: Arc<Vec<Tstrata_types_ObjectAction>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C0(t_17)) };
}
__nm_Tstrata_types_Result_3ca6d467::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bae4eb4a::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_3146d2bc_u_k11d013f3();
r_24 = k_strata_kernel_json_de_invalid_14b5ec4a_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_3146d2bc_u_k11d013f3__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_3146d2bc_u_k11d013f3() -> Arc<String> { __nm_konst(16469336512313135401u64, "k_strata_kernel_json_de_array_3146d2bc_u_k11d013f3", k_strata_kernel_json_de_array_3146d2bc_u_k11d013f3__nm_init) }

pub fn k_strata_kernel_json_de_array_36743d40_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_b596d992 {
let mut r_24: Tstrata_types_Result_b596d992;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_b596d992;
let mut t_9: Tstrata_types_Result_b596d992;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_36743d40_u_k2af4fdfa();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_b596d992;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b596d992::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_15: Tstrata_types_Result_cedd4f5b;
let mut r_19: Tstrata_types_Result_b596d992;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cedd4f5b::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationCondition;
let mut t_17: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C0(t_17)) };
}
__nm_Tstrata_types_Result_cedd4f5b::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_b596d992::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_36743d40_u_k247d78c2();
r_24 = k_strata_kernel_json_de_invalid_025ba483_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_36743d40_u_k247d78c2__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_36743d40_u_k247d78c2() -> Arc<String> { __nm_konst(16877334079671673280u64, "k_strata_kernel_json_de_array_36743d40_u_k247d78c2", k_strata_kernel_json_de_array_36743d40_u_k247d78c2__nm_init) }

pub fn k_strata_kernel_json_de_array_3951d5c8(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45087c4d { k_strata_kernel_json_de_array_3951d5c8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>) };
}

fn k_strata_kernel_json_de_array_3951d5c8_kfa555dc9__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_3951d5c8_kfa555dc9() -> Arc<String> { __nm_konst(8229099172951488721u64, "k_strata_kernel_json_de_array_3951d5c8_kfa555dc9", k_strata_kernel_json_de_array_3951d5c8_kfa555dc9__nm_init) }

pub fn k_strata_kernel_json_de_array_3951d5c8_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_45087c4d {
let mut r_26: Tstrata_types_Result_45087c4d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Json>>;
let mut t_9: Tstrata_types_Result_45087c4d;
let mut t_10: Tstrata_types_Result_45087c4d;
let mut t_12: u64;
let mut t_13: u64;
v_8 = __f0.clone();
t_9 = k_strata_kernel_json_de_array_3951d5c8_kb791a45c();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_11: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_45087c4d;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_17: Tstrata_types_Result_fda84735;
let mut r_21: Tstrata_types_Result_45087c4d;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_18: Tstrata_types_FieldId;
let mut t_19: Arc<Vec<Tstrata_types_FieldId>>;
v_18 = __f0;
t_19 = { let mut __t = v_15; let __v = v_18; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_21 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_19)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_23;
t_12 = (t_12).wrapping_add(1u64);
}
r_26 = t_10;
}
_ => {
let mut t_1: Arc<String>;
t_1 = k_strata_kernel_json_de_array_3951d5c8_kfa555dc9();
r_26 = k_strata_kernel_json_de_invalid_5ebe3ecb_u(a0, t_1);
}
}
}
return r_26;
}

pub fn k_strata_kernel_json_de_array_3951d5c8_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_45087c4d {
let mut r_24: Tstrata_types_Result_45087c4d;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_45087c4d;
let mut t_9: Tstrata_types_Result_45087c4d;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_3951d5c8_u_k46419f58();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_45087c4d;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_15: Tstrata_types_Result_fda84735;
let mut r_19: Tstrata_types_Result_45087c4d;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_16: Tstrata_types_FieldId;
let mut t_17: Arc<Vec<Tstrata_types_FieldId>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_17)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_3951d5c8_u_k351fdbca();
r_24 = k_strata_kernel_json_de_invalid_5ebe3ecb_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_3951d5c8_u_k351fdbca__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_3951d5c8_u_k351fdbca() -> Arc<String> { __nm_konst(10940797707614756673u64, "k_strata_kernel_json_de_array_3951d5c8_u_k351fdbca", k_strata_kernel_json_de_array_3951d5c8_u_k351fdbca__nm_init) }

pub fn k_strata_kernel_json_de_array_3fe18b24_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73d4f9d3>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_f5999244 {
let mut r_24: Tstrata_types_Result_f5999244;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_f5999244;
let mut t_9: Tstrata_types_Result_f5999244;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_3fe18b24_u_kc35e3419();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_f5999244;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f5999244::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_RenditionDef>>;
let mut t_15: Tstrata_types_Result_73d4f9d3;
let mut r_19: Tstrata_types_Result_f5999244;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73d4f9d3::C0(__f0) => {
let mut v_16: Tstrata_types_RenditionDef;
let mut t_17: Arc<Vec<Tstrata_types_RenditionDef>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C0(t_17)) };
}
__nm_Tstrata_types_Result_73d4f9d3::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_f5999244::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_3fe18b24_u_k3011f325();
r_24 = k_strata_kernel_json_de_invalid_b9d011c6_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_3fe18b24_u_k3011f325__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_3fe18b24_u_k3011f325() -> Arc<String> { __nm_konst(10786701237992130803u64, "k_strata_kernel_json_de_array_3fe18b24_u_k3011f325", k_strata_kernel_json_de_array_3fe18b24_u_k3011f325__nm_init) }

pub fn k_strata_kernel_json_de_array_41429bb6_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0b843d97 {
let mut r_24: Tstrata_types_Result_0b843d97;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_0b843d97;
let mut t_9: Tstrata_types_Result_0b843d97;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_41429bb6_u_kbd88ea64();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_0b843d97;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_Value>>;
let mut t_15: Tstrata_types_Result_fb6d630f;
let mut r_19: Tstrata_types_Result_0b843d97;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_16: Tstrata_types_Value;
let mut t_17: Arc<Vec<Tstrata_types_Value>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_17)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_41429bb6_u_k8b498649__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_41429bb6_u_k8b498649() -> Arc<String> { __nm_konst(6084631069907936469u64, "k_strata_kernel_json_de_array_41429bb6_u_k8b498649", k_strata_kernel_json_de_array_41429bb6_u_k8b498649__nm_init) }

pub fn k_strata_kernel_json_de_array_4931ac9f(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5a91c367 { k_strata_kernel_json_de_array_4931ac9f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>) };
}

fn k_strata_kernel_json_de_array_4931ac9f_kcabff96f__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_4931ac9f_kcabff96f() -> Arc<String> { __nm_konst(8458452298392010812u64, "k_strata_kernel_json_de_array_4931ac9f_kcabff96f", k_strata_kernel_json_de_array_4931ac9f_kcabff96f__nm_init) }

pub fn k_strata_kernel_json_de_array_4931ac9f_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5a91c367 {
let mut r_26: Tstrata_types_Result_5a91c367;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Json>>;
let mut t_9: Tstrata_types_Result_5a91c367;
let mut t_10: Tstrata_types_Result_5a91c367;
let mut t_12: u64;
let mut t_13: u64;
v_8 = __f0.clone();
t_9 = k_strata_kernel_json_de_array_4931ac9f_k98577df0();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_11: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_5a91c367;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_17: Tstrata_types_Result_090e02c8;
let mut r_21: Tstrata_types_Result_5a91c367;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_090e02c8::C0(__f0) => {
let mut v_18: Tstrata_types_AggregateDef;
let mut t_19: Arc<Vec<Tstrata_types_AggregateDef>>;
v_18 = __f0;
t_19 = { let mut __t = v_15; let __v = v_18; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_21 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_19)) };
}
__nm_Tstrata_types_Result_090e02c8::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_23;
t_12 = (t_12).wrapping_add(1u64);
}
r_26 = t_10;
}
_ => {
let mut t_1: Arc<String>;
t_1 = k_strata_kernel_json_de_array_4931ac9f_kcabff96f();
r_26 = k_strata_kernel_json_de_invalid_e94f6e3d_u(a0, t_1);
}
}
}
return r_26;
}

pub fn k_strata_kernel_json_de_array_56d7cff3_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_15a1e09a {
let mut r_24: Tstrata_types_Result_15a1e09a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_15a1e09a;
let mut t_9: Tstrata_types_Result_15a1e09a;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_56d7cff3_u_ke4d8f7d9();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_15a1e09a;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_15a1e09a::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_UiField>>;
let mut t_15: Tstrata_types_Result_65e83879;
let mut r_19: Tstrata_types_Result_15a1e09a;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_65e83879::C0(__f0) => {
let mut v_16: Tstrata_types_UiField;
let mut t_17: Arc<Vec<Tstrata_types_UiField>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C0(t_17)) };
}
__nm_Tstrata_types_Result_65e83879::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_15a1e09a::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_56d7cff3_u_kbe78bfd2();
r_24 = k_strata_kernel_json_de_invalid_6d0a2537_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_56d7cff3_u_kbe78bfd2__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_56d7cff3_u_kbe78bfd2() -> Arc<String> { __nm_konst(2631421279035572651u64, "k_strata_kernel_json_de_array_56d7cff3_u_kbe78bfd2", k_strata_kernel_json_de_array_56d7cff3_u_kbe78bfd2__nm_init) }

pub fn k_strata_kernel_json_de_array_5beed534(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4e23e210 { k_strata_kernel_json_de_array_5beed534_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210>) };
}

fn k_strata_kernel_json_de_array_5beed534_k08220474__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_5beed534_k08220474() -> Arc<String> { __nm_konst(6348227228877681957u64, "k_strata_kernel_json_de_array_5beed534_k08220474", k_strata_kernel_json_de_array_5beed534_k08220474__nm_init) }

pub fn k_strata_kernel_json_de_array_5beed534_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4e23e210 {
let mut r_26: Tstrata_types_Result_4e23e210;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Json>>;
let mut t_9: Tstrata_types_Result_4e23e210;
let mut t_10: Tstrata_types_Result_4e23e210;
let mut t_12: u64;
let mut t_13: u64;
v_8 = __f0.clone();
t_9 = k_strata_kernel_json_de_array_5beed534_k50e7a7c2();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_11: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_4e23e210;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4e23e210::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_UiOption>>;
let mut t_17: Tstrata_types_Result_d7ce486a;
let mut r_21: Tstrata_types_Result_4e23e210;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7ce486a::C0(__f0) => {
let mut v_18: Tstrata_types_UiOption;
let mut t_19: Arc<Vec<Tstrata_types_UiOption>>;
v_18 = __f0;
t_19 = { let mut __t = v_15; let __v = v_18; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_21 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C0(t_19)) };
}
__nm_Tstrata_types_Result_d7ce486a::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_4e23e210::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_23;
t_12 = (t_12).wrapping_add(1u64);
}
r_26 = t_10;
}
_ => {
let mut t_1: Arc<String>;
t_1 = k_strata_kernel_json_de_array_5beed534_k08220474();
r_26 = k_strata_kernel_json_de_invalid_2402284a_u(a0, t_1);
}
}
}
return r_26;
}

pub fn k_strata_kernel_json_de_array_8c558dc0_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_167bf30b {
let mut r_24: Tstrata_types_Result_167bf30b;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_167bf30b;
let mut t_9: Tstrata_types_Result_167bf30b;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_8c558dc0_u_kf8292c54();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_167bf30b;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_15: Tstrata_types_Result_da31d824;
let mut r_19: Tstrata_types_Result_167bf30b;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_da31d824::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationStep;
let mut t_17: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C0(t_17)) };
}
__nm_Tstrata_types_Result_da31d824::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_8c558dc0_u_k263e4d3b();
r_24 = k_strata_kernel_json_de_invalid_7e4c6157_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_8c558dc0_u_k263e4d3b__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_8c558dc0_u_k263e4d3b() -> Arc<String> { __nm_konst(11976447616927982777u64, "k_strata_kernel_json_de_array_8c558dc0_u_k263e4d3b", k_strata_kernel_json_de_array_8c558dc0_u_k263e4d3b__nm_init) }

pub fn k_strata_kernel_json_de_array_8d382415_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_bce979f9 {
let mut r_24: Tstrata_types_Result_bce979f9;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_bce979f9;
let mut t_9: Tstrata_types_Result_bce979f9;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_8d382415_u_kbee44b82();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_bce979f9;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bce979f9::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_15: Tstrata_types_Result_6dd79cf4;
let mut r_19: Tstrata_types_Result_bce979f9;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6dd79cf4::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationInput;
let mut t_17: Arc<Vec<Tstrata_types_TenantOperationInput>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C0(t_17)) };
}
__nm_Tstrata_types_Result_6dd79cf4::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bce979f9::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_8d382415_u_kba8c5dac();
r_24 = k_strata_kernel_json_de_invalid_3d34779c_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_8d382415_u_kba8c5dac__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_8d382415_u_kba8c5dac() -> Arc<String> { __nm_konst(5445152213223336309u64, "k_strata_kernel_json_de_array_8d382415_u_kba8c5dac", k_strata_kernel_json_de_array_8d382415_u_kba8c5dac__nm_init) }

pub fn k_strata_kernel_json_de_array_cf2d0a25_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0cdf51ad {
let mut r_24: Tstrata_types_Result_0cdf51ad;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_0cdf51ad;
let mut t_9: Tstrata_types_Result_0cdf51ad;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_cf2d0a25_u_kf8569b7e();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_0cdf51ad;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_Expr>>;
let mut t_15: Tstrata_types_Result_51e0da99;
let mut r_19: Tstrata_types_Result_0cdf51ad;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_16: Tstrata_types_Expr;
let mut t_17: Arc<Vec<Tstrata_types_Expr>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_17)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_cf2d0a25_u_k5e29017e();
r_24 = k_strata_kernel_json_de_invalid_a8ce745f_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_cf2d0a25_u_k5e29017e__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_cf2d0a25_u_k5e29017e() -> Arc<String> { __nm_konst(2235645099701735501u64, "k_strata_kernel_json_de_array_cf2d0a25_u_k5e29017e", k_strata_kernel_json_de_array_cf2d0a25_u_k5e29017e__nm_init) }

pub fn k_strata_kernel_json_de_array_ebc5802f_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_e190b6db {
let mut r_24: Tstrata_types_Result_e190b6db;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_e190b6db;
let mut t_9: Tstrata_types_Result_e190b6db;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_ebc5802f_u_k2ede3faa();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_e190b6db;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_14: Arc<Vec<Arc<String>>>;
let mut t_15: Tstrata_types_Result_bf59562b;
let mut r_19: Tstrata_types_Result_e190b6db;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Arc<Vec<Arc<String>>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_17)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_ebc5802f_u_kb8676eec();
r_24 = k_strata_kernel_json_de_invalid_1ffb8852_u(a1, t_0);
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_ebc5802f_u_kb8676eec__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_ebc5802f_u_kb8676eec() -> Arc<String> { __nm_konst(3935323098802961605u64, "k_strata_kernel_json_de_array_ebc5802f_u_kb8676eec", k_strata_kernel_json_de_array_ebc5802f_u_kb8676eec__nm_init) }

pub fn k_strata_kernel_json_de_bool_96e37f39(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f41683d1 {
let mut r_10: Tstrata_types_Result_f41683d1;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_1: u8;
v_1 = __f0.clone();
r_10 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(v_1)) };
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_0);
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init() -> Arc<String> {
return Arc::new(String::from("a boolean"));
}

pub fn k_strata_kernel_json_de_bool_96e37f39_kfe345795() -> Arc<String> { __nm_konst(10217334848272212456u64, "k_strata_kernel_json_de_bool_96e37f39_kfe345795", k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init) }

pub fn k_strata_kernel_json_de_digits_f95934e7(mut a0: Arc<String>) -> Tstd_Option_fe180200 {
let mut t_0: Arc<String>;
let mut x_1: u8;
let mut r_8: Arc<String>;
let mut x_9: Arc<String>;
let mut t_10: Arc<Vec<u32>>;
let mut t_11: Tstd_Option_fe180200;
let mut t_12: Tstd_Option_fe180200;
let mut t_14: u64;
let mut t_15: u64;
let mut x_31: Tstd_Option_fe180200;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstd_Option_fe180200;
t_0 = k_strata_kernel_json_de_digits_f95934e7_kf5296183();
x_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (x_1) != 0 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
t_2 = Big::S(1i64);
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(1i64);
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_8 = __nm_sslice(&*{a0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
} else {
r_8 = a0;
}
x_9 = r_8;
t_10 = k_std_str_chars_34ebed42(x_9.clone());
t_11 = k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.digits");
let mut t_13: u32;
let mut x_17: Big;
let mut r_30: Tstd_Option_fe180200;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
x_17 = k_std_char_code_b1b749bb(t_13);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_30 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_29: Tstd_Option_fe180200;
v_18 = __f0;
t_19 = Big::S(48i64);
t_20 = __nm_blt(x_17.clone(), t_19);
if (t_20) != 0 {
r_29 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut t_21: Big;
let mut t_22: u8;
let mut r_28: Tstd_Option_fe180200;
t_21 = Big::S(57i64);
t_22 = __nm_blt(t_21, x_17.clone());
if (t_22) != 0 {
r_28 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
t_23 = Big::S(10i64);
t_24 = __nm_bmul(v_18, t_23);
t_25 = Big::S(48i64);
t_26 = __nm_bsub(x_17, t_25);
t_27 = __nm_badd(t_24, t_26);
r_28 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_27)) };
}
r_29 = r_28;
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_30;
t_14 = (t_14).wrapping_add(1u64);
}
x_31 = t_12;
t_32 = __nm_bofu(((__nm_sblen(&*{x_9})) as u128));
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_38 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut r_37: Tstd_Option_fe180200;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_37 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_35: Big;
let mut r_36: Big;
v_35 = __f0;
if (x_1) != 0 {
r_36 = __nm_bneg(v_35);
} else {
r_36 = v_35;
}
r_37 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_36)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
return r_38;
}

fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init() -> Tstd_Option_fe180200 {
let mut t_0: Big;
t_0 = Big::S(0i64);
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_0)) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7() -> Tstd_Option_fe180200 { __nm_konst(4767207979346903744u64, "k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7", k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k585292fc() -> Tstd_Option_fe180200 { __nm_konst(15676023325414375907u64, "k_strata_kernel_json_de_digits_f95934e7_k585292fc", k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_json_de_digits_f95934e7_kf5296183() -> Arc<String> { __nm_konst(8088984042418690541u64, "k_strata_kernel_json_de_digits_f95934e7_kf5296183", k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init) }

pub fn k_strata_kernel_json_de_distinct_set_104bb57d_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_8ab5c1dc {
let mut r_32: Tstrata_types_Result_8ab5c1dc;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_8ab5c1dc;
let mut t_9: Tstrata_types_Result_8ab5c1dc;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_distinct_set_104bb57d_u_kddd34d6c();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_10: Tstrata_types_Json;
let mut r_29: Tstrata_types_Result_8ab5c1dc;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_14: Tstd_Set_284063f7;
let mut t_15: Tstrata_types_Result_bf59562b;
let mut r_27: Tstrata_types_Result_8ab5c1dc;
v_14 = __f0.clone();
t_15 = (&*(a1.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: u8;
let mut r_25: Tstrata_types_Result_8ab5c1dc;
v_16 = __f0;
t_17 = k_std_set_has_d3ea80de_u(a0.clone(), v_14.clone(), v_16.clone());
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_json_de_distinct_set_104bb57d_u_k5fc70b0e();
t_19 = k_std_set_size_09cafd70(v_14);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_json_de_distinct_set_104bb57d_u_k5d172321();
t_23 = __nm_cat(t_21, &*{t_22});
r_25 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_23)) };
} else {
let mut t_24: Tstd_Set_284063f7;
t_24 = k_std_set_insert_9d1a40e7_u(a0.clone(), v_14, v_16);
r_25 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
r_32 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_distinct_set_104bb57d_u_k16e6312d();
r_32 = k_strata_kernel_json_de_invalid_0cd3659f_u(a2, t_0);
}
}
}
return r_32;
}

fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k16e6312d__nm_init() -> Arc<String> {
return Arc::new(String::from("an array of distinct items"));
}

pub fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k16e6312d() -> Arc<String> { __nm_konst(17337957656987568178u64, "k_strata_kernel_json_de_distinct_set_104bb57d_u_k16e6312d", k_strata_kernel_json_de_distinct_set_104bb57d_u_k16e6312d__nm_init) }

fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k5d172321__nm_init() -> Arc<String> {
return Arc::new(String::from(" of a set repeats an earlier item"));
}

pub fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k5d172321() -> Arc<String> { __nm_konst(13890168829313683325u64, "k_strata_kernel_json_de_distinct_set_104bb57d_u_k5d172321", k_strata_kernel_json_de_distinct_set_104bb57d_u_k5d172321__nm_init) }

fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k5fc70b0e__nm_init() -> Arc<String> {
return Arc::new(String::from("item "));
}

pub fn k_strata_kernel_json_de_distinct_set_104bb57d_u_k5fc70b0e() -> Arc<String> { __nm_konst(1250215223730605482u64, "k_strata_kernel_json_de_distinct_set_104bb57d_u_k5fc70b0e", k_strata_kernel_json_de_distinct_set_104bb57d_u_k5fc70b0e__nm_init) }

pub fn k_strata_kernel_json_de_distinct_set_70addb41_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_83f102d8 {
let mut r_32: Tstrata_types_Result_83f102d8;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_83f102d8;
let mut t_9: Tstrata_types_Result_83f102d8;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_distinct_set_70addb41_u_k5850ff7a();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_10: Tstrata_types_Json;
let mut r_29: Tstrata_types_Result_83f102d8;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_14: Tstd_Set_52c34521;
let mut t_15: Tstrata_types_Result_5e924abe;
let mut r_27: Tstrata_types_Result_83f102d8;
v_14 = __f0.clone();
t_15 = (&*(a1.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e924abe::C0(__f0) => {
let mut v_16: Tstrata_types_Action;
let mut t_17: u8;
let mut r_25: Tstrata_types_Result_83f102d8;
v_16 = __f0;
t_17 = k_std_set_has_996aac9e_u(a0.clone(), v_14.clone(), v_16.clone());
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_json_de_distinct_set_70addb41_u_k3dbb6f65();
t_19 = k_std_set_size_24d5b428(v_14);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_json_de_distinct_set_70addb41_u_k0ef7b1ce();
t_23 = __nm_cat(t_21, &*{t_22});
r_25 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(t_23)) };
} else {
let mut t_24: Tstd_Set_52c34521;
t_24 = k_std_set_insert_245a8a19_u(a0.clone(), v_14, v_16);
r_25 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_5e924abe::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
r_32 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_distinct_set_70addb41_u_kd7593638();
r_32 = k_strata_kernel_json_de_invalid_8f5e4095_u(a2, t_0);
}
}
}
return r_32;
}

fn k_strata_kernel_json_de_distinct_set_70addb41_u_k0ef7b1ce__nm_init() -> Arc<String> {
return Arc::new(String::from(" of a set repeats an earlier item"));
}

pub fn k_strata_kernel_json_de_distinct_set_70addb41_u_k0ef7b1ce() -> Arc<String> { __nm_konst(3502254377344114400u64, "k_strata_kernel_json_de_distinct_set_70addb41_u_k0ef7b1ce", k_strata_kernel_json_de_distinct_set_70addb41_u_k0ef7b1ce__nm_init) }

fn k_strata_kernel_json_de_distinct_set_70addb41_u_k3dbb6f65__nm_init() -> Arc<String> {
return Arc::new(String::from("item "));
}

pub fn k_strata_kernel_json_de_distinct_set_70addb41_u_k3dbb6f65() -> Arc<String> { __nm_konst(11106147221348901859u64, "k_strata_kernel_json_de_distinct_set_70addb41_u_k3dbb6f65", k_strata_kernel_json_de_distinct_set_70addb41_u_k3dbb6f65__nm_init) }

fn k_strata_kernel_json_de_distinct_set_70addb41_u_kd7593638__nm_init() -> Arc<String> {
return Arc::new(String::from("an array of distinct items"));
}

pub fn k_strata_kernel_json_de_distinct_set_70addb41_u_kd7593638() -> Arc<String> { __nm_konst(9992557606589631733u64, "k_strata_kernel_json_de_distinct_set_70addb41_u_kd7593638", k_strata_kernel_json_de_distinct_set_70addb41_u_kd7593638__nm_init) }

pub fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_e3ca5eeb {
let mut r_32: Tstrata_types_Result_e3ca5eeb;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_e3ca5eeb;
let mut t_9: Tstrata_types_Result_e3ca5eeb;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb8004ab1();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_10: Tstrata_types_Json;
let mut r_29: Tstrata_types_Result_e3ca5eeb;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_14: Tstd_Set_a4e5261e;
let mut t_15: Tstrata_types_Result_165047e6;
let mut r_27: Tstrata_types_Result_e3ca5eeb;
v_14 = __f0.clone();
t_15 = (&*(a1.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_16: Tstrata_types_RoleId;
let mut t_17: u8;
let mut r_25: Tstrata_types_Result_e3ca5eeb;
v_16 = __f0;
t_17 = k_std_set_has_4580e789_u(a0.clone(), v_14.clone(), v_16.clone());
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb5d67def();
t_19 = k_std_set_size_906a4d9b(v_14);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k43cedb27();
t_23 = __nm_cat(t_21, &*{t_22});
r_25 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(t_23)) };
} else {
let mut t_24: Tstd_Set_a4e5261e;
t_24 = k_std_set_insert_d807bca6_u(a0.clone(), v_14, v_16);
r_25 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
r_32 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k52c459c9();
r_32 = k_strata_kernel_json_de_invalid_531311ef_u(a2, t_0);
}
}
}
return r_32;
}

fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k43cedb27__nm_init() -> Arc<String> {
return Arc::new(String::from(" of a set repeats an earlier item"));
}

pub fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k43cedb27() -> Arc<String> { __nm_konst(10162754356816435676u64, "k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k43cedb27", k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k43cedb27__nm_init) }

fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k52c459c9__nm_init() -> Arc<String> {
return Arc::new(String::from("an array of distinct items"));
}

pub fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k52c459c9() -> Arc<String> { __nm_konst(598874237673148366u64, "k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k52c459c9", k_strata_kernel_json_de_distinct_set_b0f3ac36_u_k52c459c9__nm_init) }

fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb5d67def__nm_init() -> Arc<String> {
return Arc::new(String::from("item "));
}

pub fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb5d67def() -> Arc<String> { __nm_konst(6323042462886534469u64, "k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb5d67def", k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb5d67def__nm_init) }

pub fn k_strata_kernel_json_de_distinct_set_edf3d253_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_e1ee7947 {
let mut r_32: Tstrata_types_Result_e1ee7947;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_e1ee7947;
let mut t_9: Tstrata_types_Result_e1ee7947;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_distinct_set_edf3d253_u_ke9f68800();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_10: Tstrata_types_Json;
let mut r_29: Tstrata_types_Result_e1ee7947;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e1ee7947::C0(__f0) => {
let mut v_14: Tstd_Set_be3942e6;
let mut t_15: Tstrata_types_Result_cf587d1f;
let mut r_27: Tstrata_types_Result_e1ee7947;
v_14 = __f0.clone();
t_15 = (&*(a1.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cf587d1f::C0(__f0) => {
let mut v_16: Tstrata_types_SettingLevel;
let mut t_17: u8;
let mut r_25: Tstrata_types_Result_e1ee7947;
v_16 = __f0;
t_17 = k_std_set_has_bc5e3875_u(a0.clone(), v_14.clone(), v_16.clone());
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_json_de_distinct_set_edf3d253_u_k7ad2e738();
t_19 = k_std_set_size_77bcfc52(v_14);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_json_de_distinct_set_edf3d253_u_k2a9ef90b();
t_23 = __nm_cat(t_21, &*{t_22});
r_25 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(t_23)) };
} else {
let mut t_24: Tstd_Set_be3942e6;
t_24 = k_std_set_insert_9b1e1031_u(a0.clone(), v_14, v_16);
r_25 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_cf587d1f::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_e1ee7947::C1(__f0) => {
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
r_32 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_distinct_set_edf3d253_u_kf7b6dc14();
r_32 = k_strata_kernel_json_de_invalid_48b95e89_u(a2, t_0);
}
}
}
return r_32;
}

fn k_strata_kernel_json_de_distinct_set_edf3d253_u_k2a9ef90b__nm_init() -> Arc<String> {
return Arc::new(String::from(" of a set repeats an earlier item"));
}

pub fn k_strata_kernel_json_de_distinct_set_edf3d253_u_k2a9ef90b() -> Arc<String> { __nm_konst(5761667265674144047u64, "k_strata_kernel_json_de_distinct_set_edf3d253_u_k2a9ef90b", k_strata_kernel_json_de_distinct_set_edf3d253_u_k2a9ef90b__nm_init) }

fn k_strata_kernel_json_de_distinct_set_edf3d253_u_k7ad2e738__nm_init() -> Arc<String> {
return Arc::new(String::from("item "));
}

pub fn k_strata_kernel_json_de_distinct_set_edf3d253_u_k7ad2e738() -> Arc<String> { __nm_konst(10865957790538855051u64, "k_strata_kernel_json_de_distinct_set_edf3d253_u_k7ad2e738", k_strata_kernel_json_de_distinct_set_edf3d253_u_k7ad2e738__nm_init) }

fn k_strata_kernel_json_de_distinct_set_edf3d253_u_kf7b6dc14__nm_init() -> Arc<String> {
return Arc::new(String::from("an array of distinct items"));
}

pub fn k_strata_kernel_json_de_distinct_set_edf3d253_u_kf7b6dc14() -> Arc<String> { __nm_konst(2811109455176097346u64, "k_strata_kernel_json_de_distinct_set_edf3d253_u_kf7b6dc14", k_strata_kernel_json_de_distinct_set_edf3d253_u_kf7b6dc14__nm_init) }

pub fn k_strata_kernel_json_de_distinct_set_fac8f326_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_2a77e3f6 {
let mut r_32: Tstrata_types_Result_2a77e3f6;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_2a77e3f6;
let mut t_9: Tstrata_types_Result_2a77e3f6;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_distinct_set_fac8f326_u_kaefa8f4a();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_10: Tstrata_types_Json;
let mut r_29: Tstrata_types_Result_2a77e3f6;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_14: Tstd_Set_ce3f58bf;
let mut t_15: Tstrata_types_Result_3ca6d467;
let mut r_27: Tstrata_types_Result_2a77e3f6;
v_14 = __f0.clone();
t_15 = (&*(a1.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3ca6d467::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectAction;
let mut t_17: u8;
let mut r_25: Tstrata_types_Result_2a77e3f6;
v_16 = __f0;
t_17 = k_std_set_has_22c9117c_u(a0.clone(), v_14.clone(), v_16.clone());
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_json_de_distinct_set_fac8f326_u_kafaa0841();
t_19 = k_std_set_size_29fe46a7(v_14);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_json_de_distinct_set_fac8f326_u_kd4c5aeff();
t_23 = __nm_cat(t_21, &*{t_22});
r_25 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(t_23)) };
} else {
let mut t_24: Tstd_Set_ce3f58bf;
t_24 = k_std_set_insert_e27f3c0b_u(a0.clone(), v_14, v_16);
r_25 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_3ca6d467::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
r_32 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_distinct_set_fac8f326_u_k7f8a9a6f();
r_32 = k_strata_kernel_json_de_invalid_cb6cfadc_u(a2, t_0);
}
}
}
return r_32;
}

fn k_strata_kernel_json_de_distinct_set_fac8f326_u_k7f8a9a6f__nm_init() -> Arc<String> {
return Arc::new(String::from("an array of distinct items"));
}

pub fn k_strata_kernel_json_de_distinct_set_fac8f326_u_k7f8a9a6f() -> Arc<String> { __nm_konst(7637221600375517376u64, "k_strata_kernel_json_de_distinct_set_fac8f326_u_k7f8a9a6f", k_strata_kernel_json_de_distinct_set_fac8f326_u_k7f8a9a6f__nm_init) }

fn k_strata_kernel_json_de_distinct_set_fac8f326_u_kafaa0841__nm_init() -> Arc<String> {
return Arc::new(String::from("item "));
}

pub fn k_strata_kernel_json_de_distinct_set_fac8f326_u_kafaa0841() -> Arc<String> { __nm_konst(16249470959818871039u64, "k_strata_kernel_json_de_distinct_set_fac8f326_u_kafaa0841", k_strata_kernel_json_de_distinct_set_fac8f326_u_kafaa0841__nm_init) }

fn k_strata_kernel_json_de_distinct_set_fac8f326_u_kd4c5aeff__nm_init() -> Arc<String> {
return Arc::new(String::from(" of a set repeats an earlier item"));
}

pub fn k_strata_kernel_json_de_distinct_set_fac8f326_u_kd4c5aeff() -> Arc<String> { __nm_konst(5760737272215840280u64, "k_strata_kernel_json_de_distinct_set_fac8f326_u_kd4c5aeff", k_strata_kernel_json_de_distinct_set_fac8f326_u_kd4c5aeff__nm_init) }

pub fn k_strata_kernel_json_de_hex_4cb8082f(mut a0: u8) -> u8 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_16: u8;
x_0 = __nm_bofu(((a0) as u128));
t_1 = Big::S(48i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_16 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: u8;
let mut r_15: u8;
t_3 = Big::S(57i64);
t_4 = __nm_ble(x_0.clone(), t_3);
if (t_4) != 0 {
r_15 = 1u8;
} else {
let mut t_5: Big;
let mut t_6: u8;
let mut r_14: u8;
t_5 = Big::S(65i64);
t_6 = __nm_blt(x_0.clone(), t_5);
if (t_6) != 0 {
r_14 = 0u8;
} else {
let mut t_7: Big;
let mut t_8: u8;
let mut r_13: u8;
t_7 = Big::S(70i64);
t_8 = __nm_ble(x_0.clone(), t_7);
if (t_8) != 0 {
r_13 = 1u8;
} else {
let mut t_9: Big;
let mut t_10: u8;
let mut r_12: u8;
t_9 = Big::S(97i64);
t_10 = __nm_blt(x_0.clone(), t_9);
if (t_10) != 0 {
r_12 = 0u8;
} else {
let mut t_11: Big;
t_11 = Big::S(102i64);
r_12 = __nm_ble(x_0, t_11);
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_json_de_hex_run_68d3800c_u(mut a0: Arc<String>, mut a1: Big, mut a2: Big) -> u8 {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: u8;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_range_b5e8a0dd_u(a1, a2);
t_1 = 1u8;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.de.hex_run");
let mut t_2: Big;
let mut r_8: u8;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
if (t_1) != 0 {
let mut t_6: Big;
let mut t_7: u8;
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_2.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.hex_run", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_7 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_2)) as u64));
r_8 = k_strata_kernel_json_de_hex_4cb8082f(t_7);
} else {
r_8 = 0u8;
}
t_1 = r_8;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_json_de_i64_43d11b9f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4dad7280 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Tstrata_types_Result_c9d0406d;
let mut r_7: Tstrata_types_Result_4dad7280;
t_0 = k_strata_kernel_json_de_i64_43d11b9f_kec420154();
t_1 = Big::S(-9223372036854775808i64);
t_2 = Big::S(9223372036854775807i64);
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_4: Big;
let mut t_5: i64;
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.i64", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as i64);
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_json_de_i64_43d11b9f_kec420154() -> Arc<String> { __nm_konst(4222760959476481016u64, "k_strata_kernel_json_de_i64_43d11b9f_kec420154", k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init) }

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: Big, mut a3: Big) -> Tstrata_types_Result_c9d0406d {
let mut r_27: Tstrata_types_Result_c9d0406d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstd_Option_fe180200;
let mut r_23: Tstrata_types_Result_c9d0406d;
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_digits_f95934e7(v_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca();
t_4 = __nm_cat(t_3, &*{v_1});
t_5 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_6, &*{a1});
r_23 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_7)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_8: Big;
let mut t_9: u8;
let mut r_22: Tstrata_types_Result_c9d0406d;
v_8 = __f0;
t_9 = __nm_blt(v_8.clone(), a2);
if (t_9) != 0 {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_10 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_11 = __nm_cat(t_10, &*{v_1});
t_12 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1});
r_22 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_14)) };
} else {
let mut t_15: u8;
let mut r_21: Tstrata_types_Result_c9d0406d;
t_15 = __nm_blt(a3, v_8.clone());
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_16 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_17 = __nm_cat(t_16, &*{v_1});
t_18 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{a1});
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_20)) };
} else {
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C0(v_8)) };
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_23;
}
_ => {
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
}
}
return r_27;
}

fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid value: integer `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d() -> Arc<String> { __nm_konst(11235791131933335032u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d", k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: floating point `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca() -> Arc<String> { __nm_konst(15922979714911002320u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca", k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected "));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026() -> Arc<String> { __nm_konst(6110381554457584074u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026", k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init) }

pub fn k_strata_kernel_json_de_invalid_019033de_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_019033de_u_k59f81895();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_019033de_u_k375f1af1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_019033de_u_k375f1af1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_019033de_u_k375f1af1() -> Arc<String> { __nm_konst(2898117485897846472u64, "k_strata_kernel_json_de_invalid_019033de_u_k375f1af1", k_strata_kernel_json_de_invalid_019033de_u_k375f1af1__nm_init) }

fn k_strata_kernel_json_de_invalid_019033de_u_k59f81895__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_019033de_u_k59f81895() -> Arc<String> { __nm_konst(10068107149417669492u64, "k_strata_kernel_json_de_invalid_019033de_u_k59f81895", k_strata_kernel_json_de_invalid_019033de_u_k59f81895__nm_init) }

pub fn k_strata_kernel_json_de_invalid_02255516_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c9d0406d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_02255516_u_k516d32f5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_02255516_u_k516d32f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_02255516_u_k516d32f5() -> Arc<String> { __nm_konst(2048348477218165336u64, "k_strata_kernel_json_de_invalid_02255516_u_k516d32f5", k_strata_kernel_json_de_invalid_02255516_u_k516d32f5__nm_init) }

fn k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7() -> Arc<String> { __nm_konst(12121973067386888581u64, "k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7", k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_025ba483_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b596d992 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_025ba483_u_k858805a1();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_025ba483_u_k7841fb5d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_025ba483_u_k7841fb5d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_025ba483_u_k7841fb5d() -> Arc<String> { __nm_konst(6776260642088350085u64, "k_strata_kernel_json_de_invalid_025ba483_u_k7841fb5d", k_strata_kernel_json_de_invalid_025ba483_u_k7841fb5d__nm_init) }

fn k_strata_kernel_json_de_invalid_025ba483_u_k858805a1__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_025ba483_u_k858805a1() -> Arc<String> { __nm_konst(17795732050679601778u64, "k_strata_kernel_json_de_invalid_025ba483_u_k858805a1", k_strata_kernel_json_de_invalid_025ba483_u_k858805a1__nm_init) }

pub fn k_strata_kernel_json_de_invalid_041a5f69_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fdc6c61e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_041a5f69_u_k0c4feba4();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_041a5f69_u_k64062b97();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_041a5f69_u_k0c4feba4__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_041a5f69_u_k0c4feba4() -> Arc<String> { __nm_konst(12923491888704118251u64, "k_strata_kernel_json_de_invalid_041a5f69_u_k0c4feba4", k_strata_kernel_json_de_invalid_041a5f69_u_k0c4feba4__nm_init) }

fn k_strata_kernel_json_de_invalid_041a5f69_u_k64062b97__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_041a5f69_u_k64062b97() -> Arc<String> { __nm_konst(4847322493066825243u64, "k_strata_kernel_json_de_invalid_041a5f69_u_k64062b97", k_strata_kernel_json_de_invalid_041a5f69_u_k64062b97__nm_init) }

pub fn k_strata_kernel_json_de_invalid_04f8b46e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_da31d824 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_04f8b46e_u_k5f7e9871();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_04f8b46e_u_kdf578733();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_04f8b46e_u_k5f7e9871__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_04f8b46e_u_k5f7e9871() -> Arc<String> { __nm_konst(4224033186554400942u64, "k_strata_kernel_json_de_invalid_04f8b46e_u_k5f7e9871", k_strata_kernel_json_de_invalid_04f8b46e_u_k5f7e9871__nm_init) }

fn k_strata_kernel_json_de_invalid_04f8b46e_u_kdf578733__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_04f8b46e_u_kdf578733() -> Arc<String> { __nm_konst(10971090974356364775u64, "k_strata_kernel_json_de_invalid_04f8b46e_u_kdf578733", k_strata_kernel_json_de_invalid_04f8b46e_u_kdf578733__nm_init) }

pub fn k_strata_kernel_json_de_invalid_074bd046_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1ad2654c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_074bd046_u_kcd43cbb4();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_074bd046_u_kd117b829();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_074bd046_u_kcd43cbb4__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_074bd046_u_kcd43cbb4() -> Arc<String> { __nm_konst(14195035301907191738u64, "k_strata_kernel_json_de_invalid_074bd046_u_kcd43cbb4", k_strata_kernel_json_de_invalid_074bd046_u_kcd43cbb4__nm_init) }

fn k_strata_kernel_json_de_invalid_074bd046_u_kd117b829__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_074bd046_u_kd117b829() -> Arc<String> { __nm_konst(3414913359605383864u64, "k_strata_kernel_json_de_invalid_074bd046_u_kd117b829", k_strata_kernel_json_de_invalid_074bd046_u_kd117b829__nm_init) }

pub fn k_strata_kernel_json_de_invalid_0bc36b24_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_358b5592 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_0bc36b24_u_k61ecea60();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_0bc36b24_u_k0a5037b5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_0bc36b24_u_k0a5037b5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_0bc36b24_u_k0a5037b5() -> Arc<String> { __nm_konst(7770109172311231973u64, "k_strata_kernel_json_de_invalid_0bc36b24_u_k0a5037b5", k_strata_kernel_json_de_invalid_0bc36b24_u_k0a5037b5__nm_init) }

fn k_strata_kernel_json_de_invalid_0bc36b24_u_k61ecea60__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_0bc36b24_u_k61ecea60() -> Arc<String> { __nm_konst(17883180939688203598u64, "k_strata_kernel_json_de_invalid_0bc36b24_u_k61ecea60", k_strata_kernel_json_de_invalid_0bc36b24_u_k61ecea60__nm_init) }

pub fn k_strata_kernel_json_de_invalid_0cd3659f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8ab5c1dc {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_0cd3659f_u_kf7ab6b7d();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_0cd3659f_u_k3e46221f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_0cd3659f_u_k3e46221f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_0cd3659f_u_k3e46221f() -> Arc<String> { __nm_konst(2271429335348582005u64, "k_strata_kernel_json_de_invalid_0cd3659f_u_k3e46221f", k_strata_kernel_json_de_invalid_0cd3659f_u_k3e46221f__nm_init) }

fn k_strata_kernel_json_de_invalid_0cd3659f_u_kf7ab6b7d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_0cd3659f_u_kf7ab6b7d() -> Arc<String> { __nm_konst(7839366957320515762u64, "k_strata_kernel_json_de_invalid_0cd3659f_u_kf7ab6b7d", k_strata_kernel_json_de_invalid_0cd3659f_u_kf7ab6b7d__nm_init) }

pub fn k_strata_kernel_json_de_invalid_0dd7ffd5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6e967904 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_0dd7ffd5_u_k47ffbab8();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_0dd7ffd5_u_k5c8a68d7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_0dd7ffd5_u_k47ffbab8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_0dd7ffd5_u_k47ffbab8() -> Arc<String> { __nm_konst(9238583910281226685u64, "k_strata_kernel_json_de_invalid_0dd7ffd5_u_k47ffbab8", k_strata_kernel_json_de_invalid_0dd7ffd5_u_k47ffbab8__nm_init) }

fn k_strata_kernel_json_de_invalid_0dd7ffd5_u_k5c8a68d7__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_0dd7ffd5_u_k5c8a68d7() -> Arc<String> { __nm_konst(17873025766181699272u64, "k_strata_kernel_json_de_invalid_0dd7ffd5_u_k5c8a68d7", k_strata_kernel_json_de_invalid_0dd7ffd5_u_k5c8a68d7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_14b5ec4a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bae4eb4a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_14b5ec4a_u_k01c802e1();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_14b5ec4a_u_k7aa340e8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_14b5ec4a_u_k01c802e1__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_14b5ec4a_u_k01c802e1() -> Arc<String> { __nm_konst(336594445268492373u64, "k_strata_kernel_json_de_invalid_14b5ec4a_u_k01c802e1", k_strata_kernel_json_de_invalid_14b5ec4a_u_k01c802e1__nm_init) }

fn k_strata_kernel_json_de_invalid_14b5ec4a_u_k7aa340e8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_14b5ec4a_u_k7aa340e8() -> Arc<String> { __nm_konst(14447923393525527141u64, "k_strata_kernel_json_de_invalid_14b5ec4a_u_k7aa340e8", k_strata_kernel_json_de_invalid_14b5ec4a_u_k7aa340e8__nm_init) }

pub fn k_strata_kernel_json_de_invalid_16cf53c8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c4d6287a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_16cf53c8_u_kef8f2e5f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_16cf53c8_u_k82fc698d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_16cf53c8_u_k82fc698d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_16cf53c8_u_k82fc698d() -> Arc<String> { __nm_konst(4157675797782310345u64, "k_strata_kernel_json_de_invalid_16cf53c8_u_k82fc698d", k_strata_kernel_json_de_invalid_16cf53c8_u_k82fc698d__nm_init) }

fn k_strata_kernel_json_de_invalid_16cf53c8_u_kef8f2e5f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_16cf53c8_u_kef8f2e5f() -> Arc<String> { __nm_konst(7458258211737658678u64, "k_strata_kernel_json_de_invalid_16cf53c8_u_kef8f2e5f", k_strata_kernel_json_de_invalid_16cf53c8_u_kef8f2e5f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_17af3db5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_27f18560 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_17af3db5_u_k6b2f063f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_17af3db5_u_k8a1dbede();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_17af3db5_u_k6b2f063f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_17af3db5_u_k6b2f063f() -> Arc<String> { __nm_konst(9227465983046162979u64, "k_strata_kernel_json_de_invalid_17af3db5_u_k6b2f063f", k_strata_kernel_json_de_invalid_17af3db5_u_k6b2f063f__nm_init) }

fn k_strata_kernel_json_de_invalid_17af3db5_u_k8a1dbede__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_17af3db5_u_k8a1dbede() -> Arc<String> { __nm_konst(821373614242359778u64, "k_strata_kernel_json_de_invalid_17af3db5_u_k8a1dbede", k_strata_kernel_json_de_invalid_17af3db5_u_k8a1dbede__nm_init) }

pub fn k_strata_kernel_json_de_invalid_185c8a46_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6d27ba69 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_185c8a46_u_k2ce7fd72();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_185c8a46_u_k4d49a03a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_185c8a46_u_k2ce7fd72__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_185c8a46_u_k2ce7fd72() -> Arc<String> { __nm_konst(6181149568539268848u64, "k_strata_kernel_json_de_invalid_185c8a46_u_k2ce7fd72", k_strata_kernel_json_de_invalid_185c8a46_u_k2ce7fd72__nm_init) }

fn k_strata_kernel_json_de_invalid_185c8a46_u_k4d49a03a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_185c8a46_u_k4d49a03a() -> Arc<String> { __nm_konst(12019873229445313258u64, "k_strata_kernel_json_de_invalid_185c8a46_u_k4d49a03a", k_strata_kernel_json_de_invalid_185c8a46_u_k4d49a03a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1865e9c5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3b74fde0 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1865e9c5_u_kd81d45ac();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1865e9c5_u_k5d958daa();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1865e9c5_u_k5d958daa__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1865e9c5_u_k5d958daa() -> Arc<String> { __nm_konst(18054290763495317893u64, "k_strata_kernel_json_de_invalid_1865e9c5_u_k5d958daa", k_strata_kernel_json_de_invalid_1865e9c5_u_k5d958daa__nm_init) }

fn k_strata_kernel_json_de_invalid_1865e9c5_u_kd81d45ac__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1865e9c5_u_kd81d45ac() -> Arc<String> { __nm_konst(15338350763001470783u64, "k_strata_kernel_json_de_invalid_1865e9c5_u_kd81d45ac", k_strata_kernel_json_de_invalid_1865e9c5_u_kd81d45ac__nm_init) }

pub fn k_strata_kernel_json_de_invalid_194d7587_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_68a988c6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_194d7587_u_k438d6f77();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_194d7587_u_ka5210791();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_194d7587_u_k438d6f77__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_194d7587_u_k438d6f77() -> Arc<String> { __nm_konst(9971741796081677698u64, "k_strata_kernel_json_de_invalid_194d7587_u_k438d6f77", k_strata_kernel_json_de_invalid_194d7587_u_k438d6f77__nm_init) }

fn k_strata_kernel_json_de_invalid_194d7587_u_ka5210791__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_194d7587_u_ka5210791() -> Arc<String> { __nm_konst(13668397040942196477u64, "k_strata_kernel_json_de_invalid_194d7587_u_ka5210791", k_strata_kernel_json_de_invalid_194d7587_u_ka5210791__nm_init) }

pub fn k_strata_kernel_json_de_invalid_195012bc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_7ab096cd {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_195012bc_u_k333e2cf3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_195012bc_u_k2e5f291e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_195012bc_u_k2e5f291e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_195012bc_u_k2e5f291e() -> Arc<String> { __nm_konst(6033192000666065767u64, "k_strata_kernel_json_de_invalid_195012bc_u_k2e5f291e", k_strata_kernel_json_de_invalid_195012bc_u_k2e5f291e__nm_init) }

fn k_strata_kernel_json_de_invalid_195012bc_u_k333e2cf3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_195012bc_u_k333e2cf3() -> Arc<String> { __nm_konst(12473624496614550013u64, "k_strata_kernel_json_de_invalid_195012bc_u_k333e2cf3", k_strata_kernel_json_de_invalid_195012bc_u_k333e2cf3__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1980a049_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_af50785b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1980a049_u_k9165bd10();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1980a049_u_ka71e94d8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1980a049_u_k9165bd10__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1980a049_u_k9165bd10() -> Arc<String> { __nm_konst(15569939278850813819u64, "k_strata_kernel_json_de_invalid_1980a049_u_k9165bd10", k_strata_kernel_json_de_invalid_1980a049_u_k9165bd10__nm_init) }

fn k_strata_kernel_json_de_invalid_1980a049_u_ka71e94d8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1980a049_u_ka71e94d8() -> Arc<String> { __nm_konst(12763564995384143202u64, "k_strata_kernel_json_de_invalid_1980a049_u_ka71e94d8", k_strata_kernel_json_de_invalid_1980a049_u_ka71e94d8__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1a269940_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f8acc995 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1a269940_u_kee6817ca();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1a269940_u_kbbce84a4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f8acc995 { v: Arc::new(__nm_Tstrata_types_Result_f8acc995::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1a269940_u_kbbce84a4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1a269940_u_kbbce84a4() -> Arc<String> { __nm_konst(16437203590421813235u64, "k_strata_kernel_json_de_invalid_1a269940_u_kbbce84a4", k_strata_kernel_json_de_invalid_1a269940_u_kbbce84a4__nm_init) }

fn k_strata_kernel_json_de_invalid_1a269940_u_kee6817ca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1a269940_u_kee6817ca() -> Arc<String> { __nm_konst(7882196920379258359u64, "k_strata_kernel_json_de_invalid_1a269940_u_kee6817ca", k_strata_kernel_json_de_invalid_1a269940_u_kee6817ca__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1a7b3a9e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_a906d6db {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1a7b3a9e_u_k75e09bed();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1a7b3a9e_u_k2b35a555();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_a906d6db { v: Arc::new(__nm_Tstrata_types_Result_a906d6db::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1a7b3a9e_u_k2b35a555__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1a7b3a9e_u_k2b35a555() -> Arc<String> { __nm_konst(9695646688680609745u64, "k_strata_kernel_json_de_invalid_1a7b3a9e_u_k2b35a555", k_strata_kernel_json_de_invalid_1a7b3a9e_u_k2b35a555__nm_init) }

fn k_strata_kernel_json_de_invalid_1a7b3a9e_u_k75e09bed__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1a7b3a9e_u_k75e09bed() -> Arc<String> { __nm_konst(3048220386306377709u64, "k_strata_kernel_json_de_invalid_1a7b3a9e_u_k75e09bed", k_strata_kernel_json_de_invalid_1a7b3a9e_u_k75e09bed__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1ce789b8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0debdeea {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1ce789b8_u_kc2ccb6ee();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1ce789b8_u_k847e7cc0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1ce789b8_u_k847e7cc0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1ce789b8_u_k847e7cc0() -> Arc<String> { __nm_konst(8734871625369129667u64, "k_strata_kernel_json_de_invalid_1ce789b8_u_k847e7cc0", k_strata_kernel_json_de_invalid_1ce789b8_u_k847e7cc0__nm_init) }

fn k_strata_kernel_json_de_invalid_1ce789b8_u_kc2ccb6ee__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1ce789b8_u_kc2ccb6ee() -> Arc<String> { __nm_konst(3727460021235087743u64, "k_strata_kernel_json_de_invalid_1ce789b8_u_kc2ccb6ee", k_strata_kernel_json_de_invalid_1ce789b8_u_kc2ccb6ee__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1d24c125_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4b667a77 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1d24c125_u_ked75b5b6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1d24c125_u_k9d59dea6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1d24c125_u_k9d59dea6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1d24c125_u_k9d59dea6() -> Arc<String> { __nm_konst(7140156351877454076u64, "k_strata_kernel_json_de_invalid_1d24c125_u_k9d59dea6", k_strata_kernel_json_de_invalid_1d24c125_u_k9d59dea6__nm_init) }

fn k_strata_kernel_json_de_invalid_1d24c125_u_ked75b5b6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1d24c125_u_ked75b5b6() -> Arc<String> { __nm_konst(15546155791879411339u64, "k_strata_kernel_json_de_invalid_1d24c125_u_ked75b5b6", k_strata_kernel_json_de_invalid_1d24c125_u_ked75b5b6__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1e8884e0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_53ab3231 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1e8884e0_u_k0a8f0244();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1e8884e0_u_k03f33afc();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1e8884e0_u_k03f33afc__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1e8884e0_u_k03f33afc() -> Arc<String> { __nm_konst(5523847481094425053u64, "k_strata_kernel_json_de_invalid_1e8884e0_u_k03f33afc", k_strata_kernel_json_de_invalid_1e8884e0_u_k03f33afc__nm_init) }

fn k_strata_kernel_json_de_invalid_1e8884e0_u_k0a8f0244__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1e8884e0_u_k0a8f0244() -> Arc<String> { __nm_konst(15164167795657304034u64, "k_strata_kernel_json_de_invalid_1e8884e0_u_k0a8f0244", k_strata_kernel_json_de_invalid_1e8884e0_u_k0a8f0244__nm_init) }

pub fn k_strata_kernel_json_de_invalid_1ffb8852_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_1ffb8852_u_ka32d215a();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_1ffb8852_u_k4ce32bb8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_1ffb8852_u_k4ce32bb8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_1ffb8852_u_k4ce32bb8() -> Arc<String> { __nm_konst(2578751922485704748u64, "k_strata_kernel_json_de_invalid_1ffb8852_u_k4ce32bb8", k_strata_kernel_json_de_invalid_1ffb8852_u_k4ce32bb8__nm_init) }

fn k_strata_kernel_json_de_invalid_1ffb8852_u_ka32d215a__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_1ffb8852_u_ka32d215a() -> Arc<String> { __nm_konst(15449970045350591007u64, "k_strata_kernel_json_de_invalid_1ffb8852_u_ka32d215a", k_strata_kernel_json_de_invalid_1ffb8852_u_ka32d215a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_224d2385_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bc05778e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_224d2385_u_kdfb09c99();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_224d2385_u_k672ed3e2();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_224d2385_u_k672ed3e2__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_224d2385_u_k672ed3e2() -> Arc<String> { __nm_konst(14780688782243807604u64, "k_strata_kernel_json_de_invalid_224d2385_u_k672ed3e2", k_strata_kernel_json_de_invalid_224d2385_u_k672ed3e2__nm_init) }

fn k_strata_kernel_json_de_invalid_224d2385_u_kdfb09c99__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_224d2385_u_kdfb09c99() -> Arc<String> { __nm_konst(14178160373087450707u64, "k_strata_kernel_json_de_invalid_224d2385_u_kdfb09c99", k_strata_kernel_json_de_invalid_224d2385_u_kdfb09c99__nm_init) }

pub fn k_strata_kernel_json_de_invalid_232dbd12_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ff7d1914 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_232dbd12_u_ke1b57ee3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_232dbd12_u_kea88047b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_232dbd12_u_ke1b57ee3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_232dbd12_u_ke1b57ee3() -> Arc<String> { __nm_konst(6111867581072760450u64, "k_strata_kernel_json_de_invalid_232dbd12_u_ke1b57ee3", k_strata_kernel_json_de_invalid_232dbd12_u_ke1b57ee3__nm_init) }

fn k_strata_kernel_json_de_invalid_232dbd12_u_kea88047b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_232dbd12_u_kea88047b() -> Arc<String> { __nm_konst(17640243648133648663u64, "k_strata_kernel_json_de_invalid_232dbd12_u_kea88047b", k_strata_kernel_json_de_invalid_232dbd12_u_kea88047b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2392e799_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d82aa0b1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2392e799_u_k2276cc77();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2392e799_u_k773e59d3();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d82aa0b1 { v: Arc::new(__nm_Tstrata_types_Result_d82aa0b1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2392e799_u_k2276cc77__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2392e799_u_k2276cc77() -> Arc<String> { __nm_konst(4788804095468482719u64, "k_strata_kernel_json_de_invalid_2392e799_u_k2276cc77", k_strata_kernel_json_de_invalid_2392e799_u_k2276cc77__nm_init) }

fn k_strata_kernel_json_de_invalid_2392e799_u_k773e59d3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2392e799_u_k773e59d3() -> Arc<String> { __nm_konst(472062980759194549u64, "k_strata_kernel_json_de_invalid_2392e799_u_k773e59d3", k_strata_kernel_json_de_invalid_2392e799_u_k773e59d3__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2402284a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4e23e210 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2402284a_u_kda02b33b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2402284a_u_k73338dd5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2402284a_u_k73338dd5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2402284a_u_k73338dd5() -> Arc<String> { __nm_konst(1479140038019398278u64, "k_strata_kernel_json_de_invalid_2402284a_u_k73338dd5", k_strata_kernel_json_de_invalid_2402284a_u_k73338dd5__nm_init) }

fn k_strata_kernel_json_de_invalid_2402284a_u_kda02b33b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2402284a_u_kda02b33b() -> Arc<String> { __nm_konst(11721382733043942249u64, "k_strata_kernel_json_de_invalid_2402284a_u_kda02b33b", k_strata_kernel_json_de_invalid_2402284a_u_kda02b33b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2451f062_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cc5ebdc6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2451f062_u_k1e6092fb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2451f062_u_kaec6e575();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2451f062_u_k1e6092fb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2451f062_u_k1e6092fb() -> Arc<String> { __nm_konst(9787555882367976780u64, "k_strata_kernel_json_de_invalid_2451f062_u_k1e6092fb", k_strata_kernel_json_de_invalid_2451f062_u_k1e6092fb__nm_init) }

fn k_strata_kernel_json_de_invalid_2451f062_u_kaec6e575__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2451f062_u_kaec6e575() -> Arc<String> { __nm_konst(14338167378428057105u64, "k_strata_kernel_json_de_invalid_2451f062_u_kaec6e575", k_strata_kernel_json_de_invalid_2451f062_u_kaec6e575__nm_init) }

pub fn k_strata_kernel_json_de_invalid_258d9494_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1a80ba7b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_258d9494_u_ke8d5e16f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_258d9494_u_kcacaa5e1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1a80ba7b { v: Arc::new(__nm_Tstrata_types_Result_1a80ba7b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_258d9494_u_kcacaa5e1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_258d9494_u_kcacaa5e1() -> Arc<String> { __nm_konst(3201443585890179078u64, "k_strata_kernel_json_de_invalid_258d9494_u_kcacaa5e1", k_strata_kernel_json_de_invalid_258d9494_u_kcacaa5e1__nm_init) }

fn k_strata_kernel_json_de_invalid_258d9494_u_ke8d5e16f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_258d9494_u_ke8d5e16f() -> Arc<String> { __nm_konst(8964268772909860976u64, "k_strata_kernel_json_de_invalid_258d9494_u_ke8d5e16f", k_strata_kernel_json_de_invalid_258d9494_u_ke8d5e16f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_272dad50_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_94a80fa1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_272dad50_u_kd24558e2();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_272dad50_u_k35f9567c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_94a80fa1 { v: Arc::new(__nm_Tstrata_types_Result_94a80fa1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_272dad50_u_k35f9567c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_272dad50_u_k35f9567c() -> Arc<String> { __nm_konst(7789096194535864912u64, "k_strata_kernel_json_de_invalid_272dad50_u_k35f9567c", k_strata_kernel_json_de_invalid_272dad50_u_k35f9567c__nm_init) }

fn k_strata_kernel_json_de_invalid_272dad50_u_kd24558e2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_272dad50_u_kd24558e2() -> Arc<String> { __nm_konst(13045881418611484310u64, "k_strata_kernel_json_de_invalid_272dad50_u_kd24558e2", k_strata_kernel_json_de_invalid_272dad50_u_kd24558e2__nm_init) }

pub fn k_strata_kernel_json_de_invalid_280c44f0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_19845a09 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_280c44f0_u_k7b879946();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_280c44f0_u_kc5ce3198();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_19845a09 { v: Arc::new(__nm_Tstrata_types_Result_19845a09::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_280c44f0_u_k7b879946__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_280c44f0_u_k7b879946() -> Arc<String> { __nm_konst(11216603418086222352u64, "k_strata_kernel_json_de_invalid_280c44f0_u_k7b879946", k_strata_kernel_json_de_invalid_280c44f0_u_k7b879946__nm_init) }

fn k_strata_kernel_json_de_invalid_280c44f0_u_kc5ce3198__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_280c44f0_u_kc5ce3198() -> Arc<String> { __nm_konst(5075792191120483881u64, "k_strata_kernel_json_de_invalid_280c44f0_u_kc5ce3198", k_strata_kernel_json_de_invalid_280c44f0_u_kc5ce3198__nm_init) }

pub fn k_strata_kernel_json_de_invalid_28564956_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_100025a7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_28564956_u_k0b7b4e81();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_28564956_u_k75245a12();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_28564956_u_k0b7b4e81__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_28564956_u_k0b7b4e81() -> Arc<String> { __nm_konst(13269085222697365496u64, "k_strata_kernel_json_de_invalid_28564956_u_k0b7b4e81", k_strata_kernel_json_de_invalid_28564956_u_k0b7b4e81__nm_init) }

fn k_strata_kernel_json_de_invalid_28564956_u_k75245a12__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_28564956_u_k75245a12() -> Arc<String> { __nm_konst(5060568601604273092u64, "k_strata_kernel_json_de_invalid_28564956_u_k75245a12", k_strata_kernel_json_de_invalid_28564956_u_k75245a12__nm_init) }

pub fn k_strata_kernel_json_de_invalid_29ed8c1b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f07cb818 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_29ed8c1b_u_kfcd18ee7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_29ed8c1b_u_kdb69b6cb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_29ed8c1b_u_kdb69b6cb__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_29ed8c1b_u_kdb69b6cb() -> Arc<String> { __nm_konst(17477141063083380532u64, "k_strata_kernel_json_de_invalid_29ed8c1b_u_kdb69b6cb", k_strata_kernel_json_de_invalid_29ed8c1b_u_kdb69b6cb__nm_init) }

fn k_strata_kernel_json_de_invalid_29ed8c1b_u_kfcd18ee7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_29ed8c1b_u_kfcd18ee7() -> Arc<String> { __nm_konst(1718645419904794918u64, "k_strata_kernel_json_de_invalid_29ed8c1b_u_kfcd18ee7", k_strata_kernel_json_de_invalid_29ed8c1b_u_kfcd18ee7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2a6a286e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ad75409e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2a6a286e_u_kbff0d734();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2a6a286e_u_k22a8fcb8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2a6a286e_u_k22a8fcb8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2a6a286e_u_k22a8fcb8() -> Arc<String> { __nm_konst(16655772375602896203u64, "k_strata_kernel_json_de_invalid_2a6a286e_u_k22a8fcb8", k_strata_kernel_json_de_invalid_2a6a286e_u_k22a8fcb8__nm_init) }

fn k_strata_kernel_json_de_invalid_2a6a286e_u_kbff0d734__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2a6a286e_u_kbff0d734() -> Arc<String> { __nm_konst(14770697817546693251u64, "k_strata_kernel_json_de_invalid_2a6a286e_u_kbff0d734", k_strata_kernel_json_de_invalid_2a6a286e_u_kbff0d734__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2bfbccb1_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1e248a9b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2bfbccb1_u_k2e58b5b6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2bfbccb1_u_kab0a1a78();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2bfbccb1_u_k2e58b5b6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2bfbccb1_u_k2e58b5b6() -> Arc<String> { __nm_konst(11036219925311304086u64, "k_strata_kernel_json_de_invalid_2bfbccb1_u_k2e58b5b6", k_strata_kernel_json_de_invalid_2bfbccb1_u_k2e58b5b6__nm_init) }

fn k_strata_kernel_json_de_invalid_2bfbccb1_u_kab0a1a78__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2bfbccb1_u_kab0a1a78() -> Arc<String> { __nm_konst(8914901530205938320u64, "k_strata_kernel_json_de_invalid_2bfbccb1_u_kab0a1a78", k_strata_kernel_json_de_invalid_2bfbccb1_u_kab0a1a78__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2e0eab48_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_de5dc58e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2e0eab48_u_kcdf07e97();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2e0eab48_u_k65710058();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2e0eab48_u_k65710058__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2e0eab48_u_k65710058() -> Arc<String> { __nm_konst(9866090534153172645u64, "k_strata_kernel_json_de_invalid_2e0eab48_u_k65710058", k_strata_kernel_json_de_invalid_2e0eab48_u_k65710058__nm_init) }

fn k_strata_kernel_json_de_invalid_2e0eab48_u_kcdf07e97__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2e0eab48_u_kcdf07e97() -> Arc<String> { __nm_konst(10115024484164348918u64, "k_strata_kernel_json_de_invalid_2e0eab48_u_kcdf07e97", k_strata_kernel_json_de_invalid_2e0eab48_u_kcdf07e97__nm_init) }

pub fn k_strata_kernel_json_de_invalid_2fd8eacc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8a632499 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_2fd8eacc_u_kb944a0ff();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_2fd8eacc_u_k2b7fcae1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_2fd8eacc_u_k2b7fcae1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_2fd8eacc_u_k2b7fcae1() -> Arc<String> { __nm_konst(11851329878482302930u64, "k_strata_kernel_json_de_invalid_2fd8eacc_u_k2b7fcae1", k_strata_kernel_json_de_invalid_2fd8eacc_u_k2b7fcae1__nm_init) }

fn k_strata_kernel_json_de_invalid_2fd8eacc_u_kb944a0ff__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_2fd8eacc_u_kb944a0ff() -> Arc<String> { __nm_konst(17365721472030729168u64, "k_strata_kernel_json_de_invalid_2fd8eacc_u_kb944a0ff", k_strata_kernel_json_de_invalid_2fd8eacc_u_kb944a0ff__nm_init) }

pub fn k_strata_kernel_json_de_invalid_326779ac_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3dd5866d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_326779ac_u_kb7dca284();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_326779ac_u_kb7a9436b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_326779ac_u_kb7a9436b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_326779ac_u_kb7a9436b() -> Arc<String> { __nm_konst(4001852198565036424u64, "k_strata_kernel_json_de_invalid_326779ac_u_kb7a9436b", k_strata_kernel_json_de_invalid_326779ac_u_kb7a9436b__nm_init) }

fn k_strata_kernel_json_de_invalid_326779ac_u_kb7dca284__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_326779ac_u_kb7dca284() -> Arc<String> { __nm_konst(8662493701434561633u64, "k_strata_kernel_json_de_invalid_326779ac_u_kb7dca284", k_strata_kernel_json_de_invalid_326779ac_u_kb7dca284__nm_init) }

fn k_strata_kernel_json_de_invalid_3608cc0f_u_k9ae3dffd__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3608cc0f_u_k9ae3dffd() -> Arc<String> { __nm_konst(13099767880096609921u64, "k_strata_kernel_json_de_invalid_3608cc0f_u_k9ae3dffd", k_strata_kernel_json_de_invalid_3608cc0f_u_k9ae3dffd__nm_init) }

fn k_strata_kernel_json_de_invalid_3608cc0f_u_kc01597d5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3608cc0f_u_kc01597d5() -> Arc<String> { __nm_konst(2010788358405688214u64, "k_strata_kernel_json_de_invalid_3608cc0f_u_kc01597d5", k_strata_kernel_json_de_invalid_3608cc0f_u_kc01597d5__nm_init) }

pub fn k_strata_kernel_json_de_invalid_361be9fc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ea2749df {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_361be9fc_u_k424eabc8();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_361be9fc_u_kd8b5a792();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_361be9fc_u_k424eabc8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_361be9fc_u_k424eabc8() -> Arc<String> { __nm_konst(4184096312910350750u64, "k_strata_kernel_json_de_invalid_361be9fc_u_k424eabc8", k_strata_kernel_json_de_invalid_361be9fc_u_k424eabc8__nm_init) }

fn k_strata_kernel_json_de_invalid_361be9fc_u_kd8b5a792__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_361be9fc_u_kd8b5a792() -> Arc<String> { __nm_konst(13235233691849526411u64, "k_strata_kernel_json_de_invalid_361be9fc_u_kd8b5a792", k_strata_kernel_json_de_invalid_361be9fc_u_kd8b5a792__nm_init) }

pub fn k_strata_kernel_json_de_invalid_38b6f33a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ca9d6d17 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_38b6f33a_u_k1eec3815();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_38b6f33a_u_k1b342600();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_38b6f33a_u_k1b342600__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_38b6f33a_u_k1b342600() -> Arc<String> { __nm_konst(2929433499612704645u64, "k_strata_kernel_json_de_invalid_38b6f33a_u_k1b342600", k_strata_kernel_json_de_invalid_38b6f33a_u_k1b342600__nm_init) }

fn k_strata_kernel_json_de_invalid_38b6f33a_u_k1eec3815__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_38b6f33a_u_k1eec3815() -> Arc<String> { __nm_konst(14327729049189726753u64, "k_strata_kernel_json_de_invalid_38b6f33a_u_k1eec3815", k_strata_kernel_json_de_invalid_38b6f33a_u_k1eec3815__nm_init) }

pub fn k_strata_kernel_json_de_invalid_3a034c81_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cedd4f5b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3a034c81_u_kbd5b5096();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3a034c81_u_k5610c805();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_3a034c81_u_k5610c805__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3a034c81_u_k5610c805() -> Arc<String> { __nm_konst(10945015809235635204u64, "k_strata_kernel_json_de_invalid_3a034c81_u_k5610c805", k_strata_kernel_json_de_invalid_3a034c81_u_k5610c805__nm_init) }

fn k_strata_kernel_json_de_invalid_3a034c81_u_kbd5b5096__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3a034c81_u_kbd5b5096() -> Arc<String> { __nm_konst(16162586983380323685u64, "k_strata_kernel_json_de_invalid_3a034c81_u_kbd5b5096", k_strata_kernel_json_de_invalid_3a034c81_u_kbd5b5096__nm_init) }

pub fn k_strata_kernel_json_de_invalid_3af35d95_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6e5dd969 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3af35d95_u_k6ffcf4f2();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3af35d95_u_k5f7c7a12();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6e5dd969 { v: Arc::new(__nm_Tstrata_types_Result_6e5dd969::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_3af35d95_u_k5f7c7a12__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3af35d95_u_k5f7c7a12() -> Arc<String> { __nm_konst(8173814203207075477u64, "k_strata_kernel_json_de_invalid_3af35d95_u_k5f7c7a12", k_strata_kernel_json_de_invalid_3af35d95_u_k5f7c7a12__nm_init) }

fn k_strata_kernel_json_de_invalid_3af35d95_u_k6ffcf4f2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3af35d95_u_k6ffcf4f2() -> Arc<String> { __nm_konst(18123957105631657102u64, "k_strata_kernel_json_de_invalid_3af35d95_u_k6ffcf4f2", k_strata_kernel_json_de_invalid_3af35d95_u_k6ffcf4f2__nm_init) }

pub fn k_strata_kernel_json_de_invalid_3c644822_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_acf0c4f9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3c644822_u_ke016fa6b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3c644822_u_ka3480e3f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_3c644822_u_ka3480e3f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3c644822_u_ka3480e3f() -> Arc<String> { __nm_konst(725969553521022018u64, "k_strata_kernel_json_de_invalid_3c644822_u_ka3480e3f", k_strata_kernel_json_de_invalid_3c644822_u_ka3480e3f__nm_init) }

fn k_strata_kernel_json_de_invalid_3c644822_u_ke016fa6b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3c644822_u_ke016fa6b() -> Arc<String> { __nm_konst(2227384583188817338u64, "k_strata_kernel_json_de_invalid_3c644822_u_ke016fa6b", k_strata_kernel_json_de_invalid_3c644822_u_ke016fa6b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_3d34779c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bce979f9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3d34779c_u_k21cb1810();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3d34779c_u_k8874df2b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_3d34779c_u_k21cb1810__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3d34779c_u_k21cb1810() -> Arc<String> { __nm_konst(13722033732608076741u64, "k_strata_kernel_json_de_invalid_3d34779c_u_k21cb1810", k_strata_kernel_json_de_invalid_3d34779c_u_k21cb1810__nm_init) }

fn k_strata_kernel_json_de_invalid_3d34779c_u_k8874df2b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3d34779c_u_k8874df2b() -> Arc<String> { __nm_konst(934178507246616008u64, "k_strata_kernel_json_de_invalid_3d34779c_u_k8874df2b", k_strata_kernel_json_de_invalid_3d34779c_u_k8874df2b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_3e1a0fce_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8a61d177 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3e1a0fce_u_k537d7d88();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3e1a0fce_u_k716f2539();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_3e1a0fce_u_k537d7d88__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_3e1a0fce_u_k537d7d88() -> Arc<String> { __nm_konst(4688067837129423741u64, "k_strata_kernel_json_de_invalid_3e1a0fce_u_k537d7d88", k_strata_kernel_json_de_invalid_3e1a0fce_u_k537d7d88__nm_init) }

fn k_strata_kernel_json_de_invalid_3e1a0fce_u_k716f2539__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_3e1a0fce_u_k716f2539() -> Arc<String> { __nm_konst(13902980392027475933u64, "k_strata_kernel_json_de_invalid_3e1a0fce_u_k716f2539", k_strata_kernel_json_de_invalid_3e1a0fce_u_k716f2539__nm_init) }

pub fn k_strata_kernel_json_de_invalid_45014c48_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2e8e7d00 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_45014c48_u_k57c834f8();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_45014c48_u_ke30b3a7c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_45014c48_u_k57c834f8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_45014c48_u_k57c834f8() -> Arc<String> { __nm_konst(16488990731645945929u64, "k_strata_kernel_json_de_invalid_45014c48_u_k57c834f8", k_strata_kernel_json_de_invalid_45014c48_u_k57c834f8__nm_init) }

fn k_strata_kernel_json_de_invalid_45014c48_u_ke30b3a7c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_45014c48_u_ke30b3a7c() -> Arc<String> { __nm_konst(984854833173332664u64, "k_strata_kernel_json_de_invalid_45014c48_u_ke30b3a7c", k_strata_kernel_json_de_invalid_45014c48_u_ke30b3a7c__nm_init) }

pub fn k_strata_kernel_json_de_invalid_46eea139_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2ce843ed {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_46eea139_u_k9cf4aecd();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_46eea139_u_k57131be4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_2ce843ed { v: Arc::new(__nm_Tstrata_types_Result_2ce843ed::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_46eea139_u_k57131be4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_46eea139_u_k57131be4() -> Arc<String> { __nm_konst(8333394846756802440u64, "k_strata_kernel_json_de_invalid_46eea139_u_k57131be4", k_strata_kernel_json_de_invalid_46eea139_u_k57131be4__nm_init) }

fn k_strata_kernel_json_de_invalid_46eea139_u_k9cf4aecd__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_46eea139_u_k9cf4aecd() -> Arc<String> { __nm_konst(6897092072026100999u64, "k_strata_kernel_json_de_invalid_46eea139_u_k9cf4aecd", k_strata_kernel_json_de_invalid_46eea139_u_k9cf4aecd__nm_init) }

pub fn k_strata_kernel_json_de_invalid_48b95e89_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e1ee7947 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_48b95e89_u_kfc74a9a6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_48b95e89_u_k40d48326();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_48b95e89_u_k40d48326__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_48b95e89_u_k40d48326() -> Arc<String> { __nm_konst(10414184888681994717u64, "k_strata_kernel_json_de_invalid_48b95e89_u_k40d48326", k_strata_kernel_json_de_invalid_48b95e89_u_k40d48326__nm_init) }

fn k_strata_kernel_json_de_invalid_48b95e89_u_kfc74a9a6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_48b95e89_u_kfc74a9a6() -> Arc<String> { __nm_konst(5493596520587072142u64, "k_strata_kernel_json_de_invalid_48b95e89_u_kfc74a9a6", k_strata_kernel_json_de_invalid_48b95e89_u_kfc74a9a6__nm_init) }

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51() -> Arc<String> { __nm_konst(586017320271341143u64, "k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51", k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51__nm_init) }

fn k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4() -> Arc<String> { __nm_konst(10658569543605892598u64, "k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4", k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4__nm_init) }

pub fn k_strata_kernel_json_de_invalid_4bc368cf_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1042a4df {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_4bc368cf_u_kd314161e();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_4bc368cf_u_k7d76e588();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_4bc368cf_u_k7d76e588__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_4bc368cf_u_k7d76e588() -> Arc<String> { __nm_konst(6523934664196705627u64, "k_strata_kernel_json_de_invalid_4bc368cf_u_k7d76e588", k_strata_kernel_json_de_invalid_4bc368cf_u_k7d76e588__nm_init) }

fn k_strata_kernel_json_de_invalid_4bc368cf_u_kd314161e__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_4bc368cf_u_kd314161e() -> Arc<String> { __nm_konst(1436981532213319452u64, "k_strata_kernel_json_de_invalid_4bc368cf_u_kd314161e", k_strata_kernel_json_de_invalid_4bc368cf_u_kd314161e__nm_init) }

pub fn k_strata_kernel_json_de_invalid_52d07b2b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5e924abe {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_52d07b2b_u_kcaff74f6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_52d07b2b_u_k9efe499b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_52d07b2b_u_k9efe499b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_52d07b2b_u_k9efe499b() -> Arc<String> { __nm_konst(3048250928137338480u64, "k_strata_kernel_json_de_invalid_52d07b2b_u_k9efe499b", k_strata_kernel_json_de_invalid_52d07b2b_u_k9efe499b__nm_init) }

fn k_strata_kernel_json_de_invalid_52d07b2b_u_kcaff74f6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_52d07b2b_u_kcaff74f6() -> Arc<String> { __nm_konst(6415116824388382259u64, "k_strata_kernel_json_de_invalid_52d07b2b_u_kcaff74f6", k_strata_kernel_json_de_invalid_52d07b2b_u_kcaff74f6__nm_init) }

pub fn k_strata_kernel_json_de_invalid_531311ef_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e3ca5eeb {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_531311ef_u_k506a0956();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_531311ef_u_k038f4ad1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_531311ef_u_k038f4ad1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_531311ef_u_k038f4ad1() -> Arc<String> { __nm_konst(6120105587117885590u64, "k_strata_kernel_json_de_invalid_531311ef_u_k038f4ad1", k_strata_kernel_json_de_invalid_531311ef_u_k038f4ad1__nm_init) }

fn k_strata_kernel_json_de_invalid_531311ef_u_k506a0956__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_531311ef_u_k506a0956() -> Arc<String> { __nm_konst(155238496914346892u64, "k_strata_kernel_json_de_invalid_531311ef_u_k506a0956", k_strata_kernel_json_de_invalid_531311ef_u_k506a0956__nm_init) }

pub fn k_strata_kernel_json_de_invalid_55d512cc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ac914ddd {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_55d512cc_u_k983b583b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_55d512cc_u_kc55ff814();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_55d512cc_u_k983b583b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_55d512cc_u_k983b583b() -> Arc<String> { __nm_konst(14642601972274903026u64, "k_strata_kernel_json_de_invalid_55d512cc_u_k983b583b", k_strata_kernel_json_de_invalid_55d512cc_u_k983b583b__nm_init) }

fn k_strata_kernel_json_de_invalid_55d512cc_u_kc55ff814__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_55d512cc_u_kc55ff814() -> Arc<String> { __nm_konst(5749034961961891701u64, "k_strata_kernel_json_de_invalid_55d512cc_u_kc55ff814", k_strata_kernel_json_de_invalid_55d512cc_u_kc55ff814__nm_init) }

pub fn k_strata_kernel_json_de_invalid_57648d7e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_65e83879 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_57648d7e_u_kef6fa886();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_57648d7e_u_k0f710022();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_57648d7e_u_k0f710022__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_57648d7e_u_k0f710022() -> Arc<String> { __nm_konst(8616955295884147103u64, "k_strata_kernel_json_de_invalid_57648d7e_u_k0f710022", k_strata_kernel_json_de_invalid_57648d7e_u_k0f710022__nm_init) }

fn k_strata_kernel_json_de_invalid_57648d7e_u_kef6fa886__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_57648d7e_u_kef6fa886() -> Arc<String> { __nm_konst(13367325498129426207u64, "k_strata_kernel_json_de_invalid_57648d7e_u_kef6fa886", k_strata_kernel_json_de_invalid_57648d7e_u_kef6fa886__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5cc463eb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5712cd0c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5cc463eb_u_k6db16c91();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5cc463eb_u_kc9b611b0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5cc463eb_u_k6db16c91__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5cc463eb_u_k6db16c91() -> Arc<String> { __nm_konst(6229755337503703565u64, "k_strata_kernel_json_de_invalid_5cc463eb_u_k6db16c91", k_strata_kernel_json_de_invalid_5cc463eb_u_k6db16c91__nm_init) }

fn k_strata_kernel_json_de_invalid_5cc463eb_u_kc9b611b0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5cc463eb_u_kc9b611b0() -> Arc<String> { __nm_konst(13253103331416606771u64, "k_strata_kernel_json_de_invalid_5cc463eb_u_kc9b611b0", k_strata_kernel_json_de_invalid_5cc463eb_u_kc9b611b0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5d425fc1_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db53df62 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5d425fc1_u_k1fa41f77();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5d425fc1_u_kf61310ad();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5d425fc1_u_k1fa41f77__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5d425fc1_u_k1fa41f77() -> Arc<String> { __nm_konst(5421568688407009430u64, "k_strata_kernel_json_de_invalid_5d425fc1_u_k1fa41f77", k_strata_kernel_json_de_invalid_5d425fc1_u_k1fa41f77__nm_init) }

fn k_strata_kernel_json_de_invalid_5d425fc1_u_kf61310ad__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5d425fc1_u_kf61310ad() -> Arc<String> { __nm_konst(15308087103400465123u64, "k_strata_kernel_json_de_invalid_5d425fc1_u_kf61310ad", k_strata_kernel_json_de_invalid_5d425fc1_u_kf61310ad__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5d89d108_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_01f7bb77 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5d89d108_u_kd7bc8d1f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5d89d108_u_k6edb2e5d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_01f7bb77 { v: Arc::new(__nm_Tstrata_types_Result_01f7bb77::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5d89d108_u_k6edb2e5d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5d89d108_u_k6edb2e5d() -> Arc<String> { __nm_konst(6165637953132046511u64, "k_strata_kernel_json_de_invalid_5d89d108_u_k6edb2e5d", k_strata_kernel_json_de_invalid_5d89d108_u_k6edb2e5d__nm_init) }

fn k_strata_kernel_json_de_invalid_5d89d108_u_kd7bc8d1f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5d89d108_u_kd7bc8d1f() -> Arc<String> { __nm_konst(13105524843522405896u64, "k_strata_kernel_json_de_invalid_5d89d108_u_kd7bc8d1f", k_strata_kernel_json_de_invalid_5d89d108_u_kd7bc8d1f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5dddc788_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6b161a16 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5dddc788_u_k16a0f151();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5dddc788_u_kcb58df5d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5dddc788_u_k16a0f151__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5dddc788_u_k16a0f151() -> Arc<String> { __nm_konst(5495935919250990431u64, "k_strata_kernel_json_de_invalid_5dddc788_u_k16a0f151", k_strata_kernel_json_de_invalid_5dddc788_u_k16a0f151__nm_init) }

fn k_strata_kernel_json_de_invalid_5dddc788_u_kcb58df5d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5dddc788_u_kcb58df5d() -> Arc<String> { __nm_konst(15573754566749396492u64, "k_strata_kernel_json_de_invalid_5dddc788_u_kcb58df5d", k_strata_kernel_json_de_invalid_5dddc788_u_kcb58df5d__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5ebe3ecb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_45087c4d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5ebe3ecb_u_kcc71e65f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5ebe3ecb_u_k3ee0d413();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5ebe3ecb_u_k3ee0d413__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5ebe3ecb_u_k3ee0d413() -> Arc<String> { __nm_konst(7612373156043089312u64, "k_strata_kernel_json_de_invalid_5ebe3ecb_u_k3ee0d413", k_strata_kernel_json_de_invalid_5ebe3ecb_u_k3ee0d413__nm_init) }

fn k_strata_kernel_json_de_invalid_5ebe3ecb_u_kcc71e65f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5ebe3ecb_u_kcc71e65f() -> Arc<String> { __nm_konst(14697363370278173530u64, "k_strata_kernel_json_de_invalid_5ebe3ecb_u_kcc71e65f", k_strata_kernel_json_de_invalid_5ebe3ecb_u_kcc71e65f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_5fc758ab_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_5fc758ab_u_k8a70a44f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_5fc758ab_u_k0967c40d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_5fc758ab_u_k0967c40d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_5fc758ab_u_k0967c40d() -> Arc<String> { __nm_konst(12334297906509949204u64, "k_strata_kernel_json_de_invalid_5fc758ab_u_k0967c40d", k_strata_kernel_json_de_invalid_5fc758ab_u_k0967c40d__nm_init) }

fn k_strata_kernel_json_de_invalid_5fc758ab_u_k8a70a44f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_5fc758ab_u_k8a70a44f() -> Arc<String> { __nm_konst(6688671974472883172u64, "k_strata_kernel_json_de_invalid_5fc758ab_u_k8a70a44f", k_strata_kernel_json_de_invalid_5fc758ab_u_k8a70a44f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_65a08e4f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_7350585b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_65a08e4f_u_k2c6bf96b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_65a08e4f_u_k4633c18a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_65a08e4f_u_k2c6bf96b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_65a08e4f_u_k2c6bf96b() -> Arc<String> { __nm_konst(6625522035389782085u64, "k_strata_kernel_json_de_invalid_65a08e4f_u_k2c6bf96b", k_strata_kernel_json_de_invalid_65a08e4f_u_k2c6bf96b__nm_init) }

fn k_strata_kernel_json_de_invalid_65a08e4f_u_k4633c18a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_65a08e4f_u_k4633c18a() -> Arc<String> { __nm_konst(4493300020333759898u64, "k_strata_kernel_json_de_invalid_65a08e4f_u_k4633c18a", k_strata_kernel_json_de_invalid_65a08e4f_u_k4633c18a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_660224cb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_26e20af4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_660224cb_u_k7ca9d050();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_660224cb_u_kfd2be044();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_660224cb_u_k7ca9d050__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_660224cb_u_k7ca9d050() -> Arc<String> { __nm_konst(6294438434148213096u64, "k_strata_kernel_json_de_invalid_660224cb_u_k7ca9d050", k_strata_kernel_json_de_invalid_660224cb_u_k7ca9d050__nm_init) }

fn k_strata_kernel_json_de_invalid_660224cb_u_kfd2be044__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_660224cb_u_kfd2be044() -> Arc<String> { __nm_konst(854740567713170671u64, "k_strata_kernel_json_de_invalid_660224cb_u_kfd2be044", k_strata_kernel_json_de_invalid_660224cb_u_kfd2be044__nm_init) }

pub fn k_strata_kernel_json_de_invalid_6810aeeb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0c3b7cdf {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_6810aeeb_u_k69a1bce7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_6810aeeb_u_ka5cedab0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_6810aeeb_u_k69a1bce7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_6810aeeb_u_k69a1bce7() -> Arc<String> { __nm_konst(16403143684098907805u64, "k_strata_kernel_json_de_invalid_6810aeeb_u_k69a1bce7", k_strata_kernel_json_de_invalid_6810aeeb_u_k69a1bce7__nm_init) }

fn k_strata_kernel_json_de_invalid_6810aeeb_u_ka5cedab0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_6810aeeb_u_ka5cedab0() -> Arc<String> { __nm_konst(7886910806373121976u64, "k_strata_kernel_json_de_invalid_6810aeeb_u_ka5cedab0", k_strata_kernel_json_de_invalid_6810aeeb_u_ka5cedab0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_6d0a2537_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_15a1e09a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_6d0a2537_u_k10ba73a0();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_6d0a2537_u_k25d27a15();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_6d0a2537_u_k10ba73a0__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_6d0a2537_u_k10ba73a0() -> Arc<String> { __nm_konst(16823557842892678716u64, "k_strata_kernel_json_de_invalid_6d0a2537_u_k10ba73a0", k_strata_kernel_json_de_invalid_6d0a2537_u_k10ba73a0__nm_init) }

fn k_strata_kernel_json_de_invalid_6d0a2537_u_k25d27a15__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_6d0a2537_u_k25d27a15() -> Arc<String> { __nm_konst(3472575154046036338u64, "k_strata_kernel_json_de_invalid_6d0a2537_u_k25d27a15", k_strata_kernel_json_de_invalid_6d0a2537_u_k25d27a15__nm_init) }

pub fn k_strata_kernel_json_de_invalid_6e9c3d70_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_142da949 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_6e9c3d70_u_k7a0eff4f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_6e9c3d70_u_k61d8f5e6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_6e9c3d70_u_k61d8f5e6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_6e9c3d70_u_k61d8f5e6() -> Arc<String> { __nm_konst(1052241086389299901u64, "k_strata_kernel_json_de_invalid_6e9c3d70_u_k61d8f5e6", k_strata_kernel_json_de_invalid_6e9c3d70_u_k61d8f5e6__nm_init) }

fn k_strata_kernel_json_de_invalid_6e9c3d70_u_k7a0eff4f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_6e9c3d70_u_k7a0eff4f() -> Arc<String> { __nm_konst(16369695806922732094u64, "k_strata_kernel_json_de_invalid_6e9c3d70_u_k7a0eff4f", k_strata_kernel_json_de_invalid_6e9c3d70_u_k7a0eff4f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_6f705d4c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_02d8adfa {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_6f705d4c_u_k3ef53801();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_6f705d4c_u_k24ff80fb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_6f705d4c_u_k24ff80fb__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_6f705d4c_u_k24ff80fb() -> Arc<String> { __nm_konst(4300772976333805278u64, "k_strata_kernel_json_de_invalid_6f705d4c_u_k24ff80fb", k_strata_kernel_json_de_invalid_6f705d4c_u_k24ff80fb__nm_init) }

fn k_strata_kernel_json_de_invalid_6f705d4c_u_k3ef53801__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_6f705d4c_u_k3ef53801() -> Arc<String> { __nm_konst(9401822565412549446u64, "k_strata_kernel_json_de_invalid_6f705d4c_u_k3ef53801", k_strata_kernel_json_de_invalid_6f705d4c_u_k3ef53801__nm_init) }

pub fn k_strata_kernel_json_de_invalid_6f7debe0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f16f18d7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_6f7debe0_u_k3ed9a37d();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_6f7debe0_u_k0614bc49();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_6f7debe0_u_k0614bc49__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_6f7debe0_u_k0614bc49() -> Arc<String> { __nm_konst(11572207429224365635u64, "k_strata_kernel_json_de_invalid_6f7debe0_u_k0614bc49", k_strata_kernel_json_de_invalid_6f7debe0_u_k0614bc49__nm_init) }

fn k_strata_kernel_json_de_invalid_6f7debe0_u_k3ed9a37d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_6f7debe0_u_k3ed9a37d() -> Arc<String> { __nm_konst(12113777661339987401u64, "k_strata_kernel_json_de_invalid_6f7debe0_u_k3ed9a37d", k_strata_kernel_json_de_invalid_6f7debe0_u_k3ed9a37d__nm_init) }

pub fn k_strata_kernel_json_de_invalid_7190ce5e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_624b555c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_7190ce5e_u_kd58acc3c();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_7190ce5e_u_ke4275f4f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_7190ce5e_u_kd58acc3c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_7190ce5e_u_kd58acc3c() -> Arc<String> { __nm_konst(5011229800410702393u64, "k_strata_kernel_json_de_invalid_7190ce5e_u_kd58acc3c", k_strata_kernel_json_de_invalid_7190ce5e_u_kd58acc3c__nm_init) }

fn k_strata_kernel_json_de_invalid_7190ce5e_u_ke4275f4f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_7190ce5e_u_ke4275f4f() -> Arc<String> { __nm_konst(5489740298879340567u64, "k_strata_kernel_json_de_invalid_7190ce5e_u_ke4275f4f", k_strata_kernel_json_de_invalid_7190ce5e_u_ke4275f4f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_73b3f96f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9acb7e69 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_73b3f96f_u_k6320a0ca();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_73b3f96f_u_k16a3c75a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_73b3f96f_u_k16a3c75a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_73b3f96f_u_k16a3c75a() -> Arc<String> { __nm_konst(11363305279977758946u64, "k_strata_kernel_json_de_invalid_73b3f96f_u_k16a3c75a", k_strata_kernel_json_de_invalid_73b3f96f_u_k16a3c75a__nm_init) }

fn k_strata_kernel_json_de_invalid_73b3f96f_u_k6320a0ca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_73b3f96f_u_k6320a0ca() -> Arc<String> { __nm_konst(4129737528796946226u64, "k_strata_kernel_json_de_invalid_73b3f96f_u_k6320a0ca", k_strata_kernel_json_de_invalid_73b3f96f_u_k6320a0ca__nm_init) }

pub fn k_strata_kernel_json_de_invalid_777f1552_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cb6346e9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_777f1552_u_kb35be0ad();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_777f1552_u_ke8feadd7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_777f1552_u_kb35be0ad__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_777f1552_u_kb35be0ad() -> Arc<String> { __nm_konst(2167604252972675391u64, "k_strata_kernel_json_de_invalid_777f1552_u_kb35be0ad", k_strata_kernel_json_de_invalid_777f1552_u_kb35be0ad__nm_init) }

fn k_strata_kernel_json_de_invalid_777f1552_u_ke8feadd7__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_777f1552_u_ke8feadd7() -> Arc<String> { __nm_konst(13005602700703106614u64, "k_strata_kernel_json_de_invalid_777f1552_u_ke8feadd7", k_strata_kernel_json_de_invalid_777f1552_u_ke8feadd7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_78002c78_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6dd79cf4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_78002c78_u_k9aa909de();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_78002c78_u_k83376f66();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6dd79cf4 { v: Arc::new(__nm_Tstrata_types_Result_6dd79cf4::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_78002c78_u_k83376f66__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_78002c78_u_k83376f66() -> Arc<String> { __nm_konst(6732837803140486137u64, "k_strata_kernel_json_de_invalid_78002c78_u_k83376f66", k_strata_kernel_json_de_invalid_78002c78_u_k83376f66__nm_init) }

fn k_strata_kernel_json_de_invalid_78002c78_u_k9aa909de__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_78002c78_u_k9aa909de() -> Arc<String> { __nm_konst(2858387139158969981u64, "k_strata_kernel_json_de_invalid_78002c78_u_k9aa909de", k_strata_kernel_json_de_invalid_78002c78_u_k9aa909de__nm_init) }

pub fn k_strata_kernel_json_de_invalid_78df5ee5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6b6037c7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_78df5ee5_u_k2a2bb494();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_78df5ee5_u_k46d55eb1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_78df5ee5_u_k2a2bb494__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_78df5ee5_u_k2a2bb494() -> Arc<String> { __nm_konst(492474259727109432u64, "k_strata_kernel_json_de_invalid_78df5ee5_u_k2a2bb494", k_strata_kernel_json_de_invalid_78df5ee5_u_k2a2bb494__nm_init) }

fn k_strata_kernel_json_de_invalid_78df5ee5_u_k46d55eb1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_78df5ee5_u_k46d55eb1() -> Arc<String> { __nm_konst(16306108559919507721u64, "k_strata_kernel_json_de_invalid_78df5ee5_u_k46d55eb1", k_strata_kernel_json_de_invalid_78df5ee5_u_k46d55eb1__nm_init) }

pub fn k_strata_kernel_json_de_invalid_7c37e24e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b40d4cc9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_7c37e24e_u_k09f6bc8c();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_7c37e24e_u_k0006b909();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_7c37e24e_u_k0006b909__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_7c37e24e_u_k0006b909() -> Arc<String> { __nm_konst(10706079571741086976u64, "k_strata_kernel_json_de_invalid_7c37e24e_u_k0006b909", k_strata_kernel_json_de_invalid_7c37e24e_u_k0006b909__nm_init) }

fn k_strata_kernel_json_de_invalid_7c37e24e_u_k09f6bc8c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_7c37e24e_u_k09f6bc8c() -> Arc<String> { __nm_konst(7733607349002648515u64, "k_strata_kernel_json_de_invalid_7c37e24e_u_k09f6bc8c", k_strata_kernel_json_de_invalid_7c37e24e_u_k09f6bc8c__nm_init) }

pub fn k_strata_kernel_json_de_invalid_7e4c6157_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_167bf30b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_7e4c6157_u_kc2106dc5();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_7e4c6157_u_kdeb63bb3();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_7e4c6157_u_kc2106dc5__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_7e4c6157_u_kc2106dc5() -> Arc<String> { __nm_konst(3143808550755220263u64, "k_strata_kernel_json_de_invalid_7e4c6157_u_kc2106dc5", k_strata_kernel_json_de_invalid_7e4c6157_u_kc2106dc5__nm_init) }

fn k_strata_kernel_json_de_invalid_7e4c6157_u_kdeb63bb3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_7e4c6157_u_kdeb63bb3() -> Arc<String> { __nm_konst(4451934891382444871u64, "k_strata_kernel_json_de_invalid_7e4c6157_u_kdeb63bb3", k_strata_kernel_json_de_invalid_7e4c6157_u_kdeb63bb3__nm_init) }

pub fn k_strata_kernel_json_de_invalid_7ff91eeb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db4b8020 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_7ff91eeb_u_kd2a5bd1d();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_7ff91eeb_u_k5b3be7af();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_db4b8020 { v: Arc::new(__nm_Tstrata_types_Result_db4b8020::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_7ff91eeb_u_k5b3be7af__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_7ff91eeb_u_k5b3be7af() -> Arc<String> { __nm_konst(4019335486143134695u64, "k_strata_kernel_json_de_invalid_7ff91eeb_u_k5b3be7af", k_strata_kernel_json_de_invalid_7ff91eeb_u_k5b3be7af__nm_init) }

fn k_strata_kernel_json_de_invalid_7ff91eeb_u_kd2a5bd1d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_7ff91eeb_u_kd2a5bd1d() -> Arc<String> { __nm_konst(17763410937259121056u64, "k_strata_kernel_json_de_invalid_7ff91eeb_u_kd2a5bd1d", k_strata_kernel_json_de_invalid_7ff91eeb_u_kd2a5bd1d__nm_init) }

pub fn k_strata_kernel_json_de_invalid_830d7b9b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0722baa9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_830d7b9b_u_k9d633ebb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_830d7b9b_u_k7d335dac();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_830d7b9b_u_k7d335dac__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_830d7b9b_u_k7d335dac() -> Arc<String> { __nm_konst(800363390952324507u64, "k_strata_kernel_json_de_invalid_830d7b9b_u_k7d335dac", k_strata_kernel_json_de_invalid_830d7b9b_u_k7d335dac__nm_init) }

fn k_strata_kernel_json_de_invalid_830d7b9b_u_k9d633ebb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_830d7b9b_u_k9d633ebb() -> Arc<String> { __nm_konst(18144326846189178440u64, "k_strata_kernel_json_de_invalid_830d7b9b_u_k9d633ebb", k_strata_kernel_json_de_invalid_830d7b9b_u_k9d633ebb__nm_init) }

pub fn k_strata_kernel_json_de_invalid_84724ead_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0() -> Arc<String> { __nm_konst(11756336009351882056u64, "k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0", k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0__nm_init) }

fn k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0() -> Arc<String> { __nm_konst(6794407084674574481u64, "k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0", k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8a9702e8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_825d0997 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8a9702e8_u_k14414338();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8a9702e8_u_kc2c3d47a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8a9702e8_u_k14414338__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8a9702e8_u_k14414338() -> Arc<String> { __nm_konst(9765880996635406816u64, "k_strata_kernel_json_de_invalid_8a9702e8_u_k14414338", k_strata_kernel_json_de_invalid_8a9702e8_u_k14414338__nm_init) }

fn k_strata_kernel_json_de_invalid_8a9702e8_u_kc2c3d47a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8a9702e8_u_kc2c3d47a() -> Arc<String> { __nm_konst(46097165627945519u64, "k_strata_kernel_json_de_invalid_8a9702e8_u_kc2c3d47a", k_strata_kernel_json_de_invalid_8a9702e8_u_kc2c3d47a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8aa7ddb8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_edda9cb5 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8aa7ddb8_u_kc8fc8d37();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8aa7ddb8_u_k676615da();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8aa7ddb8_u_k676615da__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8aa7ddb8_u_k676615da() -> Arc<String> { __nm_konst(526776081000523771u64, "k_strata_kernel_json_de_invalid_8aa7ddb8_u_k676615da", k_strata_kernel_json_de_invalid_8aa7ddb8_u_k676615da__nm_init) }

fn k_strata_kernel_json_de_invalid_8aa7ddb8_u_kc8fc8d37__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8aa7ddb8_u_kc8fc8d37() -> Arc<String> { __nm_konst(2103855966780538024u64, "k_strata_kernel_json_de_invalid_8aa7ddb8_u_kc8fc8d37", k_strata_kernel_json_de_invalid_8aa7ddb8_u_kc8fc8d37__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8f060556_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8f060556_u_k6756e24b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8f060556_u_kfc9ed3a6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8f060556_u_k6756e24b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8f060556_u_k6756e24b() -> Arc<String> { __nm_konst(11475778274262975536u64, "k_strata_kernel_json_de_invalid_8f060556_u_k6756e24b", k_strata_kernel_json_de_invalid_8f060556_u_k6756e24b__nm_init) }

fn k_strata_kernel_json_de_invalid_8f060556_u_kfc9ed3a6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8f060556_u_kfc9ed3a6() -> Arc<String> { __nm_konst(2235439387066316258u64, "k_strata_kernel_json_de_invalid_8f060556_u_kfc9ed3a6", k_strata_kernel_json_de_invalid_8f060556_u_kfc9ed3a6__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8f169f7f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8f169f7f_u_k3bd7b3a0();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8f169f7f_u_k2bcbef73();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8f169f7f_u_k2bcbef73__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8f169f7f_u_k2bcbef73() -> Arc<String> { __nm_konst(9230981308438367711u64, "k_strata_kernel_json_de_invalid_8f169f7f_u_k2bcbef73", k_strata_kernel_json_de_invalid_8f169f7f_u_k2bcbef73__nm_init) }

fn k_strata_kernel_json_de_invalid_8f169f7f_u_k3bd7b3a0__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8f169f7f_u_k3bd7b3a0() -> Arc<String> { __nm_konst(14631718195779228393u64, "k_strata_kernel_json_de_invalid_8f169f7f_u_k3bd7b3a0", k_strata_kernel_json_de_invalid_8f169f7f_u_k3bd7b3a0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8f5e4095_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_83f102d8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8f5e4095_u_kfd2b078f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8f5e4095_u_kc9eb7995();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8f5e4095_u_kc9eb7995__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8f5e4095_u_kc9eb7995() -> Arc<String> { __nm_konst(10343394375494123006u64, "k_strata_kernel_json_de_invalid_8f5e4095_u_kc9eb7995", k_strata_kernel_json_de_invalid_8f5e4095_u_kc9eb7995__nm_init) }

fn k_strata_kernel_json_de_invalid_8f5e4095_u_kfd2b078f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8f5e4095_u_kfd2b078f() -> Arc<String> { __nm_konst(14012011337496805511u64, "k_strata_kernel_json_de_invalid_8f5e4095_u_kfd2b078f", k_strata_kernel_json_de_invalid_8f5e4095_u_kfd2b078f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_8f9e9d6f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_73d4f9d3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_8f9e9d6f_u_ke1390856();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_8f9e9d6f_u_k2c23dec6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_73d4f9d3 { v: Arc::new(__nm_Tstrata_types_Result_73d4f9d3::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_8f9e9d6f_u_k2c23dec6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_8f9e9d6f_u_k2c23dec6() -> Arc<String> { __nm_konst(7251172083977358954u64, "k_strata_kernel_json_de_invalid_8f9e9d6f_u_k2c23dec6", k_strata_kernel_json_de_invalid_8f9e9d6f_u_k2c23dec6__nm_init) }

fn k_strata_kernel_json_de_invalid_8f9e9d6f_u_ke1390856__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_8f9e9d6f_u_ke1390856() -> Arc<String> { __nm_konst(17954400961944103247u64, "k_strata_kernel_json_de_invalid_8f9e9d6f_u_ke1390856", k_strata_kernel_json_de_invalid_8f9e9d6f_u_ke1390856__nm_init) }

pub fn k_strata_kernel_json_de_invalid_9187998c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6d293c10 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_9187998c_u_k06a7a923();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_9187998c_u_k78fc4923();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_9187998c_u_k06a7a923__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_9187998c_u_k06a7a923() -> Arc<String> { __nm_konst(10130410136915868925u64, "k_strata_kernel_json_de_invalid_9187998c_u_k06a7a923", k_strata_kernel_json_de_invalid_9187998c_u_k06a7a923__nm_init) }

fn k_strata_kernel_json_de_invalid_9187998c_u_k78fc4923__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_9187998c_u_k78fc4923() -> Arc<String> { __nm_konst(14109725413634726119u64, "k_strata_kernel_json_de_invalid_9187998c_u_k78fc4923", k_strata_kernel_json_de_invalid_9187998c_u_k78fc4923__nm_init) }

pub fn k_strata_kernel_json_de_invalid_94b2e576_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c59f2064 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_94b2e576_u_k6d69700c();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_94b2e576_u_k9df84fd4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_94b2e576_u_k6d69700c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_94b2e576_u_k6d69700c() -> Arc<String> { __nm_konst(11457888153195002518u64, "k_strata_kernel_json_de_invalid_94b2e576_u_k6d69700c", k_strata_kernel_json_de_invalid_94b2e576_u_k6d69700c__nm_init) }

fn k_strata_kernel_json_de_invalid_94b2e576_u_k9df84fd4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_94b2e576_u_k9df84fd4() -> Arc<String> { __nm_konst(4453753797860441395u64, "k_strata_kernel_json_de_invalid_94b2e576_u_k9df84fd4", k_strata_kernel_json_de_invalid_94b2e576_u_k9df84fd4__nm_init) }

pub fn k_strata_kernel_json_de_invalid_9516ac5f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_148ccb94 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_9516ac5f_u_kfe5f47fb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_9516ac5f_u_k050d5a6a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_9516ac5f_u_k050d5a6a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_9516ac5f_u_k050d5a6a() -> Arc<String> { __nm_konst(11166753715997437582u64, "k_strata_kernel_json_de_invalid_9516ac5f_u_k050d5a6a", k_strata_kernel_json_de_invalid_9516ac5f_u_k050d5a6a__nm_init) }

fn k_strata_kernel_json_de_invalid_9516ac5f_u_kfe5f47fb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_9516ac5f_u_kfe5f47fb() -> Arc<String> { __nm_konst(7334063740126067658u64, "k_strata_kernel_json_de_invalid_9516ac5f_u_kfe5f47fb", k_strata_kernel_json_de_invalid_9516ac5f_u_kfe5f47fb__nm_init) }

pub fn k_strata_kernel_json_de_invalid_96c1b647_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ff1d8be6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_96c1b647_u_k214a5fdb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_96c1b647_u_kc8e5b712();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_96c1b647_u_k214a5fdb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_96c1b647_u_k214a5fdb() -> Arc<String> { __nm_konst(1301311128034913578u64, "k_strata_kernel_json_de_invalid_96c1b647_u_k214a5fdb", k_strata_kernel_json_de_invalid_96c1b647_u_k214a5fdb__nm_init) }

fn k_strata_kernel_json_de_invalid_96c1b647_u_kc8e5b712__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_96c1b647_u_kc8e5b712() -> Arc<String> { __nm_konst(1755109450017349197u64, "k_strata_kernel_json_de_invalid_96c1b647_u_kc8e5b712", k_strata_kernel_json_de_invalid_96c1b647_u_kc8e5b712__nm_init) }

pub fn k_strata_kernel_json_de_invalid_9761614c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_81c9a660 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_9761614c_u_k52d02179();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_9761614c_u_k09626aa8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_9761614c_u_k09626aa8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_9761614c_u_k09626aa8() -> Arc<String> { __nm_konst(4554075827166319444u64, "k_strata_kernel_json_de_invalid_9761614c_u_k09626aa8", k_strata_kernel_json_de_invalid_9761614c_u_k09626aa8__nm_init) }

fn k_strata_kernel_json_de_invalid_9761614c_u_k52d02179__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_9761614c_u_k52d02179() -> Arc<String> { __nm_konst(327308987351628250u64, "k_strata_kernel_json_de_invalid_9761614c_u_k52d02179", k_strata_kernel_json_de_invalid_9761614c_u_k52d02179__nm_init) }

pub fn k_strata_kernel_json_de_invalid_97a104e7_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e7c89cd1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_97a104e7_u_k046f044f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_97a104e7_u_kffc934df();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_97a104e7_u_k046f044f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_97a104e7_u_k046f044f() -> Arc<String> { __nm_konst(4126831976572612213u64, "k_strata_kernel_json_de_invalid_97a104e7_u_k046f044f", k_strata_kernel_json_de_invalid_97a104e7_u_k046f044f__nm_init) }

fn k_strata_kernel_json_de_invalid_97a104e7_u_kffc934df__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_97a104e7_u_kffc934df() -> Arc<String> { __nm_konst(8887667013011497068u64, "k_strata_kernel_json_de_invalid_97a104e7_u_kffc934df", k_strata_kernel_json_de_invalid_97a104e7_u_kffc934df__nm_init) }

pub fn k_strata_kernel_json_de_invalid_9db3f111_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_01fe13ae {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_9db3f111_u_k9065ba25();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_9db3f111_u_k6127aff1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_01fe13ae { v: Arc::new(__nm_Tstrata_types_Result_01fe13ae::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_9db3f111_u_k6127aff1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_9db3f111_u_k6127aff1() -> Arc<String> { __nm_konst(1025948406485176355u64, "k_strata_kernel_json_de_invalid_9db3f111_u_k6127aff1", k_strata_kernel_json_de_invalid_9db3f111_u_k6127aff1__nm_init) }

fn k_strata_kernel_json_de_invalid_9db3f111_u_k9065ba25__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_9db3f111_u_k9065ba25() -> Arc<String> { __nm_konst(9622395455317652174u64, "k_strata_kernel_json_de_invalid_9db3f111_u_k9065ba25", k_strata_kernel_json_de_invalid_9db3f111_u_k9065ba25__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a1e55c1f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a1e55c1f_u_k7472dcca();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a1e55c1f_u_k40a96d6f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a1e55c1f_u_k40a96d6f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a1e55c1f_u_k40a96d6f() -> Arc<String> { __nm_konst(14660592064252859435u64, "k_strata_kernel_json_de_invalid_a1e55c1f_u_k40a96d6f", k_strata_kernel_json_de_invalid_a1e55c1f_u_k40a96d6f__nm_init) }

fn k_strata_kernel_json_de_invalid_a1e55c1f_u_k7472dcca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a1e55c1f_u_k7472dcca() -> Arc<String> { __nm_konst(676310892303000816u64, "k_strata_kernel_json_de_invalid_a1e55c1f_u_k7472dcca", k_strata_kernel_json_de_invalid_a1e55c1f_u_k7472dcca__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a24c2a7d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aabfe193 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a24c2a7d_u_kdd434a44();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a24c2a7d_u_kfc558f4d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a24c2a7d_u_kdd434a44__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a24c2a7d_u_kdd434a44() -> Arc<String> { __nm_konst(11423885572446492986u64, "k_strata_kernel_json_de_invalid_a24c2a7d_u_kdd434a44", k_strata_kernel_json_de_invalid_a24c2a7d_u_kdd434a44__nm_init) }

fn k_strata_kernel_json_de_invalid_a24c2a7d_u_kfc558f4d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a24c2a7d_u_kfc558f4d() -> Arc<String> { __nm_konst(10062901639308528920u64, "k_strata_kernel_json_de_invalid_a24c2a7d_u_kfc558f4d", k_strata_kernel_json_de_invalid_a24c2a7d_u_kfc558f4d__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a322dd46_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aa077a26 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a322dd46_u_k01f1acb6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a322dd46_u_ke9850630();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a322dd46_u_k01f1acb6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a322dd46_u_k01f1acb6() -> Arc<String> { __nm_konst(5419751973476155172u64, "k_strata_kernel_json_de_invalid_a322dd46_u_k01f1acb6", k_strata_kernel_json_de_invalid_a322dd46_u_k01f1acb6__nm_init) }

fn k_strata_kernel_json_de_invalid_a322dd46_u_ke9850630__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a322dd46_u_ke9850630() -> Arc<String> { __nm_konst(16759847394852049943u64, "k_strata_kernel_json_de_invalid_a322dd46_u_ke9850630", k_strata_kernel_json_de_invalid_a322dd46_u_ke9850630__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a494eb36_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aa535bda {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a494eb36_u_k63cc2989();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a494eb36_u_k5ea68699();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a494eb36_u_k5ea68699__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a494eb36_u_k5ea68699() -> Arc<String> { __nm_konst(752650455084011171u64, "k_strata_kernel_json_de_invalid_a494eb36_u_k5ea68699", k_strata_kernel_json_de_invalid_a494eb36_u_k5ea68699__nm_init) }

fn k_strata_kernel_json_de_invalid_a494eb36_u_k63cc2989__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a494eb36_u_k63cc2989() -> Arc<String> { __nm_konst(11221618437557731321u64, "k_strata_kernel_json_de_invalid_a494eb36_u_k63cc2989", k_strata_kernel_json_de_invalid_a494eb36_u_k63cc2989__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a7e36df2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_73085862 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a7e36df2_u_ka47a5a9e();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a7e36df2_u_kf89da73a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a7e36df2_u_ka47a5a9e__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a7e36df2_u_ka47a5a9e() -> Arc<String> { __nm_konst(7554997561512686853u64, "k_strata_kernel_json_de_invalid_a7e36df2_u_ka47a5a9e", k_strata_kernel_json_de_invalid_a7e36df2_u_ka47a5a9e__nm_init) }

fn k_strata_kernel_json_de_invalid_a7e36df2_u_kf89da73a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a7e36df2_u_kf89da73a() -> Arc<String> { __nm_konst(11916004790724292319u64, "k_strata_kernel_json_de_invalid_a7e36df2_u_kf89da73a", k_strata_kernel_json_de_invalid_a7e36df2_u_kf89da73a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_a8ce745f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_a8ce745f_u_k5ac74a89();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_a8ce745f_u_k7ce46a41();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_a8ce745f_u_k5ac74a89__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_a8ce745f_u_k5ac74a89() -> Arc<String> { __nm_konst(9271303370279217741u64, "k_strata_kernel_json_de_invalid_a8ce745f_u_k5ac74a89", k_strata_kernel_json_de_invalid_a8ce745f_u_k5ac74a89__nm_init) }

fn k_strata_kernel_json_de_invalid_a8ce745f_u_k7ce46a41__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_a8ce745f_u_k7ce46a41() -> Arc<String> { __nm_konst(5965103419385438454u64, "k_strata_kernel_json_de_invalid_a8ce745f_u_k7ce46a41", k_strata_kernel_json_de_invalid_a8ce745f_u_k7ce46a41__nm_init) }

pub fn k_strata_kernel_json_de_invalid_aba98743_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f510002f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_aba98743_u_kdf7062b5();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_aba98743_u_kc84b0d9c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_aba98743_u_kc84b0d9c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_aba98743_u_kc84b0d9c() -> Arc<String> { __nm_konst(7779676102708203813u64, "k_strata_kernel_json_de_invalid_aba98743_u_kc84b0d9c", k_strata_kernel_json_de_invalid_aba98743_u_kc84b0d9c__nm_init) }

fn k_strata_kernel_json_de_invalid_aba98743_u_kdf7062b5__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_aba98743_u_kdf7062b5() -> Arc<String> { __nm_konst(14750450181898779075u64, "k_strata_kernel_json_de_invalid_aba98743_u_kdf7062b5", k_strata_kernel_json_de_invalid_aba98743_u_kdf7062b5__nm_init) }

pub fn k_strata_kernel_json_de_invalid_b00f7917_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1bb7cfa0 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_b00f7917_u_k38de2d76();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_b00f7917_u_k5f0830dd();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1bb7cfa0 { v: Arc::new(__nm_Tstrata_types_Result_1bb7cfa0::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_b00f7917_u_k38de2d76__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_b00f7917_u_k38de2d76() -> Arc<String> { __nm_konst(3742323984319941504u64, "k_strata_kernel_json_de_invalid_b00f7917_u_k38de2d76", k_strata_kernel_json_de_invalid_b00f7917_u_k38de2d76__nm_init) }

fn k_strata_kernel_json_de_invalid_b00f7917_u_k5f0830dd__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_b00f7917_u_k5f0830dd() -> Arc<String> { __nm_konst(4088949335742956605u64, "k_strata_kernel_json_de_invalid_b00f7917_u_k5f0830dd", k_strata_kernel_json_de_invalid_b00f7917_u_k5f0830dd__nm_init) }

pub fn k_strata_kernel_json_de_invalid_b80df47b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_549cf52b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_b80df47b_u_k7b4daa51();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_b80df47b_u_kb84440d1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_b80df47b_u_k7b4daa51__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_b80df47b_u_k7b4daa51() -> Arc<String> { __nm_konst(4912619554783086792u64, "k_strata_kernel_json_de_invalid_b80df47b_u_k7b4daa51", k_strata_kernel_json_de_invalid_b80df47b_u_k7b4daa51__nm_init) }

fn k_strata_kernel_json_de_invalid_b80df47b_u_kb84440d1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_b80df47b_u_kb84440d1() -> Arc<String> { __nm_konst(12100019738726116134u64, "k_strata_kernel_json_de_invalid_b80df47b_u_kb84440d1", k_strata_kernel_json_de_invalid_b80df47b_u_kb84440d1__nm_init) }

pub fn k_strata_kernel_json_de_invalid_b9d011c6_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f5999244 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_b9d011c6_u_kcc80b129();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_b9d011c6_u_kf482dcf6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_b9d011c6_u_kcc80b129__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_b9d011c6_u_kcc80b129() -> Arc<String> { __nm_konst(5978761550262598773u64, "k_strata_kernel_json_de_invalid_b9d011c6_u_kcc80b129", k_strata_kernel_json_de_invalid_b9d011c6_u_kcc80b129__nm_init) }

fn k_strata_kernel_json_de_invalid_b9d011c6_u_kf482dcf6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_b9d011c6_u_kf482dcf6() -> Arc<String> { __nm_konst(13793616372459260557u64, "k_strata_kernel_json_de_invalid_b9d011c6_u_kf482dcf6", k_strata_kernel_json_de_invalid_b9d011c6_u_kf482dcf6__nm_init) }

pub fn k_strata_kernel_json_de_invalid_ba349d73_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_66686e78 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_ba349d73_u_k3d6f1898();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_ba349d73_u_k1adfd0c8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_ba349d73_u_k1adfd0c8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_ba349d73_u_k1adfd0c8() -> Arc<String> { __nm_konst(1917300898239822623u64, "k_strata_kernel_json_de_invalid_ba349d73_u_k1adfd0c8", k_strata_kernel_json_de_invalid_ba349d73_u_k1adfd0c8__nm_init) }

fn k_strata_kernel_json_de_invalid_ba349d73_u_k3d6f1898__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_ba349d73_u_k3d6f1898() -> Arc<String> { __nm_konst(16650987148218325004u64, "k_strata_kernel_json_de_invalid_ba349d73_u_k3d6f1898", k_strata_kernel_json_de_invalid_ba349d73_u_k3d6f1898__nm_init) }

pub fn k_strata_kernel_json_de_invalid_ba8653f2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ef75d7ff {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_ba8653f2_u_k6114e8da();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_ba8653f2_u_k90d5ff2a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_ba8653f2_u_k6114e8da__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_ba8653f2_u_k6114e8da() -> Arc<String> { __nm_konst(16055183558387057976u64, "k_strata_kernel_json_de_invalid_ba8653f2_u_k6114e8da", k_strata_kernel_json_de_invalid_ba8653f2_u_k6114e8da__nm_init) }

fn k_strata_kernel_json_de_invalid_ba8653f2_u_k90d5ff2a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_ba8653f2_u_k90d5ff2a() -> Arc<String> { __nm_konst(3305579483074342526u64, "k_strata_kernel_json_de_invalid_ba8653f2_u_k90d5ff2a", k_strata_kernel_json_de_invalid_ba8653f2_u_k90d5ff2a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d45d6f07 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf() -> Arc<String> { __nm_konst(15612489391160215053u64, "k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf", k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf__nm_init) }

fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7() -> Arc<String> { __nm_konst(2622946995269960126u64, "k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7", k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_c0491e5f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_edba7f23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_c0491e5f_u_k14f09ef7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_c0491e5f_u_k7788045f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_c0491e5f_u_k14f09ef7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_c0491e5f_u_k14f09ef7() -> Arc<String> { __nm_konst(2373450643696169692u64, "k_strata_kernel_json_de_invalid_c0491e5f_u_k14f09ef7", k_strata_kernel_json_de_invalid_c0491e5f_u_k14f09ef7__nm_init) }

fn k_strata_kernel_json_de_invalid_c0491e5f_u_k7788045f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_c0491e5f_u_k7788045f() -> Arc<String> { __nm_konst(2775643686248906428u64, "k_strata_kernel_json_de_invalid_c0491e5f_u_k7788045f", k_strata_kernel_json_de_invalid_c0491e5f_u_k7788045f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_c1142074_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db3949fc {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_c1142074_u_kef453a42();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_c1142074_u_ked2f62a1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_c1142074_u_ked2f62a1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_c1142074_u_ked2f62a1() -> Arc<String> { __nm_konst(11891093206618649420u64, "k_strata_kernel_json_de_invalid_c1142074_u_ked2f62a1", k_strata_kernel_json_de_invalid_c1142074_u_ked2f62a1__nm_init) }

fn k_strata_kernel_json_de_invalid_c1142074_u_kef453a42__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_c1142074_u_kef453a42() -> Arc<String> { __nm_konst(3690661817904521524u64, "k_strata_kernel_json_de_invalid_c1142074_u_kef453a42", k_strata_kernel_json_de_invalid_c1142074_u_kef453a42__nm_init) }

pub fn k_strata_kernel_json_de_invalid_c418f446_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ede2cbba {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_c418f446_u_k5bb5aa13();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_c418f446_u_ka3bb17a9();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ede2cbba { v: Arc::new(__nm_Tstrata_types_Result_ede2cbba::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_c418f446_u_k5bb5aa13__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_c418f446_u_k5bb5aa13() -> Arc<String> { __nm_konst(6327322185190743672u64, "k_strata_kernel_json_de_invalid_c418f446_u_k5bb5aa13", k_strata_kernel_json_de_invalid_c418f446_u_k5bb5aa13__nm_init) }

fn k_strata_kernel_json_de_invalid_c418f446_u_ka3bb17a9__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_c418f446_u_ka3bb17a9() -> Arc<String> { __nm_konst(14006812180387092780u64, "k_strata_kernel_json_de_invalid_c418f446_u_ka3bb17a9", k_strata_kernel_json_de_invalid_c418f446_u_ka3bb17a9__nm_init) }

pub fn k_strata_kernel_json_de_invalid_c58ef647_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4d2fb1e8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_c58ef647_u_ke3a19ec2();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_c58ef647_u_k5972ef90();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_c58ef647_u_k5972ef90__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_c58ef647_u_k5972ef90() -> Arc<String> { __nm_konst(17308648191493098051u64, "k_strata_kernel_json_de_invalid_c58ef647_u_k5972ef90", k_strata_kernel_json_de_invalid_c58ef647_u_k5972ef90__nm_init) }

fn k_strata_kernel_json_de_invalid_c58ef647_u_ke3a19ec2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_c58ef647_u_ke3a19ec2() -> Arc<String> { __nm_konst(7701423303590691796u64, "k_strata_kernel_json_de_invalid_c58ef647_u_ke3a19ec2", k_strata_kernel_json_de_invalid_c58ef647_u_ke3a19ec2__nm_init) }

pub fn k_strata_kernel_json_de_invalid_c91d6665_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db0b5a61 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_c91d6665_u_kac790c23();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_c91d6665_u_k0ade9f6f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_c91d6665_u_k0ade9f6f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_c91d6665_u_k0ade9f6f() -> Arc<String> { __nm_konst(3103820896673859182u64, "k_strata_kernel_json_de_invalid_c91d6665_u_k0ade9f6f", k_strata_kernel_json_de_invalid_c91d6665_u_k0ade9f6f__nm_init) }

fn k_strata_kernel_json_de_invalid_c91d6665_u_kac790c23__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_c91d6665_u_kac790c23() -> Arc<String> { __nm_konst(17782907544446004911u64, "k_strata_kernel_json_de_invalid_c91d6665_u_kac790c23", k_strata_kernel_json_de_invalid_c91d6665_u_kac790c23__nm_init) }

pub fn k_strata_kernel_json_de_invalid_cae73c0b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_df647270 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_cae73c0b_u_k851a1f2a();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_cae73c0b_u_kece12ed0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_cae73c0b_u_k851a1f2a__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_cae73c0b_u_k851a1f2a() -> Arc<String> { __nm_konst(3322081806288977421u64, "k_strata_kernel_json_de_invalid_cae73c0b_u_k851a1f2a", k_strata_kernel_json_de_invalid_cae73c0b_u_k851a1f2a__nm_init) }

fn k_strata_kernel_json_de_invalid_cae73c0b_u_kece12ed0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_cae73c0b_u_kece12ed0() -> Arc<String> { __nm_konst(2273495477579534448u64, "k_strata_kernel_json_de_invalid_cae73c0b_u_kece12ed0", k_strata_kernel_json_de_invalid_cae73c0b_u_kece12ed0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_cb6cfadc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2a77e3f6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_cb6cfadc_u_kd1ce41db();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_cb6cfadc_u_kd3ccc053();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_cb6cfadc_u_kd1ce41db__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_cb6cfadc_u_kd1ce41db() -> Arc<String> { __nm_konst(13150908659883437608u64, "k_strata_kernel_json_de_invalid_cb6cfadc_u_kd1ce41db", k_strata_kernel_json_de_invalid_cb6cfadc_u_kd1ce41db__nm_init) }

fn k_strata_kernel_json_de_invalid_cb6cfadc_u_kd3ccc053__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_cb6cfadc_u_kd3ccc053() -> Arc<String> { __nm_konst(13208968664724087162u64, "k_strata_kernel_json_de_invalid_cb6cfadc_u_kd3ccc053", k_strata_kernel_json_de_invalid_cb6cfadc_u_kd3ccc053__nm_init) }

pub fn k_strata_kernel_json_de_invalid_cd234c44_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_cd234c44_u_k96cf806f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_cd234c44_u_k8dee6de0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_cd234c44_u_k8dee6de0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_cd234c44_u_k8dee6de0() -> Arc<String> { __nm_konst(12467233758418800999u64, "k_strata_kernel_json_de_invalid_cd234c44_u_k8dee6de0", k_strata_kernel_json_de_invalid_cd234c44_u_k8dee6de0__nm_init) }

fn k_strata_kernel_json_de_invalid_cd234c44_u_k96cf806f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_cd234c44_u_k96cf806f() -> Arc<String> { __nm_konst(16531375626161256614u64, "k_strata_kernel_json_de_invalid_cd234c44_u_k96cf806f", k_strata_kernel_json_de_invalid_cd234c44_u_k96cf806f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_ceca99cc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_45844d2c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_ceca99cc_u_kf19e41e7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_ceca99cc_u_ka92dc8e4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_ceca99cc_u_ka92dc8e4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_ceca99cc_u_ka92dc8e4() -> Arc<String> { __nm_konst(3474240092263604549u64, "k_strata_kernel_json_de_invalid_ceca99cc_u_ka92dc8e4", k_strata_kernel_json_de_invalid_ceca99cc_u_ka92dc8e4__nm_init) }

fn k_strata_kernel_json_de_invalid_ceca99cc_u_kf19e41e7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_ceca99cc_u_kf19e41e7() -> Arc<String> { __nm_konst(17502984617557406201u64, "k_strata_kernel_json_de_invalid_ceca99cc_u_kf19e41e7", k_strata_kernel_json_de_invalid_ceca99cc_u_kf19e41e7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d12226d2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_052c06a3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d12226d2_u_kc11b9cbe();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d12226d2_u_ka60bcd04();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d12226d2_u_ka60bcd04__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d12226d2_u_ka60bcd04() -> Arc<String> { __nm_konst(11138305675241069961u64, "k_strata_kernel_json_de_invalid_d12226d2_u_ka60bcd04", k_strata_kernel_json_de_invalid_d12226d2_u_ka60bcd04__nm_init) }

fn k_strata_kernel_json_de_invalid_d12226d2_u_kc11b9cbe__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d12226d2_u_kc11b9cbe() -> Arc<String> { __nm_konst(14744140004461685692u64, "k_strata_kernel_json_de_invalid_d12226d2_u_kc11b9cbe", k_strata_kernel_json_de_invalid_d12226d2_u_kc11b9cbe__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d192a202_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b1c04f2e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d192a202_u_k25bae02f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d192a202_u_k04cc93a3();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d192a202_u_k04cc93a3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d192a202_u_k04cc93a3() -> Arc<String> { __nm_konst(11989786380614221070u64, "k_strata_kernel_json_de_invalid_d192a202_u_k04cc93a3", k_strata_kernel_json_de_invalid_d192a202_u_k04cc93a3__nm_init) }

fn k_strata_kernel_json_de_invalid_d192a202_u_k25bae02f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d192a202_u_k25bae02f() -> Arc<String> { __nm_konst(15917253571247208101u64, "k_strata_kernel_json_de_invalid_d192a202_u_k25bae02f", k_strata_kernel_json_de_invalid_d192a202_u_k25bae02f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d1ff09a4_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c643d33e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d1ff09a4_u_kaf3b0f2f();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d1ff09a4_u_k94255d86();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d1ff09a4_u_k94255d86__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d1ff09a4_u_k94255d86() -> Arc<String> { __nm_konst(15165298716240238753u64, "k_strata_kernel_json_de_invalid_d1ff09a4_u_k94255d86", k_strata_kernel_json_de_invalid_d1ff09a4_u_k94255d86__nm_init) }

fn k_strata_kernel_json_de_invalid_d1ff09a4_u_kaf3b0f2f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d1ff09a4_u_kaf3b0f2f() -> Arc<String> { __nm_konst(3862411572916453481u64, "k_strata_kernel_json_de_invalid_d1ff09a4_u_kaf3b0f2f", k_strata_kernel_json_de_invalid_d1ff09a4_u_kaf3b0f2f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d25104b3_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3() -> Arc<String> { __nm_konst(14055713227191119394u64, "k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3", k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3__nm_init) }

fn k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39() -> Arc<String> { __nm_konst(3387681949892964934u64, "k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39", k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d34f1f74_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cf587d1f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d34f1f74_u_k82be7a71();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d34f1f74_u_ka80cd361();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d34f1f74_u_k82be7a71__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d34f1f74_u_k82be7a71() -> Arc<String> { __nm_konst(8705761288332713499u64, "k_strata_kernel_json_de_invalid_d34f1f74_u_k82be7a71", k_strata_kernel_json_de_invalid_d34f1f74_u_k82be7a71__nm_init) }

fn k_strata_kernel_json_de_invalid_d34f1f74_u_ka80cd361__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d34f1f74_u_ka80cd361() -> Arc<String> { __nm_konst(13997140134946945024u64, "k_strata_kernel_json_de_invalid_d34f1f74_u_ka80cd361", k_strata_kernel_json_de_invalid_d34f1f74_u_ka80cd361__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d36c1fa0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e603f224 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d36c1fa0_u_k7b479266();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d36c1fa0_u_k621b5dd8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d36c1fa0_u_k621b5dd8__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d36c1fa0_u_k621b5dd8() -> Arc<String> { __nm_konst(16947975551012847248u64, "k_strata_kernel_json_de_invalid_d36c1fa0_u_k621b5dd8", k_strata_kernel_json_de_invalid_d36c1fa0_u_k621b5dd8__nm_init) }

fn k_strata_kernel_json_de_invalid_d36c1fa0_u_k7b479266__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d36c1fa0_u_k7b479266() -> Arc<String> { __nm_konst(11955176153842996661u64, "k_strata_kernel_json_de_invalid_d36c1fa0_u_k7b479266", k_strata_kernel_json_de_invalid_d36c1fa0_u_k7b479266__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d44271b7_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bc233240 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d44271b7_u_k3c2984d4();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d44271b7_u_k1d8fdcce();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d44271b7_u_k1d8fdcce__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d44271b7_u_k1d8fdcce() -> Arc<String> { __nm_konst(5959400398238078758u64, "k_strata_kernel_json_de_invalid_d44271b7_u_k1d8fdcce", k_strata_kernel_json_de_invalid_d44271b7_u_k1d8fdcce__nm_init) }

fn k_strata_kernel_json_de_invalid_d44271b7_u_k3c2984d4__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d44271b7_u_k3c2984d4() -> Arc<String> { __nm_konst(2129122139541995003u64, "k_strata_kernel_json_de_invalid_d44271b7_u_k3c2984d4", k_strata_kernel_json_de_invalid_d44271b7_u_k3c2984d4__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d4863d2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9fde56c7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d4863d2c_u_k5bb6c4d3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d4863d2c_u_k08fc9495();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d4863d2c_u_k08fc9495__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d4863d2c_u_k08fc9495() -> Arc<String> { __nm_konst(3250797248424740741u64, "k_strata_kernel_json_de_invalid_d4863d2c_u_k08fc9495", k_strata_kernel_json_de_invalid_d4863d2c_u_k08fc9495__nm_init) }

fn k_strata_kernel_json_de_invalid_d4863d2c_u_k5bb6c4d3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d4863d2c_u_k5bb6c4d3() -> Arc<String> { __nm_konst(15407756861045490014u64, "k_strata_kernel_json_de_invalid_d4863d2c_u_k5bb6c4d3", k_strata_kernel_json_de_invalid_d4863d2c_u_k5bb6c4d3__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d53a81ca_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d53a81ca_u_k97dbd129();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d53a81ca_u_k3e43fb19();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d53a81ca_u_k3e43fb19__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d53a81ca_u_k3e43fb19() -> Arc<String> { __nm_konst(8326354227310853537u64, "k_strata_kernel_json_de_invalid_d53a81ca_u_k3e43fb19", k_strata_kernel_json_de_invalid_d53a81ca_u_k3e43fb19__nm_init) }

fn k_strata_kernel_json_de_invalid_d53a81ca_u_k97dbd129__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d53a81ca_u_k97dbd129() -> Arc<String> { __nm_konst(16451498220170634253u64, "k_strata_kernel_json_de_invalid_d53a81ca_u_k97dbd129", k_strata_kernel_json_de_invalid_d53a81ca_u_k97dbd129__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d8b40f62_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_11cfdfbe {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d8b40f62_u_kb9988f8a();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d8b40f62_u_kb583de2f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d8b40f62_u_kb583de2f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d8b40f62_u_kb583de2f() -> Arc<String> { __nm_konst(17007744120437995957u64, "k_strata_kernel_json_de_invalid_d8b40f62_u_kb583de2f", k_strata_kernel_json_de_invalid_d8b40f62_u_kb583de2f__nm_init) }

fn k_strata_kernel_json_de_invalid_d8b40f62_u_kb9988f8a__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d8b40f62_u_kb9988f8a() -> Arc<String> { __nm_konst(4719765675413594471u64, "k_strata_kernel_json_de_invalid_d8b40f62_u_kb9988f8a", k_strata_kernel_json_de_invalid_d8b40f62_u_kb9988f8a__nm_init) }

pub fn k_strata_kernel_json_de_invalid_da98bf17_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_090e02c8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_da98bf17_u_kef2df541();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_da98bf17_u_k3e0e80b3();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_da98bf17_u_k3e0e80b3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_da98bf17_u_k3e0e80b3() -> Arc<String> { __nm_konst(10101878024801850031u64, "k_strata_kernel_json_de_invalid_da98bf17_u_k3e0e80b3", k_strata_kernel_json_de_invalid_da98bf17_u_k3e0e80b3__nm_init) }

fn k_strata_kernel_json_de_invalid_da98bf17_u_kef2df541__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_da98bf17_u_kef2df541() -> Arc<String> { __nm_konst(2719049677998104161u64, "k_strata_kernel_json_de_invalid_da98bf17_u_kef2df541", k_strata_kernel_json_de_invalid_da98bf17_u_kef2df541__nm_init) }

pub fn k_strata_kernel_json_de_invalid_db1f48c4_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5169a69b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_db1f48c4_u_k3cf4f953();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_db1f48c4_u_k97fb233b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_5169a69b { v: Arc::new(__nm_Tstrata_types_Result_5169a69b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_db1f48c4_u_k3cf4f953__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_db1f48c4_u_k3cf4f953() -> Arc<String> { __nm_konst(16985353339639076382u64, "k_strata_kernel_json_de_invalid_db1f48c4_u_k3cf4f953", k_strata_kernel_json_de_invalid_db1f48c4_u_k3cf4f953__nm_init) }

fn k_strata_kernel_json_de_invalid_db1f48c4_u_k97fb233b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_db1f48c4_u_k97fb233b() -> Arc<String> { __nm_konst(14675885434008236406u64, "k_strata_kernel_json_de_invalid_db1f48c4_u_k97fb233b", k_strata_kernel_json_de_invalid_db1f48c4_u_k97fb233b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_dcaff504_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_92771fe4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_dcaff504_u_k3ed9b6e6();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_dcaff504_u_k5f6181fa();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_dcaff504_u_k3ed9b6e6__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_dcaff504_u_k3ed9b6e6() -> Arc<String> { __nm_konst(10520291614936814189u64, "k_strata_kernel_json_de_invalid_dcaff504_u_k3ed9b6e6", k_strata_kernel_json_de_invalid_dcaff504_u_k3ed9b6e6__nm_init) }

fn k_strata_kernel_json_de_invalid_dcaff504_u_k5f6181fa__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_dcaff504_u_k5f6181fa() -> Arc<String> { __nm_konst(3479832074842505831u64, "k_strata_kernel_json_de_invalid_dcaff504_u_k5f6181fa", k_strata_kernel_json_de_invalid_dcaff504_u_k5f6181fa__nm_init) }

pub fn k_strata_kernel_json_de_invalid_dcd8944e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_dcd8944e_u_kc6d3fac8();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_dcd8944e_u_kdf9416ab();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_dcd8944e_u_kc6d3fac8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_dcd8944e_u_kc6d3fac8() -> Arc<String> { __nm_konst(4967576952985242985u64, "k_strata_kernel_json_de_invalid_dcd8944e_u_kc6d3fac8", k_strata_kernel_json_de_invalid_dcd8944e_u_kc6d3fac8__nm_init) }

fn k_strata_kernel_json_de_invalid_dcd8944e_u_kdf9416ab__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_dcd8944e_u_kdf9416ab() -> Arc<String> { __nm_konst(10181424321986647405u64, "k_strata_kernel_json_de_invalid_dcd8944e_u_kdf9416ab", k_strata_kernel_json_de_invalid_dcd8944e_u_kdf9416ab__nm_init) }

pub fn k_strata_kernel_json_de_invalid_dce6fdbf_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f2a77259 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_dce6fdbf_u_k2c7464a3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_dce6fdbf_u_ke416551f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_dce6fdbf_u_k2c7464a3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_dce6fdbf_u_k2c7464a3() -> Arc<String> { __nm_konst(11903192825604379717u64, "k_strata_kernel_json_de_invalid_dce6fdbf_u_k2c7464a3", k_strata_kernel_json_de_invalid_dce6fdbf_u_k2c7464a3__nm_init) }

fn k_strata_kernel_json_de_invalid_dce6fdbf_u_ke416551f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_dce6fdbf_u_ke416551f() -> Arc<String> { __nm_konst(5656205750016280284u64, "k_strata_kernel_json_de_invalid_dce6fdbf_u_ke416551f", k_strata_kernel_json_de_invalid_dce6fdbf_u_ke416551f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_def0188d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f2ce7847 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_def0188d_u_k198a8b9c();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_def0188d_u_k5878204b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_def0188d_u_k198a8b9c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_def0188d_u_k198a8b9c() -> Arc<String> { __nm_konst(17580552430755380142u64, "k_strata_kernel_json_de_invalid_def0188d_u_k198a8b9c", k_strata_kernel_json_de_invalid_def0188d_u_k198a8b9c__nm_init) }

fn k_strata_kernel_json_de_invalid_def0188d_u_k5878204b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_def0188d_u_k5878204b() -> Arc<String> { __nm_konst(9806830293553485569u64, "k_strata_kernel_json_de_invalid_def0188d_u_k5878204b", k_strata_kernel_json_de_invalid_def0188d_u_k5878204b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_e3551a02_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f3efb59b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_e3551a02_u_k266e801d();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_e3551a02_u_kac90e5a1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_e3551a02_u_k266e801d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_e3551a02_u_k266e801d() -> Arc<String> { __nm_konst(150305462141955537u64, "k_strata_kernel_json_de_invalid_e3551a02_u_k266e801d", k_strata_kernel_json_de_invalid_e3551a02_u_k266e801d__nm_init) }

fn k_strata_kernel_json_de_invalid_e3551a02_u_kac90e5a1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_e3551a02_u_kac90e5a1() -> Arc<String> { __nm_konst(15810660221873909014u64, "k_strata_kernel_json_de_invalid_e3551a02_u_kac90e5a1", k_strata_kernel_json_de_invalid_e3551a02_u_kac90e5a1__nm_init) }

pub fn k_strata_kernel_json_de_invalid_e464dfc5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f7814ee8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_e464dfc5_u_k10c6a085();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_e464dfc5_u_k37d8793c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f7814ee8 { v: Arc::new(__nm_Tstrata_types_Result_f7814ee8::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_e464dfc5_u_k10c6a085__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_e464dfc5_u_k10c6a085() -> Arc<String> { __nm_konst(11465955799741046946u64, "k_strata_kernel_json_de_invalid_e464dfc5_u_k10c6a085", k_strata_kernel_json_de_invalid_e464dfc5_u_k10c6a085__nm_init) }

fn k_strata_kernel_json_de_invalid_e464dfc5_u_k37d8793c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_e464dfc5_u_k37d8793c() -> Arc<String> { __nm_konst(1140651415164556059u64, "k_strata_kernel_json_de_invalid_e464dfc5_u_k37d8793c", k_strata_kernel_json_de_invalid_e464dfc5_u_k37d8793c__nm_init) }

pub fn k_strata_kernel_json_de_invalid_e917f706_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4e50a10e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_e917f706_u_kffc09af8();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_e917f706_u_k6d4bb42b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_e917f706_u_k6d4bb42b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_e917f706_u_k6d4bb42b() -> Arc<String> { __nm_konst(15326022810678491982u64, "k_strata_kernel_json_de_invalid_e917f706_u_k6d4bb42b", k_strata_kernel_json_de_invalid_e917f706_u_k6d4bb42b__nm_init) }

fn k_strata_kernel_json_de_invalid_e917f706_u_kffc09af8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_e917f706_u_kffc09af8() -> Arc<String> { __nm_konst(12010544822534845186u64, "k_strata_kernel_json_de_invalid_e917f706_u_kffc09af8", k_strata_kernel_json_de_invalid_e917f706_u_kffc09af8__nm_init) }

pub fn k_strata_kernel_json_de_invalid_e94f6e3d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5a91c367 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_e94f6e3d_u_kde866db7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_e94f6e3d_u_k517a8e00();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_e94f6e3d_u_k517a8e00__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_e94f6e3d_u_k517a8e00() -> Arc<String> { __nm_konst(13081189475652177270u64, "k_strata_kernel_json_de_invalid_e94f6e3d_u_k517a8e00", k_strata_kernel_json_de_invalid_e94f6e3d_u_k517a8e00__nm_init) }

fn k_strata_kernel_json_de_invalid_e94f6e3d_u_kde866db7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_e94f6e3d_u_kde866db7() -> Arc<String> { __nm_konst(4497596588581247038u64, "k_strata_kernel_json_de_invalid_e94f6e3d_u_kde866db7", k_strata_kernel_json_de_invalid_e94f6e3d_u_kde866db7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_e9fddaec_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ce2e1641 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_e9fddaec_u_k99ef9e55();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_e9fddaec_u_kee9cb8e5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_ce2e1641 { v: Arc::new(__nm_Tstrata_types_Result_ce2e1641::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_e9fddaec_u_k99ef9e55__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_e9fddaec_u_k99ef9e55() -> Arc<String> { __nm_konst(14009937381967854589u64, "k_strata_kernel_json_de_invalid_e9fddaec_u_k99ef9e55", k_strata_kernel_json_de_invalid_e9fddaec_u_k99ef9e55__nm_init) }

fn k_strata_kernel_json_de_invalid_e9fddaec_u_kee9cb8e5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_e9fddaec_u_kee9cb8e5() -> Arc<String> { __nm_konst(14334693055007974086u64, "k_strata_kernel_json_de_invalid_e9fddaec_u_kee9cb8e5", k_strata_kernel_json_de_invalid_e9fddaec_u_kee9cb8e5__nm_init) }

pub fn k_strata_kernel_json_de_invalid_ebaca683_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d7ce486a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_ebaca683_u_kd935311c();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_ebaca683_u_k7029a4c2();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_ebaca683_u_k7029a4c2__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_ebaca683_u_k7029a4c2() -> Arc<String> { __nm_konst(10792902839698298300u64, "k_strata_kernel_json_de_invalid_ebaca683_u_k7029a4c2", k_strata_kernel_json_de_invalid_ebaca683_u_k7029a4c2__nm_init) }

fn k_strata_kernel_json_de_invalid_ebaca683_u_kd935311c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_ebaca683_u_kd935311c() -> Arc<String> { __nm_konst(8635944458959725829u64, "k_strata_kernel_json_de_invalid_ebaca683_u_kd935311c", k_strata_kernel_json_de_invalid_ebaca683_u_kd935311c__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f174d461_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f174d461_u_k96579095();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f174d461_u_kff7cfdd9();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f174d461_u_k96579095__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f174d461_u_k96579095() -> Arc<String> { __nm_konst(9133315712417487129u64, "k_strata_kernel_json_de_invalid_f174d461_u_k96579095", k_strata_kernel_json_de_invalid_f174d461_u_k96579095__nm_init) }

fn k_strata_kernel_json_de_invalid_f174d461_u_kff7cfdd9__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f174d461_u_kff7cfdd9() -> Arc<String> { __nm_konst(11434501828037595980u64, "k_strata_kernel_json_de_invalid_f174d461_u_kff7cfdd9", k_strata_kernel_json_de_invalid_f174d461_u_kff7cfdd9__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f1baa37d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5978ea5a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f1baa37d_u_k07340042();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f1baa37d_u_k72668f1f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f1baa37d_u_k07340042__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f1baa37d_u_k07340042() -> Arc<String> { __nm_konst(8665807114929142908u64, "k_strata_kernel_json_de_invalid_f1baa37d_u_k07340042", k_strata_kernel_json_de_invalid_f1baa37d_u_k07340042__nm_init) }

fn k_strata_kernel_json_de_invalid_f1baa37d_u_k72668f1f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f1baa37d_u_k72668f1f() -> Arc<String> { __nm_konst(4856752742575696629u64, "k_strata_kernel_json_de_invalid_f1baa37d_u_k72668f1f", k_strata_kernel_json_de_invalid_f1baa37d_u_k72668f1f__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f2c737ef_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8ada76f7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f2c737ef_u_k07e8f7eb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f2c737ef_u_kb645c42b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f2c737ef_u_k07e8f7eb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f2c737ef_u_k07e8f7eb() -> Arc<String> { __nm_konst(15832163102824510796u64, "k_strata_kernel_json_de_invalid_f2c737ef_u_k07e8f7eb", k_strata_kernel_json_de_invalid_f2c737ef_u_k07e8f7eb__nm_init) }

fn k_strata_kernel_json_de_invalid_f2c737ef_u_kb645c42b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f2c737ef_u_kb645c42b() -> Arc<String> { __nm_konst(17143740796345814143u64, "k_strata_kernel_json_de_invalid_f2c737ef_u_kb645c42b", k_strata_kernel_json_de_invalid_f2c737ef_u_kb645c42b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f33ec1a8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1a5dca73 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f33ec1a8_u_k42a3ed25();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f33ec1a8_u_ke89185e2();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f33ec1a8_u_k42a3ed25__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f33ec1a8_u_k42a3ed25() -> Arc<String> { __nm_konst(17925958410792237212u64, "k_strata_kernel_json_de_invalid_f33ec1a8_u_k42a3ed25", k_strata_kernel_json_de_invalid_f33ec1a8_u_k42a3ed25__nm_init) }

fn k_strata_kernel_json_de_invalid_f33ec1a8_u_ke89185e2__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f33ec1a8_u_ke89185e2() -> Arc<String> { __nm_konst(10925745236846865182u64, "k_strata_kernel_json_de_invalid_f33ec1a8_u_ke89185e2", k_strata_kernel_json_de_invalid_f33ec1a8_u_ke89185e2__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f4697470_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_a53cdeae {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f4697470_u_k608f01eb();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f4697470_u_k0abd0bff();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f4697470_u_k0abd0bff__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f4697470_u_k0abd0bff() -> Arc<String> { __nm_konst(9235401551451259281u64, "k_strata_kernel_json_de_invalid_f4697470_u_k0abd0bff", k_strata_kernel_json_de_invalid_f4697470_u_k0abd0bff__nm_init) }

fn k_strata_kernel_json_de_invalid_f4697470_u_k608f01eb__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f4697470_u_k608f01eb() -> Arc<String> { __nm_konst(16045254244252806650u64, "k_strata_kernel_json_de_invalid_f4697470_u_k608f01eb", k_strata_kernel_json_de_invalid_f4697470_u_k608f01eb__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f471538f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d99fd6a3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f471538f_u_k87ec9153();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f471538f_u_k67ffb89a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f471538f_u_k67ffb89a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f471538f_u_k67ffb89a() -> Arc<String> { __nm_konst(3027700236949762495u64, "k_strata_kernel_json_de_invalid_f471538f_u_k67ffb89a", k_strata_kernel_json_de_invalid_f471538f_u_k67ffb89a__nm_init) }

fn k_strata_kernel_json_de_invalid_f471538f_u_k87ec9153__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f471538f_u_k87ec9153() -> Arc<String> { __nm_konst(9211824039543888837u64, "k_strata_kernel_json_de_invalid_f471538f_u_k87ec9153", k_strata_kernel_json_de_invalid_f471538f_u_k87ec9153__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f7cd8c38_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_10ea827d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f7cd8c38_u_k4c64987e();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f7cd8c38_u_k902b947e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f7cd8c38_u_k4c64987e__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f7cd8c38_u_k4c64987e() -> Arc<String> { __nm_konst(4000453044664260621u64, "k_strata_kernel_json_de_invalid_f7cd8c38_u_k4c64987e", k_strata_kernel_json_de_invalid_f7cd8c38_u_k4c64987e__nm_init) }

fn k_strata_kernel_json_de_invalid_f7cd8c38_u_k902b947e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f7cd8c38_u_k902b947e() -> Arc<String> { __nm_konst(13380716450329617624u64, "k_strata_kernel_json_de_invalid_f7cd8c38_u_k902b947e", k_strata_kernel_json_de_invalid_f7cd8c38_u_k902b947e__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f90e588a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_063e37ad {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f90e588a_u_k673aec86();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f90e588a_u_k3743ae46();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f90e588a_u_k3743ae46__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f90e588a_u_k3743ae46() -> Arc<String> { __nm_konst(2418563107306839911u64, "k_strata_kernel_json_de_invalid_f90e588a_u_k3743ae46", k_strata_kernel_json_de_invalid_f90e588a_u_k3743ae46__nm_init) }

fn k_strata_kernel_json_de_invalid_f90e588a_u_k673aec86__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f90e588a_u_k673aec86() -> Arc<String> { __nm_konst(1962653088334871075u64, "k_strata_kernel_json_de_invalid_f90e588a_u_k673aec86", k_strata_kernel_json_de_invalid_f90e588a_u_k673aec86__nm_init) }

pub fn k_strata_kernel_json_de_invalid_f9a69d2f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_139d2b3c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_f9a69d2f_u_k55549788();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_f9a69d2f_u_kd7f4a69b();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_f9a69d2f_u_k55549788__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_f9a69d2f_u_k55549788() -> Arc<String> { __nm_konst(7323320959141707500u64, "k_strata_kernel_json_de_invalid_f9a69d2f_u_k55549788", k_strata_kernel_json_de_invalid_f9a69d2f_u_k55549788__nm_init) }

fn k_strata_kernel_json_de_invalid_f9a69d2f_u_kd7f4a69b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_f9a69d2f_u_kd7f4a69b() -> Arc<String> { __nm_konst(16544477252362038174u64, "k_strata_kernel_json_de_invalid_f9a69d2f_u_kd7f4a69b", k_strata_kernel_json_de_invalid_f9a69d2f_u_kd7f4a69b__nm_init) }

pub fn k_strata_kernel_json_de_invalid_fafbb341_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_25655588 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_fafbb341_u_kad9bae1b();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_fafbb341_u_k7c1a8f63();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_fafbb341_u_k7c1a8f63__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_fafbb341_u_k7c1a8f63() -> Arc<String> { __nm_konst(4724441625957630040u64, "k_strata_kernel_json_de_invalid_fafbb341_u_k7c1a8f63", k_strata_kernel_json_de_invalid_fafbb341_u_k7c1a8f63__nm_init) }

fn k_strata_kernel_json_de_invalid_fafbb341_u_kad9bae1b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_fafbb341_u_kad9bae1b() -> Arc<String> { __nm_konst(11911072802994562155u64, "k_strata_kernel_json_de_invalid_fafbb341_u_kad9bae1b", k_strata_kernel_json_de_invalid_fafbb341_u_kad9bae1b__nm_init) }

pub fn k_strata_kernel_json_de_key_str_3c875d3e(mut a0: Arc<String>) -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(a0)) };
}

pub fn k_strata_kernel_json_de_map_0b1ae323_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_26e20af4 {
let mut r_29: Tstrata_types_Result_26e20af4;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_26e20af4;
let mut t_12: Tstrata_types_Result_26e20af4;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_0b1ae323_u_kb67aa4b6();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_26e20af4;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26e20af4::C0(__f0) => {
let mut v_17: Tstd_Map_074347ad;
let mut t_18: Tstrata_types_Result_bf59562b;
let mut r_26: Tstrata_types_Result_26e20af4;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_27f18560;
let mut r_24: Tstrata_types_Result_26e20af4;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_27f18560::C0(__f0) => {
let mut v_21: Tstrata_types_UiElement;
let mut t_22: Tstd_Map_074347ad;
v_21 = __f0;
t_22 = k_std_map_insert_bf87ebe7_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C0(t_22)) };
}
__nm_Tstrata_types_Result_27f18560::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_26e20af4::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_0b1ae323_u_ked7f78d2();
r_29 = k_strata_kernel_json_de_invalid_660224cb_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_0b1ae323_u_ked7f78d2__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_0b1ae323_u_ked7f78d2() -> Arc<String> { __nm_konst(303615307857308632u64, "k_strata_kernel_json_de_map_0b1ae323_u_ked7f78d2", k_strata_kernel_json_de_map_0b1ae323_u_ked7f78d2__nm_init) }

pub fn k_strata_kernel_json_de_map_124e1bcc(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>> { k_strata_kernel_json_de_map_124e1bcc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>) };
}

fn k_strata_kernel_json_de_map_124e1bcc_k73bc3838__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_124e1bcc_k73bc3838() -> Arc<String> { __nm_konst(6450101162056801058u64, "k_strata_kernel_json_de_map_124e1bcc_k73bc3838", k_strata_kernel_json_de_map_124e1bcc_k73bc3838__nm_init) }

pub fn k_strata_kernel_json_de_map_124e1bcc_l_0(mut cp_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd> { k_strata_kernel_json_de_map_124e1bcc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>) };
}

pub fn k_strata_kernel_json_de_map_124e1bcc_l_1(mut cp_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ac914ddd { k_strata_kernel_json_de_map_124e1bcc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>) };
}

pub fn k_strata_kernel_json_de_map_124e1bcc_l_2(mut cp_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>, mut cp_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd {
let mut r_35: Tstrata_types_Result_ac914ddd;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_14: Tstrata_types_Result_ac914ddd;
let mut t_15: Tstrata_types_Result_ac914ddd;
let mut t_17: u64;
let mut t_18: u64;
v_12 = __f0.clone();
t_13 = k_std_map_entries_cdcfb600(v_12);
t_14 = k_strata_kernel_json_de_map_124e1bcc_k28fd7410();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_16: Tstd_Tuple2_10f8778a;
let mut r_34: Tstrata_types_Result_ac914ddd;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_20: Tstd_Map_be31dcb4;
let mut t_22: Tstrata_types_Result_bf59562b;
let mut r_32: Tstrata_types_Result_ac914ddd;
v_20 = __f0;
t_22 = (&*(cp_21.clone()))(t_16.f_0);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_23: Arc<String>;
let mut t_25: Tstrata_types_Result_f510002f;
let mut r_30: Tstrata_types_Result_ac914ddd;
v_23 = __f0;
t_25 = (&*(cp_24.clone()))(t_16.f_1);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f510002f::C0(__f0) => {
let mut v_26: Tstrata_types_ArgSource;
let mut t_28: Tstd_Map_be31dcb4;
v_26 = __f0;
t_28 = k_std_map_insert_7d730fc7_u(cp_27.clone(), v_20, v_23, v_26);
r_30 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_28)) };
}
__nm_Tstrata_types_Result_f510002f::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_34;
t_17 = (t_17).wrapping_add(1u64);
}
r_35 = t_15;
}
_ => {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_json_de_map_124e1bcc_k73bc3838();
r_35 = k_strata_kernel_json_de_invalid_55d512cc_u(a0, t_3);
}
}
}
return r_35;
}

pub fn k_strata_kernel_json_de_map_124e1bcc_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd {
let mut r_29: Tstrata_types_Result_ac914ddd;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_ac914ddd;
let mut t_12: Tstrata_types_Result_ac914ddd;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_124e1bcc_u_k5bc34f31();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_ac914ddd;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_17: Tstd_Map_be31dcb4;
let mut t_18: Tstrata_types_Result_bf59562b;
let mut r_26: Tstrata_types_Result_ac914ddd;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_f510002f;
let mut r_24: Tstrata_types_Result_ac914ddd;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f510002f::C0(__f0) => {
let mut v_21: Tstrata_types_ArgSource;
let mut t_22: Tstd_Map_be31dcb4;
v_21 = __f0;
t_22 = k_std_map_insert_7d730fc7_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_22)) };
}
__nm_Tstrata_types_Result_f510002f::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_124e1bcc_u_k8ecb91cc();
r_29 = k_strata_kernel_json_de_invalid_55d512cc_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_124e1bcc_u_k8ecb91cc__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_124e1bcc_u_k8ecb91cc() -> Arc<String> { __nm_konst(15655518617820261450u64, "k_strata_kernel_json_de_map_124e1bcc_u_k8ecb91cc", k_strata_kernel_json_de_map_124e1bcc_u_k8ecb91cc__nm_init) }

pub fn k_strata_kernel_json_de_map_17919535_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_de5dc58e {
let mut r_29: Tstrata_types_Result_de5dc58e;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_de5dc58e;
let mut t_12: Tstrata_types_Result_de5dc58e;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_17919535_u_kf1a72fba();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_de5dc58e;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_17: Tstd_Map_59763ed2;
let mut t_18: Tstrata_types_Result_0b3adb3f;
let mut r_26: Tstrata_types_Result_de5dc58e;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_19: Tstrata_types_ConstraintId;
let mut t_20: Tstrata_types_Result_aa535bda;
let mut r_24: Tstrata_types_Result_de5dc58e;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aa535bda::C0(__f0) => {
let mut v_21: Tstrata_types_ConstraintDef;
let mut t_22: Tstd_Map_59763ed2;
v_21 = __f0;
t_22 = k_std_map_insert_80dcbb37_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C0(t_22)) };
}
__nm_Tstrata_types_Result_aa535bda::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_17919535_u_kd9f13437();
r_29 = k_strata_kernel_json_de_invalid_2e0eab48_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_17919535_u_kd9f13437__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_17919535_u_kd9f13437() -> Arc<String> { __nm_konst(13098868539394012200u64, "k_strata_kernel_json_de_map_17919535_u_kd9f13437", k_strata_kernel_json_de_map_17919535_u_kd9f13437__nm_init) }

pub fn k_strata_kernel_json_de_map_2aa67a03(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>> { k_strata_kernel_json_de_map_2aa67a03_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>) };
}

fn k_strata_kernel_json_de_map_2aa67a03_k8d75395e__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_2aa67a03_k8d75395e() -> Arc<String> { __nm_konst(2228218246503430377u64, "k_strata_kernel_json_de_map_2aa67a03_k8d75395e", k_strata_kernel_json_de_map_2aa67a03_k8d75395e__nm_init) }

pub fn k_strata_kernel_json_de_map_2aa67a03_l_0(mut cp_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d> { k_strata_kernel_json_de_map_2aa67a03_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>) };
}

pub fn k_strata_kernel_json_de_map_2aa67a03_l_1(mut cp_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_10ea827d { k_strata_kernel_json_de_map_2aa67a03_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>) };
}

pub fn k_strata_kernel_json_de_map_2aa67a03_l_2(mut cp_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>, mut cp_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_10ea827d {
let mut r_35: Tstrata_types_Result_10ea827d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_14: Tstrata_types_Result_10ea827d;
let mut t_15: Tstrata_types_Result_10ea827d;
let mut t_17: u64;
let mut t_18: u64;
v_12 = __f0.clone();
t_13 = k_std_map_entries_cdcfb600(v_12);
t_14 = k_strata_kernel_json_de_map_2aa67a03_k8c7da4cb();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_16: Tstd_Tuple2_10f8778a;
let mut r_34: Tstrata_types_Result_10ea827d;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_10ea827d::C0(__f0) => {
let mut v_20: Tstd_Map_55f0dfeb;
let mut t_22: Tstrata_types_Result_bf59562b;
let mut r_32: Tstrata_types_Result_10ea827d;
v_20 = __f0;
t_22 = (&*(cp_21.clone()))(t_16.f_0);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_23: Arc<String>;
let mut t_25: Tstrata_types_Result_052c06a3;
let mut r_30: Tstrata_types_Result_10ea827d;
v_23 = __f0;
t_25 = (&*(cp_24.clone()))(t_16.f_1);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_052c06a3::C0(__f0) => {
let mut v_26: Tstrata_types_RowJoin;
let mut t_28: Tstd_Map_55f0dfeb;
v_26 = __f0;
t_28 = k_std_map_insert_bfba19a7_u(cp_27.clone(), v_20, v_23, v_26);
r_30 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C0(t_28)) };
}
__nm_Tstrata_types_Result_052c06a3::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_10ea827d::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_34;
t_17 = (t_17).wrapping_add(1u64);
}
r_35 = t_15;
}
_ => {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_json_de_map_2aa67a03_k8d75395e();
r_35 = k_strata_kernel_json_de_invalid_f7cd8c38_u(a0, t_3);
}
}
}
return r_35;
}

pub fn k_strata_kernel_json_de_map_2be91ea2_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ad75409e {
let mut r_29: Tstrata_types_Result_ad75409e;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_ad75409e;
let mut t_12: Tstrata_types_Result_ad75409e;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_2be91ea2_u_k1ebe8b84();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_ad75409e;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ad75409e::C0(__f0) => {
let mut v_17: Tstd_Map_3b27ed69;
let mut t_18: Tstrata_types_Result_5974e53d;
let mut r_26: Tstrata_types_Result_ad75409e;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5974e53d::C0(__f0) => {
let mut v_19: Tstrata_types_SegmentKey;
let mut t_20: Tstrata_types_Result_7ab096cd;
let mut r_24: Tstrata_types_Result_ad75409e;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ab096cd::C0(__f0) => {
let mut v_21: Tstrata_types_SegmentDecl;
let mut t_22: Tstd_Map_3b27ed69;
v_21 = __f0;
t_22 = k_std_map_insert_0b5023bf_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C0(t_22)) };
}
__nm_Tstrata_types_Result_7ab096cd::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_5974e53d::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_ad75409e::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_2be91ea2_u_keaa86a9c();
r_29 = k_strata_kernel_json_de_invalid_2a6a286e_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_2be91ea2_u_keaa86a9c__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_2be91ea2_u_keaa86a9c() -> Arc<String> { __nm_konst(2694723076334590247u64, "k_strata_kernel_json_de_map_2be91ea2_u_keaa86a9c", k_strata_kernel_json_de_map_2be91ea2_u_keaa86a9c__nm_init) }

pub fn k_strata_kernel_json_de_map_2e6c4b33_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_df647270 {
let mut r_29: Tstrata_types_Result_df647270;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_df647270;
let mut t_12: Tstrata_types_Result_df647270;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_2e6c4b33_u_k031f5de8();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_df647270;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df647270::C0(__f0) => {
let mut v_17: Tstd_Map_ce0fae1e;
let mut t_18: Tstrata_types_Result_bf59562b;
let mut r_26: Tstrata_types_Result_df647270;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_51e0da99;
let mut r_24: Tstrata_types_Result_df647270;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_21: Tstrata_types_Expr;
let mut t_22: Tstd_Map_ce0fae1e;
v_21 = __f0;
t_22 = k_std_map_insert_10fed096_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C0(t_22)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_df647270::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_2e6c4b33_u_k41ea2544();
r_29 = k_strata_kernel_json_de_invalid_cae73c0b_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_2e6c4b33_u_k41ea2544__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_2e6c4b33_u_k41ea2544() -> Arc<String> { __nm_konst(7255054644792569363u64, "k_strata_kernel_json_de_map_2e6c4b33_u_k41ea2544", k_strata_kernel_json_de_map_2e6c4b33_u_k41ea2544__nm_init) }

pub fn k_strata_kernel_json_de_map_394915a8_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_335fe3b6 {
let mut r_29: Tstrata_types_Result_335fe3b6;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_335fe3b6;
let mut t_12: Tstrata_types_Result_335fe3b6;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_394915a8_u_k3d36240e();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_335fe3b6;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_17: Tstd_Map_43abfc77;
let mut t_18: Tstrata_types_Result_fda84735;
let mut r_26: Tstrata_types_Result_335fe3b6;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_19: Tstrata_types_FieldId;
let mut t_20: Tstrata_types_Result_51e0da99;
let mut r_24: Tstrata_types_Result_335fe3b6;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_21: Tstrata_types_Expr;
let mut t_22: Tstd_Map_43abfc77;
v_21 = __f0;
t_22 = k_std_map_insert_51512a07_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_22)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_394915a8_u_k72045f3a();
r_29 = k_strata_kernel_json_de_invalid_f174d461_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_394915a8_u_k72045f3a__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_394915a8_u_k72045f3a() -> Arc<String> { __nm_konst(11854296108788988385u64, "k_strata_kernel_json_de_map_394915a8_u_k72045f3a", k_strata_kernel_json_de_map_394915a8_u_k72045f3a__nm_init) }

pub fn k_strata_kernel_json_de_map_5bbe4a74_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ea2749df {
let mut r_29: Tstrata_types_Result_ea2749df;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_ea2749df;
let mut t_12: Tstrata_types_Result_ea2749df;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_5bbe4a74_u_k626b8b1e();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_ea2749df;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2749df::C0(__f0) => {
let mut v_17: Tstd_Map_83000ed9;
let mut t_18: Tstrata_types_Result_1a60211b;
let mut r_26: Tstrata_types_Result_ea2749df;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_19: Tstrata_types_QueryId;
let mut t_20: Tstrata_types_Result_ff7d1914;
let mut r_24: Tstrata_types_Result_ea2749df;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ff7d1914::C0(__f0) => {
let mut v_21: Tstrata_types_QueryDef;
let mut t_22: Tstd_Map_83000ed9;
v_21 = __f0;
t_22 = k_std_map_insert_484331b6_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C0(t_22)) };
}
__nm_Tstrata_types_Result_ff7d1914::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_ea2749df::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_5bbe4a74_u_kbe79b0ba();
r_29 = k_strata_kernel_json_de_invalid_361be9fc_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_5bbe4a74_u_kbe79b0ba__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_5bbe4a74_u_kbe79b0ba() -> Arc<String> { __nm_konst(12829105457807049371u64, "k_strata_kernel_json_de_map_5bbe4a74_u_kbe79b0ba", k_strata_kernel_json_de_map_5bbe4a74_u_kbe79b0ba__nm_init) }

pub fn k_strata_kernel_json_de_map_6630efe6_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_5978ea5a {
let mut r_29: Tstrata_types_Result_5978ea5a;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_5978ea5a;
let mut t_12: Tstrata_types_Result_5978ea5a;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_6630efe6_u_kb6e5b320();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_5978ea5a;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5978ea5a::C0(__f0) => {
let mut v_17: Tstd_Map_8000f1a8;
let mut t_18: Tstrata_types_Result_b458f903;
let mut r_26: Tstrata_types_Result_5978ea5a;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeId;
let mut t_20: Tstrata_types_Result_e536e12a;
let mut r_24: Tstrata_types_Result_5978ea5a;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_21: Tstrata_types_ObjectTypeDef;
let mut t_22: Tstd_Map_8000f1a8;
v_21 = __f0;
t_22 = k_std_map_insert_45005843_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C0(t_22)) };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_5978ea5a::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_6630efe6_u_kf962ee8a();
r_29 = k_strata_kernel_json_de_invalid_f1baa37d_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_6630efe6_u_kf962ee8a__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_6630efe6_u_kf962ee8a() -> Arc<String> { __nm_konst(3366313497927328093u64, "k_strata_kernel_json_de_map_6630efe6_u_kf962ee8a", k_strata_kernel_json_de_map_6630efe6_u_kf962ee8a__nm_init) }

pub fn k_strata_kernel_json_de_map_6d2ffb2a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_624b555c {
let mut r_29: Tstrata_types_Result_624b555c;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_624b555c;
let mut t_12: Tstrata_types_Result_624b555c;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_6d2ffb2a_u_k64e21557();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_624b555c;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_624b555c::C0(__f0) => {
let mut v_17: Tstd_Map_b6eb4a85;
let mut t_18: Tstrata_types_Result_fda84735;
let mut r_26: Tstrata_types_Result_624b555c;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_19: Tstrata_types_FieldId;
let mut t_20: Tstrata_types_Result_db53df62;
let mut r_24: Tstrata_types_Result_624b555c;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db53df62::C0(__f0) => {
let mut v_21: Tstrata_types_UiFieldDisplay;
let mut t_22: Tstd_Map_b6eb4a85;
v_21 = __f0;
t_22 = k_std_map_insert_a04c13c6_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C0(t_22)) };
}
__nm_Tstrata_types_Result_db53df62::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_624b555c::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_6d2ffb2a_u_k2e53c44a();
r_29 = k_strata_kernel_json_de_invalid_7190ce5e_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_6d2ffb2a_u_k2e53c44a__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_6d2ffb2a_u_k2e53c44a() -> Arc<String> { __nm_konst(8750990526940551290u64, "k_strata_kernel_json_de_map_6d2ffb2a_u_k2e53c44a", k_strata_kernel_json_de_map_6d2ffb2a_u_k2e53c44a__nm_init) }

pub fn k_strata_kernel_json_de_map_70f2d6a0(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>> { k_strata_kernel_json_de_map_70f2d6a0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>) };
}

fn k_strata_kernel_json_de_map_70f2d6a0_kc458ae26__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_kc458ae26() -> Arc<String> { __nm_konst(14812012861811218107u64, "k_strata_kernel_json_de_map_70f2d6a0_kc458ae26", k_strata_kernel_json_de_map_70f2d6a0_kc458ae26__nm_init) }

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_0(mut cp_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69> { k_strata_kernel_json_de_map_70f2d6a0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>) };
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_1(mut cp_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6d27ba69 { k_strata_kernel_json_de_map_70f2d6a0_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>) };
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_2(mut cp_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut cp_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69 {
let mut r_35: Tstrata_types_Result_6d27ba69;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_14: Tstrata_types_Result_6d27ba69;
let mut t_15: Tstrata_types_Result_6d27ba69;
let mut t_17: u64;
let mut t_18: u64;
v_12 = __f0.clone();
t_13 = k_std_map_entries_cdcfb600(v_12);
t_14 = k_strata_kernel_json_de_map_70f2d6a0_kf8865306();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_16: Tstd_Tuple2_10f8778a;
let mut r_34: Tstrata_types_Result_6d27ba69;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_20: Tstd_Map_f7883c28;
let mut t_22: Tstrata_types_Result_bf59562b;
let mut r_32: Tstrata_types_Result_6d27ba69;
v_20 = __f0;
t_22 = (&*(cp_21.clone()))(t_16.f_0);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_23: Arc<String>;
let mut t_25: Tstrata_types_Result_bf59562b;
let mut r_30: Tstrata_types_Result_6d27ba69;
v_23 = __f0;
t_25 = (&*(cp_24.clone()))(t_16.f_1);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_26: Arc<String>;
let mut t_28: Tstd_Map_f7883c28;
v_26 = __f0;
t_28 = k_std_map_insert_4382fd7b_u(cp_27.clone(), v_20, v_23, v_26);
r_30 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C0(t_28)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_34;
t_17 = (t_17).wrapping_add(1u64);
}
r_35 = t_15;
}
_ => {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_json_de_map_70f2d6a0_kc458ae26();
r_35 = k_strata_kernel_json_de_invalid_185c8a46_u(a0, t_3);
}
}
}
return r_35;
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69 {
let mut r_29: Tstrata_types_Result_6d27ba69;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_6d27ba69;
let mut t_12: Tstrata_types_Result_6d27ba69;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_70f2d6a0_u_kb1f79df5();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_6d27ba69;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_17: Tstd_Map_f7883c28;
let mut t_18: Tstrata_types_Result_bf59562b;
let mut r_26: Tstrata_types_Result_6d27ba69;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_bf59562b;
let mut r_24: Tstrata_types_Result_6d27ba69;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: Tstd_Map_f7883c28;
v_21 = __f0;
t_22 = k_std_map_insert_4382fd7b_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C0(t_22)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_70f2d6a0_u_kab1cc619();
r_29 = k_strata_kernel_json_de_invalid_185c8a46_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_70f2d6a0_u_kab1cc619__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_u_kab1cc619() -> Arc<String> { __nm_konst(14069770529056339948u64, "k_strata_kernel_json_de_map_70f2d6a0_u_kab1cc619", k_strata_kernel_json_de_map_70f2d6a0_u_kab1cc619__nm_init) }

pub fn k_strata_kernel_json_de_map_795c71b3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_1ad2654c {
let mut r_29: Tstrata_types_Result_1ad2654c;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_1ad2654c;
let mut t_12: Tstrata_types_Result_1ad2654c;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_795c71b3_u_k769ee95f();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_1ad2654c;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1ad2654c::C0(__f0) => {
let mut v_17: Tstd_Map_c971934e;
let mut t_18: Tstrata_types_Result_d86628b4;
let mut r_26: Tstrata_types_Result_1ad2654c;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d86628b4::C0(__f0) => {
let mut v_19: Tstrata_types_WorkflowId;
let mut t_20: Tstrata_types_Result_6d293c10;
let mut r_24: Tstrata_types_Result_1ad2654c;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d293c10::C0(__f0) => {
let mut v_21: Tstrata_types_WorkflowDef;
let mut t_22: Tstd_Map_c971934e;
v_21 = __f0;
t_22 = k_std_map_insert_55485417_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C0(t_22)) };
}
__nm_Tstrata_types_Result_6d293c10::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_d86628b4::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_1ad2654c::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_795c71b3_u_kc48e4174();
r_29 = k_strata_kernel_json_de_invalid_074bd046_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_795c71b3_u_kc48e4174__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_795c71b3_u_kc48e4174() -> Arc<String> { __nm_konst(8160984636214506179u64, "k_strata_kernel_json_de_map_795c71b3_u_kc48e4174", k_strata_kernel_json_de_map_795c71b3_u_kc48e4174__nm_init) }

pub fn k_strata_kernel_json_de_map_87a22831_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_25655588 {
let mut r_29: Tstrata_types_Result_25655588;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_25655588;
let mut t_12: Tstrata_types_Result_25655588;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_87a22831_u_kacf7b2a5();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_25655588;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_17: Tstd_Map_32c06dab;
let mut t_18: Tstrata_types_Result_fda84735;
let mut r_26: Tstrata_types_Result_25655588;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_19: Tstrata_types_FieldId;
let mut t_20: Tstrata_types_Result_b40d4cc9;
let mut r_24: Tstrata_types_Result_25655588;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b40d4cc9::C0(__f0) => {
let mut v_21: Tstrata_types_FieldDef;
let mut t_22: Tstd_Map_32c06dab;
v_21 = __f0;
t_22 = k_std_map_insert_26864234_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C0(t_22)) };
}
__nm_Tstrata_types_Result_b40d4cc9::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_87a22831_u_k469e4381();
r_29 = k_strata_kernel_json_de_invalid_fafbb341_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_87a22831_u_k469e4381__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_87a22831_u_k469e4381() -> Arc<String> { __nm_konst(12844251665018904239u64, "k_strata_kernel_json_de_map_87a22831_u_k469e4381", k_strata_kernel_json_de_map_87a22831_u_k469e4381__nm_init) }

pub fn k_strata_kernel_json_de_map_b6127643_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_edba7f23 {
let mut r_29: Tstrata_types_Result_edba7f23;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_edba7f23;
let mut t_12: Tstrata_types_Result_edba7f23;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_b6127643_u_ka41bbcb7();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_edba7f23;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edba7f23::C0(__f0) => {
let mut v_17: Tstd_Map_2cf67cf9;
let mut t_18: Tstrata_types_Result_8e211b41;
let mut r_26: Tstrata_types_Result_edba7f23;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_19: Tstrata_types_ViewId;
let mut t_20: Tstrata_types_Result_cc5ebdc6;
let mut r_24: Tstrata_types_Result_edba7f23;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cc5ebdc6::C0(__f0) => {
let mut v_21: Tstrata_types_ViewDef;
let mut t_22: Tstd_Map_2cf67cf9;
v_21 = __f0;
t_22 = k_std_map_insert_7a2e7165_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C0(t_22)) };
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_edba7f23::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_b6127643_u_k4362df2b();
r_29 = k_strata_kernel_json_de_invalid_c0491e5f_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_b6127643_u_k4362df2b__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_b6127643_u_k4362df2b() -> Arc<String> { __nm_konst(13715574719288443060u64, "k_strata_kernel_json_de_map_b6127643_u_k4362df2b", k_strata_kernel_json_de_map_b6127643_u_k4362df2b__nm_init) }

pub fn k_strata_kernel_json_de_map_beecb78c_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_3a87f471>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1bb7cfa0>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_db3949fc {
let mut r_29: Tstrata_types_Result_db3949fc;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_db3949fc;
let mut t_12: Tstrata_types_Result_db3949fc;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_beecb78c_u_kfa64daa6();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_db3949fc;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
let mut v_17: Tstd_Map_24ea284f;
let mut t_18: Tstrata_types_Result_3a87f471;
let mut r_26: Tstrata_types_Result_db3949fc;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3a87f471::C0(__f0) => {
let mut v_19: Tstrata_types_StepName;
let mut t_20: Tstrata_types_Result_1bb7cfa0;
let mut r_24: Tstrata_types_Result_db3949fc;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1bb7cfa0::C0(__f0) => {
let mut v_21: Tstrata_types_AutomationStepDef;
let mut t_22: Tstd_Map_24ea284f;
v_21 = __f0;
t_22 = k_std_map_insert_98859d7c_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_22)) };
}
__nm_Tstrata_types_Result_1bb7cfa0::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_3a87f471::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_beecb78c_u_k644cbb2f();
r_29 = k_strata_kernel_json_de_invalid_c1142074_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_beecb78c_u_k644cbb2f__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_beecb78c_u_k644cbb2f() -> Arc<String> { __nm_konst(5023819017075967077u64, "k_strata_kernel_json_de_map_beecb78c_u_k644cbb2f", k_strata_kernel_json_de_map_beecb78c_u_k644cbb2f__nm_init) }

pub fn k_strata_kernel_json_de_map_bf08baea_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_af50785b {
let mut r_29: Tstrata_types_Result_af50785b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_af50785b;
let mut t_12: Tstrata_types_Result_af50785b;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_bf08baea_u_k97d5b20e();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_af50785b;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af50785b::C0(__f0) => {
let mut v_17: Tstd_Map_d57eb5a3;
let mut t_18: Tstrata_types_Result_165047e6;
let mut r_26: Tstrata_types_Result_af50785b;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_19: Tstrata_types_RoleId;
let mut t_20: Tstrata_types_Result_02d8adfa;
let mut r_24: Tstrata_types_Result_af50785b;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_02d8adfa::C0(__f0) => {
let mut v_21: Tstrata_types_RoleDef;
let mut t_22: Tstd_Map_d57eb5a3;
v_21 = __f0;
t_22 = k_std_map_insert_db10e161_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C0(t_22)) };
}
__nm_Tstrata_types_Result_02d8adfa::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_af50785b::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_bf08baea_u_kcf059878();
r_29 = k_strata_kernel_json_de_invalid_1980a049_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_bf08baea_u_kcf059878__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_bf08baea_u_kcf059878() -> Arc<String> { __nm_konst(8848180522491170464u64, "k_strata_kernel_json_de_map_bf08baea_u_kcf059878", k_strata_kernel_json_de_map_bf08baea_u_kcf059878__nm_init) }

pub fn k_strata_kernel_json_de_map_c23f7c16_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_db0b5a61 {
let mut r_29: Tstrata_types_Result_db0b5a61;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_db0b5a61;
let mut t_12: Tstrata_types_Result_db0b5a61;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_c23f7c16_u_k7a2fe06d();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_db0b5a61;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db0b5a61::C0(__f0) => {
let mut v_17: Tstd_Map_c09b7cca;
let mut t_18: Tstrata_types_Result_5d158359;
let mut r_26: Tstrata_types_Result_db0b5a61;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_19: Tstrata_types_PolicyId;
let mut t_20: Tstrata_types_Result_cb6346e9;
let mut r_24: Tstrata_types_Result_db0b5a61;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb6346e9::C0(__f0) => {
let mut v_21: Tstrata_types_PolicyDef;
let mut t_22: Tstd_Map_c09b7cca;
v_21 = __f0;
t_22 = k_std_map_insert_aa836071_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C0(t_22)) };
}
__nm_Tstrata_types_Result_cb6346e9::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_db0b5a61::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_c23f7c16_u_k02fa0a80();
r_29 = k_strata_kernel_json_de_invalid_c91d6665_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_c23f7c16_u_k02fa0a80__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_c23f7c16_u_k02fa0a80() -> Arc<String> { __nm_konst(544247615126708690u64, "k_strata_kernel_json_de_map_c23f7c16_u_k02fa0a80", k_strata_kernel_json_de_map_c23f7c16_u_k02fa0a80__nm_init) }

pub fn k_strata_kernel_json_de_map_d0de35a2(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>> { k_strata_kernel_json_de_map_d0de35a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>) };
}

fn k_strata_kernel_json_de_map_d0de35a2_kcf35ffc7__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_d0de35a2_kcf35ffc7() -> Arc<String> { __nm_konst(15345862735761740510u64, "k_strata_kernel_json_de_map_d0de35a2_kcf35ffc7", k_strata_kernel_json_de_map_d0de35a2_kcf35ffc7__nm_init) }

pub fn k_strata_kernel_json_de_map_d0de35a2_l_0(mut cp_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7> { k_strata_kernel_json_de_map_d0de35a2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>) };
}

pub fn k_strata_kernel_json_de_map_d0de35a2_l_1(mut cp_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_100025a7 { k_strata_kernel_json_de_map_d0de35a2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>) };
}

pub fn k_strata_kernel_json_de_map_d0de35a2_l_2(mut cp_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>, mut cp_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_100025a7 {
let mut r_35: Tstrata_types_Result_100025a7;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_14: Tstrata_types_Result_100025a7;
let mut t_15: Tstrata_types_Result_100025a7;
let mut t_17: u64;
let mut t_18: u64;
v_12 = __f0.clone();
t_13 = k_std_map_entries_cdcfb600(v_12);
t_14 = k_strata_kernel_json_de_map_d0de35a2_kf8fee27a();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_16: Tstd_Tuple2_10f8778a;
let mut r_34: Tstrata_types_Result_100025a7;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_100025a7::C0(__f0) => {
let mut v_20: Tstd_Map_cca7c101;
let mut t_22: Tstrata_types_Result_bf59562b;
let mut r_32: Tstrata_types_Result_100025a7;
v_20 = __f0;
t_22 = (&*(cp_21.clone()))(t_16.f_0);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_23: Arc<String>;
let mut t_25: Tstrata_types_Result_81c9a660;
let mut r_30: Tstrata_types_Result_100025a7;
v_23 = __f0;
t_25 = (&*(cp_24.clone()))(t_16.f_1);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_81c9a660::C0(__f0) => {
let mut v_26: Tstrata_types_RowMark;
let mut t_28: Tstd_Map_cca7c101;
v_26 = __f0;
t_28 = k_std_map_insert_182e4354_u(cp_27.clone(), v_20, v_23, v_26);
r_30 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C0(t_28)) };
}
__nm_Tstrata_types_Result_81c9a660::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_100025a7::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_34;
t_17 = (t_17).wrapping_add(1u64);
}
r_35 = t_15;
}
_ => {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_json_de_map_d0de35a2_kcf35ffc7();
r_35 = k_strata_kernel_json_de_invalid_28564956_u(a0, t_3);
}
}
}
return r_35;
}

pub fn k_strata_kernel_json_de_map_d59d9a25(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>> { k_strata_kernel_json_de_map_d59d9a25_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>) };
}

fn k_strata_kernel_json_de_map_d59d9a25_k8bd86ea4__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_d59d9a25_k8bd86ea4() -> Arc<String> { __nm_konst(11110845537411069315u64, "k_strata_kernel_json_de_map_d59d9a25_k8bd86ea4", k_strata_kernel_json_de_map_d59d9a25_k8bd86ea4__nm_init) }

pub fn k_strata_kernel_json_de_map_d59d9a25_l_0(mut cp_38: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00> { k_strata_kernel_json_de_map_d59d9a25_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>) };
}

pub fn k_strata_kernel_json_de_map_d59d9a25_l_1(mut cp_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut cp_37: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_2e8e7d00 { k_strata_kernel_json_de_map_d59d9a25_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>) };
}

pub fn k_strata_kernel_json_de_map_d59d9a25_l_2(mut cp_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut cp_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>, mut cp_27: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00 {
let mut r_35: Tstrata_types_Result_2e8e7d00;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_14: Tstrata_types_Result_2e8e7d00;
let mut t_15: Tstrata_types_Result_2e8e7d00;
let mut t_17: u64;
let mut t_18: u64;
v_12 = __f0.clone();
t_13 = k_std_map_entries_cdcfb600(v_12);
t_14 = k_strata_kernel_json_de_map_d59d9a25_k6ca36dcb();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_16: Tstd_Tuple2_10f8778a;
let mut r_34: Tstrata_types_Result_2e8e7d00;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2e8e7d00::C0(__f0) => {
let mut v_20: Tstd_Map_0cc11342;
let mut t_22: Tstrata_types_Result_0b3adb3f;
let mut r_32: Tstrata_types_Result_2e8e7d00;
v_20 = __f0;
t_22 = (&*(cp_21.clone()))(t_16.f_0);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_23: Tstrata_types_ConstraintId;
let mut t_25: Tstrata_types_Result_73085862;
let mut r_30: Tstrata_types_Result_2e8e7d00;
v_23 = __f0;
t_25 = (&*(cp_24.clone()))(t_16.f_1);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73085862::C0(__f0) => {
let mut v_26: Tstrata_types_UniqueDef;
let mut t_28: Tstd_Map_0cc11342;
v_26 = __f0;
t_28 = k_std_map_insert_15326956_u(cp_27.clone(), v_20, v_23, v_26);
r_30 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C0(t_28)) };
}
__nm_Tstrata_types_Result_73085862::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_2e8e7d00::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_34;
t_17 = (t_17).wrapping_add(1u64);
}
r_35 = t_15;
}
_ => {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_json_de_map_d59d9a25_k8bd86ea4();
r_35 = k_strata_kernel_json_de_invalid_45014c48_u(a0, t_3);
}
}
}
return r_35;
}

pub fn k_strata_kernel_json_de_map_eb6f7020_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_9fde56c7 {
let mut r_29: Tstrata_types_Result_9fde56c7;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstrata_types_Result_9fde56c7;
let mut t_12: Tstrata_types_Result_9fde56c7;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0.clone();
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_kernel_json_de_map_eb6f7020_u_k49e45a31();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_28: Tstrata_types_Result_9fde56c7;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_17: Tstd_Map_fbadeb07;
let mut t_18: Tstrata_types_Result_bf59562b;
let mut r_26: Tstrata_types_Result_9fde56c7;
v_17 = __f0;
t_18 = (&*(a1.clone()))(t_13.f_0);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_ef75d7ff;
let mut r_24: Tstrata_types_Result_9fde56c7;
v_19 = __f0;
t_20 = (&*(a2.clone()))(t_13.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
let mut v_21: Tstrata_types_ViewSection;
let mut t_22: Tstd_Map_fbadeb07;
v_21 = __f0;
t_22 = k_std_map_insert_0e6b8331_u(a0.clone(), v_17, v_19, v_21);
r_24 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_22)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_27: Arc<String>;
v_27 = __f0;
r_28 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_28;
t_14 = (t_14).wrapping_add(1u64);
}
r_29 = t_12;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_map_eb6f7020_u_k79400dc7();
r_29 = k_strata_kernel_json_de_invalid_d4863d2c_u(a3, t_0);
}
}
}
return r_29;
}

fn k_strata_kernel_json_de_map_eb6f7020_u_k79400dc7__nm_init() -> Arc<String> {
return Arc::new(String::from("a map"));
}

pub fn k_strata_kernel_json_de_map_eb6f7020_u_k79400dc7() -> Arc<String> { __nm_konst(6830986872057795217u64, "k_strata_kernel_json_de_map_eb6f7020_u_k79400dc7", k_strata_kernel_json_de_map_eb6f7020_u_k79400dc7__nm_init) }

pub fn k_strata_kernel_json_de_set_303c93ac_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_2a77e3f6 {
let mut t_0: Tstrata_types_Result_bae4eb4a;
let mut r_4: Tstrata_types_Result_2a77e3f6;
t_0 = k_strata_kernel_json_de_array_3146d2bc_u(a1, a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bae4eb4a::C0(__f0) => {
let mut v_1: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_2: Tstd_Set_ce3f58bf;
v_1 = __f0;
t_2 = k_std_set_of_array_99987ac5_u(a0, v_1);
r_4 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C0(t_2)) };
}
__nm_Tstrata_types_Result_bae4eb4a::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_str_172dcb3a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bf59562b {
let mut r_10: Tstrata_types_Result_bf59562b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_10 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_5)) };
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_0);
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init() -> Arc<String> {
return Arc::new(String::from("a string"));
}

pub fn k_strata_kernel_json_de_str_172dcb3a_k56f74746() -> Arc<String> { __nm_konst(2434009307693942619u64, "k_strata_kernel_json_de_str_172dcb3a_k56f74746", k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init) }

pub fn k_strata_kernel_json_de_u32_8630af84(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_248e2173 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Tstrata_types_Result_c9d0406d;
let mut r_7: Tstrata_types_Result_248e2173;
t_0 = k_strata_kernel_json_de_u32_8630af84_k09d73cd0();
t_1 = Big::S(0i64);
t_2 = Big::S(4294967295i64);
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_4: Big;
let mut t_5: u32;
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u32", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as u32);
r_7 = Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_u32_8630af84_k09d73cd0__nm_init() -> Arc<String> {
return Arc::new(String::from("u32"));
}

pub fn k_strata_kernel_json_de_u32_8630af84_k09d73cd0() -> Arc<String> { __nm_konst(1019041173932659474u64, "k_strata_kernel_json_de_u32_8630af84_k09d73cd0", k_strata_kernel_json_de_u32_8630af84_k09d73cd0__nm_init) }

pub fn k_strata_kernel_json_de_u64_9b9d55e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Tstrata_types_Result_c9d0406d;
let mut r_7: Tstrata_types_Result_e6c1e447;
t_0 = k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc();
t_1 = Big::S(0i64);
t_2 = k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99();
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_4: Big;
let mut t_5: u64;
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u64", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as u64);
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init() -> Arc<String> {
return Arc::new(String::from("u64"));
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc() -> Arc<String> { __nm_konst(3825031607750154488u64, "k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc", k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init) }

fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99() -> Big { __nm_konst(13648737306515279346u64, "k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99", k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init) }

pub fn k_strata_kernel_json_de_unexpected_c6831017(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_11: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_k63c24b64();
} else {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b();
}
r_11 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_2 = __f0;
t_3 = k_strata_kernel_json_de_unexpected_c6831017_k870735b5();
t_4 = __nm_cat(t_3, &*{v_2});
t_5 = k_strata_kernel_json_de_unexpected_c6831017_k3c55273c();
r_11 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_json_de_unexpected_c6831017_k0430f682();
t_8 = k_strata_kernel_debug_str_366768f8(v_6);
r_11 = __nm_cat(t_7, &*{t_8});
}
__nm_Tstrata_types_Json::C4(__f0) => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86();
}
__nm_Tstrata_types_Json::C5(__f0) => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_k44b67a46();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init() -> Arc<String> {
return Arc::new(String::from("string "));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682() -> Arc<String> { __nm_konst(9211717752552426670u64, "k_strata_kernel_json_de_unexpected_c6831017_k0430f682", k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init() -> Arc<String> {
return Arc::new(String::from("`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c() -> Arc<String> { __nm_konst(17363268235066852173u64, "k_strata_kernel_json_de_unexpected_c6831017_k3c55273c", k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init() -> Arc<String> {
return Arc::new(String::from("map"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46() -> Arc<String> { __nm_konst(12185511739221615340u64, "k_strata_kernel_json_de_unexpected_c6831017_k44b67a46", k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `true`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64() -> Arc<String> { __nm_konst(5657529847133680717u64, "k_strata_kernel_json_de_unexpected_c6831017_k63c24b64", k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init() -> Arc<String> {
return Arc::new(String::from("integer `"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5() -> Arc<String> { __nm_konst(9702171233208173098u64, "k_strata_kernel_json_de_unexpected_c6831017_k870735b5", k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc() -> Arc<String> { __nm_konst(2257658340238572193u64, "k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc", k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `false`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b() -> Arc<String> { __nm_konst(10319533493851956167u64, "k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b", k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86() -> Arc<String> { __nm_konst(5398152563278108852u64, "k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86", k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init) }

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut t_4: Big;
let mut t_5: u8;
let mut r_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut r_251: u8;
t_0 = Big::S(65i64);
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (__nm_ble(t_2, t_1.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_3 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_1)) as u64));
t_4 = __nm_bofu(((t_3) as u128));
t_5 = __nm_ble(t_0, t_4);
if (t_5) != 0 {
r_24 = k_strata_kernel_json_de_urn_prefix_255a88cd_o0(a0.clone());
} else {
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u8;
t_21 = Big::S(0i64);
t_22 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_23 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_21)) as u64));
r_24 = __nm_bofu(((t_23) as u128));
}
t_25 = Big::S(117i64);
t_26 = __nm_beq(r_24, t_25);
if (t_26) != 0 {
r_251 = k_strata_kernel_json_de_urn_prefix_255a88cd_o1(a0);
} else {
r_251 = 0u8;
}
return r_251;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o0(mut a0: Arc<String>) -> Big {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_20: Big;
let mut r_24: Big;
t_6 = Big::S(0i64);
t_7 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_7, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_8 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_6)) as u64));
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(90i64);
t_11 = __nm_ble(t_9, t_10);
if (t_11) != 0 {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut t_15: Big;
let mut t_16: Big;
t_12 = Big::S(0i64);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_14 = __nm_sbat(&*{a0}, ((__nm_btos(t_12)) as u64));
t_15 = __nm_bofu(((t_14) as u128));
t_16 = Big::S(32i64);
r_20 = __nm_badd(t_15, t_16);
} else {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_17.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_19 = __nm_sbat(&*{a0}, ((__nm_btos(t_17)) as u64));
r_20 = __nm_bofu(((t_19) as u128));
}
r_24 = r_20;
return r_24;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o1(mut a0: Arc<String>) -> u8 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: u8;
let mut t_31: Big;
let mut t_32: u8;
let mut r_51: Big;
let mut t_52: Big;
let mut t_53: u8;
let mut r_250: u8;
let mut r_251: u8;
t_27 = Big::S(65i64);
t_28 = Big::S(1i64);
t_29 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_30 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_28)) as u64));
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_ble(t_27, t_31);
if (t_32) != 0 {
r_51 = k_strata_kernel_json_de_urn_prefix_255a88cd_o2(a0.clone());
} else {
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: u8;
t_48 = Big::S(1i64);
t_49 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_50 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_48)) as u64));
r_51 = __nm_bofu(((t_50) as u128));
}
t_52 = Big::S(114i64);
t_53 = __nm_beq(r_51, t_52);
if (t_53) != 0 {
r_250 = k_strata_kernel_json_de_urn_prefix_255a88cd_o3(a0);
} else {
r_250 = 0u8;
}
r_251 = r_250;
return r_251;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o10(mut a0: Arc<String>) -> Big {
let mut t_141: Big;
let mut t_142: Big;
let mut t_143: u8;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: u8;
let mut r_155: Big;
let mut r_159: Big;
t_141 = Big::S(5i64);
t_142 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_141.clone(), Big::S(0i64))) | (__nm_ble(t_142, t_141.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_143 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_141)) as u64));
t_144 = __nm_bofu(((t_143) as u128));
t_145 = Big::S(90i64);
t_146 = __nm_ble(t_144, t_145);
if (t_146) != 0 {
let mut t_147: Big;
let mut t_148: Big;
let mut t_149: u8;
let mut t_150: Big;
let mut t_151: Big;
t_147 = Big::S(5i64);
t_148 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_147.clone(), Big::S(0i64))) | (__nm_ble(t_148, t_147.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_149 = __nm_sbat(&*{a0}, ((__nm_btos(t_147)) as u64));
t_150 = __nm_bofu(((t_149) as u128));
t_151 = Big::S(32i64);
r_155 = __nm_badd(t_150, t_151);
} else {
let mut t_152: Big;
let mut t_153: Big;
let mut t_154: u8;
t_152 = Big::S(5i64);
t_153 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_152.clone(), Big::S(0i64))) | (__nm_ble(t_153, t_152.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_154 = __nm_sbat(&*{a0}, ((__nm_btos(t_152)) as u64));
r_155 = __nm_bofu(((t_154) as u128));
}
r_159 = r_155;
return r_159;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o11(mut a0: Arc<String>) -> u8 {
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: u8;
let mut t_166: Big;
let mut t_167: u8;
let mut r_186: Big;
let mut t_187: Big;
let mut t_188: u8;
let mut r_245: u8;
let mut r_246: u8;
t_162 = Big::S(65i64);
t_163 = Big::S(6i64);
t_164 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_163.clone(), Big::S(0i64))) | (__nm_ble(t_164, t_163.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_165 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_163)) as u64));
t_166 = __nm_bofu(((t_165) as u128));
t_167 = __nm_ble(t_162, t_166);
if (t_167) != 0 {
r_186 = k_strata_kernel_json_de_urn_prefix_255a88cd_o12(a0.clone());
} else {
let mut t_183: Big;
let mut t_184: Big;
let mut t_185: u8;
t_183 = Big::S(6i64);
t_184 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_ble(t_184, t_183.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_185 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_183)) as u64));
r_186 = __nm_bofu(((t_185) as u128));
}
t_187 = Big::S(105i64);
t_188 = __nm_beq(r_186, t_187);
if (t_188) != 0 {
r_245 = k_strata_kernel_json_de_urn_prefix_255a88cd_o13(a0);
} else {
r_245 = 0u8;
}
r_246 = r_245;
return r_246;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o12(mut a0: Arc<String>) -> Big {
let mut t_168: Big;
let mut t_169: Big;
let mut t_170: u8;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: u8;
let mut r_182: Big;
let mut r_186: Big;
t_168 = Big::S(6i64);
t_169 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_168.clone(), Big::S(0i64))) | (__nm_ble(t_169, t_168.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_170 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_168)) as u64));
t_171 = __nm_bofu(((t_170) as u128));
t_172 = Big::S(90i64);
t_173 = __nm_ble(t_171, t_172);
if (t_173) != 0 {
let mut t_174: Big;
let mut t_175: Big;
let mut t_176: u8;
let mut t_177: Big;
let mut t_178: Big;
t_174 = Big::S(6i64);
t_175 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_174.clone(), Big::S(0i64))) | (__nm_ble(t_175, t_174.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_176 = __nm_sbat(&*{a0}, ((__nm_btos(t_174)) as u64));
t_177 = __nm_bofu(((t_176) as u128));
t_178 = Big::S(32i64);
r_182 = __nm_badd(t_177, t_178);
} else {
let mut t_179: Big;
let mut t_180: Big;
let mut t_181: u8;
t_179 = Big::S(6i64);
t_180 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_179.clone(), Big::S(0i64))) | (__nm_ble(t_180, t_179.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_181 = __nm_sbat(&*{a0}, ((__nm_btos(t_179)) as u64));
r_182 = __nm_bofu(((t_181) as u128));
}
r_186 = r_182;
return r_186;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o13(mut a0: Arc<String>) -> u8 {
let mut t_189: Big;
let mut t_190: Big;
let mut t_191: Big;
let mut t_192: u8;
let mut t_193: Big;
let mut t_194: u8;
let mut r_213: Big;
let mut t_214: Big;
let mut t_215: u8;
let mut r_244: u8;
let mut r_245: u8;
t_189 = Big::S(65i64);
t_190 = Big::S(7i64);
t_191 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_190.clone(), Big::S(0i64))) | (__nm_ble(t_191, t_190.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_192 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_190)) as u64));
t_193 = __nm_bofu(((t_192) as u128));
t_194 = __nm_ble(t_189, t_193);
if (t_194) != 0 {
let mut t_195: Big;
let mut t_196: Big;
let mut t_197: u8;
let mut t_198: Big;
let mut t_199: Big;
let mut t_200: u8;
let mut r_209: Big;
t_195 = Big::S(7i64);
t_196 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_195.clone(), Big::S(0i64))) | (__nm_ble(t_196, t_195.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_197 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_195)) as u64));
t_198 = __nm_bofu(((t_197) as u128));
t_199 = Big::S(90i64);
t_200 = __nm_ble(t_198, t_199);
if (t_200) != 0 {
let mut t_201: Big;
let mut t_202: Big;
let mut t_203: u8;
let mut t_204: Big;
let mut t_205: Big;
t_201 = Big::S(7i64);
t_202 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_201.clone(), Big::S(0i64))) | (__nm_ble(t_202, t_201.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_203 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_201)) as u64));
t_204 = __nm_bofu(((t_203) as u128));
t_205 = Big::S(32i64);
r_209 = __nm_badd(t_204, t_205);
} else {
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: u8;
t_206 = Big::S(7i64);
t_207 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (__nm_ble(t_207, t_206.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_208 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_206)) as u64));
r_209 = __nm_bofu(((t_208) as u128));
}
r_213 = r_209;
} else {
let mut t_210: Big;
let mut t_211: Big;
let mut t_212: u8;
t_210 = Big::S(7i64);
t_211 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_210.clone(), Big::S(0i64))) | (__nm_ble(t_211, t_210.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_212 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_210)) as u64));
r_213 = __nm_bofu(((t_212) as u128));
}
t_214 = Big::S(100i64);
t_215 = __nm_beq(r_213, t_214);
if (t_215) != 0 {
let mut t_216: Big;
let mut t_217: Big;
let mut t_218: Big;
let mut t_219: u8;
let mut t_220: Big;
let mut t_221: u8;
let mut r_240: Big;
let mut t_241: Big;
let mut t_242: u8;
let mut r_243: u8;
t_216 = Big::S(65i64);
t_217 = Big::S(8i64);
t_218 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_217.clone(), Big::S(0i64))) | (__nm_ble(t_218, t_217.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_219 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_217)) as u64));
t_220 = __nm_bofu(((t_219) as u128));
t_221 = __nm_ble(t_216, t_220);
if (t_221) != 0 {
let mut t_222: Big;
let mut t_223: Big;
let mut t_224: u8;
let mut t_225: Big;
let mut t_226: Big;
let mut t_227: u8;
let mut r_236: Big;
t_222 = Big::S(8i64);
t_223 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_222.clone(), Big::S(0i64))) | (__nm_ble(t_223, t_222.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_224 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_222)) as u64));
t_225 = __nm_bofu(((t_224) as u128));
t_226 = Big::S(90i64);
t_227 = __nm_ble(t_225, t_226);
if (t_227) != 0 {
let mut t_228: Big;
let mut t_229: Big;
let mut t_230: u8;
let mut t_231: Big;
let mut t_232: Big;
t_228 = Big::S(8i64);
t_229 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_228.clone(), Big::S(0i64))) | (__nm_ble(t_229, t_228.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_230 = __nm_sbat(&*{a0}, ((__nm_btos(t_228)) as u64));
t_231 = __nm_bofu(((t_230) as u128));
t_232 = Big::S(32i64);
r_236 = __nm_badd(t_231, t_232);
} else {
let mut t_233: Big;
let mut t_234: Big;
let mut t_235: u8;
t_233 = Big::S(8i64);
t_234 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_233.clone(), Big::S(0i64))) | (__nm_ble(t_234, t_233.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_235 = __nm_sbat(&*{a0}, ((__nm_btos(t_233)) as u64));
r_236 = __nm_bofu(((t_235) as u128));
}
r_240 = r_236;
} else {
let mut t_237: Big;
let mut t_238: Big;
let mut t_239: u8;
t_237 = Big::S(8i64);
t_238 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_237.clone(), Big::S(0i64))) | (__nm_ble(t_238, t_237.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_239 = __nm_sbat(&*{a0}, ((__nm_btos(t_237)) as u64));
r_240 = __nm_bofu(((t_239) as u128));
}
t_241 = Big::S(58i64);
t_242 = __nm_beq(r_240, t_241);
if (t_242) != 0 {
r_243 = 1u8;
} else {
r_243 = 0u8;
}
r_244 = r_243;
} else {
r_244 = 0u8;
}
r_245 = r_244;
return r_245;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o2(mut a0: Arc<String>) -> Big {
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut r_47: Big;
let mut r_51: Big;
t_33 = Big::S(1i64);
t_34 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_35 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_33)) as u64));
t_36 = __nm_bofu(((t_35) as u128));
t_37 = Big::S(90i64);
t_38 = __nm_ble(t_36, t_37);
if (t_38) != 0 {
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u8;
let mut t_42: Big;
let mut t_43: Big;
t_39 = Big::S(1i64);
t_40 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_41 = __nm_sbat(&*{a0}, ((__nm_btos(t_39)) as u64));
t_42 = __nm_bofu(((t_41) as u128));
t_43 = Big::S(32i64);
r_47 = __nm_badd(t_42, t_43);
} else {
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: u8;
t_44 = Big::S(1i64);
t_45 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_46 = __nm_sbat(&*{a0}, ((__nm_btos(t_44)) as u64));
r_47 = __nm_bofu(((t_46) as u128));
}
r_51 = r_47;
return r_51;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o3(mut a0: Arc<String>) -> u8 {
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: u8;
let mut t_58: Big;
let mut t_59: u8;
let mut r_78: Big;
let mut t_79: Big;
let mut t_80: u8;
let mut r_249: u8;
let mut r_250: u8;
t_54 = Big::S(65i64);
t_55 = Big::S(2i64);
t_56 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_55.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_57 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_55)) as u64));
t_58 = __nm_bofu(((t_57) as u128));
t_59 = __nm_ble(t_54, t_58);
if (t_59) != 0 {
r_78 = k_strata_kernel_json_de_urn_prefix_255a88cd_o4(a0.clone());
} else {
let mut t_75: Big;
let mut t_76: Big;
let mut t_77: u8;
t_75 = Big::S(2i64);
t_76 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_ble(t_76, t_75.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_77 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_75)) as u64));
r_78 = __nm_bofu(((t_77) as u128));
}
t_79 = Big::S(110i64);
t_80 = __nm_beq(r_78, t_79);
if (t_80) != 0 {
r_249 = k_strata_kernel_json_de_urn_prefix_255a88cd_o5(a0);
} else {
r_249 = 0u8;
}
r_250 = r_249;
return r_250;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o4(mut a0: Arc<String>) -> Big {
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: u8;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: u8;
let mut r_74: Big;
let mut r_78: Big;
t_60 = Big::S(2i64);
t_61 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_62 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_60)) as u64));
t_63 = __nm_bofu(((t_62) as u128));
t_64 = Big::S(90i64);
t_65 = __nm_ble(t_63, t_64);
if (t_65) != 0 {
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: u8;
let mut t_69: Big;
let mut t_70: Big;
t_66 = Big::S(2i64);
t_67 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_68 = __nm_sbat(&*{a0}, ((__nm_btos(t_66)) as u64));
t_69 = __nm_bofu(((t_68) as u128));
t_70 = Big::S(32i64);
r_74 = __nm_badd(t_69, t_70);
} else {
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u8;
t_71 = Big::S(2i64);
t_72 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_73 = __nm_sbat(&*{a0}, ((__nm_btos(t_71)) as u64));
r_74 = __nm_bofu(((t_73) as u128));
}
r_78 = r_74;
return r_78;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o5(mut a0: Arc<String>) -> u8 {
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
let mut t_84: u8;
let mut t_85: Big;
let mut t_86: u8;
let mut r_105: Big;
let mut t_106: Big;
let mut t_107: u8;
let mut r_248: u8;
let mut r_249: u8;
t_81 = Big::S(65i64);
t_82 = Big::S(3i64);
t_83 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (__nm_ble(t_83, t_82.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_84 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_82)) as u64));
t_85 = __nm_bofu(((t_84) as u128));
t_86 = __nm_ble(t_81, t_85);
if (t_86) != 0 {
r_105 = k_strata_kernel_json_de_urn_prefix_255a88cd_o6(a0.clone());
} else {
let mut t_102: Big;
let mut t_103: Big;
let mut t_104: u8;
t_102 = Big::S(3i64);
t_103 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_102.clone(), Big::S(0i64))) | (__nm_ble(t_103, t_102.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_104 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_102)) as u64));
r_105 = __nm_bofu(((t_104) as u128));
}
t_106 = Big::S(58i64);
t_107 = __nm_beq(r_105, t_106);
if (t_107) != 0 {
r_248 = k_strata_kernel_json_de_urn_prefix_255a88cd_o7(a0);
} else {
r_248 = 0u8;
}
r_249 = r_248;
return r_249;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o6(mut a0: Arc<String>) -> Big {
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: u8;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: u8;
let mut r_101: Big;
let mut r_105: Big;
t_87 = Big::S(3i64);
t_88 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_89 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_87)) as u64));
t_90 = __nm_bofu(((t_89) as u128));
t_91 = Big::S(90i64);
t_92 = __nm_ble(t_90, t_91);
if (t_92) != 0 {
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: u8;
let mut t_96: Big;
let mut t_97: Big;
t_93 = Big::S(3i64);
t_94 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_95 = __nm_sbat(&*{a0}, ((__nm_btos(t_93)) as u64));
t_96 = __nm_bofu(((t_95) as u128));
t_97 = Big::S(32i64);
r_101 = __nm_badd(t_96, t_97);
} else {
let mut t_98: Big;
let mut t_99: Big;
let mut t_100: u8;
t_98 = Big::S(3i64);
t_99 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_ble(t_99, t_98.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_100 = __nm_sbat(&*{a0}, ((__nm_btos(t_98)) as u64));
r_101 = __nm_bofu(((t_100) as u128));
}
r_105 = r_101;
return r_105;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o7(mut a0: Arc<String>) -> u8 {
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: u8;
let mut t_112: Big;
let mut t_113: u8;
let mut r_132: Big;
let mut t_133: Big;
let mut t_134: u8;
let mut r_247: u8;
let mut r_248: u8;
t_108 = Big::S(65i64);
t_109 = Big::S(4i64);
t_110 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_111 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_109)) as u64));
t_112 = __nm_bofu(((t_111) as u128));
t_113 = __nm_ble(t_108, t_112);
if (t_113) != 0 {
r_132 = k_strata_kernel_json_de_urn_prefix_255a88cd_o8(a0.clone());
} else {
let mut t_129: Big;
let mut t_130: Big;
let mut t_131: u8;
t_129 = Big::S(4i64);
t_130 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_129.clone(), Big::S(0i64))) | (__nm_ble(t_130, t_129.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_131 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_129)) as u64));
r_132 = __nm_bofu(((t_131) as u128));
}
t_133 = Big::S(117i64);
t_134 = __nm_beq(r_132, t_133);
if (t_134) != 0 {
r_247 = k_strata_kernel_json_de_urn_prefix_255a88cd_o9(a0);
} else {
r_247 = 0u8;
}
r_248 = r_247;
return r_248;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o8(mut a0: Arc<String>) -> Big {
let mut t_114: Big;
let mut t_115: Big;
let mut t_116: u8;
let mut t_117: Big;
let mut t_118: Big;
let mut t_119: u8;
let mut r_128: Big;
let mut r_132: Big;
t_114 = Big::S(4i64);
t_115 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_114.clone(), Big::S(0i64))) | (__nm_ble(t_115, t_114.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_116 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_114)) as u64));
t_117 = __nm_bofu(((t_116) as u128));
t_118 = Big::S(90i64);
t_119 = __nm_ble(t_117, t_118);
if (t_119) != 0 {
let mut t_120: Big;
let mut t_121: Big;
let mut t_122: u8;
let mut t_123: Big;
let mut t_124: Big;
t_120 = Big::S(4i64);
t_121 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_120.clone(), Big::S(0i64))) | (__nm_ble(t_121, t_120.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_122 = __nm_sbat(&*{a0}, ((__nm_btos(t_120)) as u64));
t_123 = __nm_bofu(((t_122) as u128));
t_124 = Big::S(32i64);
r_128 = __nm_badd(t_123, t_124);
} else {
let mut t_125: Big;
let mut t_126: Big;
let mut t_127: u8;
t_125 = Big::S(4i64);
t_126 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_125.clone(), Big::S(0i64))) | (__nm_ble(t_126, t_125.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_127 = __nm_sbat(&*{a0}, ((__nm_btos(t_125)) as u64));
r_128 = __nm_bofu(((t_127) as u128));
}
r_132 = r_128;
return r_132;
}

pub fn k_strata_kernel_json_de_urn_prefix_255a88cd_o9(mut a0: Arc<String>) -> u8 {
let mut t_135: Big;
let mut t_136: Big;
let mut t_137: Big;
let mut t_138: u8;
let mut t_139: Big;
let mut t_140: u8;
let mut r_159: Big;
let mut t_160: Big;
let mut t_161: u8;
let mut r_246: u8;
let mut r_247: u8;
t_135 = Big::S(65i64);
t_136 = Big::S(5i64);
t_137 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_136.clone(), Big::S(0i64))) | (__nm_ble(t_137, t_136.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_138 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_136)) as u64));
t_139 = __nm_bofu(((t_138) as u128));
t_140 = __nm_ble(t_135, t_139);
if (t_140) != 0 {
r_159 = k_strata_kernel_json_de_urn_prefix_255a88cd_o10(a0.clone());
} else {
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: u8;
t_156 = Big::S(5i64);
t_157 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_156.clone(), Big::S(0i64))) | (__nm_ble(t_157, t_156.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.urn_prefix", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_158 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_156)) as u64));
r_159 = __nm_bofu(((t_158) as u128));
}
t_160 = Big::S(117i64);
t_161 = __nm_beq(r_159, t_160);
if (t_161) != 0 {
r_246 = k_strata_kernel_json_de_urn_prefix_255a88cd_o11(a0);
} else {
r_246 = 0u8;
}
r_247 = r_246;
return r_247;
}

pub fn k_strata_kernel_json_de_uuid36_2cac683c(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_51: u8;
let mut r_53: Tstd_Option_ac72a09a;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(36i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_50: u8;
t_3 = Big::S(8i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid36", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_3)) as u64));
t_6 = __nm_bofu(((t_5) as u128));
t_7 = Big::S(45i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_49: u8;
t_9 = Big::S(13i64);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid36", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_11 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_9)) as u64));
t_12 = __nm_bofu(((t_11) as u128));
t_13 = Big::S(45i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_48: u8;
t_15 = Big::S(18i64);
t_16 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid36", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_17 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_15)) as u64));
t_18 = __nm_bofu(((t_17) as u128));
t_19 = Big::S(45i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u8;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut r_47: u8;
t_21 = Big::S(23i64);
t_22 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid36", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_23 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_21)) as u64));
t_24 = __nm_bofu(((t_23) as u128));
t_25 = Big::S(45i64);
t_26 = __nm_beq(t_24, t_25);
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut r_46: u8;
t_27 = Big::S(0i64);
t_28 = Big::S(8i64);
t_29 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_27, t_28);
if (t_29) != 0 {
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut r_45: u8;
t_30 = Big::S(9i64);
t_31 = Big::S(13i64);
t_32 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_30, t_31);
if (t_32) != 0 {
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_44: u8;
t_33 = Big::S(14i64);
t_34 = Big::S(18i64);
t_35 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_33, t_34);
if (t_35) != 0 {
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut r_43: u8;
t_36 = Big::S(19i64);
t_37 = Big::S(23i64);
t_38 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_36, t_37);
if (t_38) != 0 {
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u8;
let mut r_42: u8;
t_39 = Big::S(24i64);
t_40 = Big::S(36i64);
t_41 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_39, t_40);
if (t_41) != 0 {
r_42 = 1u8;
} else {
r_42 = 0u8;
}
r_43 = r_42;
} else {
r_43 = 0u8;
}
r_44 = r_43;
} else {
r_44 = 0u8;
}
r_45 = r_44;
} else {
r_45 = 0u8;
}
r_46 = r_45;
} else {
r_46 = 0u8;
}
r_47 = r_46;
} else {
r_47 = 0u8;
}
r_48 = r_47;
} else {
r_48 = 0u8;
}
r_49 = r_48;
} else {
r_49 = 0u8;
}
r_50 = r_49;
} else {
r_50 = 0u8;
}
r_51 = r_50;
} else {
r_51 = 0u8;
}
if (r_51) != 0 {
let mut t_52: Arc<String>;
t_52 = k_std_str_lower_ascii_e68674d5(a0);
r_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_52)) };
} else {
r_53 = k_strata_kernel_json_de_uuid36_2cac683c_kfd1fb1b1();
}
return r_53;
}

fn k_strata_kernel_json_de_uuid36_2cac683c_kfd1fb1b1__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_json_de_uuid36_2cac683c_kfd1fb1b1() -> Tstd_Option_ac72a09a { __nm_konst(8431337450524910680u64, "k_strata_kernel_json_de_uuid36_2cac683c_kfd1fb1b1", k_strata_kernel_json_de_uuid36_2cac683c_kfd1fb1b1__nm_init) }

pub fn k_strata_kernel_json_de_uuid_err_89742357_u(mut a0: Arc<String>, mut a1: Big) -> Arc<String> {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_186: Arc<String>;
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(x_0.clone(), t_1);
if (t_2) != 0 {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
t_3 = k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4();
t_4 = __nm_bdec(x_0);
r_186 = __nm_cat(t_3, &*{t_4});
} else {
r_186 = k_strata_kernel_json_de_uuid_err_89742357_u_o0(x_0, a1, a0);
}
return r_186;
}

fn k_strata_kernel_json_de_uuid_err_89742357_u_k311ee479__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group length in group 1: expected 4, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_k311ee479() -> Arc<String> { __nm_konst(11973528381029202537u64, "k_strata_kernel_json_de_uuid_err_89742357_u_k311ee479", k_strata_kernel_json_de_uuid_err_89742357_u_k311ee479__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f() -> Arc<Vec<Big>> { __nm_konst(2671177947700419460u64, "k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f", k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_k5e6c5746__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group count: expected 5, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_k5e6c5746() -> Arc<String> { __nm_konst(2325405956300203560u64, "k_strata_kernel_json_de_uuid_err_89742357_u_k5e6c5746", k_strata_kernel_json_de_uuid_err_89742357_u_k5e6c5746__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_k74234a08__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group length in group 4: expected 12, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_k74234a08() -> Arc<String> { __nm_konst(665706164045866627u64, "k_strata_kernel_json_de_uuid_err_89742357_u_k74234a08", k_strata_kernel_json_de_uuid_err_89742357_u_k74234a08__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_ka226d832__nm_init() -> Arc<String> {
return Arc::new(String::from("` at "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_ka226d832() -> Arc<String> { __nm_konst(3564892497345720708u64, "k_strata_kernel_json_de_uuid_err_89742357_u_ka226d832", k_strata_kernel_json_de_uuid_err_89742357_u_ka226d832__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length: found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4() -> Arc<String> { __nm_konst(714791479516268092u64, "k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4", k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_kd3da1514__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group length in group 3: expected 4, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_kd3da1514() -> Arc<String> { __nm_konst(3453109057574885284u64, "k_strata_kernel_json_de_uuid_err_89742357_u_kd3da1514", k_strata_kernel_json_de_uuid_err_89742357_u_kd3da1514__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_kda875c35__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group length in group 2: expected 4, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_kda875c35() -> Arc<String> { __nm_konst(17603295717366333121u64, "k_strata_kernel_json_de_uuid_err_89742357_u_kda875c35", k_strata_kernel_json_de_uuid_err_89742357_u_kda875c35__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_keabc534b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid character: found `"));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_keabc534b() -> Arc<String> { __nm_konst(4554359479366163901u64, "k_strata_kernel_json_de_uuid_err_89742357_u_keabc534b", k_strata_kernel_json_de_uuid_err_89742357_u_keabc534b__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_kedbb1b08__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid group length in group 0: expected 8, found "));
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_kedbb1b08() -> Arc<String> { __nm_konst(2357039309425345385u64, "k_strata_kernel_json_de_uuid_err_89742357_u_kedbb1b08", k_strata_kernel_json_de_uuid_err_89742357_u_kedbb1b08__nm_init) }

fn k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887() -> Tstd_Option_ac72a09a { __nm_konst(57541484707092000u64, "k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887", k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887__nm_init) }

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o0(mut x_0: Big, mut a1: Big, mut a0: Arc<String>) -> Arc<String> {
let mut t_5: Big;
let mut t_6: u8;
let mut r_185: Arc<String>;
let mut r_186: Arc<String>;
t_5 = Big::S(45i64);
t_6 = __nm_blt(t_5, x_0.clone());
if (t_6) != 0 {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_7 = k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4();
t_8 = __nm_bdec(x_0);
r_185 = __nm_cat(t_7, &*{t_8});
} else {
r_185 = k_strata_kernel_json_de_uuid_err_89742357_u_o1(a1, x_0, a0);
}
r_186 = r_185;
return r_186;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o1(mut a1: Big, mut x_0: Big, mut a0: Arc<String>) -> Arc<String> {
let mut t_9: Big;
let mut t_10: u8;
let mut r_27: u8;
let mut x_28: u8;
let mut r_35: u8;
let mut x_36: u8;
let mut r_38: Big;
let mut x_39: Big;
let mut r_41: Big;
let mut x_42: Big;
let mut r_44: Big;
let mut x_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: u64;
let mut x_49: Arc<String>;
let mut t_50: Arc<Vec<u32>>;
let mut t_51: Big;
let mut t_52: Arc<Vec<Big>>;
let mut t_53: Tstd_Option_ac72a09a;
let mut t_54: Big;
let mut t_55: Tstd_Tuple5_9a180838;
let mut t_56: Tstd_Tuple5_9a180838;
let mut t_58: u64;
let mut t_59: u64;
let mut x_115: Tstd_Tuple5_9a180838;
let mut r_184: Arc<String>;
let mut r_185: Arc<String>;
t_9 = Big::S(0i64);
t_10 = __nm_beq(a1.clone(), t_9);
if (t_10) != 0 {
r_27 = k_strata_kernel_json_de_uuid_err_89742357_u_o2(x_0.clone(), a0.clone());
} else {
r_27 = 0u8;
}
x_28 = r_27;
if (x_28) != 0 {
r_35 = 0u8;
} else {
let mut t_29: Big;
let mut t_30: u8;
let mut r_34: u8;
t_29 = Big::S(0i64);
t_30 = __nm_beq(a1.clone(), t_29);
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: u8;
let mut r_33: u8;
t_31 = Big::S(9i64);
t_32 = __nm_ble(t_31, x_0.clone());
if (t_32) != 0 {
r_33 = k_strata_kernel_json_de_urn_prefix_255a88cd(a0.clone());
} else {
r_33 = 0u8;
}
r_34 = r_33;
} else {
r_34 = 0u8;
}
r_35 = r_34;
}
x_36 = r_35;
if (x_28) != 0 {
r_38 = Big::S(1i64);
} else {
let mut r_37: Big;
if (x_36) != 0 {
r_37 = Big::S(9i64);
} else {
r_37 = Big::S(0i64);
}
r_38 = r_37;
}
x_39 = r_38;
if (x_28) != 0 {
let mut t_40: Big;
t_40 = Big::S(1i64);
r_41 = __nm_bsub(x_0.clone(), t_40);
} else {
r_41 = x_0.clone();
}
x_42 = r_41;
if (x_28) != 0 {
r_44 = Big::S(1i64);
} else {
let mut r_43: Big;
if (x_36) != 0 {
r_43 = Big::S(3i64);
} else {
r_43 = a1;
}
r_44 = r_43;
}
x_45 = r_44;
t_46 = __nm_bsub(x_42.clone(), x_39.clone());
t_47 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_39.clone(), Big::S(0i64))) | (((__nm_blt(t_46.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), x_39.clone())) | (__nm_blt(__nm_bsub(t_47.clone(), x_39.clone()), t_46.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_48 = (((__nm_btos(x_39.clone())) as u64)).wrapping_add(((__nm_btos(t_46.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_39.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_48)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_49 = __nm_sslice(&*{a0}, ((__nm_btos(x_39.clone())) as u64), ((__nm_btos(t_46)) as u64));
t_50 = k_std_str_chars_34ebed42(x_49);
t_51 = Big::S(0i64);
t_52 = k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f();
t_53 = k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887();
t_54 = Big::S(0i64);
t_55 = Tstd_Tuple5_9a180838 { f_0: x_45, f_1: t_51, f_2: t_52, f_3: t_53, f_4: t_54 };
t_56 = t_55;
t_58 = 0u64;
t_59 = (t_50.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.json.de.uuid_err");
let mut t_57: u32;
let mut r_114: Tstd_Tuple5_9a180838;
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = t_50[__nm_ix(t_58)].clone();
{ let __nm_s = t_56.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_114 = k_strata_kernel_json_de_uuid_err_89742357_u_o3(t_57, t_56, x_39.clone());
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_114 = t_56;
}
_ => {
__nm_trap();
}
}
}
t_56 = r_114;
t_58 = (t_58).wrapping_add(1u64);
}
x_115 = t_56;
{ let __nm_s = x_115.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_184 = k_strata_kernel_json_de_uuid_err_89742357_u_o4(x_115, x_0, x_42, x_39);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_183: Arc<String>;
v_183 = __f0.clone();
r_184 = v_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
return r_185;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o2(mut x_0: Big, mut a0: Arc<String>) -> u8 {
let mut t_11: Big;
let mut t_12: u8;
let mut r_26: u8;
let mut r_27: u8;
t_11 = Big::S(2i64);
t_12 = __nm_ble(t_11, x_0.clone());
if (t_12) != 0 {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_25: u8;
t_13 = Big::S(0i64);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_15 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_13)) as u64));
t_16 = __nm_bofu(((t_15) as u128));
t_17 = Big::S(123i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut t_23: Big;
let mut t_24: Big;
t_19 = Big::S(1i64);
t_20 = __nm_bsub(x_0, t_19);
t_21 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_22 = __nm_sbat(&*{a0}, ((__nm_btos(t_20)) as u64));
t_23 = __nm_bofu(((t_22) as u128));
t_24 = Big::S(125i64);
r_25 = __nm_beq(t_23, t_24);
} else {
r_25 = 0u8;
}
r_26 = r_25;
} else {
r_26 = 0u8;
}
r_27 = r_26;
return r_27;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o3(mut t_57: u32, mut t_56: Tstd_Tuple5_9a180838, mut x_39: Big) -> Tstd_Tuple5_9a180838 {
let mut x_61: Big;
let mut t_62: Big;
let mut t_63: u8;
let mut r_70: Big;
let mut x_71: Big;
let mut t_72: Big;
let mut t_73: u8;
let mut r_87: u8;
let mut r_112: Tstd_Tuple5_9a180838;
let mut r_114: Tstd_Tuple5_9a180838;
x_61 = k_std_char_code_b1b749bb(t_57);
t_62 = Big::S(128i64);
t_63 = __nm_blt(x_61.clone(), t_62);
if (t_63) != 0 {
r_70 = Big::S(1i64);
} else {
let mut t_64: Big;
let mut t_65: u8;
let mut r_69: Big;
t_64 = Big::S(2048i64);
t_65 = __nm_blt(x_61.clone(), t_64);
if (t_65) != 0 {
r_69 = Big::S(2i64);
} else {
let mut t_66: Big;
let mut t_67: u8;
let mut r_68: Big;
t_66 = Big::S(65536i64);
t_67 = __nm_blt(x_61.clone(), t_66);
if (t_67) != 0 {
r_68 = Big::S(3i64);
} else {
r_68 = Big::S(4i64);
}
r_69 = r_68;
}
r_70 = r_69;
}
x_71 = __nm_badd(t_56.f_4.clone(), r_70);
t_72 = Big::S(48i64);
t_73 = __nm_blt(x_61.clone(), t_72);
if (t_73) != 0 {
r_87 = 0u8;
} else {
let mut t_74: Big;
let mut t_75: u8;
let mut r_86: u8;
t_74 = Big::S(57i64);
t_75 = __nm_ble(x_61.clone(), t_74);
if (t_75) != 0 {
r_86 = 1u8;
} else {
let mut t_76: Big;
let mut t_77: u8;
let mut r_85: u8;
t_76 = Big::S(65i64);
t_77 = __nm_blt(x_61.clone(), t_76);
if (t_77) != 0 {
r_85 = 0u8;
} else {
let mut t_78: Big;
let mut t_79: u8;
let mut r_84: u8;
t_78 = Big::S(70i64);
t_79 = __nm_ble(x_61.clone(), t_78);
if (t_79) != 0 {
r_84 = 1u8;
} else {
let mut t_80: Big;
let mut t_81: u8;
let mut r_83: u8;
t_80 = Big::S(97i64);
t_81 = __nm_blt(x_61.clone(), t_80);
if (t_81) != 0 {
r_83 = 0u8;
} else {
let mut t_82: Big;
t_82 = Big::S(102i64);
r_83 = __nm_ble(x_61.clone(), t_82);
}
r_84 = r_83;
}
r_85 = r_84;
}
r_86 = r_85;
}
r_87 = r_86;
}
if (r_87) != 0 {
let mut t_88: Tstd_Option_ac72a09a;
t_88 = k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887();
r_112 = Tstd_Tuple5_9a180838 { f_0: t_56.f_0, f_1: t_56.f_1, f_2: t_56.f_2, f_3: t_88, f_4: x_71 };
} else {
let mut t_89: Big;
let mut t_90: u8;
let mut r_111: Tstd_Tuple5_9a180838;
t_89 = Big::S(45i64);
t_90 = __nm_beq(x_61.clone(), t_89);
if (t_90) != 0 {
let mut t_91: Big;
let mut t_92: u8;
let mut r_93: Big;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: Big;
let mut t_97: u8;
let mut r_98: Arc<Vec<Big>>;
let mut t_99: Tstd_Option_ac72a09a;
t_91 = Big::S(0i64);
t_92 = __nm_beq(t_56.f_0.clone(), t_91);
if (t_92) != 0 {
r_93 = Big::S(2i64);
} else {
r_93 = t_56.f_0;
}
t_94 = Big::S(1i64);
t_95 = __nm_badd(t_56.f_1.clone(), t_94);
t_96 = Big::S(4i64);
t_97 = __nm_blt(t_56.f_1, t_96);
if (t_97) != 0 {
r_98 = { let mut __t = t_56.f_2; let __v = t_56.f_4; __nm_push("strata.kernel.json.de.uuid_err", &mut __t, __v); __t };
} else {
r_98 = t_56.f_2;
}
t_99 = k_strata_kernel_json_de_uuid_err_89742357_u_kf0304887();
r_111 = Tstd_Tuple5_9a180838 { f_0: r_93, f_1: t_95, f_2: r_98, f_3: t_99, f_4: x_71 };
} else {
let mut t_100: Arc<String>;
let mut t_101: Arc<Vec<Big>>;
let mut t_102: Arc<Vec<Big>>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Big;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstd_Option_ac72a09a;
t_100 = k_strata_kernel_json_de_uuid_err_89742357_u_keabc534b();
t_101 = k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f();
t_102 = { let mut __t = t_101; let __v = x_61; __nm_push("strata.kernel.json.de.uuid_err", &mut __t, __v); __t };
t_103 = k_std_unicode_encode_7dd1ca56(t_102);
t_104 = __nm_cat(t_100, &*{t_103});
t_105 = k_strata_kernel_json_de_uuid_err_89742357_u_ka226d832();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = __nm_badd(t_56.f_4, x_39);
t_108 = __nm_bdec(t_107);
t_109 = __nm_cat(t_106, &*{t_108});
t_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_109)) };
r_111 = Tstd_Tuple5_9a180838 { f_0: t_56.f_0, f_1: t_56.f_1, f_2: t_56.f_2, f_3: t_110, f_4: x_71 };
}
r_112 = r_111;
}
r_114 = r_112;
return r_114;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o4(mut x_115: Tstd_Tuple5_9a180838, mut x_0: Big, mut x_42: Big, mut x_39: Big) -> Arc<String> {
let mut t_116: Big;
let mut t_117: u8;
let mut r_182: Arc<String>;
let mut r_184: Arc<String>;
t_116 = Big::S(0i64);
t_117 = __nm_beq(x_115.f_0, t_116);
if (t_117) != 0 {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
t_118 = k_strata_kernel_json_de_uuid_err_89742357_u_kbaeb27c4();
t_119 = __nm_bdec(x_0);
r_182 = __nm_cat(t_118, &*{t_119});
} else {
let mut t_120: Big;
let mut t_121: u8;
let mut r_181: Arc<String>;
t_120 = Big::S(4i64);
t_121 = __nm_beq(x_115.f_1.clone(), t_120);
if (t_121) != 0 {
let mut t_122: Big;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: Big;
let mut t_126: u8;
let mut r_176: Arc<String>;
t_122 = Big::S(0i64);
t_123 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_122.clone(), Big::S(0i64))) | (__nm_ble(t_123, t_122.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_124 = x_115.f_2[__nm_ix(((__nm_btos(t_122)) as u64))].clone();
t_125 = Big::S(8i64);
t_126 = __nm_beq(t_124, t_125);
if (t_126) != 0 {
let mut t_127: Big;
let mut t_128: Big;
let mut t_129: Big;
let mut t_130: Big;
let mut t_131: u8;
let mut r_170: Arc<String>;
t_127 = Big::S(1i64);
t_128 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_127.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_127.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_129 = x_115.f_2[__nm_ix(((__nm_btos(t_127)) as u64))].clone();
t_130 = Big::S(13i64);
t_131 = __nm_beq(t_129, t_130);
if (t_131) != 0 {
let mut t_132: Big;
let mut t_133: Big;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u8;
let mut r_162: Arc<String>;
t_132 = Big::S(2i64);
t_133 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_132.clone(), Big::S(0i64))) | (__nm_ble(t_133, t_132.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_134 = x_115.f_2[__nm_ix(((__nm_btos(t_132)) as u64))].clone();
t_135 = Big::S(18i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
let mut t_137: Big;
let mut t_138: Big;
let mut t_139: Big;
let mut t_140: Big;
let mut t_141: u8;
let mut r_154: Arc<String>;
t_137 = Big::S(3i64);
t_138 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_ble(t_138, t_137.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_139 = x_115.f_2[__nm_ix(((__nm_btos(t_137)) as u64))].clone();
t_140 = Big::S(23i64);
t_141 = __nm_beq(t_139, t_140);
if (t_141) != 0 {
let mut t_142: Arc<String>;
let mut t_143: Big;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: Arc<String>;
t_142 = k_strata_kernel_json_de_uuid_err_89742357_u_k74234a08();
t_143 = __nm_bsub(x_42, x_39);
t_144 = Big::S(24i64);
t_145 = __nm_bsub(t_143, t_144);
t_146 = __nm_bdec(t_145);
r_154 = __nm_cat(t_142, &*{t_146});
} else {
let mut t_147: Arc<String>;
let mut t_148: Big;
let mut t_149: Big;
let mut t_150: Big;
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: Arc<String>;
t_147 = k_strata_kernel_json_de_uuid_err_89742357_u_kd3da1514();
t_148 = Big::S(3i64);
t_149 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_148.clone(), Big::S(0i64))) | (__nm_ble(t_149, t_148.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_150 = {x_115.f_2}[__nm_ix(((__nm_btos(t_148)) as u64))].clone();
t_151 = Big::S(19i64);
t_152 = __nm_bsub(t_150, t_151);
t_153 = __nm_bdec(t_152);
r_154 = __nm_cat(t_147, &*{t_153});
}
r_162 = r_154;
} else {
let mut t_155: Arc<String>;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: Big;
let mut t_161: Arc<String>;
t_155 = k_strata_kernel_json_de_uuid_err_89742357_u_kda875c35();
t_156 = Big::S(2i64);
t_157 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_156.clone(), Big::S(0i64))) | (__nm_ble(t_157, t_156.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_158 = {x_115.f_2}[__nm_ix(((__nm_btos(t_156)) as u64))].clone();
t_159 = Big::S(14i64);
t_160 = __nm_bsub(t_158, t_159);
t_161 = __nm_bdec(t_160);
r_162 = __nm_cat(t_155, &*{t_161});
}
r_170 = r_162;
} else {
let mut t_163: Arc<String>;
let mut t_164: Big;
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: Big;
let mut t_169: Arc<String>;
t_163 = k_strata_kernel_json_de_uuid_err_89742357_u_k311ee479();
t_164 = Big::S(1i64);
t_165 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_164.clone(), Big::S(0i64))) | (__nm_ble(t_165, t_164.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_166 = {x_115.f_2}[__nm_ix(((__nm_btos(t_164)) as u64))].clone();
t_167 = Big::S(9i64);
t_168 = __nm_bsub(t_166, t_167);
t_169 = __nm_bdec(t_168);
r_170 = __nm_cat(t_163, &*{t_169});
}
r_176 = r_170;
} else {
let mut t_171: Arc<String>;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: Arc<String>;
t_171 = k_strata_kernel_json_de_uuid_err_89742357_u_kedbb1b08();
t_172 = Big::S(0i64);
t_173 = __nm_bofu((((x_115.f_2.len() as u64)) as u128));
if (((__nm_blt(t_172.clone(), Big::S(0i64))) | (__nm_ble(t_173, t_172.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_174 = {x_115.f_2}[__nm_ix(((__nm_btos(t_172)) as u64))].clone();
t_175 = __nm_bdec(t_174);
r_176 = __nm_cat(t_171, &*{t_175});
}
r_181 = r_176;
} else {
let mut t_177: Arc<String>;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Arc<String>;
t_177 = k_strata_kernel_json_de_uuid_err_89742357_u_k5e6c5746();
t_178 = Big::S(1i64);
t_179 = __nm_badd(x_115.f_1, t_178);
t_180 = __nm_bdec(t_179);
r_181 = __nm_cat(t_177, &*{t_180});
}
r_182 = r_181;
}
r_184 = r_182;
return r_184;
}

pub fn k_strata_kernel_json_de_uuid_shape_9a56b3ff(mut a0: Arc<String>) -> Tstd_Tuple2_4b9ecb9a {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_42: Tstd_Tuple2_4b9ecb9a;
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(36i64);
t_2 = __nm_beq(x_0.clone(), t_1);
if (t_2) != 0 {
let mut t_3: Big;
t_3 = Big::S(2i64);
r_42 = Tstd_Tuple2_4b9ecb9a { f_0: a0, f_1: t_3 };
} else {
let mut t_4: Big;
let mut t_5: u8;
let mut r_41: Tstd_Tuple2_4b9ecb9a;
t_4 = Big::S(38i64);
t_5 = __nm_beq(x_0.clone(), t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_19: u8;
let mut r_27: Tstd_Tuple2_4b9ecb9a;
t_6 = Big::S(0i64);
t_7 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_7, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_8 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_6)) as u64));
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(123i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_18: u8;
t_12 = Big::S(37i64);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_14 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_12)) as u64));
t_15 = __nm_bofu(((t_14) as u128));
t_16 = Big::S(125i64);
t_17 = __nm_beq(t_15, t_16);
if (t_17) != 0 {
r_18 = 1u8;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
if (r_19) != 0 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u64;
let mut t_24: Arc<String>;
let mut t_25: Big;
t_20 = Big::S(1i64);
t_21 = Big::S(36i64);
t_22 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_20.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_23 = (((__nm_btos(t_20.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_24 = __nm_sslice(&*{a0}, ((__nm_btos(t_20)) as u64), ((__nm_btos(t_21)) as u64));
t_25 = Big::S(2i64);
r_27 = Tstd_Tuple2_4b9ecb9a { f_0: t_24, f_1: t_25 };
} else {
let mut t_26: Big;
t_26 = Big::S(0i64);
r_27 = Tstd_Tuple2_4b9ecb9a { f_0: a0, f_1: t_26 };
}
r_41 = r_27;
} else {
let mut t_28: Big;
let mut t_29: u8;
let mut r_40: Tstd_Tuple2_4b9ecb9a;
t_28 = Big::S(45i64);
t_29 = __nm_beq(x_0, t_28);
if (t_29) != 0 {
let mut t_30: u8;
let mut r_38: Tstd_Tuple2_4b9ecb9a;
t_30 = k_strata_kernel_json_de_urn_prefix_255a88cd(a0.clone());
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u64;
let mut t_35: Arc<String>;
let mut t_36: Big;
t_31 = Big::S(9i64);
t_32 = Big::S(36i64);
t_33 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), t_31.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), t_31.clone()), t_32.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_34 = (((__nm_btos(t_31.clone())) as u64)).wrapping_add(((__nm_btos(t_32.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_31.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_34)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_35 = __nm_sslice(&*{a0}, ((__nm_btos(t_31)) as u64), ((__nm_btos(t_32)) as u64));
t_36 = Big::S(2i64);
r_38 = Tstd_Tuple2_4b9ecb9a { f_0: t_35, f_1: t_36 };
} else {
let mut t_37: Big;
t_37 = Big::S(0i64);
r_38 = Tstd_Tuple2_4b9ecb9a { f_0: a0, f_1: t_37 };
}
r_40 = r_38;
} else {
let mut t_39: Big;
t_39 = Big::S(0i64);
r_40 = Tstd_Tuple2_4b9ecb9a { f_0: a0, f_1: t_39 };
}
r_41 = r_40;
}
r_42 = r_41;
}
return r_42;
}

pub fn k_strata_kernel_json_de_uuid_text_9a44a7b5(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_48: Tstd_Option_ac72a09a;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(32i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_43: Tstd_Option_ac72a09a;
t_3 = Big::S(0i64);
t_4 = Big::S(32i64);
t_5 = k_strata_kernel_json_de_hex_run_68d3800c_u(a0.clone(), t_3, t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u64;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: u64;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u64;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u64;
let mut t_41: Arc<String>;
let mut x_42: Arc<String>;
t_6 = Big::S(0i64);
t_7 = Big::S(8i64);
t_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_6.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_6.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_9 = (((__nm_btos(t_6.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_10 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_6)) as u64), ((__nm_btos(t_7)) as u64));
t_11 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = Big::S(8i64);
t_14 = Big::S(4i64);
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_13.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_13.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_13.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_17 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_13)) as u64), ((__nm_btos(t_14)) as u64));
t_18 = __nm_cat(t_12, &*{t_17});
t_19 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Big::S(12i64);
t_22 = Big::S(4i64);
t_23 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_21.clone()), t_22.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_24 = (((__nm_btos(t_21.clone())) as u64)).wrapping_add(((__nm_btos(t_22.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_21.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_24)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_25 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_21)) as u64), ((__nm_btos(t_22)) as u64));
t_26 = __nm_cat(t_20, &*{t_25});
t_27 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = Big::S(16i64);
t_30 = Big::S(4i64);
t_31 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_29.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_29.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_32 = (((__nm_btos(t_29.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_29.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_33 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_29)) as u64), ((__nm_btos(t_30)) as u64));
t_34 = __nm_cat(t_28, &*{t_33});
t_35 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = Big::S(20i64);
t_38 = Big::S(12i64);
t_39 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), t_37.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), t_37.clone()), t_38.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_40 = (((__nm_btos(t_37.clone())) as u64)).wrapping_add(((__nm_btos(t_38.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_37.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_41 = __nm_sslice(&*{a0}, ((__nm_btos(t_37)) as u64), ((__nm_btos(t_38)) as u64));
x_42 = __nm_cat(t_36, &*{t_41});
r_43 = k_strata_kernel_json_de_uuid36_2cac683c(x_42);
} else {
r_43 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1();
}
r_48 = r_43;
} else {
let mut t_44: Tstd_Tuple2_4b9ecb9a;
let mut t_45: Big;
let mut t_46: u8;
let mut r_47: Tstd_Option_ac72a09a;
t_44 = k_strata_kernel_json_de_uuid_shape_9a56b3ff(a0);
t_45 = Big::S(2i64);
t_46 = __nm_beq(t_44.f_1, t_45);
if (t_46) != 0 {
r_47 = k_strata_kernel_json_de_uuid36_2cac683c(t_44.f_0);
} else {
r_47 = k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1();
}
r_48 = r_47;
}
return r_48;
}

fn k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5() -> Arc<String> { __nm_konst(16000064580893045224u64, "k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5", k_strata_kernel_json_de_uuid_text_9a44a7b5_kc51693c5__nm_init) }

fn k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1() -> Tstd_Option_ac72a09a { __nm_konst(11250589575551659165u64, "k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1", k_strata_kernel_json_de_uuid_text_9a44a7b5_kecee09a1__nm_init) }

