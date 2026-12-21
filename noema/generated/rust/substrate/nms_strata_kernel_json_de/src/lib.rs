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
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_array_0fe1d799_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_68a988c6 {
let mut r_19: Tstrata_types_Result_68a988c6;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_68a988c6;
let mut t_5: Tstrata_types_Result_68a988c6;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_0fe1d799_u_k368d8d5e();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_68a988c6;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_11: Tstrata_types_Result_825d0997;
let mut r_15: Tstrata_types_Result_68a988c6;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_825d0997::C0(__f0) => {
let mut v_12: Tstrata_types_WorkflowTransition;
let mut t_13: Arc<Vec<Tstrata_types_WorkflowTransition>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_13)) };
}
__nm_Tstrata_types_Result_825d0997::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_194d7587_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_22885ad2_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5712cd0c>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_8a61d177 {
let mut r_19: Tstrata_types_Result_8a61d177;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_8a61d177;
let mut t_5: Tstrata_types_Result_8a61d177;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_22885ad2_u_k20432609();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_8a61d177;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a61d177::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_11: Tstrata_types_Result_5712cd0c;
let mut r_15: Tstrata_types_Result_8a61d177;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5712cd0c::C0(__f0) => {
let mut v_12: Tstrata_types_TenantOperationLeg;
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C0(t_13)) };
}
__nm_Tstrata_types_Result_5712cd0c::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_8a61d177::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_3e1a0fce_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_2fea14b7_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0debdeea {
let mut r_19: Tstrata_types_Result_0debdeea;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_0debdeea;
let mut t_5: Tstrata_types_Result_0debdeea;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_2fea14b7_u_k96926d07();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_0debdeea;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_11: Tstrata_types_Result_063e37ad;
let mut r_15: Tstrata_types_Result_0debdeea;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_063e37ad::C0(__f0) => {
let mut v_12: Tstrata_types_OrderKey;
let mut t_13: Arc<Vec<Tstrata_types_OrderKey>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_13)) };
}
__nm_Tstrata_types_Result_063e37ad::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_1ce789b8_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_3146d2bc_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_bae4eb4a {
let mut r_19: Tstrata_types_Result_bae4eb4a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_bae4eb4a;
let mut t_5: Tstrata_types_Result_bae4eb4a;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_3146d2bc_u_k87c31fe1();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_bae4eb4a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bae4eb4a::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_11: Tstrata_types_Result_3ca6d467;
let mut r_15: Tstrata_types_Result_bae4eb4a;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3ca6d467::C0(__f0) => {
let mut v_12: Tstrata_types_ObjectAction;
let mut t_13: Arc<Vec<Tstrata_types_ObjectAction>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C0(t_13)) };
}
__nm_Tstrata_types_Result_3ca6d467::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_bae4eb4a::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_14b5ec4a_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_36743d40_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_b596d992 {
let mut r_19: Tstrata_types_Result_b596d992;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_b596d992;
let mut t_5: Tstrata_types_Result_b596d992;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_36743d40_u_k2af4fdfa();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_b596d992;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b596d992::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_11: Tstrata_types_Result_cedd4f5b;
let mut r_15: Tstrata_types_Result_b596d992;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cedd4f5b::C0(__f0) => {
let mut v_12: Tstrata_types_TenantOperationCondition;
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C0(t_13)) };
}
__nm_Tstrata_types_Result_cedd4f5b::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_b596d992::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_025ba483_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_3951d5c8(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45087c4d { k_strata_kernel_json_de_array_3951d5c8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>) };
}

pub fn k_strata_kernel_json_de_array_3951d5c8_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_45087c4d {
let mut r_21: Tstrata_types_Result_45087c4d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Json>>;
let mut t_5: Tstrata_types_Result_45087c4d;
let mut t_6: Tstrata_types_Result_45087c4d;
let mut t_8: u64;
let mut t_9: u64;
v_4 = __f0.clone();
t_5 = k_strata_kernel_json_de_array_3951d5c8_kb791a45c();
t_6 = t_5;
t_8 = 0u64;
t_9 = (v_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_7: Tstrata_types_Json;
let mut r_19: Tstrata_types_Result_45087c4d;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_13: Tstrata_types_Result_fda84735;
let mut r_17: Tstrata_types_Result_45087c4d;
v_11 = __f0;
t_13 = (&*(cp_12.clone()))(t_7);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_14: Tstrata_types_FieldId;
let mut t_15: Arc<Vec<Tstrata_types_FieldId>>;
v_14 = __f0;
t_15 = { let mut __t = v_11; let __v = v_14; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_17 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_15)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
t_6 = r_19;
t_8 = (t_8).wrapping_add(1u64);
}
r_21 = t_6;
}
_ => {
r_21 = k_strata_kernel_json_de_invalid_5ebe3ecb_u(a0, __nm_t48af7124208fa9d9());
}
}
}
return r_21;
}

pub fn k_strata_kernel_json_de_array_3951d5c8_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_45087c4d {
let mut r_19: Tstrata_types_Result_45087c4d;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_45087c4d;
let mut t_5: Tstrata_types_Result_45087c4d;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_3951d5c8_u_k46419f58();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_45087c4d;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_11: Tstrata_types_Result_fda84735;
let mut r_15: Tstrata_types_Result_45087c4d;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_12: Tstrata_types_FieldId;
let mut t_13: Arc<Vec<Tstrata_types_FieldId>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_13)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_5ebe3ecb_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_3fe18b24_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73d4f9d3>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_f5999244 {
let mut r_19: Tstrata_types_Result_f5999244;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_f5999244;
let mut t_5: Tstrata_types_Result_f5999244;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_3fe18b24_u_kc35e3419();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_f5999244;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f5999244::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_RenditionDef>>;
let mut t_11: Tstrata_types_Result_73d4f9d3;
let mut r_15: Tstrata_types_Result_f5999244;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73d4f9d3::C0(__f0) => {
let mut v_12: Tstrata_types_RenditionDef;
let mut t_13: Arc<Vec<Tstrata_types_RenditionDef>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C0(t_13)) };
}
__nm_Tstrata_types_Result_73d4f9d3::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_f5999244::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_b9d011c6_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_41429bb6_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0b843d97 {
let mut r_19: Tstrata_types_Result_0b843d97;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_0b843d97;
let mut t_5: Tstrata_types_Result_0b843d97;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_41429bb6_u_kbd88ea64();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_0b843d97;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Value>>;
let mut t_11: Tstrata_types_Result_fb6d630f;
let mut r_15: Tstrata_types_Result_0b843d97;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_12: Tstrata_types_Value;
let mut t_13: Arc<Vec<Tstrata_types_Value>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_13)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_4931ac9f(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5a91c367 { k_strata_kernel_json_de_array_4931ac9f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>) };
}

pub fn k_strata_kernel_json_de_array_4931ac9f_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5a91c367 {
let mut r_21: Tstrata_types_Result_5a91c367;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Json>>;
let mut t_5: Tstrata_types_Result_5a91c367;
let mut t_6: Tstrata_types_Result_5a91c367;
let mut t_8: u64;
let mut t_9: u64;
v_4 = __f0.clone();
t_5 = k_strata_kernel_json_de_array_4931ac9f_k98577df0();
t_6 = t_5;
t_8 = 0u64;
t_9 = (v_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_7: Tstrata_types_Json;
let mut r_19: Tstrata_types_Result_5a91c367;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_13: Tstrata_types_Result_090e02c8;
let mut r_17: Tstrata_types_Result_5a91c367;
v_11 = __f0;
t_13 = (&*(cp_12.clone()))(t_7);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_090e02c8::C0(__f0) => {
let mut v_14: Tstrata_types_AggregateDef;
let mut t_15: Arc<Vec<Tstrata_types_AggregateDef>>;
v_14 = __f0;
t_15 = { let mut __t = v_11; let __v = v_14; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_17 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_15)) };
}
__nm_Tstrata_types_Result_090e02c8::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
t_6 = r_19;
t_8 = (t_8).wrapping_add(1u64);
}
r_21 = t_6;
}
_ => {
r_21 = k_strata_kernel_json_de_invalid_e94f6e3d_u(a0, __nm_t48af7124208fa9d9());
}
}
}
return r_21;
}

pub fn k_strata_kernel_json_de_array_56d7cff3_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_15a1e09a {
let mut r_19: Tstrata_types_Result_15a1e09a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_15a1e09a;
let mut t_5: Tstrata_types_Result_15a1e09a;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_56d7cff3_u_ke4d8f7d9();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_15a1e09a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_15a1e09a::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_UiField>>;
let mut t_11: Tstrata_types_Result_65e83879;
let mut r_15: Tstrata_types_Result_15a1e09a;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_65e83879::C0(__f0) => {
let mut v_12: Tstrata_types_UiField;
let mut t_13: Arc<Vec<Tstrata_types_UiField>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C0(t_13)) };
}
__nm_Tstrata_types_Result_65e83879::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_15a1e09a::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_6d0a2537_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_5beed534(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4e23e210 { k_strata_kernel_json_de_array_5beed534_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210>) };
}

pub fn k_strata_kernel_json_de_array_5beed534_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4e23e210 {
let mut r_21: Tstrata_types_Result_4e23e210;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Json>>;
let mut t_5: Tstrata_types_Result_4e23e210;
let mut t_6: Tstrata_types_Result_4e23e210;
let mut t_8: u64;
let mut t_9: u64;
v_4 = __f0.clone();
t_5 = k_strata_kernel_json_de_array_5beed534_k50e7a7c2();
t_6 = t_5;
t_8 = 0u64;
t_9 = (v_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_7: Tstrata_types_Json;
let mut r_19: Tstrata_types_Result_4e23e210;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4e23e210::C0(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_UiOption>>;
let mut t_13: Tstrata_types_Result_d7ce486a;
let mut r_17: Tstrata_types_Result_4e23e210;
v_11 = __f0;
t_13 = (&*(cp_12.clone()))(t_7);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7ce486a::C0(__f0) => {
let mut v_14: Tstrata_types_UiOption;
let mut t_15: Arc<Vec<Tstrata_types_UiOption>>;
v_14 = __f0;
t_15 = { let mut __t = v_11; let __v = v_14; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_17 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C0(t_15)) };
}
__nm_Tstrata_types_Result_d7ce486a::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
}
__nm_Tstrata_types_Result_4e23e210::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
t_6 = r_19;
t_8 = (t_8).wrapping_add(1u64);
}
r_21 = t_6;
}
_ => {
r_21 = k_strata_kernel_json_de_invalid_2402284a_u(a0, __nm_t48af7124208fa9d9());
}
}
}
return r_21;
}

pub fn k_strata_kernel_json_de_array_8c558dc0_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_167bf30b {
let mut r_19: Tstrata_types_Result_167bf30b;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_167bf30b;
let mut t_5: Tstrata_types_Result_167bf30b;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_8c558dc0_u_kf8292c54();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_167bf30b;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_11: Tstrata_types_Result_da31d824;
let mut r_15: Tstrata_types_Result_167bf30b;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_da31d824::C0(__f0) => {
let mut v_12: Tstrata_types_TenantOperationStep;
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C0(t_13)) };
}
__nm_Tstrata_types_Result_da31d824::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_7e4c6157_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_8d382415_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_bce979f9 {
let mut r_19: Tstrata_types_Result_bce979f9;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_bce979f9;
let mut t_5: Tstrata_types_Result_bce979f9;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_8d382415_u_kbee44b82();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_bce979f9;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bce979f9::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_11: Tstrata_types_Result_6dd79cf4;
let mut r_15: Tstrata_types_Result_bce979f9;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6dd79cf4::C0(__f0) => {
let mut v_12: Tstrata_types_TenantOperationInput;
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationInput>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C0(t_13)) };
}
__nm_Tstrata_types_Result_6dd79cf4::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_bce979f9::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_3d34779c_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_cf2d0a25_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0cdf51ad {
let mut r_19: Tstrata_types_Result_0cdf51ad;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_0cdf51ad;
let mut t_5: Tstrata_types_Result_0cdf51ad;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_cf2d0a25_u_kf8569b7e();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_0cdf51ad;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Expr>>;
let mut t_11: Tstrata_types_Result_51e0da99;
let mut r_15: Tstrata_types_Result_0cdf51ad;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_12: Tstrata_types_Expr;
let mut t_13: Arc<Vec<Tstrata_types_Expr>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_13)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_a8ce745f_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_array_ebc5802f_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_e190b6db {
let mut r_19: Tstrata_types_Result_e190b6db;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_e190b6db;
let mut t_5: Tstrata_types_Result_e190b6db;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_ebc5802f_u_k2ede3faa();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_6: Tstrata_types_Json;
let mut r_17: Tstrata_types_Result_e190b6db;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_10: Arc<Vec<Arc<String>>>;
let mut t_11: Tstrata_types_Result_bf59562b;
let mut r_15: Tstrata_types_Result_e190b6db;
v_10 = __f0;
t_11 = (&*(a0.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<Vec<Arc<String>>>;
v_12 = __f0;
t_13 = { let mut __t = v_10; let __v = v_12; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_15 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_13)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_17 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5;
}
_ => {
r_19 = k_strata_kernel_json_de_invalid_1ffb8852_u(a1, __nm_t48af7124208fa9d9());
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_de_bool_96e37f39(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f41683d1 {
let mut r_5: Tstrata_types_Result_f41683d1;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0.clone();
r_5 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(v_0)) };
}
_ => {
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, __nm_t08dffcccf46a6a78());
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_de_digits_f95934e7(mut a0: Arc<String>) -> Tstd_Option_fe180200 {
let mut x_0: u8;
let mut r_7: Arc<String>;
let mut x_8: Arc<String>;
let mut t_9: Arc<Vec<u32>>;
let mut t_10: Tstd_Option_fe180200;
let mut t_11: Tstd_Option_fe180200;
let mut t_13: u64;
let mut t_14: u64;
let mut x_30: Tstd_Option_fe180200;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut r_37: Tstd_Option_fe180200;
x_0 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t3b8cd80840d11ba8());
if (x_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u64;
t_1 = Big::S(1i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{"str.slice: range out of bounds"});
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{"str.slice: not on character boundaries"});
} else {
}
r_7 = __nm_sslice(&*{a0}, ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
} else {
r_7 = a0;
}
x_8 = r_7;
t_9 = k_std_str_chars_34ebed42(x_8.clone());
t_10 = k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.json.de.digits");
let mut t_12: u32;
let mut x_16: Big;
let mut r_29: Tstd_Option_fe180200;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
x_16 = k_std_char_code_b1b749bb(t_12);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_29 = __nm_c9f673f5a2a69a1cd();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_28: Tstd_Option_fe180200;
v_17 = __f0;
t_18 = Big::S(48i64);
t_19 = __nm_blt(x_16.clone(), t_18);
if (t_19) != 0 {
r_28 = __nm_c9f673f5a2a69a1cd();
} else {
let mut t_20: Big;
let mut t_21: u8;
let mut r_27: Tstd_Option_fe180200;
t_20 = Big::S(57i64);
t_21 = __nm_blt(t_20, x_16.clone());
if (t_21) != 0 {
r_27 = __nm_c9f673f5a2a69a1cd();
} else {
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
t_22 = Big::S(10i64);
t_23 = __nm_bmul(v_17, t_22);
t_24 = Big::S(48i64);
t_25 = __nm_bsub(x_16, t_24);
t_26 = __nm_badd(t_23, t_25);
r_27 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_26)) };
}
r_28 = r_27;
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_29;
t_13 = (t_13).wrapping_add(1u64);
}
x_30 = t_11;
t_31 = __nm_bofu(((__nm_sblen(&*{x_8})) as u128));
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
if (t_33) != 0 {
r_37 = __nm_c9f673f5a2a69a1cd();
} else {
let mut r_36: Tstd_Option_fe180200;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_36 = __nm_c9f673f5a2a69a1cd();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_34: Big;
let mut r_35: Big;
v_34 = __f0;
if (x_0) != 0 {
r_35 = __nm_bneg(v_34);
} else {
r_35 = v_34;
}
r_36 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_35)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
return r_37;
}

fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init() -> Tstd_Option_fe180200 {
let mut t_0: Big;
t_0 = Big::S(0i64);
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_0)) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7() -> Tstd_Option_fe180200 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7, k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init)) }

pub fn k_strata_kernel_json_de_distinct_set_104bb57d_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_8ab5c1dc {
let mut r_25: Tstrata_types_Result_8ab5c1dc;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_8ab5c1dc;
let mut t_5: Tstrata_types_Result_8ab5c1dc;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_distinct_set_104bb57d_u_kddd34d6c();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_6: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_8ab5c1dc;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_10: Tstd_Set_284063f7;
let mut t_11: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_8ab5c1dc;
v_10 = __f0.clone();
t_11 = (&*(a1.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: u8;
let mut r_19: Tstrata_types_Result_8ab5c1dc;
v_12 = __f0;
t_13 = k_std_set_has_d3ea80de_u(a0.clone(), v_10.clone(), v_12.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_std_set_size_09cafd70(v_10);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(__nm_t709195d662eaa75b(), &*{t_15});
t_17 = __nm_cat(t_16, &*{" of a set repeats an earlier item"});
r_19 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_17)) };
} else {
let mut t_18: Tstd_Set_284063f7;
t_18 = k_std_set_insert_9d1a40e7_u(a0.clone(), v_10, v_12);
r_19 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_18)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
r_25 = t_5;
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_0cd3659f_u(a2, __nm_tb95b6cb639d990e6());
}
}
}
return r_25;
}

pub fn k_strata_kernel_json_de_distinct_set_70addb41_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_83f102d8 {
let mut r_25: Tstrata_types_Result_83f102d8;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_83f102d8;
let mut t_5: Tstrata_types_Result_83f102d8;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_distinct_set_70addb41_u_k5850ff7a();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_6: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_83f102d8;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_10: Tstd_Set_52c34521;
let mut t_11: Tstrata_types_Result_5e924abe;
let mut r_21: Tstrata_types_Result_83f102d8;
v_10 = __f0.clone();
t_11 = (&*(a1.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e924abe::C0(__f0) => {
let mut v_12: Tstrata_types_Action;
let mut t_13: u8;
let mut r_19: Tstrata_types_Result_83f102d8;
v_12 = __f0;
t_13 = k_std_set_has_996aac9e_u(a0.clone(), v_10.clone(), v_12.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_std_set_size_24d5b428(v_10);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(__nm_t709195d662eaa75b(), &*{t_15});
t_17 = __nm_cat(t_16, &*{" of a set repeats an earlier item"});
r_19 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(t_17)) };
} else {
let mut t_18: Tstd_Set_52c34521;
t_18 = k_std_set_insert_245a8a19_u(a0.clone(), v_10, v_12);
r_19 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C0(t_18)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_5e924abe::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
r_25 = t_5;
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_8f5e4095_u(a2, __nm_tb95b6cb639d990e6());
}
}
}
return r_25;
}

pub fn k_strata_kernel_json_de_distinct_set_b0f3ac36_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_e3ca5eeb {
let mut r_25: Tstrata_types_Result_e3ca5eeb;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_e3ca5eeb;
let mut t_5: Tstrata_types_Result_e3ca5eeb;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u_kb8004ab1();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_6: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_e3ca5eeb;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_10: Tstd_Set_a4e5261e;
let mut t_11: Tstrata_types_Result_165047e6;
let mut r_21: Tstrata_types_Result_e3ca5eeb;
v_10 = __f0.clone();
t_11 = (&*(a1.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_12: Tstrata_types_RoleId;
let mut t_13: u8;
let mut r_19: Tstrata_types_Result_e3ca5eeb;
v_12 = __f0;
t_13 = k_std_set_has_4580e789_u(a0.clone(), v_10.clone(), v_12.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_std_set_size_906a4d9b(v_10);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(__nm_t709195d662eaa75b(), &*{t_15});
t_17 = __nm_cat(t_16, &*{" of a set repeats an earlier item"});
r_19 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(t_17)) };
} else {
let mut t_18: Tstd_Set_a4e5261e;
t_18 = k_std_set_insert_d807bca6_u(a0.clone(), v_10, v_12);
r_19 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C0(t_18)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
r_25 = t_5;
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_531311ef_u(a2, __nm_tb95b6cb639d990e6());
}
}
}
return r_25;
}

pub fn k_strata_kernel_json_de_distinct_set_edf3d253_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_e1ee7947 {
let mut r_25: Tstrata_types_Result_e1ee7947;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_e1ee7947;
let mut t_5: Tstrata_types_Result_e1ee7947;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_distinct_set_edf3d253_u_ke9f68800();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_6: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_e1ee7947;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e1ee7947::C0(__f0) => {
let mut v_10: Tstd_Set_be3942e6;
let mut t_11: Tstrata_types_Result_cf587d1f;
let mut r_21: Tstrata_types_Result_e1ee7947;
v_10 = __f0.clone();
t_11 = (&*(a1.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cf587d1f::C0(__f0) => {
let mut v_12: Tstrata_types_SettingLevel;
let mut t_13: u8;
let mut r_19: Tstrata_types_Result_e1ee7947;
v_12 = __f0;
t_13 = k_std_set_has_bc5e3875_u(a0.clone(), v_10.clone(), v_12.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_std_set_size_77bcfc52(v_10);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(__nm_t709195d662eaa75b(), &*{t_15});
t_17 = __nm_cat(t_16, &*{" of a set repeats an earlier item"});
r_19 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(t_17)) };
} else {
let mut t_18: Tstd_Set_be3942e6;
t_18 = k_std_set_insert_9b1e1031_u(a0.clone(), v_10, v_12);
r_19 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C0(t_18)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_cf587d1f::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_e1ee7947::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
r_25 = t_5;
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_48b95e89_u(a2, __nm_tb95b6cb639d990e6());
}
}
}
return r_25;
}

pub fn k_strata_kernel_json_de_distinct_set_fac8f326_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>, mut a2: Tstrata_types_Json) -> Tstrata_types_Result_2a77e3f6 {
let mut r_25: Tstrata_types_Result_2a77e3f6;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Result_2a77e3f6;
let mut t_5: Tstrata_types_Result_2a77e3f6;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_distinct_set_fac8f326_u_kaefa8f4a();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.json.de.distinct_set");
let mut t_6: Tstrata_types_Json;
let mut r_23: Tstrata_types_Result_2a77e3f6;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_10: Tstd_Set_ce3f58bf;
let mut t_11: Tstrata_types_Result_3ca6d467;
let mut r_21: Tstrata_types_Result_2a77e3f6;
v_10 = __f0.clone();
t_11 = (&*(a1.clone()))(t_6);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3ca6d467::C0(__f0) => {
let mut v_12: Tstrata_types_ObjectAction;
let mut t_13: u8;
let mut r_19: Tstrata_types_Result_2a77e3f6;
v_12 = __f0;
t_13 = k_std_set_has_22c9117c_u(a0.clone(), v_10.clone(), v_12.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_std_set_size_29fe46a7(v_10);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(__nm_t709195d662eaa75b(), &*{t_15});
t_17 = __nm_cat(t_16, &*{" of a set repeats an earlier item"});
r_19 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(t_17)) };
} else {
let mut t_18: Tstd_Set_ce3f58bf;
t_18 = k_std_set_insert_e27f3c0b_u(a0.clone(), v_10, v_12);
r_19 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C0(t_18)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_3ca6d467::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
r_25 = t_5;
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_cb6cfadc_u(a2, __nm_tb95b6cb639d990e6());
}
}
}
return r_25;
}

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
__nm_fail("strata.kernel.json.de.hex_run", &*{"str.byteAt: index out of range"});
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Tstrata_types_Result_c9d0406d;
let mut r_6: Tstrata_types_Result_4dad7280;
t_0 = Big::S(-9223372036854775808i64);
t_1 = Big::S(9223372036854775807i64);
t_2 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, __nm_t02b13dc1e5881542(), t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_3: Big;
let mut t_4: i64;
v_3 = __f0;
if (((__nm_blt(v_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), v_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.i64", &*{"i64 out of range"});
} else {
}
t_4 = ((__nm_btos(v_3)) as i64);
r_6 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(t_4)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0;
r_6 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: Big, mut a3: Big) -> Tstrata_types_Result_c9d0406d {
let mut r_21: Tstrata_types_Result_c9d0406d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstd_Option_fe180200;
let mut r_17: Tstrata_types_Result_c9d0406d;
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_digits_f95934e7(v_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_3 = __nm_cat(__nm_tf8da3ad9734598e8(), &*{v_1});
t_4 = __nm_cat(t_3, &*{"`, expected "});
t_5 = __nm_cat(t_4, &*{a1});
r_17 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_5)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_6: Big;
let mut t_7: u8;
let mut r_16: Tstrata_types_Result_c9d0406d;
v_6 = __f0;
t_7 = __nm_blt(v_6.clone(), a2);
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_8 = __nm_cat(__nm_t4a57d28d1e610d7f(), &*{v_1});
t_9 = __nm_cat(t_8, &*{"`, expected "});
t_10 = __nm_cat(t_9, &*{a1});
r_16 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_10)) };
} else {
let mut t_11: u8;
let mut r_15: Tstrata_types_Result_c9d0406d;
t_11 = __nm_blt(a3, v_6.clone());
if (t_11) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_12 = __nm_cat(__nm_t4a57d28d1e610d7f(), &*{v_1});
t_13 = __nm_cat(t_12, &*{"`, expected "});
t_14 = __nm_cat(t_13, &*{a1});
r_15 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_14)) };
} else {
r_15 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C0(v_6)) };
}
r_16 = r_15;
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_17;
}
_ => {
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
}
}
return r_21;
}

pub fn k_strata_kernel_json_de_invalid_019033de_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_02255516_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c9d0406d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_025ba483_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b596d992 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_041a5f69_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fdc6c61e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_04f8b46e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_da31d824 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_074bd046_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1ad2654c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_0bc36b24_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_358b5592 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_0cd3659f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8ab5c1dc {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_0dd7ffd5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6e967904 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_14b5ec4a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bae4eb4a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_bae4eb4a { v: Arc::new(__nm_Tstrata_types_Result_bae4eb4a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_16cf53c8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c4d6287a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_17af3db5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_27f18560 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_185c8a46_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6d27ba69 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1865e9c5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3b74fde0 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_194d7587_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_68a988c6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_195012bc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_7ab096cd {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1980a049_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_af50785b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1a269940_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f8acc995 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f8acc995 { v: Arc::new(__nm_Tstrata_types_Result_f8acc995::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1a7b3a9e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_a906d6db {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_a906d6db { v: Arc::new(__nm_Tstrata_types_Result_a906d6db::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1ce789b8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0debdeea {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1d24c125_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4b667a77 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1e8884e0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_53ab3231 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_1ffb8852_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_224d2385_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bc05778e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_232dbd12_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ff7d1914 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2392e799_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d82aa0b1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d82aa0b1 { v: Arc::new(__nm_Tstrata_types_Result_d82aa0b1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2402284a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4e23e210 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_4e23e210 { v: Arc::new(__nm_Tstrata_types_Result_4e23e210::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2451f062_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cc5ebdc6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_258d9494_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1a80ba7b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1a80ba7b { v: Arc::new(__nm_Tstrata_types_Result_1a80ba7b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_272dad50_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_94a80fa1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_94a80fa1 { v: Arc::new(__nm_Tstrata_types_Result_94a80fa1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_280c44f0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_19845a09 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_19845a09 { v: Arc::new(__nm_Tstrata_types_Result_19845a09::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_28564956_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_100025a7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_29ed8c1b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f07cb818 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2a6a286e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ad75409e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2bfbccb1_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1e248a9b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2e0eab48_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_de5dc58e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_2fd8eacc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8a632499 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_326779ac_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3dd5866d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_361be9fc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ea2749df {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_38b6f33a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ca9d6d17 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_3a034c81_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cedd4f5b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_3af35d95_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6e5dd969 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6e5dd969 { v: Arc::new(__nm_Tstrata_types_Result_6e5dd969::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_3c644822_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_acf0c4f9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_3d34779c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bce979f9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_3e1a0fce_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8a61d177 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_45014c48_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2e8e7d00 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_46eea139_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2ce843ed {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_2ce843ed { v: Arc::new(__nm_Tstrata_types_Result_2ce843ed::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_48b95e89_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e1ee7947 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_4bc368cf_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1042a4df {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_52d07b2b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5e924abe {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_531311ef_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e3ca5eeb {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_55d512cc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ac914ddd {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_57648d7e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_65e83879 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5cc463eb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5712cd0c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5d425fc1_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db53df62 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5d89d108_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_01f7bb77 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_01f7bb77 { v: Arc::new(__nm_Tstrata_types_Result_01f7bb77::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5dddc788_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6b161a16 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5ebe3ecb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_45087c4d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_5fc758ab_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_65a08e4f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_7350585b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_660224cb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_26e20af4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_6810aeeb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0c3b7cdf {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_6d0a2537_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_15a1e09a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_6e9c3d70_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_142da949 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_6f705d4c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_02d8adfa {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_6f7debe0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f16f18d7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_7190ce5e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_624b555c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_73b3f96f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9acb7e69 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_777f1552_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cb6346e9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_78002c78_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6dd79cf4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6dd79cf4 { v: Arc::new(__nm_Tstrata_types_Result_6dd79cf4::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_78df5ee5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6b6037c7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_7c37e24e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b40d4cc9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_7e4c6157_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_167bf30b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_7ff91eeb_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db4b8020 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_db4b8020 { v: Arc::new(__nm_Tstrata_types_Result_db4b8020::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_830d7b9b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0722baa9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8a9702e8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_825d0997 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8aa7ddb8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_edda9cb5 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8f060556_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8f169f7f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8f5e4095_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_83f102d8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_8f9e9d6f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_73d4f9d3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_73d4f9d3 { v: Arc::new(__nm_Tstrata_types_Result_73d4f9d3::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_9187998c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_6d293c10 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_94b2e576_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c59f2064 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_9516ac5f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_148ccb94 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_96c1b647_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ff1d8be6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_9761614c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_81c9a660 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_97a104e7_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e7c89cd1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_9db3f111_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_01fe13ae {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_01fe13ae { v: Arc::new(__nm_Tstrata_types_Result_01fe13ae::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a1e55c1f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a24c2a7d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aabfe193 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a322dd46_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aa077a26 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a494eb36_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_aa535bda {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a7e36df2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_73085862 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_a8ce745f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_aba98743_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f510002f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_b00f7917_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1bb7cfa0 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1bb7cfa0 { v: Arc::new(__nm_Tstrata_types_Result_1bb7cfa0::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_b80df47b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_549cf52b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_b9d011c6_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f5999244 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f5999244 { v: Arc::new(__nm_Tstrata_types_Result_f5999244::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_ba349d73_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_66686e78 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_ba8653f2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ef75d7ff {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d45d6f07 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_c0491e5f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_edba7f23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_c1142074_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db3949fc {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_c418f446_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ede2cbba {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ede2cbba { v: Arc::new(__nm_Tstrata_types_Result_ede2cbba::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_c58ef647_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4d2fb1e8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_c91d6665_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_db0b5a61 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_cae73c0b_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_df647270 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_cb6cfadc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_2a77e3f6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_cd234c44_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_ceca99cc_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_45844d2c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d12226d2_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_052c06a3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d192a202_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_b1c04f2e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d1ff09a4_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c643d33e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d34f1f74_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_cf587d1f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d36c1fa0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_e603f224 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d44271b7_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bc233240 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d4863d2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9fde56c7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d53a81ca_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d8b40f62_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_11cfdfbe {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_da98bf17_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_090e02c8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_db1f48c4_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5169a69b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_5169a69b { v: Arc::new(__nm_Tstrata_types_Result_5169a69b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_dcaff504_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_92771fe4 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_dcd8944e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_dce6fdbf_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f2a77259 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_def0188d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f2ce7847 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_e3551a02_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f3efb59b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_e464dfc5_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f7814ee8 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_f7814ee8 { v: Arc::new(__nm_Tstrata_types_Result_f7814ee8::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_e917f706_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_4e50a10e {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_e94f6e3d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5a91c367 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_e9fddaec_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_ce2e1641 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_ce2e1641 { v: Arc::new(__nm_Tstrata_types_Result_ce2e1641::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_ebaca683_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d7ce486a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f174d461_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f1baa37d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_5978ea5a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f2c737ef_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8ada76f7 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f33ec1a8_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_1a5dca73 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f4697470_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_a53cdeae {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f471538f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d99fd6a3 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f7cd8c38_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_10ea827d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f90e588a_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_063e37ad {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_f9a69d2f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_139d2b3c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_fafbb341_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_25655588 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_key_str_3c875d3e(mut a0: Arc<String>) -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(a0)) };
}

pub fn k_strata_kernel_json_de_map_0b1ae323_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_26e20af4 {
let mut r_24: Tstrata_types_Result_26e20af4;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_26e20af4;
let mut t_7: Tstrata_types_Result_26e20af4;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_0b1ae323_u_kb67aa4b6();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_26e20af4;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26e20af4::C0(__f0) => {
let mut v_12: Tstd_Map_074347ad;
let mut t_13: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_26e20af4;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_Result_27f18560;
let mut r_19: Tstrata_types_Result_26e20af4;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_27f18560::C0(__f0) => {
let mut v_16: Tstrata_types_UiElement;
let mut t_17: Tstd_Map_074347ad;
v_16 = __f0;
t_17 = k_std_map_insert_bf87ebe7_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C0(t_17)) };
}
__nm_Tstrata_types_Result_27f18560::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_26e20af4::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_26e20af4 { v: Arc::new(__nm_Tstrata_types_Result_26e20af4::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_660224cb_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_124e1bcc(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>> { k_strata_kernel_json_de_map_124e1bcc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>) };
}

pub fn k_strata_kernel_json_de_map_124e1bcc_l_0(mut cp_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>> {
return { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd> { k_strata_kernel_json_de_map_124e1bcc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>) };
}

pub fn k_strata_kernel_json_de_map_124e1bcc_l_1(mut cp_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd> {
return { let __c0 = cp_31; let __c1 = a0; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ac914ddd { k_strata_kernel_json_de_map_124e1bcc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>) };
}

pub fn k_strata_kernel_json_de_map_124e1bcc_l_2(mut cp_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>, mut cp_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd {
let mut r_30: Tstrata_types_Result_ac914ddd;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_9: Tstrata_types_Result_ac914ddd;
let mut t_10: Tstrata_types_Result_ac914ddd;
let mut t_12: u64;
let mut t_13: u64;
v_7 = __f0.clone();
t_8 = k_std_map_entries_cdcfb600(v_7);
t_9 = k_strata_kernel_json_de_map_124e1bcc_k28fd7410();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_11: Tstd_Tuple2_10f8778a;
let mut r_29: Tstrata_types_Result_ac914ddd;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_15: Tstd_Map_be31dcb4;
let mut t_17: Tstrata_types_Result_bf59562b;
let mut r_27: Tstrata_types_Result_ac914ddd;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11.f_0);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_18: Arc<String>;
let mut t_20: Tstrata_types_Result_f510002f;
let mut r_25: Tstrata_types_Result_ac914ddd;
v_18 = __f0;
t_20 = (&*(cp_19.clone()))(t_11.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f510002f::C0(__f0) => {
let mut v_21: Tstrata_types_ArgSource;
let mut t_23: Tstd_Map_be31dcb4;
v_21 = __f0;
t_23 = k_std_map_insert_7d730fc7_u(cp_22.clone(), v_15, v_18, v_21);
r_25 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_23)) };
}
__nm_Tstrata_types_Result_f510002f::C1(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_25 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_29;
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
r_30 = k_strata_kernel_json_de_invalid_55d512cc_u(a0, __nm_tf242007fb8fafea9());
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_de_map_124e1bcc_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd {
let mut r_24: Tstrata_types_Result_ac914ddd;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_ac914ddd;
let mut t_7: Tstrata_types_Result_ac914ddd;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_124e1bcc_u_k5bc34f31();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_ac914ddd;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_12: Tstd_Map_be31dcb4;
let mut t_13: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_ac914ddd;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_Result_f510002f;
let mut r_19: Tstrata_types_Result_ac914ddd;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f510002f::C0(__f0) => {
let mut v_16: Tstrata_types_ArgSource;
let mut t_17: Tstd_Map_be31dcb4;
v_16 = __f0;
t_17 = k_std_map_insert_7d730fc7_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_17)) };
}
__nm_Tstrata_types_Result_f510002f::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_55d512cc_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_17919535_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_de5dc58e {
let mut r_24: Tstrata_types_Result_de5dc58e;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_de5dc58e;
let mut t_7: Tstrata_types_Result_de5dc58e;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_17919535_u_kf1a72fba();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_de5dc58e;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_12: Tstd_Map_59763ed2;
let mut t_13: Tstrata_types_Result_0b3adb3f;
let mut r_21: Tstrata_types_Result_de5dc58e;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_14: Tstrata_types_ConstraintId;
let mut t_15: Tstrata_types_Result_aa535bda;
let mut r_19: Tstrata_types_Result_de5dc58e;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aa535bda::C0(__f0) => {
let mut v_16: Tstrata_types_ConstraintDef;
let mut t_17: Tstd_Map_59763ed2;
v_16 = __f0;
t_17 = k_std_map_insert_80dcbb37_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C0(t_17)) };
}
__nm_Tstrata_types_Result_aa535bda::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_2e0eab48_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_2aa67a03(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>> { k_strata_kernel_json_de_map_2aa67a03_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>) };
}

pub fn k_strata_kernel_json_de_map_2aa67a03_l_0(mut cp_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>> {
return { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d> { k_strata_kernel_json_de_map_2aa67a03_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>) };
}

pub fn k_strata_kernel_json_de_map_2aa67a03_l_1(mut cp_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d> {
return { let __c0 = cp_31; let __c1 = a0; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_10ea827d { k_strata_kernel_json_de_map_2aa67a03_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>) };
}

pub fn k_strata_kernel_json_de_map_2aa67a03_l_2(mut cp_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>, mut cp_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_10ea827d {
let mut r_30: Tstrata_types_Result_10ea827d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_9: Tstrata_types_Result_10ea827d;
let mut t_10: Tstrata_types_Result_10ea827d;
let mut t_12: u64;
let mut t_13: u64;
v_7 = __f0.clone();
t_8 = k_std_map_entries_cdcfb600(v_7);
t_9 = k_strata_kernel_json_de_map_2aa67a03_k8c7da4cb();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_11: Tstd_Tuple2_10f8778a;
let mut r_29: Tstrata_types_Result_10ea827d;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_10ea827d::C0(__f0) => {
let mut v_15: Tstd_Map_55f0dfeb;
let mut t_17: Tstrata_types_Result_bf59562b;
let mut r_27: Tstrata_types_Result_10ea827d;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11.f_0);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_18: Arc<String>;
let mut t_20: Tstrata_types_Result_052c06a3;
let mut r_25: Tstrata_types_Result_10ea827d;
v_18 = __f0;
t_20 = (&*(cp_19.clone()))(t_11.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_052c06a3::C0(__f0) => {
let mut v_21: Tstrata_types_RowJoin;
let mut t_23: Tstd_Map_55f0dfeb;
v_21 = __f0;
t_23 = k_std_map_insert_bfba19a7_u(cp_22.clone(), v_15, v_18, v_21);
r_25 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C0(t_23)) };
}
__nm_Tstrata_types_Result_052c06a3::C1(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_25 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_10ea827d::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_10ea827d { v: Arc::new(__nm_Tstrata_types_Result_10ea827d::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_29;
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
r_30 = k_strata_kernel_json_de_invalid_f7cd8c38_u(a0, __nm_tf242007fb8fafea9());
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_de_map_2be91ea2_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ad75409e {
let mut r_24: Tstrata_types_Result_ad75409e;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_ad75409e;
let mut t_7: Tstrata_types_Result_ad75409e;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_2be91ea2_u_k1ebe8b84();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_ad75409e;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ad75409e::C0(__f0) => {
let mut v_12: Tstd_Map_3b27ed69;
let mut t_13: Tstrata_types_Result_5974e53d;
let mut r_21: Tstrata_types_Result_ad75409e;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5974e53d::C0(__f0) => {
let mut v_14: Tstrata_types_SegmentKey;
let mut t_15: Tstrata_types_Result_7ab096cd;
let mut r_19: Tstrata_types_Result_ad75409e;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ab096cd::C0(__f0) => {
let mut v_16: Tstrata_types_SegmentDecl;
let mut t_17: Tstd_Map_3b27ed69;
v_16 = __f0;
t_17 = k_std_map_insert_0b5023bf_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C0(t_17)) };
}
__nm_Tstrata_types_Result_7ab096cd::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_5974e53d::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_ad75409e::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_ad75409e { v: Arc::new(__nm_Tstrata_types_Result_ad75409e::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_2a6a286e_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_2e6c4b33_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_df647270 {
let mut r_24: Tstrata_types_Result_df647270;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_df647270;
let mut t_7: Tstrata_types_Result_df647270;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_2e6c4b33_u_k031f5de8();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_df647270;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df647270::C0(__f0) => {
let mut v_12: Tstd_Map_ce0fae1e;
let mut t_13: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_df647270;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_Result_51e0da99;
let mut r_19: Tstrata_types_Result_df647270;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_16: Tstrata_types_Expr;
let mut t_17: Tstd_Map_ce0fae1e;
v_16 = __f0;
t_17 = k_std_map_insert_10fed096_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C0(t_17)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_df647270::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_df647270 { v: Arc::new(__nm_Tstrata_types_Result_df647270::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_cae73c0b_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_394915a8_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_335fe3b6 {
let mut r_24: Tstrata_types_Result_335fe3b6;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_335fe3b6;
let mut t_7: Tstrata_types_Result_335fe3b6;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_394915a8_u_k3d36240e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_335fe3b6;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_12: Tstd_Map_43abfc77;
let mut t_13: Tstrata_types_Result_fda84735;
let mut r_21: Tstrata_types_Result_335fe3b6;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_14: Tstrata_types_FieldId;
let mut t_15: Tstrata_types_Result_51e0da99;
let mut r_19: Tstrata_types_Result_335fe3b6;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_16: Tstrata_types_Expr;
let mut t_17: Tstd_Map_43abfc77;
v_16 = __f0;
t_17 = k_std_map_insert_51512a07_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_17)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_f174d461_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_5bbe4a74_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_ea2749df {
let mut r_24: Tstrata_types_Result_ea2749df;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_ea2749df;
let mut t_7: Tstrata_types_Result_ea2749df;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_5bbe4a74_u_k626b8b1e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_ea2749df;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2749df::C0(__f0) => {
let mut v_12: Tstd_Map_83000ed9;
let mut t_13: Tstrata_types_Result_1a60211b;
let mut r_21: Tstrata_types_Result_ea2749df;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_14: Tstrata_types_QueryId;
let mut t_15: Tstrata_types_Result_ff7d1914;
let mut r_19: Tstrata_types_Result_ea2749df;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ff7d1914::C0(__f0) => {
let mut v_16: Tstrata_types_QueryDef;
let mut t_17: Tstd_Map_83000ed9;
v_16 = __f0;
t_17 = k_std_map_insert_484331b6_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C0(t_17)) };
}
__nm_Tstrata_types_Result_ff7d1914::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_ea2749df::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_ea2749df { v: Arc::new(__nm_Tstrata_types_Result_ea2749df::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_361be9fc_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_6630efe6_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_5978ea5a {
let mut r_24: Tstrata_types_Result_5978ea5a;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_5978ea5a;
let mut t_7: Tstrata_types_Result_5978ea5a;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_6630efe6_u_kb6e5b320();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_5978ea5a;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5978ea5a::C0(__f0) => {
let mut v_12: Tstd_Map_8000f1a8;
let mut t_13: Tstrata_types_Result_b458f903;
let mut r_21: Tstrata_types_Result_5978ea5a;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_14: Tstrata_types_ObjectTypeId;
let mut t_15: Tstrata_types_Result_e536e12a;
let mut r_19: Tstrata_types_Result_5978ea5a;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeDef;
let mut t_17: Tstd_Map_8000f1a8;
v_16 = __f0;
t_17 = k_std_map_insert_45005843_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C0(t_17)) };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_5978ea5a::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_5978ea5a { v: Arc::new(__nm_Tstrata_types_Result_5978ea5a::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_f1baa37d_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_6d2ffb2a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_624b555c {
let mut r_24: Tstrata_types_Result_624b555c;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_624b555c;
let mut t_7: Tstrata_types_Result_624b555c;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_6d2ffb2a_u_k64e21557();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_624b555c;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_624b555c::C0(__f0) => {
let mut v_12: Tstd_Map_b6eb4a85;
let mut t_13: Tstrata_types_Result_fda84735;
let mut r_21: Tstrata_types_Result_624b555c;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_14: Tstrata_types_FieldId;
let mut t_15: Tstrata_types_Result_db53df62;
let mut r_19: Tstrata_types_Result_624b555c;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db53df62::C0(__f0) => {
let mut v_16: Tstrata_types_UiFieldDisplay;
let mut t_17: Tstd_Map_b6eb4a85;
v_16 = __f0;
t_17 = k_std_map_insert_a04c13c6_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C0(t_17)) };
}
__nm_Tstrata_types_Result_db53df62::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_624b555c::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_7190ce5e_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_70f2d6a0(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>> { k_strata_kernel_json_de_map_70f2d6a0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>) };
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_0(mut cp_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>> {
return { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69> { k_strata_kernel_json_de_map_70f2d6a0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>) };
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_1(mut cp_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69> {
return { let __c0 = cp_31; let __c1 = a0; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6d27ba69 { k_strata_kernel_json_de_map_70f2d6a0_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>) };
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_l_2(mut cp_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut cp_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69 {
let mut r_30: Tstrata_types_Result_6d27ba69;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_9: Tstrata_types_Result_6d27ba69;
let mut t_10: Tstrata_types_Result_6d27ba69;
let mut t_12: u64;
let mut t_13: u64;
v_7 = __f0.clone();
t_8 = k_std_map_entries_cdcfb600(v_7);
t_9 = k_strata_kernel_json_de_map_70f2d6a0_kf8865306();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_11: Tstd_Tuple2_10f8778a;
let mut r_29: Tstrata_types_Result_6d27ba69;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_15: Tstd_Map_f7883c28;
let mut t_17: Tstrata_types_Result_bf59562b;
let mut r_27: Tstrata_types_Result_6d27ba69;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11.f_0);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_18: Arc<String>;
let mut t_20: Tstrata_types_Result_bf59562b;
let mut r_25: Tstrata_types_Result_6d27ba69;
v_18 = __f0;
t_20 = (&*(cp_19.clone()))(t_11.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_21: Arc<String>;
let mut t_23: Tstd_Map_f7883c28;
v_21 = __f0;
t_23 = k_std_map_insert_4382fd7b_u(cp_22.clone(), v_15, v_18, v_21);
r_25 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C0(t_23)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_25 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_29;
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
r_30 = k_strata_kernel_json_de_invalid_185c8a46_u(a0, __nm_tf242007fb8fafea9());
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_de_map_70f2d6a0_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69 {
let mut r_24: Tstrata_types_Result_6d27ba69;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_6d27ba69;
let mut t_7: Tstrata_types_Result_6d27ba69;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_70f2d6a0_u_kb1f79df5();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_6d27ba69;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_12: Tstd_Map_f7883c28;
let mut t_13: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_6d27ba69;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_Result_bf59562b;
let mut r_19: Tstrata_types_Result_6d27ba69;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Tstd_Map_f7883c28;
v_16 = __f0;
t_17 = k_std_map_insert_4382fd7b_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C0(t_17)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_185c8a46_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_795c71b3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_1ad2654c {
let mut r_24: Tstrata_types_Result_1ad2654c;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_1ad2654c;
let mut t_7: Tstrata_types_Result_1ad2654c;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_795c71b3_u_k769ee95f();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_1ad2654c;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1ad2654c::C0(__f0) => {
let mut v_12: Tstd_Map_c971934e;
let mut t_13: Tstrata_types_Result_d86628b4;
let mut r_21: Tstrata_types_Result_1ad2654c;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d86628b4::C0(__f0) => {
let mut v_14: Tstrata_types_WorkflowId;
let mut t_15: Tstrata_types_Result_6d293c10;
let mut r_19: Tstrata_types_Result_1ad2654c;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d293c10::C0(__f0) => {
let mut v_16: Tstrata_types_WorkflowDef;
let mut t_17: Tstd_Map_c971934e;
v_16 = __f0;
t_17 = k_std_map_insert_55485417_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C0(t_17)) };
}
__nm_Tstrata_types_Result_6d293c10::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_d86628b4::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_1ad2654c::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_1ad2654c { v: Arc::new(__nm_Tstrata_types_Result_1ad2654c::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_074bd046_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_87a22831_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_25655588 {
let mut r_24: Tstrata_types_Result_25655588;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_25655588;
let mut t_7: Tstrata_types_Result_25655588;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_87a22831_u_kacf7b2a5();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_25655588;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_12: Tstd_Map_32c06dab;
let mut t_13: Tstrata_types_Result_fda84735;
let mut r_21: Tstrata_types_Result_25655588;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_14: Tstrata_types_FieldId;
let mut t_15: Tstrata_types_Result_b40d4cc9;
let mut r_19: Tstrata_types_Result_25655588;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b40d4cc9::C0(__f0) => {
let mut v_16: Tstrata_types_FieldDef;
let mut t_17: Tstd_Map_32c06dab;
v_16 = __f0;
t_17 = k_std_map_insert_26864234_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C0(t_17)) };
}
__nm_Tstrata_types_Result_b40d4cc9::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_fafbb341_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_b6127643_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_edba7f23 {
let mut r_24: Tstrata_types_Result_edba7f23;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_edba7f23;
let mut t_7: Tstrata_types_Result_edba7f23;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_b6127643_u_ka41bbcb7();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_edba7f23;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edba7f23::C0(__f0) => {
let mut v_12: Tstd_Map_2cf67cf9;
let mut t_13: Tstrata_types_Result_8e211b41;
let mut r_21: Tstrata_types_Result_edba7f23;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_14: Tstrata_types_ViewId;
let mut t_15: Tstrata_types_Result_cc5ebdc6;
let mut r_19: Tstrata_types_Result_edba7f23;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cc5ebdc6::C0(__f0) => {
let mut v_16: Tstrata_types_ViewDef;
let mut t_17: Tstd_Map_2cf67cf9;
v_16 = __f0;
t_17 = k_std_map_insert_7a2e7165_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C0(t_17)) };
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_edba7f23::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_edba7f23 { v: Arc::new(__nm_Tstrata_types_Result_edba7f23::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_c0491e5f_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_beecb78c_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_3a87f471>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1bb7cfa0>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_db3949fc {
let mut r_24: Tstrata_types_Result_db3949fc;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_db3949fc;
let mut t_7: Tstrata_types_Result_db3949fc;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_beecb78c_u_kfa64daa6();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_db3949fc;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
let mut v_12: Tstd_Map_24ea284f;
let mut t_13: Tstrata_types_Result_3a87f471;
let mut r_21: Tstrata_types_Result_db3949fc;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3a87f471::C0(__f0) => {
let mut v_14: Tstrata_types_StepName;
let mut t_15: Tstrata_types_Result_1bb7cfa0;
let mut r_19: Tstrata_types_Result_db3949fc;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1bb7cfa0::C0(__f0) => {
let mut v_16: Tstrata_types_AutomationStepDef;
let mut t_17: Tstd_Map_24ea284f;
v_16 = __f0;
t_17 = k_std_map_insert_98859d7c_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_17)) };
}
__nm_Tstrata_types_Result_1bb7cfa0::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_3a87f471::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_c1142074_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_bf08baea_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_af50785b {
let mut r_24: Tstrata_types_Result_af50785b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_af50785b;
let mut t_7: Tstrata_types_Result_af50785b;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_bf08baea_u_k97d5b20e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_af50785b;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af50785b::C0(__f0) => {
let mut v_12: Tstd_Map_d57eb5a3;
let mut t_13: Tstrata_types_Result_165047e6;
let mut r_21: Tstrata_types_Result_af50785b;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_14: Tstrata_types_RoleId;
let mut t_15: Tstrata_types_Result_02d8adfa;
let mut r_19: Tstrata_types_Result_af50785b;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_02d8adfa::C0(__f0) => {
let mut v_16: Tstrata_types_RoleDef;
let mut t_17: Tstd_Map_d57eb5a3;
v_16 = __f0;
t_17 = k_std_map_insert_db10e161_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C0(t_17)) };
}
__nm_Tstrata_types_Result_02d8adfa::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_af50785b::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_af50785b { v: Arc::new(__nm_Tstrata_types_Result_af50785b::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_1980a049_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_c23f7c16_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_db0b5a61 {
let mut r_24: Tstrata_types_Result_db0b5a61;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_db0b5a61;
let mut t_7: Tstrata_types_Result_db0b5a61;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_c23f7c16_u_k7a2fe06d();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_db0b5a61;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db0b5a61::C0(__f0) => {
let mut v_12: Tstd_Map_c09b7cca;
let mut t_13: Tstrata_types_Result_5d158359;
let mut r_21: Tstrata_types_Result_db0b5a61;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_14: Tstrata_types_PolicyId;
let mut t_15: Tstrata_types_Result_cb6346e9;
let mut r_19: Tstrata_types_Result_db0b5a61;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb6346e9::C0(__f0) => {
let mut v_16: Tstrata_types_PolicyDef;
let mut t_17: Tstd_Map_c09b7cca;
v_16 = __f0;
t_17 = k_std_map_insert_aa836071_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C0(t_17)) };
}
__nm_Tstrata_types_Result_cb6346e9::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_db0b5a61::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_db0b5a61 { v: Arc::new(__nm_Tstrata_types_Result_db0b5a61::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_c91d6665_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_map_d0de35a2(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>> { k_strata_kernel_json_de_map_d0de35a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>) };
}

pub fn k_strata_kernel_json_de_map_d0de35a2_l_0(mut cp_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>> {
return { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7> { k_strata_kernel_json_de_map_d0de35a2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>) };
}

pub fn k_strata_kernel_json_de_map_d0de35a2_l_1(mut cp_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7> {
return { let __c0 = cp_31; let __c1 = a0; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_100025a7 { k_strata_kernel_json_de_map_d0de35a2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>) };
}

pub fn k_strata_kernel_json_de_map_d0de35a2_l_2(mut cp_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut cp_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>, mut cp_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_100025a7 {
let mut r_30: Tstrata_types_Result_100025a7;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_9: Tstrata_types_Result_100025a7;
let mut t_10: Tstrata_types_Result_100025a7;
let mut t_12: u64;
let mut t_13: u64;
v_7 = __f0.clone();
t_8 = k_std_map_entries_cdcfb600(v_7);
t_9 = k_strata_kernel_json_de_map_d0de35a2_kf8fee27a();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_11: Tstd_Tuple2_10f8778a;
let mut r_29: Tstrata_types_Result_100025a7;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_100025a7::C0(__f0) => {
let mut v_15: Tstd_Map_cca7c101;
let mut t_17: Tstrata_types_Result_bf59562b;
let mut r_27: Tstrata_types_Result_100025a7;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11.f_0);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_18: Arc<String>;
let mut t_20: Tstrata_types_Result_81c9a660;
let mut r_25: Tstrata_types_Result_100025a7;
v_18 = __f0;
t_20 = (&*(cp_19.clone()))(t_11.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_81c9a660::C0(__f0) => {
let mut v_21: Tstrata_types_RowMark;
let mut t_23: Tstd_Map_cca7c101;
v_21 = __f0;
t_23 = k_std_map_insert_182e4354_u(cp_22.clone(), v_15, v_18, v_21);
r_25 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C0(t_23)) };
}
__nm_Tstrata_types_Result_81c9a660::C1(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_25 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_100025a7::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_100025a7 { v: Arc::new(__nm_Tstrata_types_Result_100025a7::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_29;
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
r_30 = k_strata_kernel_json_de_invalid_28564956_u(a0, __nm_tf242007fb8fafea9());
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_de_map_d59d9a25(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>> { k_strata_kernel_json_de_map_d59d9a25_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>) };
}

pub fn k_strata_kernel_json_de_map_d59d9a25_l_0(mut cp_33: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>> {
return { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>| -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00> { k_strata_kernel_json_de_map_d59d9a25_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>) };
}

pub fn k_strata_kernel_json_de_map_d59d9a25_l_1(mut cp_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut cp_32: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00> {
return { let __c0 = cp_31; let __c1 = a0; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_2e8e7d00 { k_strata_kernel_json_de_map_d59d9a25_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>) };
}

pub fn k_strata_kernel_json_de_map_d59d9a25_l_2(mut cp_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>, mut cp_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>, mut cp_22: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a0: Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00 {
let mut r_30: Tstrata_types_Result_2e8e7d00;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_9: Tstrata_types_Result_2e8e7d00;
let mut t_10: Tstrata_types_Result_2e8e7d00;
let mut t_12: u64;
let mut t_13: u64;
v_7 = __f0.clone();
t_8 = k_std_map_entries_cdcfb600(v_7);
t_9 = k_strata_kernel_json_de_map_d59d9a25_k6ca36dcb();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_11: Tstd_Tuple2_10f8778a;
let mut r_29: Tstrata_types_Result_2e8e7d00;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2e8e7d00::C0(__f0) => {
let mut v_15: Tstd_Map_0cc11342;
let mut t_17: Tstrata_types_Result_0b3adb3f;
let mut r_27: Tstrata_types_Result_2e8e7d00;
v_15 = __f0;
t_17 = (&*(cp_16.clone()))(t_11.f_0);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_18: Tstrata_types_ConstraintId;
let mut t_20: Tstrata_types_Result_73085862;
let mut r_25: Tstrata_types_Result_2e8e7d00;
v_18 = __f0;
t_20 = (&*(cp_19.clone()))(t_11.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73085862::C0(__f0) => {
let mut v_21: Tstrata_types_UniqueDef;
let mut t_23: Tstd_Map_0cc11342;
v_21 = __f0;
t_23 = k_std_map_insert_15326956_u(cp_22.clone(), v_15, v_18, v_21);
r_25 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C0(t_23)) };
}
__nm_Tstrata_types_Result_73085862::C1(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_25 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_2e8e7d00::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_2e8e7d00 { v: Arc::new(__nm_Tstrata_types_Result_2e8e7d00::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_29;
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
r_30 = k_strata_kernel_json_de_invalid_45014c48_u(a0, __nm_tf242007fb8fafea9());
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_de_map_eb6f7020_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>, mut a3: Tstrata_types_Json) -> Tstrata_types_Result_9fde56c7 {
let mut r_24: Tstrata_types_Result_9fde56c7;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_6: Tstrata_types_Result_9fde56c7;
let mut t_7: Tstrata_types_Result_9fde56c7;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0.clone();
t_5 = k_std_map_entries_cdcfb600(v_4);
t_6 = k_strata_kernel_json_de_map_eb6f7020_u_k49e45a31();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.json.de.map");
let mut t_8: Tstd_Tuple2_10f8778a;
let mut r_23: Tstrata_types_Result_9fde56c7;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_12: Tstd_Map_fbadeb07;
let mut t_13: Tstrata_types_Result_bf59562b;
let mut r_21: Tstrata_types_Result_9fde56c7;
v_12 = __f0;
t_13 = (&*(a1.clone()))(t_8.f_0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_Result_ef75d7ff;
let mut r_19: Tstrata_types_Result_9fde56c7;
v_14 = __f0;
t_15 = (&*(a2.clone()))(t_8.f_1);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
let mut v_16: Tstrata_types_ViewSection;
let mut t_17: Tstd_Map_fbadeb07;
v_16 = __f0;
t_17 = k_std_map_insert_0e6b8331_u(a0.clone(), v_12, v_14, v_16);
r_19 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_17)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
r_24 = t_7;
}
_ => {
r_24 = k_strata_kernel_json_de_invalid_d4863d2c_u(a3, __nm_tf242007fb8fafea9());
}
}
}
return r_24;
}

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
let mut r_5: Tstrata_types_Result_bf59562b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_2)) };
}
_ => {
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, __nm_t0531ea26e02805a5());
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_de_u32_8630af84(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_248e2173 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Tstrata_types_Result_c9d0406d;
let mut r_6: Tstrata_types_Result_248e2173;
t_0 = Big::S(0i64);
t_1 = Big::S(4294967295i64);
t_2 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, __nm_t9b720f2e126a321a(), t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_3: Big;
let mut t_4: u32;
v_3 = __f0;
if (((__nm_blt(v_3.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), v_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u32", &*{"u32 out of range"});
} else {
}
t_4 = ((__nm_btos(v_3)) as u32);
r_6 = Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C0(t_4)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0;
r_6 = Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Tstrata_types_Result_c9d0406d;
let mut r_6: Tstrata_types_Result_e6c1e447;
t_0 = Big::S(0i64);
t_1 = k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99();
t_2 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, __nm_t87a99c575b389d0e(), t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_3: Big;
let mut t_4: u64;
v_3 = __f0;
if (((__nm_blt(v_3.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), v_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u64", &*{"u64 out of range"});
} else {
}
t_4 = ((__nm_btos(v_3)) as u64);
r_6 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C0(t_4)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0;
r_6 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99, k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init)) }

pub fn k_strata_kernel_json_de_unexpected_c6831017(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_8: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_8 = __nm_t77413b11a83af426();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = __nm_t4c949cfa2e008785();
} else {
r_1 = __nm_td9a06aa0b3a32f51();
}
r_8 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
v_2 = __f0;
t_3 = __nm_cat(__nm_t268a2aeca1fd23b0(), &*{v_2});
r_8 = __nm_cat(t_3, &*{"`"});
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_4: Arc<String>;
let mut t_5: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_debug_str_366768f8(v_4);
r_8 = __nm_cat(__nm_tcb579fac63f56a9c(), &*{t_5});
}
__nm_Tstrata_types_Json::C4(__f0) => {
r_8 = __nm_tecdf1f8a66dae305();
}
__nm_Tstrata_types_Json::C5(__f0) => {
r_8 = __nm_t82c047cf43d28441();
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.urn_prefix", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid36", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid36", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid36", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid36", &*{"str.byteAt: index out of range"});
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
r_53 = __nm_ce976b50b3a22bcf2();
}
return r_53;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u(mut a0: Arc<String>, mut a1: Big) -> Arc<String> {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_175: Arc<String>;
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(x_0.clone(), t_1);
if (t_2) != 0 {
let mut t_3: Arc<String>;
t_3 = __nm_bdec(x_0);
r_175 = __nm_cat(__nm_t537822ab296a8e62(), &*{t_3});
} else {
r_175 = k_strata_kernel_json_de_uuid_err_89742357_u_o0(x_0, a1, a0);
}
return r_175;
}

fn k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f, k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f__nm_init)) }

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o0(mut x_0: Big, mut a1: Big, mut a0: Arc<String>) -> Arc<String> {
let mut t_4: Big;
let mut t_5: u8;
let mut r_174: Arc<String>;
let mut r_175: Arc<String>;
t_4 = Big::S(45i64);
t_5 = __nm_blt(t_4, x_0.clone());
if (t_5) != 0 {
let mut t_6: Arc<String>;
t_6 = __nm_bdec(x_0);
r_174 = __nm_cat(__nm_t537822ab296a8e62(), &*{t_6});
} else {
r_174 = k_strata_kernel_json_de_uuid_err_89742357_u_o1(a1, x_0, a0);
}
r_175 = r_174;
return r_175;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o1(mut a1: Big, mut x_0: Big, mut a0: Arc<String>) -> Arc<String> {
let mut t_7: Big;
let mut t_8: u8;
let mut r_25: u8;
let mut x_26: u8;
let mut r_33: u8;
let mut x_34: u8;
let mut r_36: Big;
let mut x_37: Big;
let mut r_39: Big;
let mut x_40: Big;
let mut r_42: Big;
let mut x_43: Big;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: u64;
let mut x_47: Arc<String>;
let mut t_48: Arc<Vec<u32>>;
let mut t_49: Big;
let mut t_50: Arc<Vec<Big>>;
let mut t_51: Tstd_Option_ac72a09a;
let mut t_52: Big;
let mut t_53: Tstd_Tuple5_9a180838;
let mut t_54: Tstd_Tuple5_9a180838;
let mut t_56: u64;
let mut t_57: u64;
let mut x_111: Tstd_Tuple5_9a180838;
let mut r_173: Arc<String>;
let mut r_174: Arc<String>;
t_7 = Big::S(0i64);
t_8 = __nm_beq(a1.clone(), t_7);
if (t_8) != 0 {
r_25 = k_strata_kernel_json_de_uuid_err_89742357_u_o2(x_0.clone(), a0.clone());
} else {
r_25 = 0u8;
}
x_26 = r_25;
if (x_26) != 0 {
r_33 = 0u8;
} else {
let mut t_27: Big;
let mut t_28: u8;
let mut r_32: u8;
t_27 = Big::S(0i64);
t_28 = __nm_beq(a1.clone(), t_27);
if (t_28) != 0 {
let mut t_29: Big;
let mut t_30: u8;
let mut r_31: u8;
t_29 = Big::S(9i64);
t_30 = __nm_ble(t_29, x_0.clone());
if (t_30) != 0 {
r_31 = k_strata_kernel_json_de_urn_prefix_255a88cd(a0.clone());
} else {
r_31 = 0u8;
}
r_32 = r_31;
} else {
r_32 = 0u8;
}
r_33 = r_32;
}
x_34 = r_33;
if (x_26) != 0 {
r_36 = Big::S(1i64);
} else {
let mut r_35: Big;
if (x_34) != 0 {
r_35 = Big::S(9i64);
} else {
r_35 = Big::S(0i64);
}
r_36 = r_35;
}
x_37 = r_36;
if (x_26) != 0 {
let mut t_38: Big;
t_38 = Big::S(1i64);
r_39 = __nm_bsub(x_0.clone(), t_38);
} else {
r_39 = x_0.clone();
}
x_40 = r_39;
if (x_26) != 0 {
r_42 = Big::S(1i64);
} else {
let mut r_41: Big;
if (x_34) != 0 {
r_41 = Big::S(3i64);
} else {
r_41 = a1;
}
r_42 = r_41;
}
x_43 = r_42;
t_44 = __nm_bsub(x_40.clone(), x_37.clone());
t_45 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_37.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), Big::S(0i64))) | (((__nm_blt(t_45.clone(), x_37.clone())) | (__nm_blt(__nm_bsub(t_45.clone(), x_37.clone()), t_44.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"str.slice: range out of bounds"});
} else {
}
t_46 = (((__nm_btos(x_37.clone())) as u64)).wrapping_add(((__nm_btos(t_44.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_37.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_46)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"str.slice: not on character boundaries"});
} else {
}
x_47 = __nm_sslice(&*{a0}, ((__nm_btos(x_37.clone())) as u64), ((__nm_btos(t_44)) as u64));
t_48 = k_std_str_chars_34ebed42(x_47);
t_49 = Big::S(0i64);
t_50 = k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f();
t_51 = __nm_ce976b50b3a22bcf2();
t_52 = Big::S(0i64);
t_53 = Tstd_Tuple5_9a180838 { f_0: x_43, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52 };
t_54 = t_53;
t_56 = 0u64;
t_57 = (t_48.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.json.de.uuid_err");
let mut t_55: u32;
let mut r_110: Tstd_Tuple5_9a180838;
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_48[__nm_ix(t_56)].clone();
{ let __nm_s = t_54.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_110 = k_strata_kernel_json_de_uuid_err_89742357_u_o3(t_55, t_54, x_37.clone());
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_110 = t_54;
}
_ => {
__nm_trap();
}
}
}
t_54 = r_110;
t_56 = (t_56).wrapping_add(1u64);
}
x_111 = t_54;
{ let __nm_s = x_111.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_173 = k_strata_kernel_json_de_uuid_err_89742357_u_o4(x_111, x_0, x_40, x_37);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_172: Arc<String>;
v_172 = __f0.clone();
r_173 = v_172;
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
return r_174;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o2(mut x_0: Big, mut a0: Arc<String>) -> u8 {
let mut t_9: Big;
let mut t_10: u8;
let mut r_24: u8;
let mut r_25: u8;
t_9 = Big::S(2i64);
t_10 = __nm_ble(t_9, x_0.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_23: u8;
t_11 = Big::S(0i64);
t_12 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"str.byteAt: index out of range"});
} else {
}
t_13 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_11)) as u64));
t_14 = __nm_bofu(((t_13) as u128));
t_15 = Big::S(123i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: Big;
let mut t_22: Big;
t_17 = Big::S(1i64);
t_18 = __nm_bsub(x_0, t_17);
t_19 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"str.byteAt: index out of range"});
} else {
}
t_20 = __nm_sbat(&*{a0}, ((__nm_btos(t_18)) as u64));
t_21 = __nm_bofu(((t_20) as u128));
t_22 = Big::S(125i64);
r_23 = __nm_beq(t_21, t_22);
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
r_25 = r_24;
return r_25;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o3(mut t_55: u32, mut t_54: Tstd_Tuple5_9a180838, mut x_37: Big) -> Tstd_Tuple5_9a180838 {
let mut x_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut r_68: Big;
let mut x_69: Big;
let mut t_70: Big;
let mut t_71: u8;
let mut r_85: u8;
let mut r_108: Tstd_Tuple5_9a180838;
let mut r_110: Tstd_Tuple5_9a180838;
x_59 = k_std_char_code_b1b749bb(t_55);
t_60 = Big::S(128i64);
t_61 = __nm_blt(x_59.clone(), t_60);
if (t_61) != 0 {
r_68 = Big::S(1i64);
} else {
let mut t_62: Big;
let mut t_63: u8;
let mut r_67: Big;
t_62 = Big::S(2048i64);
t_63 = __nm_blt(x_59.clone(), t_62);
if (t_63) != 0 {
r_67 = Big::S(2i64);
} else {
let mut t_64: Big;
let mut t_65: u8;
let mut r_66: Big;
t_64 = Big::S(65536i64);
t_65 = __nm_blt(x_59.clone(), t_64);
if (t_65) != 0 {
r_66 = Big::S(3i64);
} else {
r_66 = Big::S(4i64);
}
r_67 = r_66;
}
r_68 = r_67;
}
x_69 = __nm_badd(t_54.f_4.clone(), r_68);
t_70 = Big::S(48i64);
t_71 = __nm_blt(x_59.clone(), t_70);
if (t_71) != 0 {
r_85 = 0u8;
} else {
let mut t_72: Big;
let mut t_73: u8;
let mut r_84: u8;
t_72 = Big::S(57i64);
t_73 = __nm_ble(x_59.clone(), t_72);
if (t_73) != 0 {
r_84 = 1u8;
} else {
let mut t_74: Big;
let mut t_75: u8;
let mut r_83: u8;
t_74 = Big::S(65i64);
t_75 = __nm_blt(x_59.clone(), t_74);
if (t_75) != 0 {
r_83 = 0u8;
} else {
let mut t_76: Big;
let mut t_77: u8;
let mut r_82: u8;
t_76 = Big::S(70i64);
t_77 = __nm_ble(x_59.clone(), t_76);
if (t_77) != 0 {
r_82 = 1u8;
} else {
let mut t_78: Big;
let mut t_79: u8;
let mut r_81: u8;
t_78 = Big::S(97i64);
t_79 = __nm_blt(x_59.clone(), t_78);
if (t_79) != 0 {
r_81 = 0u8;
} else {
let mut t_80: Big;
t_80 = Big::S(102i64);
r_81 = __nm_ble(x_59.clone(), t_80);
}
r_82 = r_81;
}
r_83 = r_82;
}
r_84 = r_83;
}
r_85 = r_84;
}
if (r_85) != 0 {
let mut t_86: Tstd_Option_ac72a09a;
t_86 = __nm_ce976b50b3a22bcf2();
r_108 = Tstd_Tuple5_9a180838 { f_0: t_54.f_0, f_1: t_54.f_1, f_2: t_54.f_2, f_3: t_86, f_4: x_69 };
} else {
let mut t_87: Big;
let mut t_88: u8;
let mut r_107: Tstd_Tuple5_9a180838;
t_87 = Big::S(45i64);
t_88 = __nm_beq(x_59.clone(), t_87);
if (t_88) != 0 {
let mut t_89: Big;
let mut t_90: u8;
let mut r_91: Big;
let mut t_92: Big;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: u8;
let mut r_96: Arc<Vec<Big>>;
let mut t_97: Tstd_Option_ac72a09a;
t_89 = Big::S(0i64);
t_90 = __nm_beq(t_54.f_0.clone(), t_89);
if (t_90) != 0 {
r_91 = Big::S(2i64);
} else {
r_91 = t_54.f_0;
}
t_92 = Big::S(1i64);
t_93 = __nm_badd(t_54.f_1.clone(), t_92);
t_94 = Big::S(4i64);
t_95 = __nm_blt(t_54.f_1, t_94);
if (t_95) != 0 {
r_96 = { let mut __t = t_54.f_2; let __v = t_54.f_4; __nm_push("strata.kernel.json.de.uuid_err", &mut __t, __v); __t };
} else {
r_96 = t_54.f_2;
}
t_97 = __nm_ce976b50b3a22bcf2();
r_107 = Tstd_Tuple5_9a180838 { f_0: r_91, f_1: t_93, f_2: r_96, f_3: t_97, f_4: x_69 };
} else {
let mut t_98: Arc<Vec<Big>>;
let mut t_99: Arc<Vec<Big>>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Big;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Tstd_Option_ac72a09a;
t_98 = k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f();
t_99 = { let mut __t = t_98; let __v = x_59; __nm_push("strata.kernel.json.de.uuid_err", &mut __t, __v); __t };
t_100 = k_std_unicode_encode_7dd1ca56(t_99);
t_101 = __nm_cat(__nm_tce23d3e345b30f71(), &*{t_100});
t_102 = __nm_cat(t_101, &*{"` at "});
t_103 = __nm_badd(t_54.f_4, x_37);
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(t_102, &*{t_104});
t_106 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_105)) };
r_107 = Tstd_Tuple5_9a180838 { f_0: t_54.f_0, f_1: t_54.f_1, f_2: t_54.f_2, f_3: t_106, f_4: x_69 };
}
r_108 = r_107;
}
r_110 = r_108;
return r_110;
}

pub fn k_strata_kernel_json_de_uuid_err_89742357_u_o4(mut x_111: Tstd_Tuple5_9a180838, mut x_0: Big, mut x_40: Big, mut x_37: Big) -> Arc<String> {
let mut t_112: Big;
let mut t_113: u8;
let mut r_171: Arc<String>;
let mut r_173: Arc<String>;
t_112 = Big::S(0i64);
t_113 = __nm_beq(x_111.f_0, t_112);
if (t_113) != 0 {
let mut t_114: Arc<String>;
t_114 = __nm_bdec(x_0);
r_171 = __nm_cat(__nm_t537822ab296a8e62(), &*{t_114});
} else {
let mut t_115: Big;
let mut t_116: u8;
let mut r_170: Arc<String>;
t_115 = Big::S(4i64);
t_116 = __nm_beq(x_111.f_1.clone(), t_115);
if (t_116) != 0 {
let mut t_117: Big;
let mut t_118: Big;
let mut t_119: Big;
let mut t_120: Big;
let mut t_121: u8;
let mut r_166: Arc<String>;
t_117 = Big::S(0i64);
t_118 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_118, t_117.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_119 = x_111.f_2[__nm_ix(((__nm_btos(t_117)) as u64))].clone();
t_120 = Big::S(8i64);
t_121 = __nm_beq(t_119, t_120);
if (t_121) != 0 {
let mut t_122: Big;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: Big;
let mut t_126: u8;
let mut r_161: Arc<String>;
t_122 = Big::S(1i64);
t_123 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_122.clone(), Big::S(0i64))) | (__nm_ble(t_123, t_122.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_124 = x_111.f_2[__nm_ix(((__nm_btos(t_122)) as u64))].clone();
t_125 = Big::S(13i64);
t_126 = __nm_beq(t_124, t_125);
if (t_126) != 0 {
let mut t_127: Big;
let mut t_128: Big;
let mut t_129: Big;
let mut t_130: Big;
let mut t_131: u8;
let mut r_154: Arc<String>;
t_127 = Big::S(2i64);
t_128 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_127.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_127.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_129 = x_111.f_2[__nm_ix(((__nm_btos(t_127)) as u64))].clone();
t_130 = Big::S(18i64);
t_131 = __nm_beq(t_129, t_130);
if (t_131) != 0 {
let mut t_132: Big;
let mut t_133: Big;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u8;
let mut r_147: Arc<String>;
t_132 = Big::S(3i64);
t_133 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_132.clone(), Big::S(0i64))) | (__nm_ble(t_133, t_132.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_134 = x_111.f_2[__nm_ix(((__nm_btos(t_132)) as u64))].clone();
t_135 = Big::S(23i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
let mut t_137: Big;
let mut t_138: Big;
let mut t_139: Big;
let mut t_140: Arc<String>;
t_137 = __nm_bsub(x_40, x_37);
t_138 = Big::S(24i64);
t_139 = __nm_bsub(t_137, t_138);
t_140 = __nm_bdec(t_139);
r_147 = __nm_cat(__nm_tadef99c64ad2d301(), &*{t_140});
} else {
let mut t_141: Big;
let mut t_142: Big;
let mut t_143: Big;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: Arc<String>;
t_141 = Big::S(3i64);
t_142 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_141.clone(), Big::S(0i64))) | (__nm_ble(t_142, t_141.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_143 = {x_111.f_2}[__nm_ix(((__nm_btos(t_141)) as u64))].clone();
t_144 = Big::S(19i64);
t_145 = __nm_bsub(t_143, t_144);
t_146 = __nm_bdec(t_145);
r_147 = __nm_cat(__nm_tc56e77ef01828e65(), &*{t_146});
}
r_154 = r_147;
} else {
let mut t_148: Big;
let mut t_149: Big;
let mut t_150: Big;
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: Arc<String>;
t_148 = Big::S(2i64);
t_149 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_148.clone(), Big::S(0i64))) | (__nm_ble(t_149, t_148.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_150 = {x_111.f_2}[__nm_ix(((__nm_btos(t_148)) as u64))].clone();
t_151 = Big::S(14i64);
t_152 = __nm_bsub(t_150, t_151);
t_153 = __nm_bdec(t_152);
r_154 = __nm_cat(__nm_tbe81cd15abd864a0(), &*{t_153});
}
r_161 = r_154;
} else {
let mut t_155: Big;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: Arc<String>;
t_155 = Big::S(1i64);
t_156 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_155.clone(), Big::S(0i64))) | (__nm_ble(t_156, t_155.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_157 = {x_111.f_2}[__nm_ix(((__nm_btos(t_155)) as u64))].clone();
t_158 = Big::S(9i64);
t_159 = __nm_bsub(t_157, t_158);
t_160 = __nm_bdec(t_159);
r_161 = __nm_cat(__nm_tb4790f0c159e300f(), &*{t_160});
}
r_166 = r_161;
} else {
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: Arc<String>;
t_162 = Big::S(0i64);
t_163 = __nm_bofu((((x_111.f_2.len() as u64)) as u128));
if (((__nm_blt(t_162.clone(), Big::S(0i64))) | (__nm_ble(t_163, t_162.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_err", &*{"array: out of bounds"});
} else {
}
t_164 = {x_111.f_2}[__nm_ix(((__nm_btos(t_162)) as u64))].clone();
t_165 = __nm_bdec(t_164);
r_166 = __nm_cat(__nm_t6fb350ffe7093c78(), &*{t_165});
}
r_170 = r_166;
} else {
let mut t_167: Big;
let mut t_168: Big;
let mut t_169: Arc<String>;
t_167 = Big::S(1i64);
t_168 = __nm_badd(x_111.f_1, t_167);
t_169 = __nm_bdec(t_168);
r_170 = __nm_cat(__nm_tdf212f028741c05e(), &*{t_169});
}
r_171 = r_170;
}
r_173 = r_171;
return r_173;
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
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.byteAt: index out of range"});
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
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.slice: range out of bounds"});
} else {
}
t_23 = (((__nm_btos(t_20.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.slice: not on character boundaries"});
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
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.slice: range out of bounds"});
} else {
}
t_34 = (((__nm_btos(t_31.clone())) as u64)).wrapping_add(((__nm_btos(t_32.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_31.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_34)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_shape", &*{"str.slice: not on character boundaries"});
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
let mut r_44: Tstd_Option_ac72a09a;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(32i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_39: Tstd_Option_ac72a09a;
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
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u64;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u64;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u64;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u64;
let mut t_37: Arc<String>;
let mut x_38: Arc<String>;
t_6 = Big::S(0i64);
t_7 = Big::S(8i64);
t_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_6.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_6.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: range out of bounds"});
} else {
}
t_9 = (((__nm_btos(t_6.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_10 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_6)) as u64), ((__nm_btos(t_7)) as u64));
t_11 = __nm_cat(t_10, &*{"-"});
t_12 = Big::S(8i64);
t_13 = Big::S(4i64);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_12.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_12.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: range out of bounds"});
} else {
}
t_15 = (((__nm_btos(t_12.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_12.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_16 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_12)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = __nm_cat(t_11, &*{t_16});
t_18 = __nm_cat(t_17, &*{"-"});
t_19 = Big::S(12i64);
t_20 = Big::S(4i64);
t_21 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), t_19.clone()), t_20.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: range out of bounds"});
} else {
}
t_22 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(t_20.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_23 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_19)) as u64), ((__nm_btos(t_20)) as u64));
t_24 = __nm_cat(t_18, &*{t_23});
t_25 = __nm_cat(t_24, &*{"-"});
t_26 = Big::S(16i64);
t_27 = Big::S(4i64);
t_28 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), t_26.clone()), t_27.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: range out of bounds"});
} else {
}
t_29 = (((__nm_btos(t_26.clone())) as u64)).wrapping_add(((__nm_btos(t_27.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_26.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_29)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_30 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_26)) as u64), ((__nm_btos(t_27)) as u64));
t_31 = __nm_cat(t_25, &*{t_30});
t_32 = __nm_cat(t_31, &*{"-"});
t_33 = Big::S(20i64);
t_34 = Big::S(12i64);
t_35 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), t_33.clone())) | (__nm_blt(__nm_bsub(t_35.clone(), t_33.clone()), t_34.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: range out of bounds"});
} else {
}
t_36 = (((__nm_btos(t_33.clone())) as u64)).wrapping_add(((__nm_btos(t_34.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_33.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_36)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.uuid_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_37 = __nm_sslice(&*{a0}, ((__nm_btos(t_33)) as u64), ((__nm_btos(t_34)) as u64));
x_38 = __nm_cat(t_32, &*{t_37});
r_39 = k_strata_kernel_json_de_uuid36_2cac683c(x_38);
} else {
r_39 = __nm_ce976b50b3a22bcf2();
}
r_44 = r_39;
} else {
let mut t_40: Tstd_Tuple2_4b9ecb9a;
let mut t_41: Big;
let mut t_42: u8;
let mut r_43: Tstd_Option_ac72a09a;
t_40 = k_strata_kernel_json_de_uuid_shape_9a56b3ff(a0);
t_41 = Big::S(2i64);
t_42 = __nm_beq(t_40.f_1, t_41);
if (t_42) != 0 {
r_43 = k_strata_kernel_json_de_uuid36_2cac683c(t_40.f_0);
} else {
r_43 = __nm_ce976b50b3a22bcf2();
}
r_44 = r_43;
}
return r_44;
}

struct __nm_Ks {
__nm_c9f673f5a2a69a1cd: std::cell::RefCell<Option<Tstd_Option_fe180200>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t02b13dc1e5881542: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0531ea26e02805a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08dffcccf46a6a78: std::cell::RefCell<Option<Arc<String>>>,
__nm_t24f44a60b4bdddb5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t268a2aeca1fd23b0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b8cd80840d11ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48af7124208fa9d9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a57d28d1e610d7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4c949cfa2e008785: std::cell::RefCell<Option<Arc<String>>>,
__nm_t537822ab296a8e62: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fb350ffe7093c78: std::cell::RefCell<Option<Arc<String>>>,
__nm_t709195d662eaa75b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t82c047cf43d28441: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87a99c575b389d0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9b720f2e126a321a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tadef99c64ad2d301: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4790f0c159e300f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb95b6cb639d990e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe81cd15abd864a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc56e77ef01828e65: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcb579fac63f56a9c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tce23d3e345b30f71: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9a06aa0b3a32f51: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf212f028741c05e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecdf1f8a66dae305: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf242007fb8fafea9: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8da3ad9734598e8: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7: std::cell::RefCell<Option<Tstd_Option_fe180200>>,
k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99: std::cell::RefCell<Option<Big>>,
k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c9f673f5a2a69a1cd: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t02b13dc1e5881542: std::cell::RefCell::new(None), __nm_t0531ea26e02805a5: std::cell::RefCell::new(None), __nm_t08dffcccf46a6a78: std::cell::RefCell::new(None), __nm_t24f44a60b4bdddb5: std::cell::RefCell::new(None), __nm_t268a2aeca1fd23b0: std::cell::RefCell::new(None), __nm_t3b8cd80840d11ba8: std::cell::RefCell::new(None), __nm_t48af7124208fa9d9: std::cell::RefCell::new(None), __nm_t4a57d28d1e610d7f: std::cell::RefCell::new(None), __nm_t4c949cfa2e008785: std::cell::RefCell::new(None), __nm_t537822ab296a8e62: std::cell::RefCell::new(None), __nm_t6fb350ffe7093c78: std::cell::RefCell::new(None), __nm_t709195d662eaa75b: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t82c047cf43d28441: std::cell::RefCell::new(None), __nm_t87a99c575b389d0e: std::cell::RefCell::new(None), __nm_t9b720f2e126a321a: std::cell::RefCell::new(None), __nm_tadef99c64ad2d301: std::cell::RefCell::new(None), __nm_tb4790f0c159e300f: std::cell::RefCell::new(None), __nm_tb95b6cb639d990e6: std::cell::RefCell::new(None), __nm_tbe81cd15abd864a0: std::cell::RefCell::new(None), __nm_tc56e77ef01828e65: std::cell::RefCell::new(None), __nm_tcb579fac63f56a9c: std::cell::RefCell::new(None), __nm_tce23d3e345b30f71: std::cell::RefCell::new(None), __nm_td9a06aa0b3a32f51: std::cell::RefCell::new(None), __nm_tdf212f028741c05e: std::cell::RefCell::new(None), __nm_tecdf1f8a66dae305: std::cell::RefCell::new(None), __nm_tf242007fb8fafea9: std::cell::RefCell::new(None), __nm_tf8da3ad9734598e8: std::cell::RefCell::new(None), k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7: std::cell::RefCell::new(None), k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99: std::cell::RefCell::new(None), k_strata_kernel_json_de_uuid_err_89742357_u_k5de9973f: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c9f673f5a2a69a1cd() -> Tstd_Option_fe180200 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f673f5a2a69a1cd, || Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t02b13dc1e5881542() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t02b13dc1e5881542, || Arc::new(String::from("i64")))) }
#[inline]
fn __nm_t0531ea26e02805a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0531ea26e02805a5, || Arc::new(String::from("a string")))) }
#[inline]
fn __nm_t08dffcccf46a6a78() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08dffcccf46a6a78, || Arc::new(String::from("a boolean")))) }
#[inline]
fn __nm_t24f44a60b4bdddb5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t24f44a60b4bdddb5, || Arc::new(String::from("invalid type: ")))) }
#[inline]
fn __nm_t268a2aeca1fd23b0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t268a2aeca1fd23b0, || Arc::new(String::from("integer `")))) }
#[inline]
fn __nm_t3b8cd80840d11ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b8cd80840d11ba8, || Arc::new(String::from("-")))) }
#[inline]
fn __nm_t48af7124208fa9d9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48af7124208fa9d9, || Arc::new(String::from("a sequence")))) }
#[inline]
fn __nm_t4a57d28d1e610d7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a57d28d1e610d7f, || Arc::new(String::from("invalid value: integer `")))) }
#[inline]
fn __nm_t4c949cfa2e008785() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4c949cfa2e008785, || Arc::new(String::from("boolean `true`")))) }
#[inline]
fn __nm_t537822ab296a8e62() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t537822ab296a8e62, || Arc::new(String::from("invalid length: found ")))) }
#[inline]
fn __nm_t6fb350ffe7093c78() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fb350ffe7093c78, || Arc::new(String::from("invalid group length in group 0: expected 8, found ")))) }
#[inline]
fn __nm_t709195d662eaa75b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t709195d662eaa75b, || Arc::new(String::from("item ")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t82c047cf43d28441() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t82c047cf43d28441, || Arc::new(String::from("map")))) }
#[inline]
fn __nm_t87a99c575b389d0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87a99c575b389d0e, || Arc::new(String::from("u64")))) }
#[inline]
fn __nm_t9b720f2e126a321a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9b720f2e126a321a, || Arc::new(String::from("u32")))) }
#[inline]
fn __nm_tadef99c64ad2d301() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tadef99c64ad2d301, || Arc::new(String::from("invalid group length in group 4: expected 12, found ")))) }
#[inline]
fn __nm_tb4790f0c159e300f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4790f0c159e300f, || Arc::new(String::from("invalid group length in group 1: expected 4, found ")))) }
#[inline]
fn __nm_tb95b6cb639d990e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb95b6cb639d990e6, || Arc::new(String::from("an array of distinct items")))) }
#[inline]
fn __nm_tbe81cd15abd864a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe81cd15abd864a0, || Arc::new(String::from("invalid group length in group 2: expected 4, found ")))) }
#[inline]
fn __nm_tc56e77ef01828e65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc56e77ef01828e65, || Arc::new(String::from("invalid group length in group 3: expected 4, found ")))) }
#[inline]
fn __nm_tcb579fac63f56a9c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcb579fac63f56a9c, || Arc::new(String::from("string ")))) }
#[inline]
fn __nm_tce23d3e345b30f71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tce23d3e345b30f71, || Arc::new(String::from("invalid character: found `")))) }
#[inline]
fn __nm_td9a06aa0b3a32f51() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9a06aa0b3a32f51, || Arc::new(String::from("boolean `false`")))) }
#[inline]
fn __nm_tdf212f028741c05e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf212f028741c05e, || Arc::new(String::from("invalid group count: expected 5, found ")))) }
#[inline]
fn __nm_tecdf1f8a66dae305() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecdf1f8a66dae305, || Arc::new(String::from("sequence")))) }
#[inline]
fn __nm_tf242007fb8fafea9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf242007fb8fafea9, || Arc::new(String::from("a map")))) }
#[inline]
fn __nm_tf8da3ad9734598e8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8da3ad9734598e8, || Arc::new(String::from("invalid type: floating point `")))) }

