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
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_agents_cyc_9::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_c96297e8 {
C0,
C1(Tstrata_kernel_segments_Batch),
}
#[derive(Clone)]
pub struct Tstd_Option_c96297e8 { pub v: Arc<__nm_Tstd_Option_c96297e8> }

impl Tstd_Option_c96297e8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9c80922e {
pub f_0: Tstrata_kernel_segments_Referencing,
pub f_1: Arc<Vec<Tstrata_types_Record>>,
}

impl Tstd_Tuple2_9c80922e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9c80922e { f_0: Tstrata_kernel_segments_Referencing { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_RecordId { f_0: 0u64 } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9fae6ad9 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Batch>>,
}

impl Tstd_Tuple2_9fae6ad9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9fae6ad9 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_ac63af33 {
pub f_0: Tstd_Set_129b97bf,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_2: Arc<Vec<Tstrata_kernel_segments_Batch>>,
}

impl Tstd_Tuple3_ac63af33 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_ac63af33 { f_0: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_6d2c9438 {
pub f_0: Tstd_Set_129b97bf,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_2: Tstd_Option_9c2dd50d,
pub f_3: u8,
pub f_4: Big,
}

impl Tstd_Tuple5_6d2c9438 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_6d2c9438 { f_0: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_3: 0u8, f_4: Big::default() } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_CopyDependency {
pub f_0: Tstrata_types_SettingId,
pub f_1: u64,
pub f_2: u64,
pub f_3: Tstrata_kernel_settings_Refinement,
}

impl Tstrata_kernel_settings_CopyDependency {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_CopyDependency { f_0: Tstrata_types_SettingId { f_0: Arc::new(String::new()) }, f_1: 0u64, f_2: 0u64, f_3: Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_settings_Refinement {
C0,
C1(Tstrata_types_TeamId),
C2(Tstrata_types_PrincipalId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_settings_Refinement { pub v: Arc<__nm_Tstrata_kernel_settings_Refinement> }

impl Tstrata_kernel_settings_Refinement {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_SettingView {
pub f_0: Tstrata_types_SettingDef,
pub f_1: Tstrata_types_SettingResolution,
pub f_2: Tstd_Set_be3942e6,
pub f_3: u64,
pub f_4: u64,
}

impl Tstrata_kernel_settings_SettingView {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_SettingView { f_0: Tstrata_types_SettingDef { f_0: Tstrata_types_SettingId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_SettingType { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_4: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_5: Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) }, f_6: Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) } }, f_1: Tstrata_types_SettingResolution { f_0: Tstrata_types_SettingId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_2: Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) }, f_3: Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) }, f_4: 0u64, f_5: 0u64 }, f_2: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_f114a8ef {
C0(Tstrata_kernel_segments_SegmentWrite),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_f114a8ef { pub v: Arc<__nm_Tstrata_types_Result_f114a8ef> }

impl Tstrata_types_Result_f114a8ef {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } })) } }
}

pub fn k_std_array_all_9f9adb6c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_4deb9a73_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_a50ee0a0_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_bsearch_85c07e0c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Target) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c8a45f0c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_fb89db06_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>, mut a2: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a3: Tstrata_kernel_segments_Referencing) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e3ba14ef_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_c8a45f0c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Target, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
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

pub fn k_std_array_bsearch_go_e3ba14ef_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>, mut a2: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a3: Tstrata_kernel_segments_Referencing, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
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

pub fn k_std_array_concat_27633ede_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<Vec<Tstrata_kernel_segments_Batch>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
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

pub fn k_std_array_concat_5dae7524_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Referencing>>) -> Arc<Vec<Tstrata_kernel_segments_Referencing>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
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

pub fn k_std_array_concat_85ba4464_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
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

pub fn k_std_array_filter_95bb7281_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_95bb7281_u_k837d3540();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_std_array_filter_95bb7281_u_k837d3540__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
}

pub fn k_std_array_filter_95bb7281_u_k837d3540() -> Arc<Vec<Tstrata_kernel_segments_Target>> { __nm_konst(12185195684474370979u64, "k_std_array_filter_95bb7281_u_k837d3540", k_std_array_filter_95bb7281_u_k837d3540__nm_init) }

pub fn k_std_array_insert_at_0a2e8aa4_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a1: Big, mut a2: Tstrata_kernel_segments_Referencing) -> Arc<Vec<Tstrata_kernel_segments_Referencing>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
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
return k_std_array_concat_5dae7524_u(t_3, t_7);
}

pub fn k_std_array_insert_at_bcad8568_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a1: Big, mut a2: Tstrata_kernel_segments_Target) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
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
return k_std_array_concat_85ba4464_u(t_3, t_7);
}

fn k_std_set_empty_1d526e9c__nm_init() -> Tstd_Set_1e124318 {
return k_std_set_empty_1d526e9c_kdb095f55();
}

pub fn k_std_set_empty_1d526e9c() -> Tstd_Set_1e124318 { __nm_konst(13810246055473099709u64, "k_std_set_empty_1d526e9c", k_std_set_empty_1d526e9c__nm_init) }

fn k_std_set_empty_1d526e9c_kdb095f55__nm_init() -> Tstd_Set_1e124318 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
return Tstd_Set_1e124318 { f_0: t_0 };
}

pub fn k_std_set_empty_1d526e9c_kdb095f55() -> Tstd_Set_1e124318 { __nm_konst(12989454534843172426u64, "k_std_set_empty_1d526e9c_kdb095f55", k_std_set_empty_1d526e9c_kdb095f55__nm_init) }

fn k_std_set_empty_f7be649e__nm_init() -> Tstd_Set_20622254 {
return k_std_set_empty_f7be649e_k0e26ece0();
}

pub fn k_std_set_empty_f7be649e() -> Tstd_Set_20622254 { __nm_konst(8012437411302073170u64, "k_std_set_empty_f7be649e", k_std_set_empty_f7be649e__nm_init) }

fn k_std_set_empty_f7be649e_k0e26ece0__nm_init() -> Tstd_Set_20622254 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Set_20622254 { f_0: t_0 };
}

pub fn k_std_set_empty_f7be649e_k0e26ece0() -> Tstd_Set_20622254 { __nm_konst(16798283439067468722u64, "k_std_set_empty_f7be649e_k0e26ece0", k_std_set_empty_f7be649e_k0e26ece0__nm_init) }

pub fn k_std_set_insert_2b2ce73a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Tstd_Set_20622254, mut a2: Tstrata_kernel_segments_Referencing) -> Tstd_Set_20622254 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { k_std_set_insert_2b2ce73a_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>) };
t_2 = k_std_set_elements_605ceef8(a1.clone());
x_3 = k_std_array_bsearch_fb89db06_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_605ceef8(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_0a2e8aa4_u(t_6, t_9, a2);
r_11 = Tstd_Set_20622254 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_2b2ce73a_u_l_0(mut a0: Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing {
return a0;
}

pub fn k_std_set_insert_4f68949e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Tstd_Set_1e124318, mut a2: Tstrata_kernel_segments_Target) -> Tstd_Set_1e124318 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { k_std_set_insert_4f68949e_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>) };
t_2 = k_std_set_elements_c3cea6e8(a1.clone());
x_3 = k_std_array_bsearch_85c07e0c_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_c3cea6e8(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_bcad8568_u(t_6, t_9, a2);
r_11 = Tstd_Set_1e124318 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_4f68949e_u_l_0(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target {
return a0;
}

pub fn k_std_set_of_array_dfdbf636_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Referencing>>) -> Tstd_Set_20622254 {
let mut t_0: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_1: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_2: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_f7be649e();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_2b2ce73a_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_agents_visible_operations_713587f8(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<Vec<Tstd_Tuple2_075b27df>> { k_strata_kernel_agents_visible_operations_713587f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>>>) };
}

fn k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7() -> Tstrata_types_AgentPolicy { __nm_konst(5421808153383351281u64, "k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7", k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7__nm_init) }

fn k_strata_kernel_agents_visible_operations_713587f8_ka0da094d__nm_init() -> Arc<Vec<Tstd_Tuple2_075b27df>> {
return Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_ka0da094d() -> Arc<Vec<Tstd_Tuple2_075b27df>> { __nm_konst(5961664897342826035u64, "k_strata_kernel_agents_visible_operations_713587f8_ka0da094d", k_strata_kernel_agents_visible_operations_713587f8_ka0da094d__nm_init) }

pub fn k_strata_kernel_agents_visible_operations_713587f8_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>> {
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_7: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_16: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_17: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut x_18: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_19: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstd_Tuple2_075b27df = Tstd_Tuple2_075b27df::__nm_zero();
let mut r_26: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_28: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
t_2 = Big::S(0i64);
t_3 = k_strata_kernel_agents_admin_powers_9aa32daf_u(cp_1.f_6.clone(), cp_1.f_5.clone(), a0.clone());
t_4 = k_std_set_size_09cafd70(t_3);
t_5 = __nm_blt(t_2, t_4);
if (t_5) != 0 {
r_28 = k_strata_kernel_agents_visible_operations_713587f8_ka0da094d();
} else {
t_6 = cp_1.f_5.f_12.clone();
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_27 = k_strata_kernel_agents_visible_operations_713587f8_ka0da094d();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_7 = __f0;
t_8 = k_std_map_entries_b25383ff(v_7);
t_9 = k_strata_kernel_agents_visible_operations_713587f8_ka0da094d();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.agents.visible_operations");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = t_11.f_1.f_7.clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_17 = k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_16 = __f0;
r_17 = v_16;
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = k_strata_kernel_agents_visible_operations_713587f8_k24fafcb7();
t_20 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_18.clone(), t_19);
t_21 = ((t_20) ^ (1u8));
t_22 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a0.clone())) };
t_23 = k_strata_kernel_agents_may_invoke_d72525f1_u(cp_1.clone(), t_22, t_11.f_1);
t_24 = ((t_21) & (t_23));
if (t_24) != 0 {
t_25 = Tstd_Tuple2_075b27df { f_0: t_11.f_0, f_1: x_18 };
r_26 = { let mut __t = t_10; let __v = t_25; __nm_push("strata.kernel.agents.visible_operations", &mut __t, __v); __t };
} else {
r_26 = t_10;
}
t_10 = r_26;
t_12 = (t_12).wrapping_add(1u64);
}
r_27 = t_10;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_aggregates_needs_703c5eda(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_aggregates_needs_703c5eda_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_aggregates_needs_703c5eda_k4194d510__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_k4194d510() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(7149356994375266337u64, "k_strata_kernel_aggregates_needs_703c5eda_k4194d510", k_strata_kernel_aggregates_needs_703c5eda_k4194d510__nm_init) }

fn k_strata_kernel_aggregates_needs_703c5eda_kb13ac39c__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_kb13ac39c() -> Tstd_Option_9c2dd50d { __nm_konst(7423614403343712308u64, "k_strata_kernel_aggregates_needs_703c5eda_kb13ac39c", k_strata_kernel_aggregates_needs_703c5eda_kb13ac39c__nm_init) }

fn k_strata_kernel_aggregates_needs_703c5eda_kbc0436b6__nm_init() -> Tstd_Option_661ee55f {
return Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_kbc0436b6() -> Tstd_Option_661ee55f { __nm_konst(195976482823523061u64, "k_strata_kernel_aggregates_needs_703c5eda_kbc0436b6", k_strata_kernel_aggregates_needs_703c5eda_kbc0436b6__nm_init) }

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_0(mut cp_2: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_9: u8 = 0u8;
let mut x_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_13: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_14: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_17: u32 = 0u32;
let mut t_18: u32 = 0u32;
let mut t_19: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>);
let mut t_26: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut r_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_34: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_44a7418e_u(t_1, cp_2.f_8.clone(), a0.f_0.clone());
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_36 = k_strata_kernel_aggregates_needs_703c5eda_k4194d510();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_4 = __f0;
t_7 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_needs_703c5eda_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_8 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_4.clone());
t_9 = k_std_array_any_bec6bf04_u(t_7, t_8);
if (t_9) != 0 {
x_10 = k_strata_kernel_summary_served_key_98acb0bd_u(cp_2.clone(), a0.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_11 = v_4.f_1.clone();
x_12 = a0.f_2;
t_13 = k_strata_kernel_aggregates_needs_703c5eda_kbc0436b6();
t_14 = k_strata_kernel_query_plan_filter_access_441a7a56_u(cp_2, v_4, x_12, t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_15 = k_strata_kernel_aggregates_needs_703c5eda_k4194d510();
t_16 = k_strata_kernel_aggregates_needs_703c5eda_kb13ac39c();
t_17 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_18 = (t_17).wrapping_add(1u32);
t_19 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(x_11, t_16, t_18)) };
r_30 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_30 = k_strata_kernel_aggregates_needs_703c5eda_k4194d510();
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
t_25 = { let __c0 = x_11; let __c1 = v_20; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_StateNeed { k_strata_kernel_aggregates_needs_703c5eda_l_22(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>) };
t_26 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_27 = 0u64;
t_28 = (v_21.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.aggregates.needs");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
{ let __v = (&*(t_25.clone()))(v_21[__nm_ix(t_27)].clone()); __nm_push("strata.kernel.aggregates.needs", &mut t_26, __v); }
t_27 = (t_27).wrapping_add(1u64);
}
r_30 = t_26;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_aggregates_needs_703c5eda_k4194d510();
t_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_31)) };
r_34 = { let mut __t = t_32; let __v = t_33; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
} else {
r_35 = k_strata_kernel_aggregates_needs_703c5eda_k4194d510();
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_22(mut cp_23: Tstrata_types_ObjectTypeId, mut cp_24: Tstrata_types_FieldId, mut a0: Tstrata_types_Value) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(cp_23, cp_24, a0)) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_5(mut cp_6: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_6.f_1);
}

pub fn k_strata_kernel_aggregates_run_aae142fb(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

fn k_strata_kernel_aggregates_run_aae142fb_k067441a8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k067441a8() -> Tstrata_types_ErrorKind { __nm_konst(16744039564620505570u64, "k_strata_kernel_aggregates_run_aae142fb_k067441a8", k_strata_kernel_aggregates_run_aae142fb_k067441a8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1a46a29e__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1a46a29e() -> Arc<String> { __nm_konst(3625271829427675339u64, "k_strata_kernel_aggregates_run_aae142fb_k1a46a29e", k_strata_kernel_aggregates_run_aae142fb_k1a46a29e__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1db91813__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no field "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1db91813() -> Arc<String> { __nm_konst(7820515414613626918u64, "k_strata_kernel_aggregates_run_aae142fb_k1db91813", k_strata_kernel_aggregates_run_aae142fb_k1db91813__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1e443bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot is of another tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1e443bdb() -> Arc<String> { __nm_konst(7366041820416799852u64, "k_strata_kernel_aggregates_run_aae142fb_k1e443bdb", k_strata_kernel_aggregates_run_aae142fb_k1e443bdb__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k270563eb__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k270563eb() -> Arc<String> { __nm_konst(9711040521311345385u64, "k_strata_kernel_aggregates_run_aae142fb_k270563eb", k_strata_kernel_aggregates_run_aae142fb_k270563eb__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k2c301600__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k2c301600() -> Tstd_Option_6699705b { __nm_konst(4772148809737229694u64, "k_strata_kernel_aggregates_run_aae142fb_k2c301600", k_strata_kernel_aggregates_run_aae142fb_k2c301600__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k3627e44f__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k3627e44f() -> Arc<String> { __nm_konst(3860367195757303998u64, "k_strata_kernel_aggregates_run_aae142fb_k3627e44f", k_strata_kernel_aggregates_run_aae142fb_k3627e44f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k3baf35e0__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k3baf35e0() -> Tstd_Option_414b82b7 { __nm_konst(10170186159357841372u64, "k_strata_kernel_aggregates_run_aae142fb_k3baf35e0", k_strata_kernel_aggregates_run_aae142fb_k3baf35e0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k45476a7d__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k45476a7d() -> Arc<String> { __nm_konst(1970866499464809588u64, "k_strata_kernel_aggregates_run_aae142fb_k45476a7d", k_strata_kernel_aggregates_run_aae142fb_k45476a7d__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4564acc5__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4564acc5() -> Tstd_Option_9c2dd50d { __nm_konst(3716246918462528314u64, "k_strata_kernel_aggregates_run_aae142fb_k4564acc5", k_strata_kernel_aggregates_run_aae142fb_k4564acc5__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4ab59f30__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4ab59f30() -> Arc<String> { __nm_konst(9850403399343189806u64, "k_strata_kernel_aggregates_run_aae142fb_k4ab59f30", k_strata_kernel_aggregates_run_aae142fb_k4ab59f30__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8__nm_init() -> Arc<String> {
return Arc::new(String::from(", which holds more records than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8() -> Arc<String> { __nm_konst(3465032739417031121u64, "k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8", k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k72357652__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k72357652() -> Tstrata_types_ErrorKind { __nm_konst(3117459753567794237u64, "k_strata_kernel_aggregates_run_aae142fb_k72357652", k_strata_kernel_aggregates_run_aae142fb_k72357652__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k7ac330cf__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k7ac330cf() -> Arc<String> { __nm_konst(12563229015611899348u64, "k_strata_kernel_aggregates_run_aae142fb_k7ac330cf", k_strata_kernel_aggregates_run_aae142fb_k7ac330cf__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8477be5f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8477be5f() -> Tstrata_types_ErrorKind { __nm_konst(10260091834220463385u64, "k_strata_kernel_aggregates_run_aae142fb_k8477be5f", k_strata_kernel_aggregates_run_aae142fb_k8477be5f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8581eed0__nm_init() -> Arc<String> {
return Arc::new(String::from(" records through the index of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8581eed0() -> Arc<String> { __nm_konst(17057340048670878859u64, "k_strata_kernel_aggregates_run_aae142fb_k8581eed0", k_strata_kernel_aggregates_run_aae142fb_k8581eed0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8dd53816__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8dd53816() -> Tstrata_types_ErrorKind { __nm_konst(18419453160120652217u64, "k_strata_kernel_aggregates_run_aae142fb_k8dd53816", k_strata_kernel_aggregates_run_aae142fb_k8dd53816__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9335ddfa__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9335ddfa() -> Arc<String> { __nm_konst(5924270808134843997u64, "k_strata_kernel_aggregates_run_aae142fb_k9335ddfa", k_strata_kernel_aggregates_run_aae142fb_k9335ddfa__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9495d90d__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9495d90d() -> Arc<String> { __nm_konst(3079331240212787785u64, "k_strata_kernel_aggregates_run_aae142fb_k9495d90d", k_strata_kernel_aggregates_run_aae142fb_k9495d90d__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16() -> Tstrata_types_Result_ead41353 { __nm_konst(1461257896128248270u64, "k_strata_kernel_aggregates_run_aae142fb_k9518fa16", k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate-filter:"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1() -> Arc<String> { __nm_konst(6326148796811526925u64, "k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1", k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ka994c913__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ka994c913() -> Tstrata_types_ErrorKind { __nm_konst(6763088095720326967u64, "k_strata_kernel_aggregates_run_aae142fb_ka994c913", k_strata_kernel_aggregates_run_aae142fb_ka994c913__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kabc57612__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kabc57612() -> Arc<String> { __nm_konst(12397598728480569471u64, "k_strata_kernel_aggregates_run_aae142fb_kabc57612", k_strata_kernel_aggregates_run_aae142fb_kabc57612__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kb373e67f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kb373e67f() -> Tstd_Option_ac72a09a { __nm_konst(16987156458776696913u64, "k_strata_kernel_aggregates_run_aae142fb_kb373e67f", k_strata_kernel_aggregates_run_aae142fb_kb373e67f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kba377a2c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kba377a2c() -> Tstrata_types_ErrorKind { __nm_konst(1039193368532541779u64, "k_strata_kernel_aggregates_run_aae142fb_kba377a2c", k_strata_kernel_aggregates_run_aae142fb_kba377a2c__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39__nm_init() -> Arc<String> {
return Arc::new(String::from(" matches "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39() -> Arc<String> { __nm_konst(3187962724756532163u64, "k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39", k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kc2870fb8__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kc2870fb8() -> Arc<String> { __nm_konst(9669080583390188872u64, "k_strata_kernel_aggregates_run_aae142fb_kc2870fb8", k_strata_kernel_aggregates_run_aae142fb_kc2870fb8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(10015746977826747999u64, "k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0", k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(10301365623314470663u64, "k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b", k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9__nm_init() -> Arc<String> {
return Arc::new(String::from(" of query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9() -> Arc<String> { __nm_konst(9064645157382371121u64, "k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9", k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ke481a0ac__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ke481a0ac() -> Tstrata_types_ErrorKind { __nm_konst(7487483873762345467u64, "k_strata_kernel_aggregates_run_aae142fb_ke481a0ac", k_strata_kernel_aggregates_run_aae142fb_ke481a0ac__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init() -> Tstrata_types_Result_dc975978 {
let mut t_0: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
t_0 = k_std_map_empty_7d07b3a5();
t_1 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_2 = Tstd_Tuple2_a62a8eea { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_2)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94() -> Tstrata_types_Result_dc975978 { __nm_konst(8378082351516347837u64, "k_strata_kernel_aggregates_run_aae142fb_kecc9fb94", k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kf31458c7__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kf31458c7() -> Arc<String> { __nm_konst(4762480797537750619u64, "k_strata_kernel_aggregates_run_aae142fb_kf31458c7", k_strata_kernel_aggregates_run_aae142fb_kf31458c7__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kff222fe5__nm_init() -> Arc<String> {
return Arc::new(String::from(" as a field to filter on"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kff222fe5() -> Arc<String> { __nm_konst(8292819404516051728u64, "k_strata_kernel_aggregates_run_aae142fb_kff222fe5", k_strata_kernel_aggregates_run_aae142fb_kff222fe5__nm_init) }

pub fn k_strata_kernel_aggregates_run_aae142fb_l_0(mut cp_295: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_295; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1(mut cp_2: Tstrata_types_State, mut cp_15: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: u8 = 0u8;
let mut x_13: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_16: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_20: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_27: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_29: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_30: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_31: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut r_36: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_37: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_38: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_47: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut r_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut r_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_62: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_63: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_77: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_96: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_97: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_99: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_102: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_106: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_110: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_111: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_112: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_114: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_115: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut v_120: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_122: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_123: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_129: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_130: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_131: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_132: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_133: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_135: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_136: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_137: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_138: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_140: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_141: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_142: Big = Big::default();
let mut t_143: u32 = 0u32;
let mut t_144: Big = Big::default();
let mut t_145: u8 = 0u8;
let mut t_146: u32 = 0u32;
let mut r_147: Big = Big::default();
let mut x_148: Big = Big::default();
let mut t_149: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_150: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_151: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_152: u32 = 0u32;
let mut t_153: u32 = 0u32;
let mut t_154: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_155: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_156: u32 = 0u32;
let mut t_157: Big = Big::default();
let mut t_158: Big = Big::default();
let mut t_159: u8 = 0u8;
let mut t_160: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: u32 = 0u32;
let mut t_175: Big = Big::default();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_179: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_180: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_181: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_182: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_183: u32 = 0u32;
let mut t_184: u32 = 0u32;
let mut t_185: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_186: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_187: u32 = 0u32;
let mut t_188: Big = Big::default();
let mut t_189: Big = Big::default();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: u32 = 0u32;
let mut t_206: Big = Big::default();
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_210: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_211: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_212: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_214: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_215: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_216: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_217: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_218: u64 = 0u64;
let mut t_219: u64 = 0u64;
let mut v_221: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_222: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_224: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_225: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_226: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_227: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_228: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_229: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_230: u32 = 0u32;
let mut t_231: Big = Big::default();
let mut t_232: Big = Big::default();
let mut t_233: u8 = 0u8;
let mut t_234: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Big = Big::default();
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: u32 = 0u32;
let mut t_253: Big = Big::default();
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_260: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_261: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_262: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_263: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_264: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_265: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_266: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_267: Big = Big::default();
let mut t_268: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_269: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_270: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_271: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_272: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_273: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_274: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_275: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_276: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_277: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_278: Arc<String> = Arc::new(String::new());
let mut t_279: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_286: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_287: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_288: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_289: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_292: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_293: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_294: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_3 = k_strata_types_TenantId_eq_dc38ce95_u(cp_2.f_0.clone(), a0.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
t_5 = k_strata_kernel_aggregates_run_aae142fb_k72357652();
t_6 = k_strata_kernel_aggregates_run_aae142fb_k1e443bdb();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_294 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_7)) };
} else {
{ let __nm_s = cp_2.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = k_strata_kernel_aggregates_run_aae142fb_k067441a8();
t_9 = k_strata_kernel_aggregates_run_aae142fb_k45476a7d();
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, t_9);
r_293 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_10)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_11 = __f0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(v_11.f_0.clone(), a0.f_0.clone());
if (t_12) != 0 {
x_13 = Tstrata_kernel_rules_Lookup { f_0: v_11.clone(), f_1: cp_2.f_2.clone() };
x_14 = v_11.f_5.clone();
x_16 = cp_15.f_0.clone();
x_17 = a0.f_1.clone();
x_18 = a0.f_3.clone();
x_19 = cp_15.f_2.clone();
x_20 = k_strata_kernel_rules_roles_of_b70b3808_u(v_11.clone(), a0.f_1.clone());
t_21 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_44a7418e_u(t_21, x_14.f_8.clone(), x_16.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_23 = k_strata_kernel_aggregates_run_aae142fb_k8dd53816();
t_24 = k_strata_kernel_aggregates_run_aae142fb_kc2870fb8();
t_25 = __nm_cat(t_24, &*{x_16.f_0});
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_25);
r_288 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_26)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_27.clone());
t_29 = k_strata_kernel_aggregates_run_aae142fb_k3baf35e0();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_35 = k_strata_types_AggregateId_eq_ff20ac64_u(t_31.f_0.clone(), cp_15.f_1.clone());
if (t_35) != 0 {
r_36 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_31)) };
} else {
r_36 = k_strata_kernel_aggregates_run_aae142fb_k3baf35e0();
}
r_38 = r_36;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_37 = __f0.clone();
r_38 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
t_39 = k_strata_kernel_aggregates_run_aae142fb_k8dd53816();
t_40 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_41 = __nm_cat(t_40, &*{x_16.f_0});
t_42 = k_strata_kernel_aggregates_run_aae142fb_k3627e44f();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = cp_15.f_1.f_0;
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_intent_DomainError_new_996df661_u(t_39, t_45);
r_287 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_46)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_47 = __f0;
t_48 = k_std_map_keys_28cb092c(cp_15.f_2.clone());
t_49 = k_strata_kernel_aggregates_run_aae142fb_kb373e67f();
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_48.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_48[__nm_ix(t_52)].clone();
{ let __nm_s = t_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_set_has_d3ea80de_u(t_55, v_27.f_3.clone(), t_51.clone());
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
} else {
r_58 = k_strata_kernel_aggregates_run_aae142fb_kb373e67f();
}
r_60 = r_58;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_59 = __f0.clone();
r_60 = t_50;
}
_ => {
__nm_trap();
}
}
}
t_50 = r_60;
t_52 = (t_52).wrapping_add(1u64);
}
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_61 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_62 = k_std_map_get_72d7be2b_u(t_61, x_14.f_1.clone(), v_27.f_1.clone());
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_63 = k_strata_kernel_aggregates_run_aae142fb_ka994c913();
t_64 = k_strata_kernel_aggregates_run_aae142fb_k9495d90d();
t_65 = v_27.f_1.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_intent_DomainError_new_996df661_u(t_63, t_66);
r_277 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_67)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_68 = __f0;
t_69 = k_std_map_keys_4df52101(cp_15.f_3.clone());
t_70 = k_strata_kernel_aggregates_run_aae142fb_k2c301600();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
{ let __nm_s = t_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_76 = k_strata_types_FieldId_eq_929a38f5(t_72.clone());
t_77 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_27.clone());
t_78 = k_std_array_any_5fb98682_u(t_76, t_77);
t_79 = ((t_78) ^ (1u8));
if (t_79) != 0 {
t_80 = k_strata_kernel_aggregates_run_aae142fb_kba377a2c();
t_81 = k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1();
t_82 = __nm_cat(t_81, &*{x_16.f_0.clone()});
t_83 = k_strata_kernel_aggregates_run_aae142fb_k1a46a29e();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = __nm_cat(t_84, &*{t_72.f_0.clone()});
t_86 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_87 = __nm_cat(t_86, &*{x_16.f_0.clone()});
t_88 = k_strata_kernel_aggregates_run_aae142fb_k4ab59f30();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_cat(t_89, &*{t_72.f_0});
t_91 = k_strata_kernel_aggregates_run_aae142fb_kff222fe5();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_80, t_85, t_92);
r_94 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_93)) };
} else {
r_94 = k_strata_kernel_aggregates_run_aae142fb_k2c301600();
}
r_96 = r_94;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_95 = __f0.clone();
r_96 = t_71;
}
_ => {
__nm_trap();
}
}
}
t_71 = r_96;
t_73 = (t_73).wrapping_add(1u64);
}
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_97 = k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_15.clone(), a0);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a43afa2c::C0 => {
t_98 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_99 = k_std_map_keys_4df52101(cp_15.f_3.clone());
{ let __nm_s = v_47.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_102 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_100 = __f0.clone();
t_101 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_102 = { let mut __t = t_101; let __v = v_100; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_103 = k_std_array_concat_02eb6597_u(t_99, r_102);
{ let __nm_s = v_47.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_106 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_104 = __f0.clone();
t_105 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_106 = { let mut __t = t_105; let __v = v_104; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_107 = k_std_array_concat_02eb6597_u(t_103, r_106);
{ let __nm_s = v_47.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_110 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_110 = { let mut __t = t_109; let __v = v_108; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_111 = k_std_array_concat_02eb6597_u(t_107, r_110);
t_112 = k_std_set_of_array_9490bc44_u(t_98, t_111);
t_113 = k_std_set_elements_78e553b6(t_112);
t_114 = k_strata_kernel_aggregates_run_aae142fb_kecc9fb94();
t_115 = t_114;
t_117 = 0u64;
t_118 = (t_113.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_113[__nm_ix(t_117)].clone();
{ let __nm_s = t_115.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_120 = __f0.clone();
t_121 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_122 = k_std_map_get_57f6cd71_u(t_121, v_68.f_2.clone(), t_116.clone());
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_123 = k_strata_kernel_aggregates_run_aae142fb_ke481a0ac();
t_124 = v_68.f_0.f_0.clone();
t_125 = k_strata_kernel_aggregates_run_aae142fb_k1db91813();
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = __nm_cat(t_126, &*{t_116.f_0});
t_128 = k_strata_kernel_intent_DomainError_new_996df661_u(t_123, t_127);
r_138 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_128)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_129 = __f0;
x_130 = v_129.f_2;
x_131 = v_129.f_6;
t_132 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_133 = k_std_map_insert_2ccd6ed1_u(t_132, v_120.f_0, t_116.clone(), x_130);
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_136 = v_120.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_134 = __f0;
t_135 = Tstd_Tuple2_a2ca5eaf { f_0: t_116, f_1: v_134 };
r_136 = { let mut __t = v_120.f_1; let __v = t_135; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_137 = Tstd_Tuple2_a62a8eea { f_0: t_133, f_1: r_136 };
r_138 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_139 = __f0.clone();
r_140 = t_115;
}
_ => {
__nm_trap();
}
}
}
t_115 = r_140;
t_117 = (t_117).wrapping_add(1u64);
}
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_141 = __f0;
t_142 = __nm_bofu(((v_47.f_7.clone()) as u128));
t_143 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_144 = __nm_bofu(((t_143) as u128));
t_145 = __nm_blt(t_142, t_144);
if (t_145) != 0 {
r_147 = __nm_bofu(((v_47.f_7.clone()) as u128));
} else {
t_146 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_147 = __nm_bofu(((t_146) as u128));
}
x_148 = r_147;
t_149 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_17.clone())) };
t_150 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_14.clone(), v_27.clone(), x_19.clone(), t_149);
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_151 = k_strata_kernel_aggregates_run_aae142fb_k4564acc5();
t_152 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_153 = (t_152).wrapping_add(1u32);
t_154 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_13.clone(), v_27.f_1.clone(), t_151, t_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_155 = __f0;
t_156 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_157 = __nm_bofu(((t_156) as u128));
t_158 = __nm_bofu((((v_155.len() as u64)) as u128));
t_159 = __nm_blt(t_157, t_158);
if (t_159) != 0 {
t_160 = k_strata_kernel_aggregates_run_aae142fb_k8477be5f();
t_161 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_162 = k_strata_kernel_aggregates_run_aae142fb_k270563eb();
t_163 = v_47.f_0.f_0.clone();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_166, &*{x_16.f_0.clone()});
t_168 = k_strata_kernel_aggregates_run_aae142fb_kf31458c7();
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = v_27.f_1.f_0.clone();
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8();
t_173 = __nm_cat(t_171, &*{t_172});
t_174 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_175 = __nm_bofu(((t_174) as u128));
t_176 = __nm_bdec(t_175);
t_177 = __nm_cat(t_173, &*{t_176});
t_178 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_160, t_161, t_177);
r_179 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_178)) };
} else {
r_179 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_155)) };
}
r_181 = r_179;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_180 = __f0;
r_181 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_180)) };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_181;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_182 = k_strata_kernel_aggregates_run_aae142fb_k4564acc5();
t_183 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_184 = (t_183).wrapping_add(1u32);
t_185 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_13.clone(), v_27.f_1.clone(), t_182, t_184);
{ let __nm_s = t_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_186 = __f0;
t_187 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_188 = __nm_bofu(((t_187) as u128));
t_189 = __nm_bofu((((v_186.len() as u64)) as u128));
t_190 = __nm_blt(t_188, t_189);
if (t_190) != 0 {
t_191 = k_strata_kernel_aggregates_run_aae142fb_k8477be5f();
t_192 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_193 = k_strata_kernel_aggregates_run_aae142fb_k270563eb();
t_194 = v_47.f_0.f_0.clone();
t_195 = __nm_cat(t_193, &*{t_194});
t_196 = k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9();
t_197 = __nm_cat(t_195, &*{t_196});
t_198 = __nm_cat(t_197, &*{x_16.f_0.clone()});
t_199 = k_strata_kernel_aggregates_run_aae142fb_kf31458c7();
t_200 = __nm_cat(t_198, &*{t_199});
t_201 = v_27.f_1.f_0.clone();
t_202 = __nm_cat(t_200, &*{t_201});
t_203 = k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8();
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_206 = __nm_bofu(((t_205) as u128));
t_207 = __nm_bdec(t_206);
t_208 = __nm_cat(t_204, &*{t_207});
t_209 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_191, t_192, t_208);
r_210 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_209)) };
} else {
r_210 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_186)) };
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_211 = __f0;
r_212 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_212;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_213 = __f0;
v_214 = __f1;
t_215 = k_strata_kernel_aggregates_run_aae142fb_k9518fa16();
t_216 = t_215;
t_218 = 0u64;
t_219 = (v_214.len() as u64);
'l_L_220: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_218) >= (t_219)) as u8)) != 0 {
break 'l_L_220;
} else {
}
t_217 = v_214[__nm_ix(t_218)].clone();
{ let __nm_s = t_216.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_221 = __f0.clone();
t_222 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_13.clone(), v_27.f_1.clone(), v_213.clone(), t_217);
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_223 = __f0;
t_224 = k_std_array_concat_4edfa6b5_u(v_221, v_223);
r_226 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_224)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_225 = __f0;
r_226 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_227 = __f0.clone();
r_228 = t_216;
}
_ => {
__nm_trap();
}
}
}
t_216 = r_228;
t_218 = (t_218).wrapping_add(1u64);
}
{ let __nm_s = t_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_229 = __f0;
t_230 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bofu((((v_229.len() as u64)) as u128));
t_233 = __nm_blt(t_231, t_232);
if (t_233) != 0 {
t_234 = k_strata_kernel_aggregates_run_aae142fb_k8477be5f();
t_235 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_236 = k_strata_kernel_aggregates_run_aae142fb_k270563eb();
t_237 = v_47.f_0.f_0.clone();
t_238 = __nm_cat(t_236, &*{t_237});
t_239 = k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9();
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = __nm_cat(t_240, &*{x_16.f_0.clone()});
t_242 = k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39();
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = __nm_bofu(((({v_229}.len() as u64)) as u128));
t_245 = __nm_bdec(t_244);
t_246 = __nm_cat(t_243, &*{t_245});
t_247 = k_strata_kernel_aggregates_run_aae142fb_k8581eed0();
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = __nm_cat(t_248, &*{v_213.f_0});
t_250 = k_strata_kernel_aggregates_run_aae142fb_k9335ddfa();
t_251 = __nm_cat(t_249, &*{t_250});
t_252 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_253 = __nm_bofu(((t_252) as u128));
t_254 = __nm_bdec(t_253);
t_255 = __nm_cat(t_251, &*{t_254});
t_256 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_234, t_235, t_255);
r_262 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_256)) };
} else {
t_260 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_l_257(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_261 = k_std_array_sort_35bf9234_u(t_260, v_229);
r_262 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_261)) };
}
r_264 = r_262;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_263 = __f0;
r_264 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_263)) };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_264;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_265;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_266 = __f0;
t_267 = Big::S(0i64);
t_268 = k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0();
r_270 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_266, x_148, v_141.f_1, v_141.f_0, v_47, v_27, x_20, x_19, x_18, x_17, x_16, x_14, x_13, v_11, cp_15, t_267, t_268);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_269 = __f0;
r_270 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_271 = __f0;
r_272 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_273 = __f0;
r_274 = v_273;
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_275 = __f0;
r_276 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_277 = r_276;
}
_ => {
__nm_trap();
}
}
}
r_286 = r_277;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_278 = __f0;
t_279 = k_strata_kernel_aggregates_run_aae142fb_kba377a2c();
t_280 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_281 = __nm_cat(t_280, &*{x_16.f_0});
t_282 = k_strata_kernel_aggregates_run_aae142fb_kabc57612();
t_283 = __nm_cat(t_281, &*{t_282});
t_284 = __nm_cat(t_283, &*{v_278});
t_285 = k_strata_kernel_intent_DomainError_new_996df661_u(t_279, t_284);
r_286 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_285)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_286;
}
_ => {
__nm_trap();
}
}
}
r_288 = r_287;
}
_ => {
__nm_trap();
}
}
}
r_292 = r_288;
} else {
t_289 = k_strata_kernel_aggregates_run_aae142fb_k067441a8();
t_290 = k_strata_kernel_aggregates_run_aae142fb_k45476a7d();
t_291 = k_strata_kernel_intent_DomainError_new_996df661_u(t_289, t_290);
r_292 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_291)) };
}
r_293 = r_292;
}
_ => {
__nm_trap();
}
}
}
r_294 = r_293;
}
return r_294;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_257(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_l_258(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_258(mut cp_259: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
return k_strata_types_RecordId_cmp_56318dd7_u(cp_259.f_0, a0.f_0);
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7> { k_strata_kernel_aggregates_section_aggrega_402e7555_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>>) };
}

fn k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d() -> Tstd_Option_414b82b7 { __nm_konst(10230684208404035958u64, "k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d", k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d__nm_init) }

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_l_0(mut cp_19: Tstrata_types_TenantSchema, mut a0: Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Tstd_Option_414b82b7 { k_strata_kernel_aggregates_section_aggrega_402e7555_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>) };
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_l_1(mut cp_3: Tstrata_types_TenantSchema, mut cp_4: Tstrata_types_QueryId, mut a0: Tstrata_types_AggregateId) -> Tstd_Option_414b82b7 {
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_5: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_6: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_9: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_10: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut r_15: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_16: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_17: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut r_18: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_5 = k_std_map_get_44a7418e_u(t_2, cp_3.f_8, cp_4);
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_18 = k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_6);
t_8 = k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d();
t_9 = t_8;
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.aggregates.section_aggregate");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_14 = k_strata_types_AggregateId_eq_ff20ac64_u(t_10.f_0.clone(), a0.clone());
if (t_14) != 0 {
r_15 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_10)) };
} else {
r_15 = k_strata_kernel_aggregates_section_aggrega_402e7555_kf1ae9c9d();
}
r_17 = r_15;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_16 = __f0.clone();
r_17 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_17;
t_11 = (t_11).wrapping_add(1u64);
}
r_18 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_approvals_decide_893f247b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> { k_strata_kernel_approvals_decide_893f247b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>>) };
}

fn k_strata_kernel_approvals_decide_893f247b_k04beda22__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C1) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_k04beda22() -> Tstrata_types_Result_22bac7af { __nm_konst(15538035276965288175u64, "k_strata_kernel_approvals_decide_893f247b_k04beda22", k_strata_kernel_approvals_decide_893f247b_k04beda22__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_k83ca6506__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C3) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_k83ca6506() -> Tstrata_types_Result_22bac7af { __nm_konst(8950162523988549847u64, "k_strata_kernel_approvals_decide_893f247b_k83ca6506", k_strata_kernel_approvals_decide_893f247b_k83ca6506__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_ka72305ae__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C4) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_ka72305ae() -> Tstrata_types_Result_22bac7af { __nm_konst(2121388284930913648u64, "k_strata_kernel_approvals_decide_893f247b_ka72305ae", k_strata_kernel_approvals_decide_893f247b_ka72305ae__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_kc2938a0b__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_kc2938a0b() -> Tstrata_types_Result_22bac7af { __nm_konst(15354219711936303817u64, "k_strata_kernel_approvals_decide_893f247b_kc2938a0b", k_strata_kernel_approvals_decide_893f247b_kc2938a0b__nm_init) }

pub fn k_strata_kernel_approvals_decide_893f247b_l_0(mut cp_48: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> {
return { let __c0 = a0; let __c1 = cp_48; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> { k_strata_kernel_approvals_decide_893f247b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_1(mut cp_46: Tstrata_types_Principal, mut cp_47: Tstrata_types_TenantState, mut a0: Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> {
return { let __c0 = cp_46; let __c1 = cp_47; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> { k_strata_kernel_approvals_decide_893f247b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_2(mut cp_43: Tstrata_types_Principal, mut cp_44: Tstrata_types_TenantState, mut cp_45: Tstd_Set_a4e5261e, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> {
return { let __c0 = cp_43; let __c1 = cp_44; let __c2 = cp_45; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> { k_strata_kernel_approvals_decide_893f247b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_3(mut cp_39: Tstrata_types_Principal, mut cp_40: Tstrata_types_TenantState, mut cp_41: Tstd_Set_a4e5261e, mut cp_42: Tstd_Option_1e1b3699, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> {
return { let __c0 = cp_39; let __c1 = cp_40; let __c2 = cp_41; let __c3 = cp_42; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_22bac7af { k_strata_kernel_approvals_decide_893f247b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_4(mut cp_5: Tstrata_types_Principal, mut cp_8: Tstrata_types_TenantState, mut cp_14: Tstd_Set_a4e5261e, mut cp_27: Tstd_Option_1e1b3699, mut cp_30: Tstrata_types_Timestamp, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_21: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_28: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut r_32: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_33: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_34: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_35: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut r_37: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_38: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_38 = k_strata_kernel_approvals_decide_893f247b_kc2938a0b();
}
__nm_Tstrata_types_Principal::C1 => {
r_38 = k_strata_kernel_approvals_decide_893f247b_kc2938a0b();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_automation_automation_name_41922c09(v_6.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_9 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_8.clone(), cp_5.clone());
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_types_owner_role_01c29659(0u8);
x_12 = k_std_set_has_4580e789_u(t_10, x_9.clone(), t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = k_std_set_inter_a80d9909_u(t_13, x_9, cp_14.clone());
t_16 = k_std_set_size_906a4d9b(t_15);
t_17 = Big::S(0i64);
x_18 = __nm_beq(t_16, t_17);
t_19 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_20 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_19)) };
t_21 = k_std_set_singleton_448112f6(t_20);
t_22 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_8, cp_5, t_21);
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
r_35 = k_strata_kernel_approvals_decide_893f247b_k04beda22();
} else {
t_24 = ((x_12) ^ (1u8));
t_25 = ((t_24) & (x_18));
if (t_25) != 0 {
t_26 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C2(cp_14)) };
r_34 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_26)) };
} else {
{ let __nm_s = cp_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_28 = __f0;
r_29 = k_strata_types_PrincipalId_eq_f32e258b_u(v_28, v_6.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
r_33 = k_strata_kernel_approvals_decide_893f247b_k83ca6506();
} else {
t_31 = (((a0.f_0) > (cp_30.f_0)) as u8);
if (t_31) != 0 {
r_32 = k_strata_kernel_approvals_decide_893f247b_ka72305ae();
} else {
r_32 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(v_6)) };
}
r_33 = r_32;
}
r_34 = r_33;
}
r_35 = r_34;
}
r_37 = r_35;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_36 = __f0;
r_37 = k_strata_kernel_approvals_decide_893f247b_kc2938a0b();
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Tstd_Option_c3522f9c { k_strata_kernel_approvals_policy_roles_48489d3e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c>) };
}

fn k_strata_kernel_approvals_policy_roles_48489d3e_kca1e07cc__nm_init() -> Tstd_Option_c3522f9c {
return Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_kca1e07cc() -> Tstd_Option_c3522f9c { __nm_konst(17135050948677025905u64, "k_strata_kernel_approvals_policy_roles_48489d3e_kca1e07cc", k_strata_kernel_approvals_policy_roles_48489d3e_kca1e07cc__nm_init) }

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_l_0(mut cp_2: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
let mut t_1: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_4: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_6: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_6d22c7d4_u(t_1, cp_2.f_6, a0);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_827ff9e5::C0 => {
r_6 = k_strata_kernel_approvals_policy_roles_48489d3e_kca1e07cc();
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_4 = __f0;
t_5 = k_std_set_singleton_da42c43d(v_4.f_1);
r_6 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f(mut a0: Tstrata_kernel_dependencies_DependencyGraph) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Set_af8caed9 { k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9>) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(mut cp_1: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_4: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_16: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_2 = k_std_map_entries_1e9d8282(cp_1.f_0);
t_3 = k_std_set_empty_d71be67b();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_Tuple2_cmp_04ec56b6(t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = (&*(t_10))(t_11);
t_13 = t_5.f_1.f_1;
t_14 = k_std_set_has_fc4c0a4e_u(t_12, t_13, a0.clone());
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_16 = k_std_set_insert_a9d5ad60_u(t_15, t_4, t_5.f_0);
} else {
r_16 = t_4;
}
t_4 = r_16;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>>) };
}

fn k_strata_kernel_erasure_erase_archived_3fddb9a2_kc4da16d8__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_kc4da16d8() -> Tstd_Option_f8e46209 { __nm_konst(966441461484365038u64, "k_strata_kernel_erasure_erase_archived_3fddb9a2_kc4da16d8", k_strata_kernel_erasure_erase_archived_3fddb9a2_kc4da16d8__nm_init) }

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(mut cp_11: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(mut cp_9: Tstrata_types_ObjectTypeDef, mut cp_10: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> {
return { let __c0 = cp_9; let __c1 = cp_10; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_f8e46209 { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Record, mut cp_5: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
let mut t_6: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut v_7: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut r_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_6 = k_strata_kernel_erasure_erase_record_8cf12002_u(cp_3, cp_4, cp_5, a0);
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f42cbea::C0 => {
r_8 = k_strata_kernel_erasure_erase_archived_3fddb9a2_kc4da16d8();
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_7 = __f0;
r_8 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_7.f_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_erasure_needs_89af55e5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_erasure_needs_89af55e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_erasure_needs_89af55e5_k542b8509__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_erasure_needs_89af55e5_k542b8509() -> Tstd_Option_9c2dd50d { __nm_konst(13172383832663658328u64, "k_strata_kernel_erasure_needs_89af55e5_k542b8509", k_strata_kernel_erasure_needs_89af55e5_k542b8509__nm_init) }

fn k_strata_kernel_erasure_needs_89af55e5_kaf5efc18__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_erasure_needs_89af55e5_kaf5efc18() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(12738377028957302927u64, "k_strata_kernel_erasure_needs_89af55e5_kaf5efc18", k_strata_kernel_erasure_needs_89af55e5_kaf5efc18__nm_init) }

pub fn k_strata_kernel_erasure_needs_89af55e5_l_0(mut cp_43: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_40: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_42: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_47: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_48: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_49: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_54: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_61: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_62: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_63: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_65: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_66: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_67: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_68: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_69: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_74: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_79: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_82: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_86: u8 = 0u8;
let mut r_87: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_88: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_89: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_90: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_91: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: u64 = 0u64;
let mut t_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_103: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_104: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_106: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_107: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_108: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_109: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_110: u64 = 0u64;
let mut v_111: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_112: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_113: Arc<String> = Arc::new(String::new());
let mut v_114: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_115: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_116: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_117: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_121: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_122: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_123: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_124: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_125: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_126: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_127: u64 = 0u64;
let mut v_128: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_129: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_130: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_132: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
v_11 = __f3;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_27 = __f0;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_28 = __f0;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
v_42 = __f4;
t_44 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43.clone());
t_45 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_44, v_39.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
t_46 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43);
t_47 = k_std_set_empty_e303dcfe();
t_48 = t_47;
t_50 = 0u64;
t_51 = (t_46.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_46[__nm_ix(t_50)].clone();
t_53 = k_std_set_elements_78e553b6(t_49.f_1);
t_54 = t_48;
t_56 = 0u64;
t_57 = (t_53.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_53[__nm_ix(t_56)].clone();
t_59 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_60 = t_49.f_0.f_0.clone();
t_61 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_38.f_0.clone())) };
t_62 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_60, t_55, t_61)) };
t_54 = k_std_set_insert_cc1161f9_u(t_59, t_54, t_62);
t_56 = (t_56).wrapping_add(1u64);
}
t_48 = t_54;
t_50 = (t_50).wrapping_add(1u64);
}
r_105 = t_48;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43.clone());
t_65 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43);
t_67 = k_std_set_empty_e303dcfe();
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
t_73 = k_std_set_elements_78e553b6(t_69.f_1);
t_74 = t_68;
t_76 = 0u64;
t_77 = (t_73.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = t_73[__nm_ix(t_76)].clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_80 = t_69.f_0.f_0.clone();
t_81 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_38.f_0.clone())) };
t_82 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_80, t_75, t_81)) };
t_74 = k_std_set_insert_cc1161f9_u(t_79, t_74, t_82);
t_76 = (t_76).wrapping_add(1u64);
}
t_68 = t_74;
t_70 = (t_70).wrapping_add(1u64);
}
t_83 = v_63.f_0.f_0.clone();
{ let __nm_s = v_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_86 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_84 = __f0;
t_85 = v_63.f_0.f_0.clone();
r_86 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_84, t_85);
}
_ => {
__nm_trap();
}
}
}
if (r_86) != 0 {
r_87 = v_40;
} else {
r_87 = k_strata_kernel_erasure_needs_89af55e5_k542b8509();
}
t_88 = k_strata_kernel_erasure_page_need_035fb04c_u(t_83, r_87);
t_89 = k_std_set_insert_cc1161f9_u(t_65, t_68, t_88);
t_90 = t_89;
t_92 = 0u64;
t_93 = (t_64.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
t_91 = t_64[__nm_ix(t_92)].clone();
t_95 = t_91.f_0.f_0.clone();
t_96 = v_63.f_0.f_0.clone();
t_97 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_95, t_96);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_98 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_98 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_98 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_99 = ((t_91.f_3) & (r_98));
if (t_99) != 0 {
t_100 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_101 = t_91.f_0.f_0;
t_102 = k_strata_kernel_erasure_needs_89af55e5_k542b8509();
t_103 = k_strata_kernel_erasure_page_need_035fb04c_u(t_101, t_102);
r_104 = k_std_set_insert_cc1161f9_u(t_100, t_90, t_103);
} else {
r_104 = t_90;
}
t_90 = r_104;
t_92 = (t_92).wrapping_add(1u64);
}
r_105 = t_90;
}
_ => {
__nm_trap();
}
}
}
r_132 = k_std_set_elements_51b64cf8(r_105);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_106 = __f0;
v_107 = __f1;
v_108 = __f2;
v_109 = __f3;
v_110 = __f4;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_111 = __f0;
v_112 = __f1;
v_113 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_114 = __f0;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_115 = __f0;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_116 = __f0;
v_117 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_120 = __f0;
v_121 = __f1;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
v_128 = __f3;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
r_132 = k_strata_kernel_erasure_needs_89af55e5_kaf5efc18();
}
_ => {
__nm_trap();
}
}
}
return r_132;
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook> { k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_0(mut cp_6: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_59c400e5| -> Tstrata_kernel_evolution_PinBook { k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_1(mut cp_2: Tstrata_kernel_evolution_PinBook, mut cp_4: Tstrata_kernel_dependencies_DependentId, mut a0: Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_5 = k_std_map_insert_e3fee5f9_u(t_3, cp_2.f_1, cp_4, a0);
return Tstrata_kernel_evolution_PinBook { f_0: cp_2.f_0, f_1: t_5, f_2: cp_2.f_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook> { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_0(mut cp_25: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook> {
return { let __c0 = cp_25; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Tstrata_kernel_evolution_PinBook { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_1(mut cp_2: Tstrata_kernel_evolution_PinBook, mut cp_5: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook {
let mut x_3: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_7: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_12: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>);
let mut t_17: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut r_21: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut x_22: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_24: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_3 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_4 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_38f59e90_u(t_4, x_3.f_0, cp_5.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_21 = k_std_map_empty_8547e1e9();
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = k_std_Tuple2_cmp_04ec56b6(t_8);
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = (&*(t_9))(t_10);
t_12 = k_std_set_elements_e635f88a(v_7.f_1);
t_16 = { let __c0 = cp_2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>) };
t_17 = Arc::new(Vec::<Tstd_Tuple2_8c5ecf16>::new());
t_18 = 0u64;
t_19 = (t_12.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.evolution.PinBook.pin");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(t_12[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.evolution.PinBook.pin", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
r_21 = k_std_map_of_entries_65a26e5d_u(t_11, t_17);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_24 = k_std_map_insert_e3fee5f9_u(t_23, cp_2.f_1, cp_5, x_22);
return Tstrata_kernel_evolution_PinBook { f_0: cp_2.f_0, f_1: t_24, f_2: cp_2.f_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_13(mut cp_14: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16 {
let mut t_15: u64 = 0u64;
t_15 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_14, a0.clone());
return Tstd_Tuple2_8c5ecf16 { f_0: a0, f_1: t_15 };
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260(mut a0: Tstrata_kernel_evolution_Touch) -> Arc<dyn Fn(Tstrata_kernel_evolution_Touch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_evolution_Touch| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_evolution_Touch) -> u8>) };
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_0(mut cp_1: Tstrata_kernel_evolution_Touch, mut a0: Tstrata_kernel_evolution_Touch) -> u8 {
let mut t_2: Big = Big::default();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_23: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_40: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_41: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_46: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut r_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
let mut r_54: u8 = 0u8;
t_2 = Big::S(0i64);
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_Tuple2_cmp_04ec56b6(t_3);
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_6 = (&*(t_4))(t_5);
t_7 = k_std_set_inter_84826825_u(t_6, cp_1.f_0.clone(), a0.f_0.clone());
t_8 = k_std_set_size_5167944a(t_7);
t_9 = __nm_blt(t_2, t_8);
if (t_9) != 0 {
r_54 = 1u8;
} else {
t_10 = Big::S(0i64);
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_Tuple2_cmp_04ec56b6(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = (&*(t_12))(t_13);
t_15 = k_std_set_inter_84826825_u(t_14, cp_1.f_0.clone(), a0.f_3);
t_16 = k_std_set_size_5167944a(t_15);
t_17 = __nm_blt(t_10, t_16);
if (t_17) != 0 {
r_53 = 1u8;
} else {
t_18 = Big::S(0i64);
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = k_std_Tuple2_cmp_04ec56b6(t_19);
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = (&*(t_20))(t_21);
t_23 = k_std_set_inter_84826825_u(t_22, cp_1.f_3, a0.f_0.clone());
t_24 = k_std_set_size_5167944a(t_23);
t_25 = __nm_blt(t_18, t_24);
if (t_25) != 0 {
r_52 = 1u8;
} else {
t_26 = Big::S(0i64);
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_28 = k_std_set_inter_dbadedf4_u(t_27, cp_1.f_1.clone(), a0.f_1.clone());
t_29 = k_std_set_size_6b6855a1(t_28);
t_30 = __nm_blt(t_26, t_29);
if (t_30) != 0 {
r_51 = 1u8;
} else {
t_31 = Big::S(0i64);
t_32 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_33 = k_std_set_inter_0cc153b5_u(t_32, cp_1.f_2, a0.f_2);
t_34 = k_std_set_size_103f45ab(t_33);
t_35 = __nm_blt(t_31, t_34);
if (t_35) != 0 {
r_50 = 1u8;
} else {
t_39 = { let __c0 = cp_1.f_1; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_40 = k_std_set_elements_e635f88a(a0.f_0);
t_41 = k_std_array_any_d95f9cce_u(t_39, t_40);
if (t_41) != 0 {
r_49 = 1u8;
} else {
t_45 = { let __c0 = a0.f_1; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_42(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_46 = k_std_set_elements_e635f88a(cp_1.f_0);
t_47 = k_std_array_any_d95f9cce_u(t_45, t_46);
if (t_47) != 0 {
r_48 = 1u8;
} else {
r_48 = 0u8;
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
}
return r_54;
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_36(mut cp_38: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_37, cp_38, a0.f_0);
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_42(mut cp_44: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_43: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_43 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_43, cp_44, a0.f_0);
}

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> { k_strata_kernel_evolution_footprints_6ec2ac2e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>>>) };
}

fn k_strata_kernel_evolution_footprints_6ec2ac2e_k35cfaeff__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_Footprint>::new());
}

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e_k35cfaeff() -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> { __nm_konst(3536453306038569015u64, "k_strata_kernel_evolution_footprints_6ec2ac2e_k35cfaeff", k_strata_kernel_evolution_footprints_6ec2ac2e_k35cfaeff__nm_init) }

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_4: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_5: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut x_9: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut x_10: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: u8 = 0u8;
let mut r_15: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
t_2 = k_strata_kernel_evolution_footprints_6ec2ac2e_k35cfaeff();
t_3 = Tstd_Tuple3_dba5dd4e { f_0: cp_1, f_1: t_2, f_2: 0u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.evolution.footprints");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
if (t_4.f_2.clone()) != 0 {
r_15 = t_4;
} else {
x_9 = k_strata_kernel_dependencies_footprint_f71459f1_u(t_5.clone(), t_4.f_0.clone());
x_10 = k_strata_kernel_transition_apply_change_fec3a354_u(t_4.f_0, t_5);
t_11 = { let mut __t = t_4.f_1; let __v = x_9; __nm_push("strata.kernel.evolution.footprints", &mut __t, __v); __t };
{ let __nm_s = x_10.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_12 = __f0;
r_14 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_13 = __f0;
r_14 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_15 = Tstd_Tuple3_dba5dd4e { f_0: x_10.f_1, f_1: t_11, f_2: r_14 };
}
t_4 = r_15;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1;
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>> { k_strata_kernel_evolution_project_record_2a5c76da_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>>) };
}

fn k_strata_kernel_evolution_project_record_2a5c76da_k21f42f21__nm_init() -> Arc<String> {
return Arc::new(String::from(": no projection of "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_k21f42f21() -> Arc<String> { __nm_konst(16902118388076304962u64, "k_strata_kernel_evolution_project_record_2a5c76da_k21f42f21", k_strata_kernel_evolution_project_record_2a5c76da_k21f42f21__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_k3dd9ed59__nm_init() -> Arc<String> {
return Arc::new(String::from(": the deprecation window of "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_k3dd9ed59() -> Arc<String> { __nm_konst(16051013834995612178u64, "k_strata_kernel_evolution_project_record_2a5c76da_k3dd9ed59", k_strata_kernel_evolution_project_record_2a5c76da_k3dd9ed59__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8() -> Arc<String> { __nm_konst(5540686605852646127u64, "k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8", k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_k8ea8193b__nm_init() -> Arc<String> {
return Arc::new(String::from(" to version "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_k8ea8193b() -> Arc<String> { __nm_konst(16259109989416393929u64, "k_strata_kernel_evolution_project_record_2a5c76da_k8ea8193b", k_strata_kernel_evolution_project_record_2a5c76da_k8ea8193b__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_kef04d2c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" closed; the dependent is refused (MIG-598)"));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_kef04d2c2() -> Arc<String> { __nm_konst(1599120229896886129u64, "k_strata_kernel_evolution_project_record_2a5c76da_kef04d2c2", k_strata_kernel_evolution_project_record_2a5c76da_kef04d2c2__nm_init) }

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_0(mut cp_99: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>> {
return { let __c0 = cp_99; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee> { k_strata_kernel_evolution_project_record_2a5c76da_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>) };
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_1(mut cp_97: Tstrata_kernel_evolution_PinBook, mut cp_98: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee> {
return { let __c0 = cp_97; let __c1 = a0; let __c2 = cp_98; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_bf4937ee { k_strata_kernel_evolution_project_record_2a5c76da_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>) };
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_2(mut cp_3: Tstrata_kernel_evolution_PinBook, mut cp_4: Tstrata_types_Record, mut cp_5: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee {
let mut t_6: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_9: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_10: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: u64 = 0u64;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_28: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_33: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut v_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_44: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_45: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_47: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_48: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_51: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut v_65: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_66: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_67: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_68: u8 = 0u8;
let mut r_69: u8 = 0u8;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut r_81: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_82: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_83: Arc<String> = Arc::new(String::new());
let mut r_84: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_90: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_91: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut r_93: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut r_94: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut r_96: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
t_6 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(cp_3.clone(), cp_5.clone());
t_7 = k_std_map_entries_ef1a3783(t_6);
t_8 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(cp_4.clone())) };
t_9 = t_8;
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.evolution.project_record");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf4937ee::C0(__f0) => {
v_14 = __f0.clone();
t_15 = t_10.f_0.f_0.clone();
t_16 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_15, cp_4.f_1.clone());
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
r_94 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_14)) };
} else {
t_18 = t_10.f_1.f_1.clone();
t_19 = __nm_bofu(((t_18) as u128));
t_20 = t_10.f_1.f_0.clone();
t_21 = __nm_bofu(((t_20) as u128));
t_22 = __nm_bsub(t_19, t_21);
t_28 = { let __c0 = t_10.f_1.f_1; (Arc::new(move |_a0: Big| -> Big { k_strata_kernel_evolution_project_record_2a5c76da_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_29 = k_std_array_tabulate_29d1614a_u(t_22, t_28);
t_30 = t_10.f_0.f_1.clone();
t_31 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_4.clone(), t_30);
t_32 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_31)) };
t_33 = t_32;
t_35 = 0u64;
t_36 = (t_29.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.evolution.project_record");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_29[__nm_ix(t_35)].clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_38 = __f0;
t_39 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = k_std_Tuple2_cmp_04ec56b6(t_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = (&*(t_40))(t_41);
t_43 = k_std_Tuple2_cmp_9a099497(t_42);
t_44 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_45 = (&*(t_43))(t_44);
t_46 = t_10.f_0.f_0.clone();
t_47 = t_10.f_0.f_1.clone();
t_48 = Tstd_Tuple2_8f02d251 { f_0: t_46, f_1: t_47 };
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.project_record", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_49 = ((__nm_btos(t_34.clone())) as u64);
t_50 = Tstd_Tuple2_8c5ecf16 { f_0: t_48, f_1: t_49 };
t_51 = k_std_map_get_c5c3c554_u(t_45, cp_3.f_2.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
t_52 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_5.clone());
t_53 = k_strata_kernel_evolution_project_record_2a5c76da_k21f42f21();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = t_10.f_0.f_0.clone();
t_56 = __nm_cat(t_54, &*{t_55.f_0});
t_57 = k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = t_10.f_0.f_1.clone();
t_60 = __nm_cat(t_58, &*{t_59.f_0});
t_61 = k_strata_kernel_evolution_project_record_2a5c76da_k8ea8193b();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_bdec(t_34);
t_64 = __nm_cat(t_62, &*{t_63});
r_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_64)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_65 = __f0;
{ let __nm_s = v_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_69 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_66 = __f0;
t_67 = k_strata_types_Timestamp_cmp_e930263a_u(v_66, a0.clone());
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_68 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_68 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
if (r_69) != 0 {
t_70 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_5.clone());
t_71 = k_strata_kernel_evolution_project_record_2a5c76da_k3dd9ed59();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = t_10.f_0.f_0.clone();
t_74 = __nm_cat(t_72, &*{t_73.f_0});
t_75 = k_strata_kernel_evolution_project_record_2a5c76da_k5bc463d8();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = t_10.f_0.f_1.clone();
t_78 = __nm_cat(t_76, &*{t_77.f_0});
t_79 = k_strata_kernel_evolution_project_record_2a5c76da_kef04d2c2();
t_80 = __nm_cat(t_78, &*{t_79});
r_81 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_80)) };
} else {
r_81 = k_strata_kernel_evolution_recode_6acddfe3_u(v_65.f_1, v_38, a0.clone());
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_83 = __f0;
r_84 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
t_33 = r_84;
t_35 = (t_35).wrapping_add(1u64);
}
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_85 = __f0;
t_86 = k_strata_kernel_types_Value_is_null_1f043704(v_85.clone());
if (t_86) != 0 {
r_91 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_14)) };
} else {
t_87 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_88 = t_10.f_0.f_1;
t_89 = k_std_map_insert_a112722b_u(t_87, v_14.f_6, t_88, v_85);
t_90 = Tstrata_types_Record { f_0: v_14.f_0, f_1: v_14.f_1, f_2: v_14.f_2, f_3: v_14.f_3, f_4: v_14.f_4, f_5: v_14.f_5, f_6: t_89 };
r_91 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(t_90)) };
}
r_93 = r_91;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_92 = __f0;
r_93 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_bf4937ee::C1(__f0) => {
v_95 = __f0.clone();
r_96 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_96;
t_11 = (t_11).wrapping_add(1u64);
}
return t_9;
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_23(mut cp_24: u64, mut a0: Big) -> Big {
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
t_25 = __nm_bofu(((cp_24) as u128));
t_26 = Big::S(1i64);
t_27 = __nm_bsub(t_25, t_26);
return __nm_bsub(t_27, a0);
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>> { k_strata_kernel_evolution_rebase_f0bb5111_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>>) };
}

fn k_strata_kernel_evolution_rebase_f0bb5111_k277fb569__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_k277fb569() -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> { __nm_konst(2798756996822625295u64, "k_strata_kernel_evolution_rebase_f0bb5111_k277fb569", k_strata_kernel_evolution_rebase_f0bb5111_k277fb569__nm_init) }

fn k_strata_kernel_evolution_rebase_f0bb5111_kf132595b__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_kf132595b() -> Tstd_Option_ac72a09a { __nm_konst(17157622431402698732u64, "k_strata_kernel_evolution_rebase_f0bb5111_kf132595b", k_strata_kernel_evolution_rebase_f0bb5111_kf132595b__nm_init) }

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_0(mut cp_43: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>> {
return { let __c0 = cp_43; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase> { k_strata_kernel_evolution_rebase_f0bb5111_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_1(mut cp_41: Tstrata_types_TenantSchema, mut cp_42: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase> {
return { let __c0 = cp_41; let __c1 = cp_42; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Tstrata_kernel_evolution_Rebase { k_strata_kernel_evolution_rebase_f0bb5111_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Arc<Vec<Tstrata_types_SchemaChange>>, mut cp_7: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase {
let mut x_4: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_6: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_8: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut v_9: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_10: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut t_11: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_12: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_13: u8 = 0u8;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: u8 = 0u8;
let mut v_16: Arc<String> = Arc::new(String::new());
let mut r_17: u8 = 0u8;
let mut x_18: u8 = 0u8;
let mut v_19: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_20: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_23: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_26: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_29: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_34: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut r_36: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_37: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
x_4 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_3.clone(), a0.clone());
x_6 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_3, cp_5);
x_8 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_7, a0);
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_9.f_0, v_9.f_1);
t_12 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_10.f_0, v_10.f_1);
t_13 = k_strata_kernel_evolution_Touch_overlaps_546de260_u(t_11, t_12);
r_15 = ((t_13) ^ (1u8));
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_14 = __f0;
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_16 = __f0.clone();
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_19 = __f0.clone();
if (x_18) != 0 {
r_29 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C0(v_19.f_0)) };
} else {
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_20 = __f0;
r_22 = v_20.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_21 = __f0;
r_22 = k_strata_kernel_evolution_rebase_f0bb5111_k277fb569();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_23 = __f0.clone();
r_25 = v_23.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_24 = __f0.clone();
r_25 = k_strata_kernel_evolution_rebase_f0bb5111_k277fb569();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_26 = __f0;
r_28 = k_strata_kernel_evolution_rebase_f0bb5111_kf132595b();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_27 = __f0;
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_22, r_25, r_28)) };
}
r_40 = r_29;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_30 = __f0.clone();
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_31 = __f0;
r_33 = v_31.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_32 = __f0;
r_33 = k_strata_kernel_evolution_rebase_f0bb5111_k277fb569();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_34 = __f0.clone();
r_36 = v_34.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_35 = __f0.clone();
r_36 = k_strata_kernel_evolution_rebase_f0bb5111_k277fb569();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_37 = __f0;
r_39 = k_strata_kernel_evolution_rebase_f0bb5111_kf132595b();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_38 = __f0;
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_33, r_36, r_39)) };
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>> { k_strata_kernel_evolution_switch_back_fc89d129_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>>) };
}

fn k_strata_kernel_evolution_switch_back_fc89d129_k068b98d5__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k068b98d5() -> Arc<String> { __nm_konst(9738562444090885575u64, "k_strata_kernel_evolution_switch_back_fc89d129_k068b98d5", k_strata_kernel_evolution_switch_back_fc89d129_k068b98d5__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k09c4e53f__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not it; the switch back would lose data (MIG-607)"));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k09c4e53f() -> Arc<String> { __nm_konst(14188991265625016819u64, "k_strata_kernel_evolution_switch_back_fc89d129_k09c4e53f", k_strata_kernel_evolution_switch_back_fc89d129_k09c4e53f__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k33367b94__nm_init() -> Arc<String> {
return Arc::new(String::from("; nothing to switch back to"));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k33367b94() -> Arc<String> { __nm_konst(14222223034397596351u64, "k_strata_kernel_evolution_switch_back_fc89d129_k33367b94", k_strata_kernel_evolution_switch_back_fc89d129_k33367b94__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k3727eb1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k3727eb1f() -> Arc<String> { __nm_konst(6987412378012160417u64, "k_strata_kernel_evolution_switch_back_fc89d129_k3727eb1f", k_strata_kernel_evolution_switch_back_fc89d129_k3727eb1f__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k440f0f16__nm_init() -> Arc<String> {
return Arc::new(String::from("no projection of "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k440f0f16() -> Arc<String> { __nm_konst(12517269056529652166u64, "k_strata_kernel_evolution_switch_back_fc89d129_k440f0f16", k_strata_kernel_evolution_switch_back_fc89d129_k440f0f16__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k67f9dd4d__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k67f9dd4d() -> Arc<String> { __nm_konst(16019960111951486121u64, "k_strata_kernel_evolution_switch_back_fc89d129_k67f9dd4d", k_strata_kernel_evolution_switch_back_fc89d129_k67f9dd4d__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_k8c968120__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads as "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_k8c968120() -> Arc<String> { __nm_konst(4970491911732006994u64, "k_strata_kernel_evolution_switch_back_fc89d129_k8c968120", k_strata_kernel_evolution_switch_back_fc89d129_k8c968120__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_ka7bf618a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is at version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_ka7bf618a() -> Arc<String> { __nm_konst(12098370604385367722u64, "k_strata_kernel_evolution_switch_back_fc89d129_ka7bf618a", k_strata_kernel_evolution_switch_back_fc89d129_ka7bf618a__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_kabda8645__nm_init() -> Arc<String> {
return Arc::new(String::from(" to version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_kabda8645() -> Arc<String> { __nm_konst(6692118983245245471u64, "k_strata_kernel_evolution_switch_back_fc89d129_kabda8645", k_strata_kernel_evolution_switch_back_fc89d129_kabda8645__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_kaf511a31__nm_init() -> Arc<String> {
return Arc::new(String::from(" in version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_kaf511a31() -> Arc<String> { __nm_konst(15025880587521124635u64, "k_strata_kernel_evolution_switch_back_fc89d129_kaf511a31", k_strata_kernel_evolution_switch_back_fc89d129_kaf511a31__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534() -> Tstrata_types_Result_6525f067 { __nm_konst(16292615122947223833u64, "k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534", k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534__nm_init) }

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_0(mut cp_162: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>> {
return { let __c0 = cp_162; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>> { k_strata_kernel_evolution_switch_back_fc89d129_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_1(mut cp_160: Tstrata_kernel_evolution_PinBook, mut cp_161: Tstrata_kernel_dependencies_DependentId, mut a0: Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>> {
return { let __c0 = cp_160; let __c1 = a0; let __c2 = cp_161; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>> { k_strata_kernel_evolution_switch_back_fc89d129_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_2(mut cp_157: Tstrata_kernel_evolution_PinBook, mut cp_158: Tstd_Tuple2_8f02d251, mut cp_159: Tstrata_kernel_dependencies_DependentId, mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>> {
return { let __c0 = cp_157; let __c1 = cp_158; let __c2 = a0; let __c3 = cp_159; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4> { k_strata_kernel_evolution_switch_back_fc89d129_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_3(mut cp_153: Tstrata_kernel_evolution_PinBook, mut cp_154: Tstd_Tuple2_8f02d251, mut cp_155: u64, mut cp_156: Tstrata_kernel_dependencies_DependentId, mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4> {
return { let __c0 = cp_153; let __c1 = cp_154; let __c2 = cp_155; let __c3 = a0; let __c4 = cp_156; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9a28deb4 { k_strata_kernel_evolution_switch_back_fc89d129_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_4(mut cp_5: Tstrata_kernel_evolution_PinBook, mut cp_6: Tstd_Tuple2_8f02d251, mut cp_13: u64, mut cp_24: Arc<Vec<Tstrata_types_Value>>, mut cp_108: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4 {
let mut x_7: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Big = Big::default();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_25: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_26: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut v_31: u8 = 0u8;
let mut v_32: u8 = 0u8;
let mut v_33: i64 = 0i64;
let mut v_34: Arc<String> = Arc::new(String::new());
let mut v_35: i64 = 0i64;
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_45: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_46: Big = Big::default();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut v_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut x_55: u64 = 0u64;
let mut x_56: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_59: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_62: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_64: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Big = Big::default();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut v_72: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_73: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut r_75: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_76: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_83: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut v_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut x_91: u64 = 0u64;
let mut x_92: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_94: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_95: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_96: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_100: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut r_101: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_102: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_103: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_104: Arc<String> = Arc::new(String::new());
let mut r_105: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_106: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Big = Big::default();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut r_128: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut r_130: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_131: Arc<String> = Arc::new(String::new());
let mut r_132: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_133: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_134: Arc<String> = Arc::new(String::new());
let mut r_135: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_136: u8 = 0u8;
let mut t_137: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_138: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_139: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_140: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_141: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_142: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_143: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_144: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_145: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_146: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_147: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_148: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut v_149: Arc<String> = Arc::new(String::new());
let mut t_150: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_151: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
let mut r_152: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
x_7 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_5.clone(), cp_6.clone());
t_8 = cp_6.f_0.f_0.clone();
t_9 = k_strata_kernel_evolution_switch_back_fc89d129_k67f9dd4d();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = cp_6.f_1.f_0.clone();
x_12 = __nm_cat(t_10, &*{t_11});
t_14 = (((cp_13) < (x_7)) as u8);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = k_strata_kernel_evolution_switch_back_fc89d129_ka7bf618a();
t_17 = __nm_cat(x_12, &*{t_16});
t_18 = __nm_bofu(((x_7) as u128));
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_evolution_switch_back_fc89d129_k33367b94();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_22)) };
r_152 = Tstd_Tuple2_9a28deb4 { f_0: t_23, f_1: cp_5 };
} else {
t_25 = k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534();
t_26 = t_25;
t_28 = 0u64;
t_29 = (cp_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = cp_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_31 = __f0.clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_38 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_32 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_33 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_34 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_35 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_36 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_37 = __f0.clone();
r_38 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_38) != 0 {
r_133 = k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534();
} else {
t_39 = Big::S(0i64);
t_40 = __nm_bofu(((x_7) as u128));
t_41 = __nm_bofu(((cp_13) as u128));
t_42 = __nm_bsub(t_40, t_41);
t_43 = k_std_array_range_b5e8a0dd_u(t_39, t_42);
t_44 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_27.clone())) };
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
{ let __nm_s = t_45.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_50 = __f0.clone();
t_51 = __nm_bofu(((x_7) as u128));
t_52 = Big::S(1i64);
t_53 = __nm_bsub(t_51, t_52);
t_54 = __nm_bsub(t_53, t_46);
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_54.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_55 = ((__nm_btos(t_54)) as u64);
x_56 = Tstd_Tuple2_8c5ecf16 { f_0: cp_6.clone(), f_1: x_55 };
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_58 = k_std_Tuple2_cmp_04ec56b6(t_57);
t_59 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_60 = (&*(t_58))(t_59);
t_61 = k_std_Tuple2_cmp_9a099497(t_60);
t_62 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_63 = (&*(t_61))(t_62);
t_64 = k_std_map_get_c5c3c554_u(t_63, cp_5.f_2.clone(), x_56);
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
t_65 = k_strata_kernel_evolution_switch_back_fc89d129_k440f0f16();
t_66 = __nm_cat(t_65, &*{x_12.clone()});
t_67 = k_strata_kernel_evolution_switch_back_fc89d129_kabda8645();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_bofu(((x_55) as u128));
t_70 = __nm_bdec(t_69);
t_71 = __nm_cat(t_68, &*{t_70});
r_73 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_71)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_72 = __f0;
r_73 = k_strata_kernel_evolution_recode_6acddfe3_u(v_72.f_1, v_50, a0.clone());
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_74 = __f0.clone();
r_75 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_45 = r_75;
t_47 = (t_47).wrapping_add(1u64);
}
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_76 = __f0;
t_77 = Big::S(0i64);
t_78 = __nm_bofu(((x_7) as u128));
t_79 = __nm_bofu(((cp_13) as u128));
t_80 = __nm_bsub(t_78, t_79);
t_81 = k_std_array_range_b5e8a0dd_u(t_77, t_80);
t_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_76.clone())) };
t_83 = t_82;
t_85 = 0u64;
t_86 = (t_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = t_81[__nm_ix(t_85)].clone();
{ let __nm_s = t_83.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_88 = __f0.clone();
t_89 = __nm_bofu(((cp_13) as u128));
t_90 = __nm_badd(t_89, t_84);
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_90.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_91 = ((__nm_btos(t_90)) as u64);
x_92 = Tstd_Tuple2_8c5ecf16 { f_0: cp_6.clone(), f_1: x_91 };
t_93 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_94 = k_std_Tuple2_cmp_04ec56b6(t_93);
t_95 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_96 = (&*(t_94))(t_95);
t_97 = k_std_Tuple2_cmp_9a099497(t_96);
t_98 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_100 = k_std_map_get_c5c3c554_u(t_99, cp_5.f_2.clone(), x_92);
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("projection missing although the backward pass found it"))});
r_103 = r_101;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_102 = __f0;
r_103 = k_strata_kernel_evolution_recode_6acddfe3_u(v_102.f_0, v_88, a0.clone());
}
_ => {
__nm_trap();
}
}
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_104 = __f0.clone();
r_105 = t_83;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_105;
t_85 = (t_85).wrapping_add(1u64);
}
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_106 = __f0;
t_107 = k_strata_types_Value_eq_f48447d0_u(v_106, t_27.clone());
if (t_107) != 0 {
r_128 = k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534();
} else {
t_109 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_108.clone());
t_110 = k_strata_kernel_evolution_switch_back_fc89d129_k068b98d5();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = k_strata_kernel_debug_types_Value_e585e563(t_27);
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = k_strata_kernel_evolution_switch_back_fc89d129_k8c968120();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = k_strata_kernel_debug_types_Value_e585e563(v_76);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_evolution_switch_back_fc89d129_kaf511a31();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_bofu(((cp_13) as u128));
t_121 = __nm_bdec(t_120);
t_122 = __nm_cat(t_119, &*{t_121});
t_123 = k_strata_kernel_evolution_switch_back_fc89d129_k3727eb1f();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = __nm_cat(t_124, &*{x_12.clone()});
t_126 = k_strata_kernel_evolution_switch_back_fc89d129_k09c4e53f();
t_127 = __nm_cat(t_125, &*{t_126});
r_128 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_127)) };
}
r_130 = r_128;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_129 = __f0;
r_130 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_129)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_130;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_131 = __f0;
r_132 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_131)) };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
}
r_135 = r_133;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_134 = __f0.clone();
r_135 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_135;
t_28 = (t_28).wrapping_add(1u64);
}
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_136 = __f0;
t_137 = k_strata_kernel_evolution_switch_back_fc89d129_kbf9ab534();
t_138 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_139 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_140 = k_std_Tuple2_cmp_04ec56b6(t_139);
t_141 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_142 = (&*(t_140))(t_141);
t_143 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_144 = k_std_map_empty_8547e1e9();
t_145 = k_std_map_get_or_543c7d50_u(t_143, cp_5.f_1.clone(), cp_108.clone(), t_144);
t_146 = k_std_map_insert_34d28360_u(t_142, t_145, cp_6, cp_13);
t_147 = k_std_map_insert_e3fee5f9_u(t_138, cp_5.f_1, cp_108, t_146);
t_148 = Tstrata_kernel_evolution_PinBook { f_0: cp_5.f_0, f_1: t_147, f_2: cp_5.f_2 };
r_151 = Tstd_Tuple2_9a28deb4 { f_0: t_137, f_1: t_148 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_149 = __f0;
t_150 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_149)) };
r_151 = Tstd_Tuple2_9a28deb4 { f_0: t_150, f_1: cp_5 };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
return r_152;
}

pub fn k_strata_kernel_holds_needs_of_f44f386c(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Tstd_Option_2fb2b9a5 { k_strata_kernel_holds_needs_of_f44f386c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5>) };
}

fn k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a__nm_init() -> Tstd_Option_2fb2b9a5 {
return Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C0) };
}

pub fn k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a() -> Tstd_Option_2fb2b9a5 { __nm_konst(11873081439995651105u64, "k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a", k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a__nm_init) }

pub fn k_strata_kernel_holds_needs_of_f44f386c_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5 {
let mut v_2: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut v_5: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_6: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_7: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut r_8: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
{ let __nm_s = cp_1.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_8 = k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_6b3d96d6_u(t_3, v_2, a0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
r_7 = k_strata_kernel_holds_needs_of_f44f386c_ke2411e6a();
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_holds_intent_of_c57e0e9d(v_5.f_3);
r_7 = Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_holds_pending_for_0743032f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>> { k_strata_kernel_holds_pending_for_0743032f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>>) };
}

fn k_strata_kernel_holds_pending_for_0743032f_k69932e9e__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
}

pub fn k_strata_kernel_holds_pending_for_0743032f_k69932e9e() -> Tstrata_types_HoldState { __nm_konst(6985729190153425968u64, "k_strata_kernel_holds_pending_for_0743032f_k69932e9e", k_strata_kernel_holds_pending_for_0743032f_k69932e9e__nm_init) }

fn k_strata_kernel_holds_pending_for_0743032f_k8ef1b85d__nm_init() -> Arc<Vec<Tstrata_types_HeldOperation>> {
return Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}

pub fn k_strata_kernel_holds_pending_for_0743032f_k8ef1b85d() -> Arc<Vec<Tstrata_types_HeldOperation>> { __nm_konst(447549696432129696u64, "k_strata_kernel_holds_pending_for_0743032f_k8ef1b85d", k_strata_kernel_holds_pending_for_0743032f_k8ef1b85d__nm_init) }

pub fn k_strata_kernel_holds_pending_for_0743032f_l_0(mut cp_30: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_types_HeldOperation>> { k_strata_kernel_holds_pending_for_0743032f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>) };
}

pub fn k_strata_kernel_holds_pending_for_0743032f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_26: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_3: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_4: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut r_29: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
t_3 = cp_2.f_5.f_23.clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_29 = k_strata_kernel_holds_pending_for_0743032f_k8ef1b85d();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_4 = __f0;
t_27 = { let __c0 = a0; let __c1 = cp_2; let __c2 = cp_26; (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_pending_for_0743032f_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_28 = k_std_map_values_074bcf29(v_4);
r_29 = k_std_array_filter_006e2f36_u(t_27, t_28);
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_kernel_holds_pending_for_0743032f_l_5(mut cp_8: Tstrata_types_Timestamp, mut cp_12: Tstrata_types_TenantState, mut cp_13: Tstrata_types_PrincipalId, mut a0: Tstrata_types_HeldOperation) -> u8 {
let mut t_6: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_9: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_14: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_17: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
t_6 = k_strata_kernel_holds_pending_for_0743032f_k69932e9e();
t_7 = k_strata_types_HoldState_eq_953db6cf_u(a0.f_10, t_6);
t_9 = k_strata_types_Timestamp_cmp_e930263a_u(cp_8, a0.f_7);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_10 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_11 = ((t_7) & (r_10));
t_14 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_13.clone())) };
t_15 = a0.f_2.f_0;
t_16 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_15)) };
t_17 = k_std_set_singleton_448112f6(t_16);
t_18 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_12, t_14, t_17);
t_19 = ((t_11) & (t_18));
t_20 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_4, cp_13.clone());
t_21 = ((t_20) ^ (1u8));
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_24 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22, cp_13);
r_24 = ((t_23) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_25 = ((t_21) & (r_24));
return ((t_19) & (t_25));
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> Arc<dyn Fn(u64) -> u8> { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(mut cp_9: Tstrata_kernel_ledger_Replay, mut a0: i64) -> Arc<dyn Fn(u64) -> u8> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: u64| -> u8 { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> u8>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(mut cp_2: Tstrata_kernel_ledger_Replay, mut cp_3: i64, mut a0: u64) -> u8 {
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut v_6: u64 = 0u64;
let mut r_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_4 = (((cp_2.f_0) == (cp_3)) as u8);
t_5 = (((cp_2.f_1) == (a0)) as u8);
{ let __nm_s = cp_2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_6 = __f0;
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_8 = ((t_5) & (r_7));
return ((t_4) & (t_8));
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_kernel_ledger_Replay { k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay>) };
}

fn k_strata_kernel_ledger_Replay_feed_c7d8f452_ka6c29cd9__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_ka6c29cd9() -> Big { __nm_konst(1881965165240938542u64, "k_strata_kernel_ledger_Replay_feed_c7d8f452_ka6c29cd9", k_strata_kernel_ledger_Replay_feed_c7d8f452_ka6c29cd9__nm_init) }

fn k_strata_kernel_ledger_Replay_feed_c7d8f452_kf321c47f__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_kf321c47f() -> Tstd_Option_dc91a3d8 { __nm_konst(5042913623359097179u64, "k_strata_kernel_ledger_Replay_feed_c7d8f452_kf321c47f", k_strata_kernel_ledger_Replay_feed_c7d8f452_kf321c47f__nm_init) }

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(mut cp_1: Tstrata_kernel_ledger_Replay, mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
let mut t_2: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut t_3: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_14: i64 = 0i64;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_24: i64 = 0i64;
let mut t_25: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_26: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut r_27: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut v_28: u64 = 0u64;
let mut r_29: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
t_2 = cp_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_7 = __nm_bofu(((t_2.f_1.clone()) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_10 = ((__nm_btos(t_9)) as u64);
t_11 = (((t_3.f_1) == (x_10)) as u8);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_10)) };
r_27 = Tstrata_kernel_ledger_Replay { f_0: t_2.f_0, f_1: t_2.f_1, f_2: t_13, f_3: t_2.f_3 };
} else {
x_14 = t_3.f_2.f_0;
t_15 = __nm_bofs(((t_2.f_0.clone()) as i128));
t_16 = __nm_bofs(((x_14) as i128));
x_17 = __nm_badd(t_15, t_16);
t_18 = Big::S(9223372036854775807i64);
t_19 = __nm_blt(t_18, x_17.clone());
t_20 = k_strata_kernel_ledger_Replay_feed_c7d8f452_ka6c29cd9();
t_21 = __nm_blt(x_17.clone(), t_20);
t_22 = ((t_19) | (t_21));
if (t_22) != 0 {
t_23 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_10)) };
r_26 = Tstrata_kernel_ledger_Replay { f_0: t_2.f_0, f_1: t_2.f_1, f_2: t_23, f_3: 1u8 };
} else {
if (((__nm_blt(x_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_24 = ((__nm_btos(x_17)) as i64);
t_25 = k_strata_kernel_ledger_Replay_feed_c7d8f452_kf321c47f();
r_26 = Tstrata_kernel_ledger_Replay { f_0: t_24, f_1: x_10, f_2: t_25, f_3: t_2.f_3 };
}
r_27 = r_26;
}
r_29 = r_27;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_28 = __f0.clone();
r_29 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_29;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstd_Tuple2_32d9ac6b { k_strata_kernel_ledger_anonymise_f4715a41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b>) };
}

fn k_strata_kernel_ledger_anonymise_f4715a41_k60ecacd6__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_k60ecacd6() -> Tstd_Option_1e1b3699 { __nm_konst(13649803604744470177u64, "k_strata_kernel_ledger_anonymise_f4715a41_k60ecacd6", k_strata_kernel_ledger_anonymise_f4715a41_k60ecacd6__nm_init) }

fn k_strata_kernel_ledger_anonymise_f4715a41_k903c130d__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_k903c130d() -> Tstd_Option_fa0a2375 { __nm_konst(1784906507071265666u64, "k_strata_kernel_ledger_anonymise_f4715a41_k903c130d", k_strata_kernel_ledger_anonymise_f4715a41_k903c130d__nm_init) }

fn k_strata_kernel_ledger_anonymise_f4715a41_ke2c1ed49__nm_init() -> Tstd_Option_e6c55bcd {
return Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_ke2c1ed49() -> Tstd_Option_e6c55bcd { __nm_konst(653917799171077618u64, "k_strata_kernel_ledger_anonymise_f4715a41_ke2c1ed49", k_strata_kernel_ledger_anonymise_f4715a41_ke2c1ed49__nm_init) }

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_0(mut cp_1: Tstrata_types_LedgerState, mut a0: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut x_2: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>);
let mut t_13: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut x_15: u64 = 0u64;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_27: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut x_29: Big = Big::default();
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>);
let mut t_51: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d> = (Arc::new(|_p0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>);
let mut t_70: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut x_74: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_83: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_84: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_85: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_86: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: Tstrata_kernel_ledger_Anonymised = Tstrata_kernel_ledger_Anonymised::__nm_zero();
let mut t_89: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
x_2 = k_std_map_entries_220faf6d(cp_1.f_0);
x_3 = k_std_map_entries_8d0dbad6(cp_1.f_1);
t_12 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>) };
t_13 = k_std_array_filter_b97a3bee_u(t_12, x_2.clone());
t_14 = __nm_bofu(((({t_13}.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_14.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_15 = ((__nm_btos(t_14)) as u64);
t_16 = Big::S(0i64);
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_3.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_3[__nm_ix(t_19)].clone();
t_26 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_27 = k_std_array_filter_b5f35768_u(t_26, t_18.f_1);
t_28 = __nm_bofu(((({t_27}.len() as u64)) as u128));
t_17 = __nm_badd(t_17, t_28);
t_19 = (t_19).wrapping_add(1u64);
}
x_29 = t_17;
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { k_strata_kernel_ledger_anonymise_f4715a41_l_31(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>) };
t_51 = Arc::new(Vec::<Tstd_Tuple2_ca22d448>::new());
t_52 = 0u64;
t_53 = (x_2.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
{ let __v = (&*(t_50.clone()))(x_2[__nm_ix(t_52)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_51, __v); }
t_52 = (t_52).wrapping_add(1u64);
}
x_55 = k_std_map_of_entries_bc4067ae_u(t_30, t_51);
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { k_strata_kernel_ledger_anonymise_f4715a41_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>) };
t_70 = Arc::new(Vec::<Tstd_Tuple2_9239d91d>::new());
t_71 = 0u64;
t_72 = (x_3.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
{ let __v = (&*(t_69.clone()))(x_3[__nm_ix(t_71)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_70, __v); }
t_71 = (t_71).wrapping_add(1u64);
}
x_74 = k_std_map_of_entries_ef714055_u(t_56, t_70);
{ let __nm_s = cp_1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_85 = k_strata_kernel_ledger_anonymise_f4715a41_ke2c1ed49();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_75 = __f0;
t_83 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_76(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_84 = k_std_array_filter_8eab7c17_u(t_83, v_75);
r_85 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
if (((__nm_blt(x_29.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_29.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_87 = ((__nm_btos(x_29)) as u64);
t_88 = Tstrata_kernel_ledger_Anonymised { f_0: x_15, f_1: t_87 };
t_89 = Tstrata_types_LedgerState { f_0: x_55, f_1: x_74, f_2: x_86 };
return Tstd_Tuple2_32d9ac6b { f_0: t_88, f_1: t_89 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_22(mut cp_24: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_25: u8 = 0u8;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_23 = __f0;
r_25 = k_strata_types_PrincipalId_eq_f32e258b_u(v_23, cp_24);
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_31(mut cp_36: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448 {
let mut t_32: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_33: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_37: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_41: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_42: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_43: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_47: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_49: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
t_32 = a0.f_1.f_0.clone();
t_33 = a0.f_1.f_1.clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_39 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_34 = __f0;
{ let __nm_s = v_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_35 = __f0;
r_38 = k_strata_types_PrincipalId_eq_f32e258b_u(v_35, cp_36);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_37 = __f0;
r_38 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
if (r_39) != 0 {
r_40 = k_strata_kernel_ledger_anonymise_f4715a41_k903c130d();
} else {
r_40 = a0.f_1.f_1.clone();
}
t_41 = a0.f_1.f_2.clone();
t_42 = a0.f_1.f_3.clone();
t_43 = a0.f_1.f_4.clone();
t_44 = a0.f_1.f_5.clone();
t_45 = a0.f_1.f_6.clone();
t_46 = a0.f_1.f_7.clone();
t_47 = a0.f_1.f_8.clone();
t_48 = a0.f_1.f_9;
t_49 = Tstrata_types_LedgerAccount { f_0: t_32, f_1: r_40, f_2: t_41, f_3: t_42, f_4: t_43, f_5: t_44, f_6: t_45, f_7: t_46, f_8: t_47, f_9: t_48 };
return Tstd_Tuple2_ca22d448 { f_0: a0.f_0, f_1: t_49 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_4(mut cp_8: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> u8 {
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_5 = a0.f_1.f_1;
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_7 = __f0;
r_10 = k_strata_types_PrincipalId_eq_f32e258b_u(v_7, cp_8);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_9 = __f0;
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_57(mut cp_63: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d {
let mut t_64: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>);
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_66: u64 = 0u64;
let mut t_67: u64 = 0u64;
t_64 = { let __c0 = cp_63; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { k_strata_kernel_ledger_anonymise_f4715a41_l_58(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>) };
t_65 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_66 = 0u64;
t_67 = (a0.f_1.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
{ let __v = (&*(t_64.clone()))(a0.f_1[__nm_ix(t_66)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_65, __v); }
t_66 = (t_66).wrapping_add(1u64);
}
return Tstd_Tuple2_9239d91d { f_0: a0.f_0, f_1: t_65 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_58(mut cp_60: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry {
let mut v_59: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_61: u8 = 0u8;
let mut r_62: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
{ let __nm_s = a0.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_59 = __f0.clone();
r_61 = k_strata_types_PrincipalId_eq_f32e258b_u(v_59, cp_60);
}
_ => {
__nm_trap();
}
}
}
if (r_61) != 0 {
r_62 = k_strata_kernel_ledger_anonymise_f4715a41_k60ecacd6();
} else {
r_62 = a0.f_5;
}
return Tstrata_types_LedgerEntry { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: r_62, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_76(mut cp_79: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut v_77: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_78: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_80: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_81: u8 = 0u8;
let mut r_82: u8 = 0u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_82 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_77 = __f0;
{ let __nm_s = v_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_78 = __f0;
r_81 = k_strata_types_PrincipalId_eq_f32e258b_u(v_78, cp_79);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_80 = __f0;
r_81 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
return ((r_82) ^ (1u8));
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

fn k_strata_kernel_ledger_balance_needs_54d19970_k85362009__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_k85362009() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(10808555754599573587u64, "k_strata_kernel_ledger_balance_needs_54d19970_k85362009", k_strata_kernel_ledger_balance_needs_54d19970_k85362009__nm_init) }

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_0(mut cp_12: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_1(mut cp_10: Tstrata_types_TenantId, mut cp_11: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_balance_needs_54d19970_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_2(mut cp_4: Tstrata_types_TenantId, mut cp_5: Tstrata_types_LedgerOwner, mut cp_6: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_3 = k_strata_kernel_ledger_balance_needs_54d19970_k85362009();
t_7 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_4, cp_5, cp_6, a0);
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_7)) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
return { let mut __t = t_3; let __v = t_9; __nm_push("strata.kernel.ledger.balance_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>>) };
}

fn k_strata_kernel_ledger_entries_needs_f369df3b_k4a411856__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_k4a411856() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(241816265754165792u64, "k_strata_kernel_ledger_entries_needs_f369df3b_k4a411856", k_strata_kernel_ledger_entries_needs_f369df3b_k4a411856__nm_init) }

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_0(mut cp_34: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_1(mut cp_32: Tstrata_types_TenantId, mut cp_33: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_2(mut cp_29: Tstrata_types_TenantId, mut cp_30: Tstrata_types_LedgerOwner, mut cp_31: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_29; let __c1 = cp_30; let __c2 = cp_31; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_entries_needs_f369df3b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_3(mut cp_25: Tstrata_types_TenantId, mut cp_26: Tstrata_types_LedgerOwner, mut cp_27: Tstrata_types_LedgerUnit, mut cp_28: Arc<String>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = cp_25; let __c1 = cp_26; let __c2 = cp_27; let __c3 = cp_28; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_entries_needs_f369df3b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_4(mut cp_9: Tstrata_types_TenantId, mut cp_10: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<String>, mut cp_19: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_5: u32 = 0u32;
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_8: u32 = 0u32;
let mut x_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_14: u32 = 0u32;
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_21: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_5 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_6 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_7 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_5, t_6);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_8 = __f0;
x_13 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_9, cp_10, cp_11, cp_12);
x_14 = (v_8).wrapping_add(1u32);
t_15 = k_strata_kernel_ledger_entries_needs_f369df3b_k4a411856();
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_13.clone())) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_16)) };
t_18 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
t_20 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_13, cp_19, x_14)) };
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_20)) };
t_22 = { let mut __t = t_18; let __v = t_21; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_22)) };
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_23 = __f0;
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Arc<Vec<Tstrata_types_LedgerEntry>> { k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>>) };
}

fn k_strata_kernel_ledger_entries_of_8fb5aec8_k6f5b499f__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_k6f5b499f() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(4003230409245719987u64, "k_strata_kernel_ledger_entries_of_8fb5aec8_k6f5b499f", k_strata_kernel_ledger_entries_of_8fb5aec8_k6f5b499f__nm_init) }

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut v_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_3: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
{ let __nm_s = cp_1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_3 = k_strata_kernel_ledger_entries_of_8fb5aec8_k6f5b499f();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_2 = __f0;
r_3 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_2, a0);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2(mut a0: Tstrata_types_LedgerExpiry) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Timestamp { k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp>) };
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(mut cp_1: Tstrata_types_LedgerExpiry, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_2: i64 = 0i64;
t_2 = ((cp_1.f_1) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(cp_1.f_0, a0, t_2);
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_ked378663__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_ked378663() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(16755211300406212357u64, "k_strata_kernel_ledger_expiry_needs_eeb9dc85_ked378663", k_strata_kernel_ledger_expiry_needs_eeb9dc85_ked378663__nm_init) }

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(mut cp_2: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: u32 = 0u32;
let mut t_4: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_5: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_1 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_ked378663();
t_3 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_4 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(cp_2, a0.f_0, t_3)) };
t_5 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_4)) };
return { let mut __t = t_1; let __v = t_5; __nm_push("strata.kernel.ledger_expiry.needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstd_Option_ddb9eb7d { k_strata_kernel_ledger_header_of_0af356f5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d>) };
}

fn k_strata_kernel_ledger_header_of_0af356f5_k0c0ae118__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_k0c0ae118() -> Tstd_Option_ddb9eb7d { __nm_konst(10705430908731785692u64, "k_strata_kernel_ledger_header_of_0af356f5_k0c0ae118", k_strata_kernel_ledger_header_of_0af356f5_k0c0ae118__nm_init) }

pub fn k_strata_kernel_ledger_header_of_0af356f5_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut v_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_3: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
{ let __nm_s = cp_1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_3 = k_strata_kernel_ledger_header_of_0af356f5_k0c0ae118();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_2 = __f0;
r_3 = k_strata_kernel_ledger_header_1054e0dd_u(v_2, a0);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_intent_needs_b95cc166_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_ledger_intent_needs_b95cc166_kcf1bd6f2__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_kcf1bd6f2() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(7266412760840619448u64, "k_strata_kernel_ledger_intent_needs_b95cc166_kcf1bd6f2", k_strata_kernel_ledger_intent_needs_b95cc166_kcf1bd6f2__nm_init) }

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_l_0(mut cp_7: Tstrata_types_TenantId, mut a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = k_strata_kernel_ledger_intent_needs_b95cc166_kcf1bd6f2();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_8 = k_strata_kernel_ledger_posting_needs_ea575041_u(cp_7.clone(), t_3);
t_2 = k_std_array_concat_9cd32787_u(t_2, t_8);
t_4 = (t_4).wrapping_add(1u64);
}
x_9 = t_2;
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = k_std_set_of_array_e6506419_u(t_10, x_9);
return k_std_set_elements_51b64cf8(t_11);
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_0(mut cp_26: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_1(mut cp_24: Tstrata_types_TenantState, mut cp_25: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_2(mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Principal, mut cp_23: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = a0; let __c3 = cp_23; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_ledger_may_hear_33bcf88c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_3(mut cp_17: Tstrata_types_TenantState, mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; let __c4 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_ledger_may_hear_33bcf88c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_Timestamp, mut cp_13: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_10: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_12: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_5.clone(), cp_6.clone(), t_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_10 = __f0;
{ let __nm_s = v_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_14 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_12 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
r_14 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_5, cp_6, cp_11, t_12, cp_13, a0);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_14;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_15 = __f0;
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(mut cp_9: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> u8 { k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_types_LedgerOwner) -> u8 {
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: u8 = 0u8;
t_4 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a0)) };
t_5 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_2, cp_3, t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_6 = __f0;
r_8 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_7 = __f0;
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_partial_523eab0e(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerNeed| -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> { k_strata_kernel_ledger_partial_523eab0e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>>) };
}

fn k_strata_kernel_ledger_partial_523eab0e_k3827b691__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_k3827b691() -> Tstd_Option_7a827052 { __nm_konst(7014199105350892685u64, "k_strata_kernel_ledger_partial_523eab0e_k3827b691", k_strata_kernel_ledger_partial_523eab0e_k3827b691__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_k5430870e__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccount>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_k5430870e() -> Arc<Vec<Tstrata_types_LedgerAccount>> { __nm_konst(17602732766856872720u64, "k_strata_kernel_ledger_partial_523eab0e_k5430870e", k_strata_kernel_ledger_partial_523eab0e_k5430870e__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_k68687cce__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_k68687cce() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(17705579777423776021u64, "k_strata_kernel_ledger_partial_523eab0e_k68687cce", k_strata_kernel_ledger_partial_523eab0e_k68687cce__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_kcb56e747__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_kcb56e747() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(7593681094316004569u64, "k_strata_kernel_ledger_partial_523eab0e_kcb56e747", k_strata_kernel_ledger_partial_523eab0e_kcb56e747__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5() -> Tstd_Option_ddb9eb7d { __nm_konst(3482904266850171636u64, "k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5", k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_kf3b94381__nm_init() -> Tstd_Option_93418ad5 {
return Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_kf3b94381() -> Tstd_Option_93418ad5 { __nm_konst(8385058667721124725u64, "k_strata_kernel_ledger_partial_523eab0e_kf3b94381", k_strata_kernel_ledger_partial_523eab0e_kf3b94381__nm_init) }

pub fn k_strata_kernel_ledger_partial_523eab0e_l_0(mut cp_323: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> {
return { let __c0 = a0; let __c1 = cp_323; (Arc::new(move |_a0: Tstrata_types_LedgerState| -> Tstrata_types_LedgerState { k_strata_kernel_ledger_partial_523eab0e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_1(mut cp_2: Tstrata_types_LedgerNeed, mut cp_4: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut v_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_8: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_12: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_20: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_21: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut r_26: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_27: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_28: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_29: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_30: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_31: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_42: u8 = 0u8;
let mut t_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_53: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_54: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_64: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_65: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut r_66: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_67: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_68: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_69: u32 = 0u32;
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_80: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut x_81: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_89: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut x_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_95: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_96: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_97: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_98: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_102: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_106: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_107: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_114: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_115: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_116: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_123: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_124: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_125: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_126: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut v_127: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_128: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_129: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_130: u32 = 0u32;
let mut v_131: u32 = 0u32;
let mut t_137: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_138: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_142: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut t_151: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_152: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_161: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_162: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_163: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_172: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_173: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_174: u64 = 0u64;
let mut t_175: u64 = 0u64;
let mut t_177: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_180: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_182: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_183: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_184: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_185: u64 = 0u64;
let mut t_186: u64 = 0u64;
let mut t_188: u8 = 0u8;
let mut r_189: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_190: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_191: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_192: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_193: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_194: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_197: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_198: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_199: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_200: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_201: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_202: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_207: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_208: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_209: u8 = 0u8;
let mut r_210: u8 = 0u8;
let mut r_211: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_212: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_213: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_214: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_215: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_216: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_219: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_220: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_221: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_222: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_224: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_225: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_226: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_227: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_228: u64 = 0u64;
let mut t_229: u64 = 0u64;
let mut t_231: u8 = 0u8;
let mut r_232: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_233: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_234: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_235: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_236: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_237: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_238: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_239: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_242: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_243: u8 = 0u8;
let mut t_244: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_245: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_246: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_247: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_248: u64 = 0u64;
let mut t_249: u64 = 0u64;
let mut t_255: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_256: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_257: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_258: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_264: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_265: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_266: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_267: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_268: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_269: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_270: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_271: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_272: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_273: u64 = 0u64;
let mut t_274: u64 = 0u64;
let mut v_276: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_277: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_278: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_281: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_282: u8 = 0u8;
let mut t_283: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_284: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_286: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_287: u64 = 0u64;
let mut t_288: u64 = 0u64;
let mut t_294: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_295: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_296: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_297: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_298: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_303: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_304: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_305: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_306: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_307: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_308: i64 = 0i64;
let mut v_309: u32 = 0u32;
let mut t_310: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_311: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_312: Big = Big::default();
let mut x_313: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_314: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_315: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_316: u64 = 0u64;
let mut t_317: u64 = 0u64;
let mut t_319: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_320: Arc<String> = Arc::new(String::new());
let mut t_321: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_322: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_3 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_ledger_account_key_30bdee25(v_3);
t_7 = k_std_map_get_e55d82a7_u(t_5, cp_4.f_0, t_6);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_12 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_ledger_account_key_30bdee25(v_8.f_0.clone());
t_11 = k_std_map_insert_c33152ce_u(t_9, a0.f_0, t_10, v_8);
r_12 = Tstrata_types_LedgerState { f_0: t_11, f_1: a0.f_1, f_2: a0.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_12;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_ledger_account_key_30bdee25(v_13);
t_17 = k_std_map_get_1c58c2e9_u(t_15, cp_4.f_1, t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_29 = k_strata_kernel_ledger_partial_523eab0e_k3827b691();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_ledger_partial_523eab0e_k3827b691();
t_20 = t_19;
t_22 = 0u64;
t_23 = (v_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = v_18[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_25 = __nm_seq(&*{t_21.f_3.clone()}, &*{v_14.clone()});
if (t_25) != 0 {
r_26 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_21)) };
} else {
r_26 = k_strata_kernel_ledger_partial_523eab0e_k3827b691();
}
r_28 = r_26;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_27 = __f0.clone();
r_28 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_28;
t_22 = (t_22).wrapping_add(1u64);
}
r_29 = t_20;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_66 = a0;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_31 = __f0;
x_32 = k_strata_kernel_ledger_account_key_30bdee25(v_31.f_0.clone());
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_1c58c2e9_u(t_33, a0.f_1.clone(), x_32.clone());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_36 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_35 = __f0;
r_36 = v_35;
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = { let __c0 = v_31.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_42 = k_std_array_any_618d8fc9_u(t_41, x_37.clone());
if (t_42) != 0 {
r_64 = x_37;
} else {
t_43 = { let mut __t = x_37; let __v = v_31; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_44 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
t_53 = { let __c0 = t_46.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_50(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_54 = k_std_array_filter_b5f35768_u(t_53, t_45.clone());
t_55 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
t_56 = { let mut __t = t_55; let __v = t_46.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_57 = k_std_array_concat_da9859ec_u(t_54, t_56);
t_62 = { let __c0 = t_46; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_58(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_63 = k_std_array_filter_b5f35768_u(t_62, t_45);
t_45 = k_std_array_concat_da9859ec_u(t_57, t_63);
t_47 = (t_47).wrapping_add(1u64);
}
r_64 = t_45;
}
t_65 = k_std_map_insert_9dcaf6ae_u(t_38, a0.f_1, x_32, r_64);
r_66 = Tstrata_types_LedgerState { f_0: a0.f_0, f_1: t_65, f_2: a0.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_66;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_67 = __f0;
v_68 = __f1;
v_69 = __f2;
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_71 = k_strata_kernel_ledger_account_key_30bdee25(v_67);
t_72 = k_std_map_get_1c58c2e9_u(t_70, cp_4.f_1, t_71);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_74 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_80 = { let __c0 = v_68; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_76(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_81 = k_std_array_filter_b5f35768_u(t_80, x_75);
t_82 = Big::S(0i64);
t_83 = __nm_bofu((((x_81.len() as u64)) as u128));
t_84 = __nm_bofu(((v_69) as u128));
t_85 = k_std_int_min_dc475d91_u(t_83, t_84);
t_86 = __nm_bofu((((x_81.len() as u64)) as u128));
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (((__nm_blt(t_85.clone(), Big::S(0i64))) | (((__nm_blt(t_86.clone(), t_82.clone())) | (__nm_blt(__nm_bsub(t_86.clone(), t_82.clone()), t_85.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = __nm_arr_slice("strata.kernel.ledger.partial", x_81, ((__nm_btos(t_82)) as u64), ((__nm_btos(t_85)) as u64));
t_88 = a0;
t_90 = 0u64;
t_91 = (t_87.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_87[__nm_ix(t_90)].clone();
x_93 = k_strata_kernel_ledger_account_key_30bdee25(t_89.f_0.clone());
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_95 = k_std_map_get_1c58c2e9_u(t_94, t_88.f_1.clone(), x_93.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_97 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_102 = { let __c0 = t_89.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_100(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_103 = k_std_array_any_618d8fc9_u(t_102, x_98.clone());
if (t_103) != 0 {
r_125 = x_98;
} else {
t_104 = { let mut __t = x_98; let __v = t_89; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_105 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
t_106 = t_105;
t_108 = 0u64;
t_109 = (t_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_104[__nm_ix(t_108)].clone();
t_114 = { let __c0 = t_107.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_111(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_115 = k_std_array_filter_b5f35768_u(t_114, t_106.clone());
t_116 = k_strata_kernel_ledger_partial_523eab0e_kcb56e747();
t_117 = { let mut __t = t_116; let __v = t_107.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_118 = k_std_array_concat_da9859ec_u(t_115, t_117);
t_123 = { let __c0 = t_107; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_119(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_124 = k_std_array_filter_b5f35768_u(t_123, t_106);
t_106 = k_std_array_concat_da9859ec_u(t_118, t_124);
t_108 = (t_108).wrapping_add(1u64);
}
r_125 = t_106;
}
t_126 = k_std_map_insert_9dcaf6ae_u(t_99, t_88.f_1, x_93, r_125);
t_88 = Tstrata_types_LedgerState { f_0: t_88.f_0, f_1: t_126, f_2: t_88.f_2 };
t_90 = (t_90).wrapping_add(1u64);
}
r_322 = t_88;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_127 = __f0;
v_128 = __f1;
v_129 = __f2;
v_130 = __f3;
v_131 = __f4;
t_137 = { let __c0 = v_127; let __c1 = v_128; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_132(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_138 = k_std_map_values_0d00efc3(cp_4.f_0);
x_139 = k_std_array_filter_aa6cae92_u(t_137, t_138);
t_140 = k_strata_kernel_ledger_partial_523eab0e_k5430870e();
t_141 = t_140;
t_143 = 0u64;
t_144 = (x_139.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = x_139[__nm_ix(t_143)].clone();
t_151 = { let __c0 = v_129.clone(); let __c1 = t_142.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_146(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_152 = k_std_array_filter_aa6cae92_u(t_151, t_141.clone());
t_153 = k_strata_kernel_ledger_partial_523eab0e_k5430870e();
t_154 = { let mut __t = t_153; let __v = t_142.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_155 = k_std_array_concat_bc870d85_u(t_152, t_154);
t_161 = { let __c0 = v_129.clone(); let __c1 = t_142; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_156(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_162 = k_std_array_filter_aa6cae92_u(t_161, t_141);
t_141 = k_std_array_concat_bc870d85_u(t_155, t_162);
t_143 = (t_143).wrapping_add(1u64);
}
x_163 = t_141;
t_164 = Big::S(0i64);
t_165 = __nm_bofu((((x_163.len() as u64)) as u128));
t_166 = __nm_bofu(((v_130) as u128));
t_167 = __nm_bofu(((v_131) as u128));
t_168 = __nm_badd(t_166, t_167);
t_169 = k_std_int_min_dc475d91_u(t_165, t_168);
t_170 = __nm_bofu((((x_163.len() as u64)) as u128));
if (((__nm_blt(t_164.clone(), Big::S(0i64))) | (((__nm_blt(t_169.clone(), Big::S(0i64))) | (((__nm_blt(t_170.clone(), t_164.clone())) | (__nm_blt(__nm_bsub(t_170.clone(), t_164.clone()), t_169.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_171 = __nm_arr_slice("strata.kernel.ledger.partial", x_163, ((__nm_btos(t_164)) as u64), ((__nm_btos(t_169)) as u64));
t_172 = a0;
t_174 = 0u64;
t_175 = (t_171.len() as u64);
'l_L_176: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_174) >= (t_175)) as u8)) != 0 {
break 'l_L_176;
} else {
}
t_173 = t_171[__nm_ix(t_174)].clone();
t_177 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_178 = k_strata_kernel_ledger_account_key_30bdee25(t_173.f_0.clone());
t_179 = k_std_map_insert_c33152ce_u(t_177, t_172.f_0, t_178, t_173);
t_172 = Tstrata_types_LedgerState { f_0: t_179, f_1: t_172.f_1, f_2: t_172.f_2 };
t_174 = (t_174).wrapping_add(1u64);
}
r_322 = t_172;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_180 = __f0;
t_181 = k_std_map_values_0d00efc3(cp_4.f_0);
t_182 = k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5();
t_183 = t_182;
t_185 = 0u64;
t_186 = (t_181.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
t_184 = t_181[__nm_ix(t_185)].clone();
{ let __nm_s = t_183.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_188 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_184.f_2.clone(), v_180.clone());
if (t_188) != 0 {
r_189 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_184)) };
} else {
r_189 = k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5();
}
r_191 = r_189;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_190 = __f0.clone();
r_191 = t_183;
}
_ => {
__nm_trap();
}
}
}
t_183 = r_191;
t_185 = (t_185).wrapping_add(1u64);
}
x_192 = t_183;
{ let __nm_s = x_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_197 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_193 = __f0;
t_194 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_195 = k_strata_kernel_ledger_account_key_30bdee25(v_193.f_0.clone());
t_196 = k_std_map_insert_c33152ce_u(t_194, a0.f_0, t_195, v_193);
r_197 = Tstrata_types_LedgerState { f_0: t_196, f_1: a0.f_1, f_2: a0.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_197;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_198 = __f0;
t_199 = k_std_map_values_0d00efc3(cp_4.f_0);
t_200 = k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5();
t_201 = t_200;
t_203 = 0u64;
t_204 = (t_199.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
{ let __nm_s = t_202.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_210 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_206 = __f0.clone();
{ let __nm_s = v_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_207 = __f0;
r_209 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_208 = __f0;
r_209 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_208, v_198.clone());
}
_ => {
__nm_trap();
}
}
}
r_210 = r_209;
}
_ => {
__nm_trap();
}
}
}
if (r_210) != 0 {
r_211 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_202)) };
} else {
r_211 = k_strata_kernel_ledger_partial_523eab0e_ke4a2e2f5();
}
r_213 = r_211;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_212 = __f0.clone();
r_213 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_213;
t_203 = (t_203).wrapping_add(1u64);
}
x_214 = t_201;
{ let __nm_s = x_214;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_219 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_215 = __f0;
t_216 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_ledger_account_key_30bdee25(v_215.f_0.clone());
t_218 = k_std_map_insert_c33152ce_u(t_216, a0.f_0, t_217, v_215);
r_219 = Tstrata_types_LedgerState { f_0: t_218, f_1: a0.f_1, f_2: a0.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_219;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_220 = __f0;
v_221 = __f1;
v_222 = __f2;
{ let __nm_s = cp_4.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_224 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_223 = __f0;
r_224 = v_223;
}
_ => {
__nm_trap();
}
}
}
t_225 = k_strata_kernel_ledger_partial_523eab0e_kf3b94381();
t_226 = t_225;
t_228 = 0u64;
t_229 = (r_224.len() as u64);
'l_L_230: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_228) >= (t_229)) as u8)) != 0 {
break 'l_L_230;
} else {
}
t_227 = r_224[__nm_ix(t_228)].clone();
{ let __nm_s = t_226.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_231 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_227.clone(), v_220.clone(), v_221.clone(), v_222.f_0.clone());
if (t_231) != 0 {
r_232 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_227)) };
} else {
r_232 = k_strata_kernel_ledger_partial_523eab0e_kf3b94381();
}
r_234 = r_232;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_233 = __f0.clone();
r_234 = t_226;
}
_ => {
__nm_trap();
}
}
}
t_226 = r_234;
t_228 = (t_228).wrapping_add(1u64);
}
x_235 = t_226;
{ let __nm_s = x_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_93418ad5::C0 => {
r_268 = a0;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_236 = __f0;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_238 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_237 = __f0;
r_238 = v_237;
}
_ => {
__nm_trap();
}
}
}
x_239 = r_238;
t_242 = { let __c0 = v_236.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_240(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_243 = k_std_array_any_b535d3c4_u(t_242, x_239.clone());
if (t_243) != 0 {
r_266 = x_239;
} else {
t_244 = { let mut __t = x_239; let __v = v_236; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_245 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
t_246 = t_245;
t_248 = 0u64;
t_249 = (t_244.len() as u64);
'l_L_250: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_248) >= (t_249)) as u8)) != 0 {
break 'l_L_250;
} else {
}
t_247 = t_244[__nm_ix(t_248)].clone();
t_255 = { let __c0 = t_247.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_251(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_256 = k_std_array_filter_8eab7c17_u(t_255, t_246.clone());
t_257 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
t_258 = { let mut __t = t_257; let __v = t_247.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_259 = k_std_array_concat_006338b0_u(t_256, t_258);
t_264 = { let __c0 = t_247; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_260(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_265 = k_std_array_filter_8eab7c17_u(t_264, t_246);
t_246 = k_std_array_concat_006338b0_u(t_259, t_265);
t_248 = (t_248).wrapping_add(1u64);
}
r_266 = t_246;
}
t_267 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_266)) };
r_268 = Tstrata_types_LedgerState { f_0: a0.f_0, f_1: a0.f_1, f_2: t_267 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_268;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
{ let __nm_s = cp_4.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_270 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_269 = __f0;
r_270 = v_269;
}
_ => {
__nm_trap();
}
}
}
t_271 = a0;
t_273 = 0u64;
t_274 = (r_270.len() as u64);
'l_L_275: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_273) >= (t_274)) as u8)) != 0 {
break 'l_L_275;
} else {
}
t_272 = r_270[__nm_ix(t_273)].clone();
{ let __nm_s = t_271.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_277 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_276 = __f0;
r_277 = v_276;
}
_ => {
__nm_trap();
}
}
}
x_278 = r_277;
t_281 = { let __c0 = t_272.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_279(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_282 = k_std_array_any_b535d3c4_u(t_281, x_278.clone());
if (t_282) != 0 {
r_305 = x_278;
} else {
t_283 = { let mut __t = x_278; let __v = t_272; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_284 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
t_285 = t_284;
t_287 = 0u64;
t_288 = (t_283.len() as u64);
'l_L_289: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_287) >= (t_288)) as u8)) != 0 {
break 'l_L_289;
} else {
}
t_286 = t_283[__nm_ix(t_287)].clone();
t_294 = { let __c0 = t_286.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_290(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_295 = k_std_array_filter_8eab7c17_u(t_294, t_285.clone());
t_296 = k_strata_kernel_ledger_partial_523eab0e_k68687cce();
t_297 = { let mut __t = t_296; let __v = t_286.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_298 = k_std_array_concat_006338b0_u(t_295, t_297);
t_303 = { let __c0 = t_286; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_299(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_304 = k_std_array_filter_8eab7c17_u(t_303, t_285);
t_285 = k_std_array_concat_006338b0_u(t_298, t_304);
t_287 = (t_287).wrapping_add(1u64);
}
r_305 = t_285;
}
t_306 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_305)) };
t_271 = Tstrata_types_LedgerState { f_0: t_271.f_0, f_1: t_271.f_1, f_2: t_306 };
t_273 = (t_273).wrapping_add(1u64);
}
r_322 = t_271;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_307 = __f0;
v_308 = __f1;
v_309 = __f2;
t_310 = k_std_map_values_0d00efc3(cp_4.f_0);
t_311 = Tstrata_types_Timestamp { f_0: v_308 };
t_312 = __nm_bofu(((v_309) as u128));
x_313 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_310, v_307, t_311, t_312);
t_314 = a0;
t_316 = 0u64;
t_317 = (x_313.len() as u64);
'l_L_318: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_316) >= (t_317)) as u8)) != 0 {
break 'l_L_318;
} else {
}
t_315 = x_313[__nm_ix(t_316)].clone();
t_319 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_320 = k_strata_kernel_ledger_account_key_30bdee25(t_315.f_0.clone());
t_321 = k_std_map_insert_c33152ce_u(t_319, t_314.f_0, t_320, t_315);
t_314 = Tstrata_types_LedgerState { f_0: t_321, f_1: t_314.f_1, f_2: t_314.f_2 };
t_316 = (t_316).wrapping_add(1u64);
}
r_322 = t_314;
}
_ => {
__nm_trap();
}
}
}
return r_322;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_100(mut cp_101: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_101.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_111(mut cp_112: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_113: u8 = 0u8;
t_113 = (((cp_112.f_1) < (a0.f_1)) as u8);
return ((t_113) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_119(mut cp_120: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_121: u8 = 0u8;
let mut t_122: u8 = 0u8;
t_121 = (((cp_120.f_1) < (a0.f_1)) as u8);
t_122 = ((t_121) ^ (1u8));
return ((t_122) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_132(mut cp_133: Tstrata_types_LedgerUnit, mut cp_135: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_134: u8 = 0u8;
let mut t_136: u8 = 0u8;
t_134 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_133);
t_136 = k_strata_types_LedgerScope_eq_0e7e183a_u(a0.f_3, cp_135);
return ((t_134) & (t_136));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_146(mut cp_147: Tstrata_types_LedgerOrder, mut cp_148: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_149: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_150: u8 = 0u8;
t_149 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_147, a0, cp_148);
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_150 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_150 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_150 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_150;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_156(mut cp_157: Tstrata_types_LedgerOrder, mut cp_158: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_159: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_160: u8 = 0u8;
t_159 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_157, a0, cp_158);
{ let __nm_s = t_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_160 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_160 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_160 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_160) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_240(mut cp_241: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_241);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_251(mut cp_252: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_253: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_254: u8 = 0u8;
t_253 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_252);
{ let __nm_s = t_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_254 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_254 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_254 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_254;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_260(mut cp_261: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_262: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_263: u8 = 0u8;
t_262 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_261);
{ let __nm_s = t_262;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_263 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_263 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_263 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_263) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_279(mut cp_280: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_280);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_290(mut cp_291: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_292: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_293: u8 = 0u8;
t_292 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_291);
{ let __nm_s = t_292;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_293 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_293 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_293 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_293;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_299(mut cp_300: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_301: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_302: u8 = 0u8;
t_301 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_300);
{ let __nm_s = t_301;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_302 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_302 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_302 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_302) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_39(mut cp_40: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_40.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_50(mut cp_51: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_52: u8 = 0u8;
t_52 = (((cp_51.f_1) < (a0.f_1)) as u8);
return ((t_52) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_58(mut cp_59: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
t_60 = (((cp_59.f_1) < (a0.f_1)) as u8);
t_61 = ((t_60) ^ (1u8));
return ((t_61) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_76(mut cp_77: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_78: u64 = 0u64;
let mut r_79: u8 = 0u8;
{ let __nm_s = cp_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_79 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_78 = __f0;
r_79 = (((v_78) < (a0.f_1)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_79;
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>>) };
}

fn k_strata_kernel_ledger_policy_account_perm_667cf088_kfc7c0d3e__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_kfc7c0d3e() -> Tstd_Option_7a827052 { __nm_konst(824407218620307043u64, "k_strata_kernel_ledger_policy_account_perm_667cf088_kfc7c0d3e", k_strata_kernel_ledger_policy_account_perm_667cf088_kfc7c0d3e__nm_init) }

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(mut cp_25: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> {
return { let __c0 = a0; let __c1 = cp_25; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(mut cp_20: Tstrata_types_Principal, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = a0; let __c1 = cp_20; let __c2 = cp_21; let __c3 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(mut cp_16: Tstd_Option_fa0a2375, mut cp_17: Tstrata_types_Principal, mut cp_18: Tstrata_types_TenantState, mut cp_19: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_16; let __c1 = cp_17; let __c2 = a0; let __c3 = cp_18; let __c4 = cp_19; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(mut cp_5: Tstd_Option_fa0a2375, mut cp_7: Tstrata_types_Principal, mut cp_9: Tstrata_types_LedgerUnit, mut cp_12: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Timestamp, mut a0: Arc<String>) -> u8 {
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_8 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_7.clone(), cp_5.clone());
t_10 = k_strata_kernel_ledger_policy_account_perm_667cf088_kfc7c0d3e();
x_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(cp_5, cp_9.clone(), a0, t_10);
t_14 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_12, cp_7, cp_13, cp_9, x_11);
r_15 = ((t_8) | (t_14));
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

fn k_strata_kernel_ledger_policy_bounded_285f5a72_k3fdc54fd__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_k3fdc54fd() -> Tstrata_types_Action { __nm_konst(11347977805155257546u64, "k_strata_kernel_ledger_policy_bounded_285f5a72_k3fdc54fd", k_strata_kernel_ledger_policy_bounded_285f5a72_k3fdc54fd__nm_init) }

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_15: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_1.clone(), a0);
t_14 = { let __c0 = x_2; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_15 = cp_1.f_5.f_6;
t_16 = k_std_map_values_8f64977d(t_15);
return k_std_array_any_44989b9c_u(t_14, t_16);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_3(mut cp_11: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_4 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0;
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_ledger_policy_bounded_285f5a72_k3fdc54fd();
t_9 = k_std_set_has_996aac9e_u(t_7, a0.f_3, t_8);
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = k_std_set_has_4580e789_u(t_10, cp_11, a0.f_1);
t_13 = ((t_9) & (t_12));
return ((r_6) & (t_13));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> {
return { let __c0 = a0; let __c1 = cp_32; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(mut cp_30: Tstrata_types_Principal, mut cp_31: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(mut cp_27: Tstrata_types_Principal, mut cp_28: Tstrata_types_TenantState, mut cp_29: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = cp_27; let __c1 = a0; let __c2 = cp_28; let __c3 = cp_29; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_LedgerOwner, mut cp_25: Tstrata_types_TenantState, mut cp_26: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; let __c3 = cp_25; let __c4 = cp_26; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_LedgerUnit, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = cp_18; let __c1 = cp_19; let __c2 = cp_20; let __c3 = a0; let __c4 = cp_21; let __c5 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<String>, mut cp_15: Tstrata_types_TenantState, mut cp_16: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_13: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_6.clone(), t_8);
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
t_13 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_14 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_10, cp_11.clone(), cp_12, t_13);
t_17 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_15, cp_6, cp_16, cp_11, x_14);
return ((t_9) | (t_17));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(mut cp_18: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = a0; let __c1 = cp_18; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(mut cp_16: Tstrata_types_Principal, mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_16; let __c1 = cp_17; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(mut cp_13: Tstrata_types_Principal, mut cp_14: Tstrata_types_TenantState, mut cp_15: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = a0; let __c1 = cp_13; let __c2 = cp_14; let __c3 = cp_15; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(mut cp_4: Tstrata_types_LedgerAccount, mut cp_6: Tstrata_types_Principal, mut cp_10: Tstrata_types_TenantState, mut cp_11: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_12: u8 = 0u8;
x_5 = cp_4.f_3.f_0;
t_7 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_6.clone(), cp_4.f_1.clone());
t_8 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_9 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(cp_4.f_1, cp_4.f_2.clone(), x_5, t_8);
t_12 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_10, cp_6, cp_11, cp_4.f_2, x_9);
return ((t_7) | (t_12));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5(mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> u8 { k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(mut cp_1: Tstrata_types_Principal, mut a0: Tstd_Option_fa0a2375) -> u8 {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_4 = __f0;
r_6 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_4);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<Vec<Tstrata_types_LedgerPoolName>> { k_strata_kernel_ledger_pool_tree_a1314f42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>>) };
}

fn k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac__nm_init() -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
return Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac() -> Arc<Vec<Tstrata_types_LedgerPoolName>> { __nm_konst(725069907382106063u64, "k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac", k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac__nm_init) }

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
let mut t_2: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut v_3: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut x_19: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_22: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_27: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut r_35: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
{ let __nm_s = cp_1.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_2 = k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac();
r_37 = { let mut __t = t_2; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_3 = __f0;
t_4 = Big::S(0i64);
t_5 = Big::S(1i64);
t_6 = k_std_map_size_25989d45(v_3.f_1.clone());
t_7 = __nm_badd(t_5, t_6);
x_8 = k_std_array_range_b5e8a0dd_u(t_4, t_7);
t_9 = k_strata_kernel_ledger_pool_tree_a1314f42_kd7e525ac();
t_10 = { let mut __t = t_9; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
t_11 = t_10;
t_13 = 0u64;
t_14 = (x_8.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = x_8[__nm_ix(t_13)].clone();
t_16 = __nm_bofu((((t_11.len() as u64)) as u128));
t_17 = __nm_blt(t_12.clone(), t_16);
if (t_17) != 0 {
t_18 = __nm_bofu((((t_11.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.pool_tree", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_19 = t_11[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_20 = k_std_map_entries_e2bdb017(v_3.f_1.clone());
t_21 = t_11;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
t_26 = t_22.f_1.f_2;
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_27 = __f0;
r_28 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_27, x_19.clone());
}
_ => {
__nm_trap();
}
}
}
t_31 = { let __c0 = t_22.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_tree_a1314f42_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_32 = k_std_array_any_30dea2ad_u(t_31, t_21.clone());
t_33 = ((t_32) ^ (1u8));
t_34 = ((r_28) & (t_33));
if (t_34) != 0 {
r_35 = { let mut __t = t_21; let __v = t_22.f_0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
} else {
r_35 = t_21;
}
t_21 = r_35;
t_23 = (t_23).wrapping_add(1u64);
}
r_36 = t_21;
} else {
r_36 = t_11;
}
t_11 = r_36;
t_13 = (t_13).wrapping_add(1u64);
}
r_37 = t_11;
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_29(mut cp_30: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_30);
}

pub fn k_strata_kernel_ledger_post_2c275c46(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPostingRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> { k_strata_kernel_ledger_post_2c275c46_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>>) };
}

fn k_strata_kernel_ledger_post_2c275c46_kd9fc1786__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_post_2c275c46_kd9fc1786() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(8087554800466742668u64, "k_strata_kernel_ledger_post_2c275c46_kd9fc1786", k_strata_kernel_ledger_post_2c275c46_kd9fc1786__nm_init) }

pub fn k_strata_kernel_ledger_post_2c275c46_l_0(mut cp_5: Tstrata_types_State, mut a0: Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e2eba7b7 { k_strata_kernel_ledger_post_2c275c46_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>) };
}

pub fn k_strata_kernel_ledger_post_2c275c46_l_1(mut cp_2: Tstrata_types_State, mut cp_4: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_3: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_3 = k_strata_kernel_ledger_post_2c275c46_kd9fc1786();
return k_strata_kernel_ledger_post_after_999b81e7_u(cp_2, t_3, cp_4, a0);
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPostingRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_posting_needs_ea575041_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_ledger_posting_needs_ea575041_k879a17f2__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041_k879a17f2() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(11730852573702711596u64, "k_strata_kernel_ledger_posting_needs_ea575041_k879a17f2", k_strata_kernel_ledger_posting_needs_ea575041_k879a17f2__nm_init) }

pub fn k_strata_kernel_ledger_posting_needs_ea575041_l_0(mut cp_2: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_6: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_12: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_13: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
x_1 = k_strata_kernel_ledger_scope_text_dc8db58d(a0.f_6);
x_3 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_2, a0.f_0.clone(), a0.f_1.clone(), x_1.clone());
t_4 = k_strata_kernel_ledger_posting_needs_ea575041_k879a17f2();
t_5 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_3.clone())) };
t_6 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_5)) };
t_7 = { let mut __t = t_4; let __v = t_6; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_3, a0.f_3)) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
t_10 = { let mut __t = t_7; let __v = t_9; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_11 = k_strata_kernel_ledger_scope_value_6b18bec3(x_1);
t_12 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(a0.f_0, a0.f_1, t_11)) };
t_13 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_12)) };
return { let mut __t = t_10; let __v = t_13; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k4b1b6133__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound-exceeded: the listing would examine "));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k4b1b6133() -> Arc<String> { __nm_konst(5845531056359081744u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_k4b1b6133", k_strata_kernel_ledger_ranked_needs_6097b1c5_k4b1b6133__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k88fb1f19__nm_init() -> Arc<String> {
return Arc::new(String::from(" accounts, more than "));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k88fb1f19() -> Arc<String> { __nm_konst(12886006918486523793u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_k88fb1f19", k_strata_kernel_ledger_ranked_needs_6097b1c5_k88fb1f19__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k8d6c2fea__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_k8d6c2fea() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(3363297582233708245u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_k8d6c2fea", k_strata_kernel_ledger_ranked_needs_6097b1c5_k8d6c2fea__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_kae790c38__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:scan-bound-exceeded"));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_kae790c38() -> Arc<String> { __nm_konst(12948185470795498149u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_kae790c38", k_strata_kernel_ledger_ranked_needs_6097b1c5_kae790c38__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_keec9446c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_keec9446c() -> Tstrata_types_ErrorKind { __nm_konst(687355705981542601u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_keec9446c", k_strata_kernel_ledger_ranked_needs_6097b1c5_keec9446c__nm_init) }

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(mut cp_44: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_44; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(mut cp_42: Tstrata_types_LedgerUnit, mut cp_43: Arc<String>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_42; let __c1 = cp_43; let __c2 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(mut cp_39: Tstrata_types_LedgerUnit, mut cp_40: Arc<String>, mut cp_41: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = a0; let __c1 = cp_39; let __c2 = cp_40; let __c3 = cp_41; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(mut cp_8: u32, mut cp_28: Tstrata_types_LedgerUnit, mut cp_29: Arc<String>, mut cp_31: Tstrata_types_LedgerOrder, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut t_6: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: u32 = 0u32;
let mut t_23: Big = Big::default();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_32: u32 = 0u32;
let mut t_33: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_34: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_36: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_38: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_4 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_5 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_6 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_4, t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_7 = __f0;
t_9 = __nm_bofu(((cp_8) as u128));
t_10 = __nm_bofu(((v_7) as u128));
x_11 = __nm_badd(t_9, t_10);
t_12 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_blt(t_13, x_11.clone());
if (t_14) != 0 {
t_15 = k_strata_kernel_ledger_ranked_needs_6097b1c5_keec9446c();
t_16 = k_strata_kernel_ledger_ranked_needs_6097b1c5_kae790c38();
t_17 = k_strata_kernel_ledger_ranked_needs_6097b1c5_k4b1b6133();
t_18 = __nm_bdec(x_11);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_ledger_ranked_needs_6097b1c5_k88fb1f19();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_23 = __nm_bofu(((t_22) as u128));
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(t_21, &*{t_24});
t_26 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_15, t_16, t_25);
r_36 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(t_26)) };
} else {
t_27 = k_strata_kernel_ledger_ranked_needs_6097b1c5_k8d6c2fea();
t_30 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_29);
t_32 = (v_7).wrapping_add(1u32);
t_33 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_28, t_30, cp_31, cp_8, t_32)) };
t_34 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_33)) };
t_35 = { let mut __t = t_27; let __v = t_34; __nm_push("strata.kernel.ledger.ranked_needs", &mut __t, __v); __t };
r_36 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_35)) };
}
r_38 = r_36;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_37 = __f0;
r_38 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_37)) };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_ledger_read_balance_ba483680(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> { k_strata_kernel_ledger_read_balance_ba483680_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>>) };
}

fn k_strata_kernel_ledger_read_balance_ba483680_k2f91d31a__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_k2f91d31a() -> Tstrata_kernel_ledger_Reach { __nm_konst(17200071477121539932u64, "k_strata_kernel_ledger_read_balance_ba483680_k2f91d31a", k_strata_kernel_ledger_read_balance_ba483680_k2f91d31a__nm_init) }

fn k_strata_kernel_ledger_read_balance_ba483680_k4b9f67d0__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_k4b9f67d0() -> Arc<String> { __nm_konst(4023741273567524372u64, "k_strata_kernel_ledger_read_balance_ba483680_k4b9f67d0", k_strata_kernel_ledger_read_balance_ba483680_k4b9f67d0__nm_init) }

fn k_strata_kernel_ledger_read_balance_ba483680_kcf2316c1__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_kcf2316c1() -> Tstd_Option_19a690c6 { __nm_konst(8464894049582796814u64, "k_strata_kernel_ledger_read_balance_ba483680_kcf2316c1", k_strata_kernel_ledger_read_balance_ba483680_kcf2316c1__nm_init) }

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_0(mut cp_59: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = cp_59; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_balance_ba483680_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_1(mut cp_57: Tstrata_types_State, mut cp_58: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_57; let __c1 = cp_58; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_balance_ba483680_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_2(mut cp_54: Tstrata_types_State, mut cp_55: Tstrata_types_LedgerOwner, mut cp_56: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = cp_56; let __c3 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_balance_ba483680_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_3(mut cp_50: Tstrata_types_State, mut cp_51: Tstrata_types_LedgerOwner, mut cp_52: Tstrata_types_LedgerUnit, mut cp_53: Arc<String>, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_50; let __c1 = cp_51; let __c2 = cp_52; let __c3 = cp_53; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_balance_ba483680_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_4(mut cp_5: Tstrata_types_State, mut cp_8: Tstrata_types_LedgerOwner, mut cp_12: Tstrata_types_LedgerUnit, mut cp_19: Arc<String>, mut cp_29: u8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_6: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_10: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_11: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_24: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_25: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_27: u8 = 0u8;
let mut t_28: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_30: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_35: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_36: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_38: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_39: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_40: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_41: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_44: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_45: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
t_6 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_5.clone(), a0.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_7 = __f0;
t_9 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_8.clone())) };
t_10 = k_strata_kernel_ledger_may_read_98ad4855_u(v_7.clone(), a0.f_1.clone(), t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_11 = __f0;
t_13 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_7.f_5.clone(), cp_12.clone());
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
t_15 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_12);
r_45 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_15)) };
} else {
t_16 = k_strata_kernel_ledger_read_balance_ba483680_k2f91d31a();
t_17 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_11, t_16);
t_18 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_8.clone())) };
t_20 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_7.clone(), a0.f_1, a0.f_3, t_18, cp_12.clone(), cp_19.clone());
t_21 = ((t_20) ^ (1u8));
t_22 = ((t_17) & (t_21));
if (t_22) != 0 {
t_23 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_44 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_23)) };
} else {
x_24 = k_strata_kernel_ledger_account_id_baae09fe_u(v_7.f_0.clone(), cp_8, cp_12.clone(), cp_19.clone());
t_25 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_24.clone())) };
t_26 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_5, t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_ledger_header_1054e0dd_u(v_7, x_24.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_29) != 0 {
t_30 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_31 = k_strata_kernel_ledger_read_balance_ba483680_k4b9f67d0();
t_32 = __nm_seq(&*{cp_19.clone()}, &*{t_31});
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
t_34 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_19);
r_35 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_34)) };
} else {
r_35 = k_strata_kernel_ledger_read_balance_ba483680_kcf2316c1();
}
t_36 = Tstrata_types_LedgerBalance { f_0: x_24, f_1: cp_12, f_2: t_30, f_3: 0u64, f_4: r_35 };
r_38 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_36)) };
} else {
t_37 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_38 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_37)) };
}
r_41 = r_38;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_ledger_balance_of_39f03729(v_39);
r_41 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_42 = __f0;
r_43 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
r_45 = r_44;
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_46 = __f0;
r_47 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_48 = __f0;
r_49 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e5b655bd { k_strata_kernel_ledger_read_definitions_5894fe42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd>) };
}

fn k_strata_kernel_ledger_read_definitions_5894fe42_k03c8bd2b__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k03c8bd2b() -> Tstd_Option_fa0a2375 { __nm_konst(931143655780256120u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k03c8bd2b", k_strata_kernel_ledger_read_definitions_5894fe42_k03c8bd2b__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_k0712e5b2__nm_init() -> Arc<String> {
return Arc::new(String::from("a read of the definitions needs "));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k0712e5b2() -> Arc<String> { __nm_konst(3766047102587214355u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k0712e5b2", k_strata_kernel_ledger_read_definitions_5894fe42_k0712e5b2__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_k42ff1f48__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k42ff1f48() -> Tstrata_types_ErrorKind { __nm_konst(5226042272688728817u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k42ff1f48", k_strata_kernel_ledger_read_definitions_5894fe42_k42ff1f48__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_k67e610c0__nm_init() -> Tstrata_types_LedgerNeed {
return Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k67e610c0() -> Tstrata_types_LedgerNeed { __nm_konst(11699519645957728973u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k67e610c0", k_strata_kernel_ledger_read_definitions_5894fe42_k67e610c0__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_k75679161__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k75679161() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(5473517902679769317u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k75679161", k_strata_kernel_ledger_read_definitions_5894fe42_k75679161__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_k9928d1df__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_k9928d1df() -> Arc<String> { __nm_konst(7023006488926902700u64, "k_strata_kernel_ledger_read_definitions_5894fe42_k9928d1df", k_strata_kernel_ledger_read_definitions_5894fe42_k9928d1df__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_kb9861837__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_kb9861837() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8298842707497300931u64, "k_strata_kernel_ledger_read_definitions_5894fe42_kb9861837", k_strata_kernel_ledger_read_definitions_5894fe42_kb9861837__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_kd247b094__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_kd247b094() -> Arc<String> { __nm_konst(4160521772469482837u64, "k_strata_kernel_ledger_read_definitions_5894fe42_kd247b094", k_strata_kernel_ledger_read_definitions_5894fe42_kd247b094__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_kd7dfdc5c__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_kd7dfdc5c() -> Tstd_Option_d7d56b19 { __nm_konst(4287182565417671203u64, "k_strata_kernel_ledger_read_definitions_5894fe42_kd7dfdc5c", k_strata_kernel_ledger_read_definitions_5894fe42_kd7dfdc5c__nm_init) }

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: u8 = 0u8;
let mut x_12: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_13: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut v_16: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_19: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_LedgerDefinitions = Tstrata_types_LedgerDefinitions::__nm_zero();
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_40: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_43: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_44: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1.clone(), a0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_ledger_read_definitions_5894fe42_k03c8bd2b();
t_5 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), a0.f_1.clone(), t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_3.clone(), a0.f_1, t_7);
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_read_definitions_5894fe42_k67e610c0();
t_10 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_1, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_11 = __f0;
x_12 = k_strata_kernel_ledger_declarations_91c22ab5(v_3.f_5);
x_13 = k_std_map_keys_6ebba5e6(x_12.f_0);
x_14 = k_std_map_keys_24c7161e(x_12.f_1);
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
{ let __nm_s = v_3.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_19 = k_strata_kernel_ledger_read_definitions_5894fe42_k75679161();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_16 = __f0;
{ let __nm_s = v_16.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_18 = k_strata_kernel_ledger_read_definitions_5894fe42_k75679161();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_17 = __f0;
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = k_std_array_concat_006338b0_u(x_12.f_2, r_19);
x_21 = k_std_array_sort_3cd471a2_u(t_15, t_20);
t_22 = Tstrata_types_LedgerDefinitions { f_0: x_13, f_1: x_14, f_2: x_21 };
r_24 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_22)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_23 = __f0;
r_24 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_24;
} else {
t_25 = k_strata_kernel_ledger_read_definitions_5894fe42_k42ff1f48();
t_26 = k_strata_kernel_ledger_read_definitions_5894fe42_k0712e5b2();
t_27 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_ledger_read_definitions_5894fe42_kb9861837();
t_30 = k_strata_kernel_ledger_read_definitions_5894fe42_k9928d1df();
t_31 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_ledger_read_definitions_5894fe42_kd247b094();
t_34 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_32, t_35);
t_37 = { let mut __t = t_29; let __v = t_36; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_38 = k_strata_kernel_ledger_read_definitions_5894fe42_kd7dfdc5c();
t_39 = Tstrata_types_DomainError { f_0: t_25, f_1: t_28, f_2: t_37, f_3: t_38 };
r_40 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_39)) };
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_41 = __f0;
r_42 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_43 = __f0;
r_44 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>>) };
}

fn k_strata_kernel_ledger_read_entries_5ca58da7_k97b68e4f__nm_init() -> Tstrata_types_Result_306a0492 {
let mut t_0: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_2: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_1 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_2 = Tstd_Tuple2_12ff1483 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_2)) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_k97b68e4f() -> Tstrata_types_Result_306a0492 { __nm_konst(15747870352193979515u64, "k_strata_kernel_ledger_read_entries_5ca58da7_k97b68e4f", k_strata_kernel_ledger_read_entries_5ca58da7_k97b68e4f__nm_init) }

fn k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b() -> Tstrata_kernel_ledger_Reach { __nm_konst(12266771757057785566u64, "k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b", k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b__nm_init) }

fn k_strata_kernel_ledger_read_entries_5ca58da7_keee15743__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_keee15743() -> Tstd_Option_dc91a3d8 { __nm_konst(13725018520211046864u64, "k_strata_kernel_ledger_read_entries_5ca58da7_keee15743", k_strata_kernel_ledger_read_entries_5ca58da7_keee15743__nm_init) }

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_0(mut cp_127: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> {
return { let __c0 = cp_127; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_1(mut cp_125: Tstrata_types_State, mut cp_126: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> {
return { let __c0 = cp_125; let __c1 = cp_126; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_2(mut cp_122: Tstrata_types_State, mut cp_123: Tstrata_types_LedgerOwner, mut cp_124: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> {
return { let __c0 = cp_122; let __c1 = cp_123; let __c2 = cp_124; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_3(mut cp_118: Tstrata_types_State, mut cp_119: Tstrata_types_LedgerOwner, mut cp_120: Tstrata_types_LedgerUnit, mut cp_121: Arc<String>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> {
return { let __c0 = cp_118; let __c1 = cp_119; let __c2 = cp_120; let __c3 = cp_121; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_38(mut cp_39: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_40: u64 = 0u64;
let mut r_41: u8 = 0u8;
{ let __nm_s = cp_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_40 = __f0;
r_41 = (((v_40) < (a0.f_1)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_4(mut cp_113: Tstrata_types_State, mut cp_114: Tstrata_types_LedgerOwner, mut cp_115: Tstrata_types_LedgerUnit, mut cp_116: Arc<String>, mut cp_117: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> {
return { let __c0 = cp_113; let __c1 = cp_114; let __c2 = cp_115; let __c3 = a0; let __c4 = cp_116; let __c5 = cp_117; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> { k_strata_kernel_ledger_read_entries_5ca58da7_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_5(mut cp_107: Tstrata_types_State, mut cp_108: Tstrata_types_LedgerOwner, mut cp_109: Tstrata_types_LedgerUnit, mut cp_110: Tstd_Option_e029f5cd, mut cp_111: Arc<String>, mut cp_112: Tstd_Option_dc91a3d8, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> {
return { let __c0 = cp_107; let __c1 = cp_108; let __c2 = cp_109; let __c3 = cp_110; let __c4 = cp_111; let __c5 = a0; let __c6 = cp_112; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_306a0492 { k_strata_kernel_ledger_read_entries_5ca58da7_l_6(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_6(mut cp_7: Tstrata_types_State, mut cp_10: Tstrata_types_LedgerOwner, mut cp_14: Tstrata_types_LedgerUnit, mut cp_18: Tstd_Option_e029f5cd, mut cp_23: Arc<String>, mut cp_30: u8, mut cp_34: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_8: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_12: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_13: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: u32 = 0u32;
let mut t_20: u32 = 0u32;
let mut t_21: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_22: u32 = 0u32;
let mut x_24: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_25: u32 = 0u32;
let mut t_26: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_27: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_28: u8 = 0u8;
let mut t_29: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_33: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_35: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_36: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_37: u8 = 0u8;
let mut t_42: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut x_52: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut r_59: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_69: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_70: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_71: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_80: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut r_81: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_82: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_83: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_84: u8 = 0u8;
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut v_88: u64 = 0u64;
let mut r_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_93: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut r_94: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_96: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_97: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_102: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_106: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
t_8 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_7.clone(), a0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_9 = __f0;
t_11 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_10.clone())) };
t_12 = k_strata_kernel_ledger_may_read_98ad4855_u(v_9.clone(), a0.f_1.clone(), t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_13 = __f0;
t_15 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_9.f_5.clone(), cp_14.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_14);
r_102 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_17)) };
} else {
t_19 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_20 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_21 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_18, t_19, t_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_22 = __f0;
x_24 = k_strata_kernel_ledger_account_id_baae09fe_u(v_9.f_0.clone(), cp_10.clone(), cp_14.clone(), cp_23.clone());
x_25 = (v_22).wrapping_add(1u32);
t_26 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_24.clone())) };
t_27 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_ledger_header_1054e0dd_u(v_9.clone(), x_24.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_30) != 0 {
r_32 = k_strata_kernel_ledger_read_entries_5ca58da7_k97b68e4f();
} else {
t_31 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_32 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_31)) };
}
r_97 = r_32;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_33 = __f0;
t_35 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_24.clone(), cp_34.clone(), x_25)) };
t_36 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7, t_35);
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_37 = __f0;
t_42 = { let __c0 = cp_34.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_38(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_43 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_9.clone(), x_24);
x_44 = k_std_array_filter_b5f35768_u(t_42, t_43);
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_44.len() as u64)) as u128));
t_47 = __nm_bofu(((v_22) as u128));
t_48 = Big::S(1i64);
t_49 = __nm_badd(t_47, t_48);
t_50 = k_std_int_min_dc475d91_u(t_46, t_49);
t_51 = __nm_bofu((((x_44.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_45.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_45.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_52 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_44, ((__nm_btos(t_45)) as u64), ((__nm_btos(t_50)) as u64));
t_53 = __nm_bofu(((v_22) as u128));
t_54 = __nm_bofu((((x_52.len() as u64)) as u128));
t_55 = __nm_blt(t_53, t_54);
if (t_55) != 0 {
t_56 = Big::S(0i64);
t_57 = __nm_bofu(((v_22) as u128));
t_58 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_59 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_52.clone(), ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
} else {
r_59 = x_52.clone();
}
x_60 = r_59;
t_61 = __nm_bofu(((v_22) as u128));
t_62 = __nm_bofu((((x_52.len() as u64)) as u128));
t_63 = __nm_blt(t_61, t_62);
if (t_63) != 0 {
t_64 = __nm_bofu(((v_22) as u128));
t_65 = Big::S(-1i64);
t_66 = __nm_badd(t_64, t_65);
t_67 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_68 = {x_52}[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
r_69 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_68.f_1)) };
} else {
r_69 = k_strata_kernel_ledger_read_entries_5ca58da7_keee15743();
}
x_70 = r_69;
t_71 = k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b();
t_72 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_13.clone(), t_71);
if (t_72) != 0 {
t_80 = { let __c0 = v_9; let __c1 = a0.f_1; let __c2 = a0.f_3; let __c3 = cp_10; let __c4 = cp_14; let __c5 = cp_23; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_73(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_81 = k_std_array_filter_b5f35768_u(t_80, x_60);
} else {
r_81 = x_60;
}
x_82 = r_81;
t_83 = k_strata_kernel_ledger_read_entries_5ca58da7_kac3b9c6b();
t_84 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_13, t_83);
t_85 = __nm_bofu((((x_82.len() as u64)) as u128));
t_86 = Big::S(0i64);
t_87 = k_std_eq_int_724c01e3_u(t_85, t_86);
{ let __nm_s = cp_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_89 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_88 = __f0;
r_89 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_90 = ((t_87) & (r_89));
t_91 = ((t_84) & (t_90));
if (t_91) != 0 {
t_92 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_94 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_92)) };
} else {
t_93 = Tstd_Tuple2_12ff1483 { f_0: x_82, f_1: x_70 };
r_94 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_93)) };
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_95 = __f0;
r_96 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_98 = __f0;
r_99 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_100 = __f0;
r_101 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_103 = __f0;
r_104 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_105 = __f0;
r_106 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
return r_106;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_73(mut cp_74: Tstrata_types_TenantState, mut cp_75: Tstrata_types_Principal, mut cp_76: Tstrata_types_Timestamp, mut cp_77: Tstrata_types_LedgerOwner, mut cp_78: Tstrata_types_LedgerUnit, mut cp_79: Arc<String>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_74, cp_75, cp_76, cp_77, cp_78, cp_79, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>>) };
}

fn k_strata_kernel_ledger_read_ranked_ee486932_k25281027__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_k25281027() -> Tstrata_kernel_ledger_Reach { __nm_konst(1460310710800824484u64, "k_strata_kernel_ledger_read_ranked_ee486932_k25281027", k_strata_kernel_ledger_read_ranked_ee486932_k25281027__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_k5b40855b__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_k5b40855b() -> Tstd_Option_fa0a2375 { __nm_konst(13684585358451323243u64, "k_strata_kernel_ledger_read_ranked_ee486932_k5b40855b", k_strata_kernel_ledger_read_ranked_ee486932_k5b40855b__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_k6c14668e__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_k6c14668e() -> Tstd_Option_e029f5cd { __nm_konst(4215935672811158257u64, "k_strata_kernel_ledger_read_ranked_ee486932_k6c14668e", k_strata_kernel_ledger_read_ranked_ee486932_k6c14668e__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_ka6559818__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_ka6559818() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> { __nm_konst(8723461336900029896u64, "k_strata_kernel_ledger_read_ranked_ee486932_ka6559818", k_strata_kernel_ledger_read_ranked_ee486932_ka6559818__nm_init) }

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_0(mut cp_101: Tstrata_types_State, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> {
return { let __c0 = cp_101; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_1(mut cp_99: Tstrata_types_State, mut cp_100: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> {
return { let __c0 = cp_99; let __c1 = cp_100; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_2(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_LedgerUnit, mut cp_98: Arc<String>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> {
return { let __c0 = cp_96; let __c1 = cp_97; let __c2 = cp_98; let __c3 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> { k_strata_kernel_ledger_read_ranked_ee486932_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_3(mut cp_92: Tstrata_types_State, mut cp_93: Tstrata_types_LedgerUnit, mut cp_94: Arc<String>, mut cp_95: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> {
return { let __c0 = cp_92; let __c1 = cp_93; let __c2 = cp_94; let __c3 = cp_95; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> { k_strata_kernel_ledger_read_ranked_ee486932_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_33(mut cp_34: Tstrata_types_LedgerUnit, mut cp_37: Arc<String>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_38: u8 = 0u8;
t_35 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_34);
t_36 = a0.f_3.f_0;
t_38 = __nm_seq(&*{t_36}, &*{cp_37});
return ((t_35) & (t_38));
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_4(mut cp_87: Tstrata_types_State, mut cp_88: Tstrata_types_LedgerUnit, mut cp_89: Arc<String>, mut cp_90: Tstrata_types_LedgerOrder, mut cp_91: u32, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> {
return { let __c0 = cp_87; let __c1 = cp_88; let __c2 = cp_89; let __c3 = cp_90; let __c4 = cp_91; let __c5 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_ee486932_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_5(mut cp_6: Tstrata_types_State, mut cp_12: Tstrata_types_LedgerUnit, mut cp_16: Arc<String>, mut cp_17: Tstrata_types_LedgerOrder, mut cp_18: u32, mut cp_19: Tstd_Option_e029f5cd, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_7: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_10: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_11: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_22: u32 = 0u32;
let mut t_23: u32 = 0u32;
let mut t_24: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_25: u32 = 0u32;
let mut t_26: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_29: u32 = 0u32;
let mut t_30: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_31: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_39: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_40: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_43: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut x_53: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: u32 = 0u32;
let mut r_58: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_59: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut x_64: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_72: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_73: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_74: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_77: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_80: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_81: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_82: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_84: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_86: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
t_7 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_6.clone(), a0.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_ledger_read_ranked_ee486932_k5b40855b();
t_10 = k_strata_kernel_ledger_may_read_98ad4855_u(v_8.clone(), a0.f_1.clone(), t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_11 = __f0;
t_13 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_8.f_5.clone(), cp_12.clone());
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
t_15 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_12);
r_82 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_15)) };
} else {
t_20 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(cp_12.clone(), cp_16.clone(), cp_17.clone(), cp_18, cp_19.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_23 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_24 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_19, t_22, t_23);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_ledger_read_ranked_ee486932_k25281027();
t_27 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_11, t_26);
if (t_27) != 0 {
r_77 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(cp_6, v_8, cp_12, cp_16, cp_17, cp_18, v_25, a0);
} else {
t_28 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_16.clone());
t_29 = (v_25).wrapping_add(1u32);
t_30 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_12.clone(), t_28, cp_17.clone(), cp_18, t_29)) };
t_31 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_6, t_30);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_32 = __f0;
t_39 = { let __c0 = cp_12; let __c1 = cp_16; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_l_33(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_40 = k_strata_kernel_ledger_accounts_of_61d914fc(v_8);
x_41 = k_std_array_filter_aa6cae92_u(t_39, t_40);
t_42 = k_strata_kernel_ledger_rank_order_8a7075c3(cp_17);
x_43 = k_std_array_sort_9d006eff_u(t_42, x_41);
x_44 = __nm_bofu((((x_43.len() as u64)) as u128));
t_45 = __nm_bofu(((cp_18) as u128));
x_46 = k_std_int_min_dc475d91_u(t_45, x_44.clone());
t_47 = __nm_bsub(x_44, x_46.clone());
t_48 = __nm_bofu(((v_25) as u128));
t_49 = Big::S(1i64);
t_50 = __nm_badd(t_48, t_49);
t_51 = k_std_int_min_dc475d91_u(t_47, t_50);
t_52 = __nm_bofu((((x_43.len() as u64)) as u128));
if (((__nm_blt(x_46.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), x_46.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), x_46.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_53 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_43, ((__nm_btos(x_46)) as u64), ((__nm_btos(t_51)) as u64));
x_54 = __nm_bofu((((x_53.len() as u64)) as u128));
t_55 = __nm_bofu(((v_25) as u128));
t_56 = __nm_blt(t_55, x_54.clone());
if (t_56) != 0 {
t_57 = (cp_18).wrapping_add(v_25);
r_58 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_57)) };
} else {
r_58 = k_strata_kernel_ledger_read_ranked_ee486932_k6c14668e();
}
x_59 = r_58;
t_60 = Big::S(0i64);
t_61 = __nm_bofu(((v_25) as u128));
t_62 = k_std_int_min_dc475d91_u(x_54, t_61);
t_63 = __nm_bofu((((x_53.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_63.clone(), t_60.clone()), t_62.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_64 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_53, ((__nm_btos(t_60)) as u64), ((__nm_btos(t_62)) as u64));
t_65 = k_strata_kernel_ledger_read_ranked_ee486932_ka6559818();
t_66 = t_65;
t_68 = 0u64;
t_69 = (x_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_64[__nm_ix(t_68)].clone();
t_71 = k_strata_kernel_ledger_rank_row_d99bd86d(t_67);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_775b794a::C0 => {
r_73 = t_66;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_72 = __f0;
r_73 = { let mut __t = t_66; let __v = v_72; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_66 = r_73;
t_68 = (t_68).wrapping_add(1u64);
}
t_74 = Tstd_Tuple2_7b8fa3eb { f_0: t_66, f_1: x_59 };
r_76 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_74)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_75 = __f0;
r_76 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_78 = __f0;
r_79 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_79;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
v_80 = __f0;
r_81 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_80)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_83 = __f0;
r_84 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_84;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_85 = __f0;
r_86 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_85)) };
}
_ => {
__nm_trap();
}
}
}
return r_86;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k0a61101b__nm_init() -> Arc<String> {
return Arc::new(String::from("the balance of the tree is out of range"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k0a61101b() -> Arc<String> { __nm_konst(12323790200897117269u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k0a61101b", k_strata_kernel_ledger_read_tree_balance_5274675e_k0a61101b__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k23546f02__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-account"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k23546f02() -> Arc<String> { __nm_konst(6316375120545762733u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k23546f02", k_strata_kernel_ledger_read_tree_balance_5274675e_k23546f02__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k2fc6ab06__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-owner"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k2fc6ab06() -> Arc<String> { __nm_konst(2813490373090595869u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k2fc6ab06", k_strata_kernel_ledger_read_tree_balance_5274675e_k2fc6ab06__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k4c7cb21b__nm_init() -> Tstrata_types_Result_8d16c8ab {
let mut t_0: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_1: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
t_0 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_1 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_0, f_2: 0u8 };
return Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_1)) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k4c7cb21b() -> Tstrata_types_Result_8d16c8ab { __nm_konst(2345302919497964552u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k4c7cb21b", k_strata_kernel_ledger_read_tree_balance_5274675e_k4c7cb21b__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k504ae840__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k504ae840() -> Arc<String> { __nm_konst(12729284259779449184u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k504ae840", k_strata_kernel_ledger_read_tree_balance_5274675e_k504ae840__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k8617bc7a__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k8617bc7a() -> Tstd_Option_19a690c6 { __nm_konst(9114270294415192440u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k8617bc7a", k_strata_kernel_ledger_read_tree_balance_5274675e_k8617bc7a__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k8d22be4b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k8d22be4b() -> Tstrata_types_ErrorKind { __nm_konst(1793485449653692450u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k8d22be4b", k_strata_kernel_ledger_read_tree_balance_5274675e_k8d22be4b__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k9531045b__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-amount"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k9531045b() -> Arc<String> { __nm_konst(6138325605722052159u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k9531045b", k_strata_kernel_ledger_read_tree_balance_5274675e_k9531045b__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_k98a6f4ad__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_k98a6f4ad() -> Tstrata_types_ErrorKind { __nm_konst(3034765504815603108u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_k98a6f4ad", k_strata_kernel_ledger_read_tree_balance_5274675e_k98a6f4ad__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_kf413e666__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger pool "));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_kf413e666() -> Arc<String> { __nm_konst(10687592896069658159u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_kf413e666", k_strata_kernel_ledger_read_tree_balance_5274675e_kf413e666__nm_init) }

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(mut cp_93: Tstrata_types_State, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_93; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(mut cp_91: Tstrata_types_State, mut cp_92: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_91; let __c1 = cp_92; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(mut cp_88: Tstrata_types_State, mut cp_89: Tstrata_types_LedgerPoolName, mut cp_90: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_88; let __c1 = cp_89; let __c2 = cp_90; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(mut cp_4: Tstrata_types_State, mut cp_7: Tstrata_types_LedgerPoolName, mut cp_27: Tstrata_types_LedgerUnit, mut cp_28: Arc<String>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_5: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_17: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_18: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_23: i64 = 0i64;
let mut x_24: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_25: u8 = 0u8;
let mut t_26: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_29: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_30: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut x_31: i64 = 0i64;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: i64 = 0i64;
let mut t_51: u8 = 0u8;
let mut r_52: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_53: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut r_54: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_59: u8 = 0u8;
let mut r_60: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut r_61: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut x_64: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_65: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_66: i64 = 0i64;
let mut x_67: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_71: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_72: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_73: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_74: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_75: u64 = 0u64;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_80: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_81: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_82: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_84: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_85: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
x_5 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_4.clone(), a0.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_6 = __f0;
t_8 = k_strata_kernel_ledger_pool_declared_83f7135b_u(v_6.f_5.clone(), cp_7.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_ledger_read_tree_balance_5274675e_k98a6f4ad();
t_11 = k_strata_kernel_ledger_read_tree_balance_5274675e_k2fc6ab06();
t_12 = k_strata_kernel_ledger_read_tree_balance_5274675e_kf413e666();
t_13 = __nm_cat(t_12, &*{cp_7.f_0});
t_14 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_10, t_11, t_13);
r_85 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_14)) };
} else {
t_15 = k_strata_kernel_ledger_pool_tree_a1314f42_u(v_6.f_5, cp_7.clone());
t_16 = k_strata_kernel_ledger_read_tree_balance_5274675e_k4c7cb21b();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
{ let __nm_s = t_17.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_22 = __f0.clone();
x_23 = v_22.f_0;
x_24 = v_22.f_1;
x_25 = v_22.f_2;
t_26 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_18.clone())) };
t_29 = k_strata_kernel_ledger_read_balance_ba483680_u(cp_4.clone(), t_26, cp_27.clone(), cp_28.clone(), 0u8, a0.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
v_30 = __f0;
x_31 = v_30.f_2.f_0.clone();
t_32 = __nm_bofs(((x_23) as i128));
t_33 = __nm_bofs(((x_31) as i128));
t_34 = __nm_badd(t_32, t_33);
t_35 = Big::S(-9223372036854775808i64);
t_36 = __nm_blt(t_34, t_35);
t_37 = Big::S(9223372036854775807i64);
t_38 = __nm_bofs(((x_23) as i128));
t_39 = __nm_bofs(((x_31) as i128));
t_40 = __nm_badd(t_38, t_39);
t_41 = __nm_blt(t_37, t_40);
t_42 = ((t_36) | (t_41));
if (t_42) != 0 {
t_43 = k_strata_kernel_ledger_read_tree_balance_5274675e_k8d22be4b();
t_44 = k_strata_kernel_ledger_read_tree_balance_5274675e_k9531045b();
t_45 = k_strata_kernel_ledger_read_tree_balance_5274675e_k0a61101b();
t_46 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_43, t_44, t_45);
r_54 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_46)) };
} else {
t_47 = __nm_bofs(((x_23) as i128));
t_48 = __nm_bofs(((x_31) as i128));
t_49 = __nm_badd(t_47, t_48);
if (((__nm_blt(t_49.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_49.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_50 = ((__nm_btos(t_49)) as i64);
t_51 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_18, cp_7.clone());
if (t_51) != 0 {
r_52 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_30)) };
} else {
r_52 = x_24;
}
t_53 = Tstd_Tuple3_0c7f3404 { f_0: t_50, f_1: r_52, f_2: 1u8 };
r_54 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_53)) };
}
r_61 = r_54;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
v_55 = __f0;
t_58 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_56(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_59 = k_std_array_any_09d4ded0_u(t_58, v_55.f_2.clone());
if (t_59) != 0 {
r_60 = t_17;
} else {
r_60 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_55)) };
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_62 = __f0.clone();
r_63 = t_17;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_63;
t_19 = (t_19).wrapping_add(1u64);
}
x_64 = t_17;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_65 = __f0;
x_66 = v_65.f_0;
x_67 = v_65.f_1;
x_68 = v_65.f_2;
t_69 = ((x_68) ^ (1u8));
if (t_69) != 0 {
t_70 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_82 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_70)) };
} else {
t_71 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(cp_7)) };
t_72 = k_strata_kernel_ledger_account_id_baae09fe_u(v_6.f_0, t_71, cp_27.clone(), cp_28.clone());
t_73 = Tstrata_types_LedgerAmount { f_0: x_66 };
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_75a97625::C0 => {
r_75 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
v_74 = __f0;
r_75 = v_74.f_3;
}
_ => {
__nm_trap();
}
}
}
t_76 = k_strata_kernel_ledger_read_tree_balance_5274675e_k504ae840();
t_77 = __nm_seq(&*{cp_28.clone()}, &*{t_76});
t_78 = ((t_77) ^ (1u8));
if (t_78) != 0 {
t_79 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_28);
r_80 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_79)) };
} else {
r_80 = k_strata_kernel_ledger_read_tree_balance_5274675e_k8617bc7a();
}
t_81 = Tstrata_types_LedgerBalance { f_0: t_72, f_1: cp_27, f_2: t_73, f_3: r_75, f_4: r_80 };
r_82 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_81)) };
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_83 = __f0;
r_84 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_86 = __f0;
r_87 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
return r_87;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_56(mut a0: Tstrata_types_Check) -> u8 {
let mut t_57: Arc<String> = Arc::new(String::new());
t_57 = k_strata_kernel_ledger_read_tree_balance_5274675e_k23546f02();
return __nm_seq(&*{a0.f_0}, &*{t_57});
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerTransaction| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(mut cp_12: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_15: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((a0.f_4.len() as u64)) as u128));
x_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = k_std_set_empty_e303dcfe();
t_5 = t_4;
t_7 = 0u64;
t_8 = (x_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger_transaction.needs");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = x_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a0.clone(), t_6);
t_14 = k_strata_kernel_ledger_posting_needs_ea575041_u(cp_12.clone(), t_13);
t_15 = k_std_set_of_array_e6506419_u(t_11, t_14);
t_5 = k_std_set_union_14dbc0a2_u(t_10, t_5, t_15);
t_7 = (t_7).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_5);
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_0(mut cp_21: Tstrata_types_TenantState, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_1(mut cp_19: Tstrata_types_TenantState, mut cp_20: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_19; let __c1 = cp_20; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_LedgerPoolName, mut cp_13: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_5: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>);
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
t_5 = k_strata_kernel_ledger_pool_tree_a1314f42_u(cp_3.f_5, cp_4);
t_14 = { let __c0 = cp_3.f_0; let __c1 = cp_13; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_l_6(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_15 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_16 = 0u64;
t_17 = (t_5.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
{ let __v = (&*(t_14.clone()))(t_5[__nm_ix(t_16)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_15, __v); }
t_16 = (t_16).wrapping_add(1u64);
}
return t_15;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_6(mut cp_7: Tstrata_types_TenantId, mut cp_9: Tstrata_types_LedgerUnit, mut cp_10: Arc<String>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_8: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_11: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_12: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_8 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_11 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_7, t_8, cp_9, cp_10);
t_12 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_11)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_12)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_ledger_verify_access_1f2060d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9>) };
}

fn k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef__nm_init() -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("permission:capability:ledger-read")), f_1: 0u8, f_2: Arc::new(String::from("does not hold ledger-read without a ledger policy")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("verifying a balance needs ledger-read, unbounded by a ledger policy")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(10861535167401897639u64, "k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef", k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef__nm_init) }

fn k_strata_kernel_ledger_verify_access_1f2060d4_k729fc9f3__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_k729fc9f3() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(458882399226084899u64, "k_strata_kernel_ledger_verify_access_1f2060d4_k729fc9f3", k_strata_kernel_ledger_verify_access_1f2060d4_k729fc9f3__nm_init) }

fn k_strata_kernel_ledger_verify_access_1f2060d4_k72bc1b36__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_k72bc1b36() -> Tstd_Option_fa0a2375 { __nm_konst(3888823732074532865u64, "k_strata_kernel_ledger_verify_access_1f2060d4_k72bc1b36", k_strata_kernel_ledger_verify_access_1f2060d4_k72bc1b36__nm_init) }

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut r_9: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_12: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1, a0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_ledger_verify_access_1f2060d4_k72bc1b36();
t_5 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), a0.f_1.clone(), t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_3, a0.f_1, t_7);
if (t_8) != 0 {
r_9 = k_strata_kernel_ledger_verify_access_1f2060d4_k729fc9f3();
} else {
r_9 = k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef();
}
r_10 = r_9;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_10 = k_strata_kernel_ledger_verify_access_1f2060d4_k65fc28ef();
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_11 = __f0;
r_12 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_13 = __f0;
r_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(mut cp_1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_2: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_4: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_2 = k_strata_kernel_object_meta_removals_063464d0(cp_1);
t_3 = a0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.object_meta.removal_needs");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_4.f_0)) };
t_3 = k_std_set_insert_cc1161f9_u(t_8, t_3, t_9);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_operations_needs_ab004dea(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> { k_strata_kernel_operations_needs_ab004dea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>>) };
}

fn k_strata_kernel_operations_needs_ab004dea_k60d6996d__nm_init() -> Tstd_Option_6085bea9 {
return Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_k60d6996d() -> Tstd_Option_6085bea9 { __nm_konst(1616755913071289272u64, "k_strata_kernel_operations_needs_ab004dea_k60d6996d", k_strata_kernel_operations_needs_ab004dea_k60d6996d__nm_init) }

pub fn k_strata_kernel_operations_needs_ab004dea_l_0(mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_operations_needs_ab004dea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_1(mut cp_7: Tstrata_types_TenantSchema, mut cp_8: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = cp_7; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_operations_needs_ab004dea_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Tstrata_types_TenantOperationId, mut cp_6: Tstd_Map_7ba94ddd, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_4: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
t_4 = k_strata_kernel_operations_needs_ab004dea_k60d6996d();
return k_strata_kernel_operations_plan_e45a5da5_u(cp_3, t_4, cp_5, cp_6, a0);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_operations_refine_needs_94e8277f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_0(mut cp_7: Tstrata_types_TenantState, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_7; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_operations_refine_needs_94e8277f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_4: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_3 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(cp_2.clone())) };
t_5 = k_std_set_empty_e303dcfe();
t_6 = k_strata_kernel_operations_plan_e45a5da5_u(cp_2.f_5, t_3, cp_4, a0, t_5);
return k_std_set_elements_51b64cf8(t_6);
}

pub fn k_strata_kernel_operations_result_of_f030807f(mut a0: Tstrata_types_Output) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> { k_strata_kernel_operations_result_of_f030807f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>>) };
}

fn k_strata_kernel_operations_result_of_f030807f_k944ec209__nm_init() -> Tstd_Option_e1203502 {
return Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_k944ec209() -> Tstd_Option_e1203502 { __nm_konst(16022008747870830001u64, "k_strata_kernel_operations_result_of_f030807f_k944ec209", k_strata_kernel_operations_result_of_f030807f_k944ec209__nm_init) }

pub fn k_strata_kernel_operations_result_of_f030807f_l_0(mut cp_40: Tstrata_types_Output, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> {
return { let __c0 = cp_40; let __c1 = a0; (Arc::new(move |_a0: u8| -> Tstd_Option_e1203502 { k_strata_kernel_operations_result_of_f030807f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_e1203502>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_1(mut cp_2: Tstrata_types_Output, mut cp_27: Tstrata_types_StateRevision, mut a0: u8) -> Tstd_Option_e1203502 {
let mut v_3: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: u64 = 0u64;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_10: u8 = 0u8;
let mut v_11: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_12: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_14: u8 = 0u8;
let mut v_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: u64 = 0u64;
let mut v_18: u8 = 0u8;
let mut v_19: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: u64 = 0u64;
let mut v_22: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_25: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_26: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_34: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_36: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_37: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Output::C0 => {
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_3 = __f0;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C2 => {
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
v_12 = __f3;
v_13 = __f4;
v_14 = __f5;
v_15 = __f6;
v_16 = __f7;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
v_25 = __f3;
v_26 = __f4;
t_28 = Tstrata_types_TenantOperationResult { f_0: v_22, f_1: a0, f_2: v_23, f_3: v_24, f_4: v_25, f_5: v_26, f_6: cp_27 };
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_28)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_29 = __f0;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_39 = k_strata_kernel_operations_result_of_f030807f_k944ec209();
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_audience_needs_3570adbd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_read_audience_needs_3570adbd_k1da4442f__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_k1da4442f() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(16642302517848702067u64, "k_strata_kernel_read_audience_needs_3570adbd_k1da4442f", k_strata_kernel_read_audience_needs_3570adbd_k1da4442f__nm_init) }

fn k_strata_kernel_read_audience_needs_3570adbd_k825b6252__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_k825b6252() -> Tstrata_types_Action { __nm_konst(5510149725057259216u64, "k_strata_kernel_read_audience_needs_3570adbd_k825b6252", k_strata_kernel_read_audience_needs_3570adbd_k825b6252__nm_init) }

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_14: u8 = 0u8;
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_17: u8 = 0u8;
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_68: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_69: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_70: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_71: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_72: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_73: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_74: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: u8 = 0u8;
let mut t_127: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_128: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_129: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_130: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_131: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: u64 = 0u64;
let mut t_136: u64 = 0u64;
let mut t_138: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_141: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_142: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_143: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_144: u8 = 0u8;
let mut v_145: i64 = 0i64;
let mut v_146: Arc<String> = Arc::new(String::new());
let mut v_147: i64 = 0i64;
let mut v_148: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_149: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_150: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_151: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_152: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_153: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_154: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_155: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_156: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_157: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_158: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_72d7be2b_u(t_2, cp_1.f_1, a0.f_1.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_158 = k_strata_kernel_read_audience_needs_3570adbd_k1da4442f();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_4 = __f0;
t_5 = k_std_map_values_8f64977d(cp_1.f_6);
t_6 = k_std_set_empty_f00da84b();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_read_audience_needs_3570adbd_k825b6252();
t_14 = k_std_set_has_996aac9e_u(t_12, t_8.f_3, t_13);
if (t_14) != 0 {
{ let __nm_s = t_8.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_15 = __f0;
r_17 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_15, a0.f_1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_17 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_17 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_17 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_16 = __f0;
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_17) != 0 {
{ let __nm_s = t_8.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_68 = t_7;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_18 = __f0;
t_67 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_l_19(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_68 = k_strata_kernel_aggregates_walk_312ba010_u(v_18, t_67, t_7);
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
} else {
r_69 = t_7;
}
r_70 = r_69;
} else {
r_70 = t_7;
}
t_7 = r_70;
t_9 = (t_9).wrapping_add(1u64);
}
x_71 = t_7;
{ let __nm_s = cp_1.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_129 = x_71;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_72 = __f0;
t_73 = x_71;
t_75 = 0u64;
t_76 = (v_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = v_72[__nm_ix(t_75)].clone();
t_78 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_74.f_2, a0.f_1.clone());
if (t_78) != 0 {
t_127 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_l_79(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_128 = k_strata_kernel_aggregates_walk_312ba010_u(t_74.f_3, t_127, t_73);
} else {
r_128 = t_73;
}
t_73 = r_128;
t_75 = (t_75).wrapping_add(1u64);
}
r_129 = t_73;
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
t_131 = k_std_set_elements_d9bfcab4(x_130);
t_132 = k_strata_kernel_read_audience_needs_3570adbd_k1da4442f();
t_133 = t_132;
t_135 = 0u64;
t_136 = (t_131.len() as u64);
'l_L_137: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_135) >= (t_136)) as u8)) != 0 {
break 'l_L_137;
} else {
}
t_134 = t_131[__nm_ix(t_135)].clone();
t_138 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_134);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_139 = __f0;
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_141 = k_std_map_get_57f6cd71_u(t_140, v_4.f_2.clone(), v_139.clone());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_155 = t_133;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_142 = __f0;
t_143 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), v_139);
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_154 = t_133;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_144 = __f0;
r_154 = t_133;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_145 = __f0;
r_154 = t_133;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_146 = __f0;
r_154 = t_133;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_147 = __f0;
r_154 = t_133;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_148 = __f0;
t_149 = k_strata_kernel_types_FieldType_ref_target_01044950(v_142.f_2);
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_152 = t_133;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_150 = __f0;
t_151 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_150.f_0, v_148)) };
r_152 = { let mut __t = t_133; let __v = t_151; __nm_push("strata.kernel.read.audience_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_153 = __f0;
r_154 = t_133;
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
}
_ => {
__nm_trap();
}
}
}
r_157 = r_155;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_156 = __f0;
r_157 = t_133;
}
_ => {
__nm_trap();
}
}
}
t_133 = r_157;
t_135 = (t_135).wrapping_add(1u64);
}
r_158 = t_133;
}
_ => {
__nm_trap();
}
}
}
return r_158;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_19(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_20(mut cp_22: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_34: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_21 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_66 = k_std_set_insert_9d1a40e7_u(t_28, cp_22, v_26);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_29 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C4 => {
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C5 => {
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_30 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_31 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_32 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_33 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_39 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_40 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_41 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_44 = __f0;
v_45 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_46 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_47 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_48 = __f0;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_56 = __f0;
v_57 = __f1;
v_58 = __f2;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_59 = __f0;
v_60 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_66 = cp_22;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_65 = __f0;
r_66 = cp_22;
}
_ => {
__nm_trap();
}
}
}
return r_66;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_79(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_l_80(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_80(mut cp_82: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_81: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_83: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_84: Arc<String> = Arc::new(String::new());
let mut v_85: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_86: Arc<String> = Arc::new(String::new());
let mut v_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_89: Arc<String> = Arc::new(String::new());
let mut v_90: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_93: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_126: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_81 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_83 = __f0;
v_84 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_85 = __f0;
v_86 = __f1;
v_87 = __f2;
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_126 = k_std_set_insert_9d1a40e7_u(t_88, cp_82, v_86);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_89 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C4 => {
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C5 => {
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_90 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_91 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_92 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_93 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_99 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_100 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_101 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_106 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_107 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_108 = __f0;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
v_112 = __f3;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_113 = __f0;
v_114 = __f1;
v_115 = __f2;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_116 = __f0;
v_117 = __f1;
v_118 = __f2;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_121 = __f0;
v_122 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_123 = __f0;
v_124 = __f1;
r_126 = cp_82;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_125 = __f0;
r_126 = cp_82;
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

pub fn k_strata_kernel_read_read_needs_155572f4(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_155572f4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_read_read_needs_155572f4_k8063c2a3__nm_init() -> Tstd_Option_bb81b09c {
return Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
}

pub fn k_strata_kernel_read_read_needs_155572f4_k8063c2a3() -> Tstd_Option_bb81b09c { __nm_konst(9519384356468328823u64, "k_strata_kernel_read_read_needs_155572f4_k8063c2a3", k_strata_kernel_read_read_needs_155572f4_k8063c2a3__nm_init) }

pub fn k_strata_kernel_read_read_needs_155572f4_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_2 = k_strata_kernel_read_read_needs_155572f4_k8063c2a3();
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(2497862728235780351u64, "k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c", k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c__nm_init) }

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(mut cp_26: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_26; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(mut cp_2: Tstrata_types_ReadRequest, mut cp_7: Tstrata_types_TenantSchema, mut a0: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_5: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_6: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_10: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_11: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>);
let mut t_20: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut r_24: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
t_8 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_44a7418e_u(t_8, cp_7.f_8.clone(), v_3);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_11 = k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_10 = __f0;
r_11 = k_strata_kernel_query_plan_named_needs_74e94e94_u(cp_7, v_10, v_4, v_5, v_6, a0);
}
_ => {
__nm_trap();
}
}
}
r_25 = r_11;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
t_14 = __nm_bofu((((v_13.len() as u64)) as u128));
t_15 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_16 = __nm_ble(t_14, t_15);
if (t_16) != 0 {
t_19 = { let __c0 = v_12; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>) };
t_20 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_21 = 0u64;
t_22 = (v_13.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.read.read_needs_with_stats");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(v_13[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.read.read_needs_with_stats", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
r_24 = t_20;
} else {
r_24 = k_strata_kernel_read_read_needs_with_stats_2c4a0045_k0e23243c();
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_17(mut cp_18: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(cp_18, a0)) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> { k_strata_kernel_retention_due_need_2ab47f41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>>) };
}

fn k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f() -> Tstd_Option_9c2dd50d { __nm_konst(10305636647268938076u64, "k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f", k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f__nm_init) }

fn k_strata_kernel_retention_due_need_2ab47f41_kb6971015__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_kb6971015() -> Tstd_Option_d7d56b19 { __nm_konst(12852150039600528252u64, "k_strata_kernel_retention_due_need_2ab47f41_kb6971015", k_strata_kernel_retention_due_need_2ab47f41_kb6971015__nm_init) }

fn k_strata_kernel_retention_due_need_2ab47f41_kda7d3316__nm_init() -> Tstrata_types_IndexBound {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = __nm_blit("9223372036854775808");
t_1 = __nm_bneg(t_0);
if (((__nm_blt(t_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_2 = ((__nm_btos(t_1)) as i64);
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_2)) };
return Tstrata_types_IndexBound { f_0: t_3, f_1: 1u8 };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_kda7d3316() -> Tstrata_types_IndexBound { __nm_konst(16094535736724889532u64, "k_strata_kernel_retention_due_need_2ab47f41_kda7d3316", k_strata_kernel_retention_due_need_2ab47f41_kda7d3316__nm_init) }

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_0(mut cp_22: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstd_Option_d7d56b19 { k_strata_kernel_retention_due_need_2ab47f41_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_14: Tstrata_types_Timestamp, mut a0: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut v_3: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_4: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_5: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut v_8: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_9: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: u32 = 0u32;
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_15: i64 = 0i64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u32 = 0u32;
let mut r_20: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_21: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
{ let __nm_s = cp_2.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_21 = k_strata_kernel_retention_due_need_2ab47f41_kb6971015();
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_3 = __f0;
{ let __nm_s = v_3.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_5 = k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_4 = __f0;
r_5 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_4.f_1)) };
}
_ => {
__nm_trap();
}
}
}
t_6 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_7 = ((__nm_btos(t_6)) as u32);
r_20 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(cp_2.f_0, r_5, t_7)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_9 = k_strata_kernel_retention_due_need_2ab47f41_k7ef9053f();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_8 = __f0;
r_9 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_8.f_1)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_11 = ((__nm_btos(t_10)) as u32);
r_20 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(cp_2.f_0, r_9, t_11)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_retention_due_need_2ab47f41_kda7d3316();
t_15 = k_strata_kernel_retention_cutoff_c18b6553_u(v_3, cp_14);
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_15)) };
t_17 = Tstrata_types_IndexBound { f_0: t_16, f_1: 1u8 };
t_18 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_19 = ((__nm_btos(t_18)) as u32);
r_20 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(cp_2.f_0, v_12, t_13, t_17, 0u8, a0, t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_20)) };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_retention_due_page_182e01fb(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> { k_strata_kernel_retention_due_page_182e01fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>>) };
}

fn k_strata_kernel_retention_due_page_182e01fb_k5739d128__nm_init() -> Tstrata_types_Result_faa702cf {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_2: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_2 = Tstrata_kernel_retention_DuePage { f_0: t_0, f_1: t_1, f_2: 0u8 };
return Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_2)) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_k5739d128() -> Tstrata_types_Result_faa702cf { __nm_konst(2724484598719020087u64, "k_strata_kernel_retention_due_page_182e01fb_k5739d128", k_strata_kernel_retention_due_page_182e01fb_k5739d128__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e() -> Tstrata_types_Value { __nm_konst(10214429506850787472u64, "k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e", k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_kce5e5341__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_retention_due_page_182e01fb_kce5e5341() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(12830319609455369989u64, "k_strata_kernel_retention_due_page_182e01fb_kce5e5341", k_strata_kernel_retention_due_page_182e01fb_kce5e5341__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_kff1c6d4f__nm_init() -> Tstd_Option_7793767e {
return Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_kff1c6d4f() -> Tstd_Option_7793767e { __nm_konst(2299338305840974938u64, "k_strata_kernel_retention_due_page_182e01fb_kff1c6d4f", k_strata_kernel_retention_due_page_182e01fb_kff1c6d4f__nm_init) }

pub fn k_strata_kernel_retention_due_page_182e01fb_l_0(mut cp_87: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> {
return { let __c0 = a0; let __c1 = cp_87; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> { k_strata_kernel_retention_due_page_182e01fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_1(mut cp_85: Tstrata_types_ObjectTypeDef, mut cp_86: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> {
return { let __c0 = cp_85; let __c1 = a0; let __c2 = cp_86; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstrata_types_Result_faa702cf { k_strata_kernel_retention_due_page_182e01fb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Timestamp, mut cp_7: Tstrata_kernel_rules_Lookup, mut a0: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
let mut x_5: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_6: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_8: u8 = 0u8;
let mut x_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_11: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_12: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_15: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_26: u32 = 0u32;
let mut t_32: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_33: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_34: Big = Big::default();
let mut x_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut r_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_42: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_45: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_46: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_47: u8 = 0u8;
let mut v_48: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_49: u32 = 0u32;
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: u8 = 0u8;
let mut v_55: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_56: u32 = 0u32;
let mut v_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut x_66: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_67: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_72: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_73: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_78: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_79: Big = Big::default();
let mut x_80: u8 = 0u8;
let mut t_81: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut t_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_83: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
let mut r_84: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
x_5 = k_strata_kernel_retention_due_need_2ab47f41_u(cp_3.clone(), cp_4.clone(), a0);
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_84 = k_strata_kernel_retention_due_page_182e01fb_k5739d128();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_6 = __f0;
t_8 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_7.f_1.clone(), v_6.clone());
if (t_8) != 0 {
x_9 = cp_3.f_0.clone();
x_10 = x_9;
x_11 = cp_7.f_0;
x_12 = cp_7.f_1;
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_c0f25c9a_u(t_13, x_11.f_7, x_10);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_16 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_15 = __f0;
r_16 = k_std_map_values_f3310c06(v_15);
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_23 = __f0;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
t_32 = { let __c0 = v_25; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_33 = k_std_array_filter_7cea53a3_u(t_32, x_17);
x_34 = __nm_bofu(((v_26) as u128));
x_35 = __nm_bofu((((x_33.len() as u64)) as u128));
t_36 = Big::S(0i64);
t_37 = __nm_blt(x_34.clone(), x_35.clone());
if (t_37) != 0 {
r_38 = x_34;
} else {
r_38 = x_35;
}
t_39 = __nm_bofu((((x_33.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(r_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), t_36.clone()), r_38.clone())))))))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_58 = __nm_arr_slice("strata.kernel.retention.due_page", x_33, ((__nm_btos(t_36)) as u64), ((__nm_btos(r_38)) as u64));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_42 = __f0;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_43 = __f0;
v_44 = __f1;
v_45 = __f2;
v_46 = __f3;
v_47 = __f4;
v_48 = __f5;
v_49 = __f6;
r_58 = k_strata_kernel_query_plan_index_page_b3ecd293_u(x_17, v_44, v_45, v_46, v_47, v_48, v_49);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
v_54 = __f4;
v_55 = __f5;
v_56 = __f6;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_57 = __f0;
r_58 = k_strata_kernel_retention_due_page_182e01fb_kce5e5341();
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
x_60 = __nm_bofu((((x_59.len() as u64)) as u128));
t_61 = Big::S(0i64);
t_62 = __nm_blt(t_61, x_60.clone());
if (t_62) != 0 {
t_63 = Big::S(1i64);
t_64 = __nm_bsub(x_60.clone(), t_63);
t_65 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (__nm_ble(t_65, t_64.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_66 = x_59[__nm_ix(((__nm_btos(t_64)) as u64))].clone();
{ let __nm_s = cp_3.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_70 = k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e();
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_67 = __f0.clone();
{ let __nm_s = v_67.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_69 = k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e();
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_69 = k_strata_kernel_retention_due_page_182e01fb_k8cf25d0e();
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_68 = __f0;
r_69 = k_strata_kernel_state_Record_get_4ef205d7_u(x_66.clone(), v_68);
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
t_71 = Tstrata_types_IndexPosition { f_0: r_70, f_1: x_66.f_0 };
r_72 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_71)) };
} else {
r_72 = k_strata_kernel_retention_due_page_182e01fb_kff1c6d4f();
}
x_73 = r_72;
t_77 = { let __c0 = cp_3; let __c1 = cp_4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_74(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_78 = k_std_array_filter_7cea53a3_u(t_77, x_59);
t_79 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_80 = __nm_ble(t_79, x_60);
t_81 = Tstrata_kernel_retention_DuePage { f_0: x_78, f_1: x_73, f_2: x_80 };
r_83 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_81)) };
} else {
t_82 = k_strata_kernel_rules_insufficient_f1fa08ec(v_6);
r_83 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C1(t_82)) };
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
return r_84;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_27(mut cp_28: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_30: u64 = 0u64;
let mut r_31: u8 = 0u8;
{ let __nm_s = cp_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_29 = __f0;
t_30 = a0.f_0.f_0;
r_31 = (((v_29.f_0) < (t_30)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_74(mut cp_75: Tstrata_types_ObjectTypeDef, mut cp_76: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_75, a0, cp_76);
}

pub fn k_strata_kernel_retention_needs_28aea3e9(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_retention_needs_28aea3e9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_retention_needs_28aea3e9_k957be440__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_retention_needs_28aea3e9_k957be440() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(15436936982989276248u64, "k_strata_kernel_retention_needs_28aea3e9_k957be440", k_strata_kernel_retention_needs_28aea3e9_k957be440__nm_init) }

pub fn k_strata_kernel_retention_needs_28aea3e9_l_0(mut cp_67: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_40: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_42: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_45: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_46: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_47: u64 = 0u64;
let mut v_48: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_49: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_53: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_54: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_57: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_74: Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>);
let mut t_75: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_79: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_80: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_83: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_84: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_85: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_86: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_87: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_88: u64 = 0u64;
let mut v_89: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_91: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_93: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
v_11 = __f3;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_27 = __f0;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_28 = __f0;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
v_42 = __f4;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_43 = __f0;
v_44 = __f1;
v_45 = __f2;
v_46 = __f3;
v_47 = __f4;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_51 = __f0;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_52 = __f0;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
t_59 = t_58;
t_61 = 0u64;
t_62 = (v_56.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = v_56[__nm_ix(t_61)].clone();
t_64 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
t_65 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_55.clone(), t_60.clone())) };
t_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.retention.needs", &mut __t, __v); __t };
t_68 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(cp_67.clone(), v_55.clone());
t_74 = { let __c0 = t_60; (Arc::new(move |_a0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { k_strata_kernel_retention_needs_28aea3e9_l_69(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>) };
t_75 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_76 = 0u64;
t_77 = (t_68.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
{ let __v = (&*(t_74.clone()))(t_68[__nm_ix(t_76)].clone()); __nm_push("strata.kernel.retention.needs", &mut t_75, __v); }
t_76 = (t_76).wrapping_add(1u64);
}
t_79 = k_std_array_concat_9cd32787_u(t_66, t_75);
t_59 = k_std_array_concat_9cd32787_u(t_59, t_79);
t_61 = (t_61).wrapping_add(1u64);
}
t_80 = k_std_set_of_array_e6506419_u(t_57, t_59);
r_93 = k_std_set_elements_51b64cf8(t_80);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_81 = __f0;
v_82 = __f1;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_83 = __f0;
v_84 = __f1;
v_85 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_86 = __f0;
v_87 = __f1;
v_88 = __f2;
v_89 = __f3;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_90 = __f0;
v_91 = __f1;
v_92 = __f2;
r_93 = k_strata_kernel_retention_needs_28aea3e9_k957be440();
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_retention_needs_28aea3e9_l_69(mut cp_72: Tstrata_types_RecordId, mut a0: Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed {
let mut t_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_70 = a0.f_0.f_0;
t_71 = a0.f_1.f_0;
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_72)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_70, t_71, t_73)) };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5(mut a0: Tstrata_types_SchemaChange) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Tstd_Tuple2_8f02d251>> { k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>>) };
}

fn k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c__nm_init() -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c() -> Arc<Vec<Tstd_Tuple2_8f02d251>> { __nm_konst(12472597464547940712u64, "k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c", k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c__nm_init) }

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(mut cp_1: Tstrata_types_SchemaChange, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_18: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_24: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_25: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_26: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_27: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_28: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_29: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_30: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_31: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_32: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_39: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_40: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_41: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_42: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_43: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_46: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: u8 = 0u8;
let mut v_61: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_62: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_65: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_66: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut v_68: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_69: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_87: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_98: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_99: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_100: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_101: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_18 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_21 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_22 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_23 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_24 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_25 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_26 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_27 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_28 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_29 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_30 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_31 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_32 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_33 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_34 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_39 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_40 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_41 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_42 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_43 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_44 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_45 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_46 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_49 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_52 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_55 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_56 = __f0;
v_57 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_58 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_59 = __f0;
v_60 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_61 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_62 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_63 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_64 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_65 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_66 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_67 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_68 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_69 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_72 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_73 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_74 = __f0;
v_75 = __f1;
v_76 = __f2;
t_77 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
t_78 = Tstd_Tuple2_8f02d251 { f_0: v_74, f_1: v_76 };
r_101 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
v_82 = __f3;
t_83 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0, v_79, v_81);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_87 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_84 = __f0;
t_85 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
t_86 = Tstd_Tuple2_8f02d251 { f_0: v_84, f_1: v_82 };
r_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_87;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
v_92 = __f4;
v_93 = __f5;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_94 = __f0;
v_95 = __f1;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_96 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_97 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_98 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_99 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_100 = __f0;
r_101 = k_strata_kernel_rewrite_new_cells_04ff42d5_k55b58b3c();
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstd_Set_284063f7 { k_strata_kernel_rules_held_capabilities_53793ef5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Tstd_Set_284063f7 {
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_1.clone(), a0);
t_3 = k_std_set_elements_7ed4fff1(t_2);
t_4 = k_std_set_empty_f00da84b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.rules.held_capabilities");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_rules_role_capabilities_72752e36_u(cp_1.f_5.clone(), t_6);
t_5 = k_std_set_union_d531662b_u(t_10, t_5, t_11);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_segments_MAX_PREVIEW_43c65c28(mut a0: u8) -> u32 {
return 1000u32;
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>>>) };
}

fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef() -> Arc<String> { __nm_konst(16498403916482729214u64, "k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef", k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef__nm_init) }

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>> {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_entries_72674ccf(cp_1.f_2);
t_4 = k_std_set_elements_78e553b6(cp_1.f_0.clone());
t_9 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_10 = Arc::new(Vec::<Arc<String>>::new());
t_11 = 0u64;
t_12 = (t_4.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_4[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
t_14 = t_10;
t_16 = 0u64;
t_17 = (t_3.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_3[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = k_std_set_has_f402d93c_u(t_20, cp_1.f_0.clone(), t_15.f_0.clone());
t_22 = ((t_21) ^ (1u8));
if (t_22) != 0 {
t_23 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef();
t_24 = __nm_cat(a0.f_0.clone(), &*{t_23});
t_25 = t_15.f_0.f_0;
t_26 = __nm_cat(t_24, &*{t_25});
r_27 = { let mut __t = t_14; let __v = t_26; __nm_push("strata.kernel.segments.Reads.field_names", &mut __t, __v); __t };
} else {
r_27 = t_14;
}
t_28 = t_15.f_1.f_1;
t_29 = k_std_set_elements_78e553b6(t_28);
t_34 = { let __c0 = t_19.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_35 = Arc::new(Vec::<Arc<String>>::new());
t_36 = 0u64;
t_37 = (t_29.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
{ let __v = (&*(t_34.clone()))(t_29[__nm_ix(t_36)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_35, __v); }
t_36 = (t_36).wrapping_add(1u64);
}
t_14 = k_std_array_concat_2da9cacc_u(r_27, t_35);
t_16 = (t_16).wrapping_add(1u64);
}
t_39 = k_std_set_of_array_7ceb5b19_u(t_2, t_14);
return k_std_set_elements_d9bfcab4(t_39);
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_30(mut cp_31: Arc<String>, mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
t_32 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef();
t_33 = __nm_cat(cp_31, &*{t_32});
return __nm_cat(t_33, &*{a0.f_0});
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_5(mut cp_6: Arc<String>, mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
t_7 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_ke4ca37ef();
t_8 = __nm_cat(cp_6, &*{t_7});
return __nm_cat(t_8, &*{a0.f_0});
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Set_ea0251ef { k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef>) };
}

fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_k9e3a72bb__nm_init() -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
return Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_k9e3a72bb() -> Arc<Vec<Tstrata_types_ObjectTypeId>> { __nm_konst(18382288918958643409u64, "k_strata_kernel_segments_Reads_objects_2d4b8dc0_k9e3a72bb", k_strata_kernel_segments_Reads_objects_2d4b8dc0_k9e3a72bb__nm_init) }

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>);
let mut t_8: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_k9e3a72bb();
t_4 = { let mut __t = t_3; let __v = a0; __nm_push("strata.kernel.segments.Reads.objects", &mut __t, __v); __t };
t_5 = k_std_map_values_3b09f76e(cp_1.f_2);
t_7 = { (Arc::new(move |_a0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>) };
t_8 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.Reads.objects");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(t_5[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.segments.Reads.objects", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
t_12 = k_std_array_concat_a4672ecc_u(t_4, t_8);
return k_std_set_of_array_d9fc5f50_u(t_2, t_12);
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_6(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_strata_kernel_segments_batch_current_c095229c(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_0(mut cp_7: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
t_6 = { let __c0 = a0.f_0; let __c1 = a0.f_2; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
return k_std_array_any_831478f2_u(t_6, cp_7);
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_1(mut cp_2: Tstrata_types_SegmentId, mut cp_4: u64, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_3: u8 = 0u8;
let mut t_5: u8 = 0u8;
t_3 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_2);
t_5 = (((a0.f_4) == (cp_4)) as u8);
return ((t_3) & (t_5));
}

pub fn k_strata_kernel_segments_batch_load_f921f36f(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> { k_strata_kernel_segments_batch_load_f921f36f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_0(mut cp_19: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> {
return { let __c0 = a0; let __c1 = cp_19; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_BatchLoad { k_strata_kernel_segments_batch_load_f921f36f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_1(mut cp_2: Tstrata_kernel_segments_Batch, mut cp_3: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u32 = 0u32;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u32 = 0u32;
let mut r_18: Tstrata_kernel_segments_BatchLoad = Tstrata_kernel_segments_BatchLoad::__nm_zero();
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
t_4 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_5 = Big::S(1i64);
t_6 = __nm_badd(t_4, t_5);
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_7 = ((__nm_btos(t_6)) as u32);
r_18 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C0(cp_3.f_2, cp_2.f_3, t_7)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
t_10 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_11 = Big::S(1i64);
t_12 = __nm_badd(t_10, t_11);
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_13 = ((__nm_btos(t_12)) as u32);
r_18 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C1(cp_3.f_2, v_8, v_9, cp_2.f_3, t_13)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
t_14 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_14, t_15);
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_17 = ((__nm_btos(t_16)) as u32);
r_18 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C2(cp_3.f_0, a0, t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>>) };
}

fn k_strata_kernel_segments_batch_targets_3dd986bb_k6e55ae8c__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_k6e55ae8c() -> Tstrata_kernel_segments_BatchScope { __nm_konst(8962248083674190469u64, "k_strata_kernel_segments_batch_targets_3dd986bb_k6e55ae8c", k_strata_kernel_segments_batch_targets_3dd986bb_k6e55ae8c__nm_init) }

fn k_strata_kernel_segments_batch_targets_3dd986bb_k75196657__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_k75196657() -> Tstrata_kernel_segments_Locate { __nm_konst(14905566237492729494u64, "k_strata_kernel_segments_batch_targets_3dd986bb_k75196657", k_strata_kernel_segments_batch_targets_3dd986bb_k75196657__nm_init) }

fn k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f() -> Tstd_Option_156801cc { __nm_konst(2825511430139678754u64, "k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f", k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f__nm_init) }

fn k_strata_kernel_segments_batch_targets_3dd986bb_k7e2efcd8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_k7e2efcd8() -> Arc<Vec<Tstrata_kernel_segments_Target>> { __nm_konst(17922055447785581704u64, "k_strata_kernel_segments_batch_targets_3dd986bb_k7e2efcd8", k_strata_kernel_segments_batch_targets_3dd986bb_k7e2efcd8__nm_init) }

fn k_strata_kernel_segments_batch_targets_3dd986bb_ke04dbab2__nm_init() -> Tstd_Tuple2_e6ca380d {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
return Tstd_Tuple2_e6ca380d { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_ke04dbab2() -> Tstd_Tuple2_e6ca380d { __nm_konst(11859676586623718492u64, "k_strata_kernel_segments_batch_targets_3dd986bb_ke04dbab2", k_strata_kernel_segments_batch_targets_3dd986bb_ke04dbab2__nm_init) }

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_0(mut cp_81: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> {
return { let __c0 = a0; let __c1 = cp_81; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_1(mut cp_79: Tstrata_kernel_segments_Batch, mut cp_80: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> {
return { let __c0 = cp_79; let __c1 = cp_80; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> { k_strata_kernel_segments_batch_targets_3dd986bb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_2(mut cp_76: Tstrata_kernel_segments_Batch, mut cp_77: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_78: Arc<Vec<Tstrata_types_Record>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> {
return { let __c0 = cp_76; let __c1 = cp_77; let __c2 = a0; let __c3 = cp_78; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_ad799d75 { k_strata_kernel_segments_batch_targets_3dd986bb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_3(mut cp_4: Tstrata_kernel_segments_Batch, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_26: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_47: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
let mut x_5: Big = Big::default();
let mut t_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_8: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut r_16: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_17: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_18: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut v_23: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_24: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_25: u8 = 0u8;
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut r_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut x_32: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>);
let mut t_37: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut x_41: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_46: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut r_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut x_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_54: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_55: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_61: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_63: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_64: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_67: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut x_68: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut r_72: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_73: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut r_74: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
let mut r_75: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
x_5 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_7 = k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f();
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_13 = k_strata_types_SegmentId_eq_70eafeff_u(t_9.f_0.clone(), cp_4.f_0.clone());
if (t_13) != 0 {
t_14 = (((t_9.f_4.clone()) == (cp_4.f_2.clone())) as u8);
if (t_14) != 0 {
r_15 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_9)) };
} else {
r_15 = k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f();
}
r_16 = r_15;
} else {
r_16 = k_strata_kernel_segments_batch_targets_3dd986bb_k7c18fb8f();
}
r_18 = r_16;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_17 = __f0.clone();
r_18 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_18;
t_10 = (t_10).wrapping_add(1u64);
}
x_19 = t_8;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
t_20 = k_strata_kernel_segments_batch_targets_3dd986bb_k7e2efcd8();
t_21 = k_strata_kernel_segments_BatchScope_key_9f4db964(cp_4.f_1);
t_22 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(cp_4.f_0, t_21)) };
r_75 = Tstd_Tuple2_ad799d75 { f_0: t_20, f_1: t_22 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_segments_batch_targets_3dd986bb_k6e55ae8c();
t_25 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(cp_4.f_1.clone(), t_24);
if (t_25) != 0 {
x_27 = __nm_bofu((((cp_26.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_ble(x_27.clone(), x_5.clone());
if (t_29) != 0 {
r_30 = x_27.clone();
} else {
r_30 = x_5.clone();
}
t_31 = __nm_bofu((((cp_26.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(r_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_28.clone()), r_30.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_32 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_26, ((__nm_btos(t_28)) as u64), ((__nm_btos(r_30)) as u64));
t_36 = { let __c0 = v_23.f_0; (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { k_strata_kernel_segments_batch_targets_3dd986bb_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>) };
t_37 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_38 = 0u64;
t_39 = (x_32.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
{ let __v = (&*(t_36.clone()))(x_32[__nm_ix(t_38)].clone()); __nm_push("strata.kernel.segments.batch_targets", &mut t_37, __v); }
t_38 = (t_38).wrapping_add(1u64);
}
x_41 = t_37;
t_42 = __nm_blt(x_5, x_27);
if (t_42) != 0 {
t_43 = Tstrata_kernel_segments_Batch { f_0: cp_4.f_0, f_1: cp_4.f_1, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: cp_4.f_4, f_5: cp_4.f_5, f_6: a0 };
r_45 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_43)) };
} else {
t_44 = k_strata_kernel_segments_BatchScope_key_9f4db964(cp_4.f_1);
r_45 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(cp_4.f_0, t_44)) };
}
x_46 = r_45;
r_74 = Tstd_Tuple2_ad799d75 { f_0: x_41, f_1: x_46 };
} else {
x_48 = __nm_bofu((((cp_47.len() as u64)) as u128));
t_49 = Big::S(0i64);
t_50 = __nm_ble(x_48.clone(), x_5.clone());
if (t_50) != 0 {
r_51 = x_48.clone();
} else {
r_51 = x_5.clone();
}
t_52 = __nm_bofu((((cp_47.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(r_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_49.clone()), r_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_53 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_47, ((__nm_btos(t_49)) as u64), ((__nm_btos(r_51)) as u64));
t_54 = k_strata_kernel_segments_batch_targets_3dd986bb_ke04dbab2();
t_55 = t_54;
t_57 = 0u64;
t_58 = (x_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = x_53[__nm_ix(t_57)].clone();
t_60 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_56.clone(), v_23.f_9.clone());
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
t_61 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_56.f_0)) };
r_67 = Tstd_Tuple2_e6ca380d { f_0: t_55.f_0, f_1: t_61 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_62 = __f0;
t_63 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_56.f_0.clone())) };
t_64 = Tstrata_kernel_segments_Target { f_0: v_23.f_0.clone(), f_1: v_62, f_2: t_63 };
t_65 = { let mut __t = t_55.f_0; let __v = t_64; __nm_push("strata.kernel.segments.batch_targets", &mut __t, __v); __t };
t_66 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_56.f_0)) };
r_67 = Tstd_Tuple2_e6ca380d { f_0: t_65, f_1: t_66 };
}
_ => {
__nm_trap();
}
}
}
t_55 = r_67;
t_57 = (t_57).wrapping_add(1u64);
}
x_68 = t_55;
t_69 = __nm_blt(x_5, x_48);
if (t_69) != 0 {
t_70 = Tstrata_kernel_segments_Batch { f_0: cp_4.f_0, f_1: cp_4.f_1, f_2: cp_4.f_2, f_3: x_68.f_1, f_4: cp_4.f_4, f_5: cp_4.f_5, f_6: a0 };
r_72 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_70)) };
} else {
t_71 = k_strata_kernel_segments_BatchScope_key_9f4db964(cp_4.f_1);
r_72 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(cp_4.f_0, t_71)) };
}
x_73 = r_72;
r_74 = Tstd_Tuple2_ad799d75 { f_0: x_68.f_0, f_1: x_73 };
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
return r_75;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_33(mut cp_34: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target {
let mut t_35: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
t_35 = k_strata_kernel_segments_batch_targets_3dd986bb_k75196657();
return Tstrata_kernel_segments_Target { f_0: cp_34, f_1: a0.f_1, f_2: t_35 };
}

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_Record) -> Tstd_Set_9f8c6afd {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = { let __c0 = a0.f_6.clone(); let __c1 = a1.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_12 = k_std_map_keys_4df52101(a0.f_6);
t_13 = k_std_map_keys_4df52101(a1.f_6);
t_14 = k_std_array_concat_02eb6597_u(t_12, t_13);
t_15 = k_std_array_filter_39d6e810_u(t_11, t_14);
return k_std_set_of_array_9490bc44_u(t_0, t_15);
}

fn k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9() -> Tstrata_types_Value { __nm_konst(8267725015585092367u64, "k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9", k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9__nm_init) }

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(mut cp_3: Tstd_Map_53439446, mut cp_7: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9();
t_5 = k_std_map_get_or_f4cc90b5_u(t_2, cp_3, a0.clone(), t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_segments_changed_fields_2feeca72_u_k36f258a9();
t_9 = k_std_map_get_or_f4cc90b5_u(t_6, cp_7, a0, t_8);
t_10 = k_strata_types_Value_eq_f48447d0_u(t_5, t_9);
return ((t_10) ^ (1u8));
}

pub fn k_strata_kernel_segments_count_3d91d0a9(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> { k_strata_kernel_segments_count_3d91d0a9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>>) };
}

fn k_strata_kernel_segments_count_3d91d0a9_k0931dd85__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k0931dd85() -> Arc<Vec<Tstrata_kernel_segments_Membership>> { __nm_konst(6464487011822000209u64, "k_strata_kernel_segments_count_3d91d0a9_k0931dd85", k_strata_kernel_segments_count_3d91d0a9_k0931dd85__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k0d315dbe__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k0d315dbe() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(12181257518971057710u64, "k_strata_kernel_segments_count_3d91d0a9_k0d315dbe", k_strata_kernel_segments_count_3d91d0a9_k0d315dbe__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k48b41291__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k48b41291() -> Tstrata_kernel_segments_Locate { __nm_konst(9831218225156020297u64, "k_strata_kernel_segments_count_3d91d0a9_k48b41291", k_strata_kernel_segments_count_3d91d0a9_k48b41291__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k5d7dc8ad__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound:segment:"));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k5d7dc8ad() -> Arc<String> { __nm_konst(390425219533784088u64, "k_strata_kernel_segments_count_3d91d0a9_k5d7dc8ad", k_strata_kernel_segments_count_3d91d0a9_k5d7dc8ad__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k5ebbddec__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound-exceeded: counting "));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k5ebbddec() -> Arc<String> { __nm_konst(12112163889848829866u64, "k_strata_kernel_segments_count_3d91d0a9_k5ebbddec", k_strata_kernel_segments_count_3d91d0a9_k5ebbddec__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k6c2dc6b6__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k6c2dc6b6() -> Arc<String> { __nm_konst(12281165608286435792u64, "k_strata_kernel_segments_count_3d91d0a9_k6c2dc6b6", k_strata_kernel_segments_count_3d91d0a9_k6c2dc6b6__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k6cd7ebb3__nm_init() -> Arc<String> {
return Arc::new(String::from("the reader may not read every subject record"));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k6cd7ebb3() -> Arc<String> { __nm_konst(7318834770392552945u64, "k_strata_kernel_segments_count_3d91d0a9_k6cd7ebb3", k_strata_kernel_segments_count_3d91d0a9_k6cd7ebb3__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_k8c2a0b47__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_k8c2a0b47() -> Tstrata_types_ErrorKind { __nm_konst(2127998549403466435u64, "k_strata_kernel_segments_count_3d91d0a9_k8c2a0b47", k_strata_kernel_segments_count_3d91d0a9_k8c2a0b47__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_ka81a3f62__nm_init() -> Tstrata_types_Result_116ea13d {
return Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(0u64)) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_ka81a3f62() -> Tstrata_types_Result_116ea13d { __nm_konst(7000985730750065674u64, "k_strata_kernel_segments_count_3d91d0a9_ka81a3f62", k_strata_kernel_segments_count_3d91d0a9_ka81a3f62__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_ka99a164a__nm_init() -> Arc<String> {
return Arc::new(String::from(" memberships"));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_ka99a164a() -> Arc<String> { __nm_konst(6708922654591105905u64, "k_strata_kernel_segments_count_3d91d0a9_ka99a164a", k_strata_kernel_segments_count_3d91d0a9_ka99a164a__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_kc412053f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_kc412053f() -> Tstrata_types_ErrorKind { __nm_konst(10713858298971178981u64, "k_strata_kernel_segments_count_3d91d0a9_kc412053f", k_strata_kernel_segments_count_3d91d0a9_kc412053f__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_kd7812c57__nm_init() -> Arc<String> {
return Arc::new(String::from(" for this reader examines more than "));
}

pub fn k_strata_kernel_segments_count_3d91d0a9_kd7812c57() -> Arc<String> { __nm_konst(8736084190986227770u64, "k_strata_kernel_segments_count_3d91d0a9_kd7812c57", k_strata_kernel_segments_count_3d91d0a9_kd7812c57__nm_init) }

fn k_strata_kernel_segments_count_3d91d0a9_ke347da91__nm_init() -> Tstrata_kernel_segments_CountPlan {
return Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C0) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_ke347da91() -> Tstrata_kernel_segments_CountPlan { __nm_konst(7032827126690344925u64, "k_strata_kernel_segments_count_3d91d0a9_ke347da91", k_strata_kernel_segments_count_3d91d0a9_ke347da91__nm_init) }

pub fn k_strata_kernel_segments_count_3d91d0a9_l_0(mut cp_83: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> {
return { let __c0 = cp_83; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> { k_strata_kernel_segments_count_3d91d0a9_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_1(mut cp_81: Tstrata_types_State, mut cp_82: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> {
return { let __c0 = cp_81; let __c1 = a0; let __c2 = cp_82; (Arc::new(move |_a0: Tstd_Option_2613afbc| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> { k_strata_kernel_segments_count_3d91d0a9_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_2(mut cp_78: Tstrata_types_State, mut cp_79: Tstrata_kernel_segments_Segment, mut cp_80: Tstrata_types_Principal, mut a0: Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> {
return { let __c0 = cp_78; let __c1 = cp_79; let __c2 = cp_80; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_7d86acb3 { k_strata_kernel_segments_count_3d91d0a9_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_3(mut cp_4: Tstrata_types_State, mut cp_9: Tstrata_kernel_segments_Segment, mut cp_10: Tstrata_types_Principal, mut cp_17: Tstd_Option_2613afbc, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3 {
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_13: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
let mut t_14: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_SegmentCount = Tstrata_types_SegmentCount::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut r_19: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Big = Big::default();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_43: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_44: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut t_45: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut t_46: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut v_50: u64 = 0u64;
let mut t_51: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_52: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_53: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_57: u8 = 0u8;
let mut t_58: u64 = 0u64;
let mut r_59: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut r_62: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_67: u64 = 0u64;
let mut t_68: Big = Big::default();
let mut t_69: u32 = 0u32;
let mut t_70: Tstrata_types_SegmentCount = Tstrata_types_SegmentCount::__nm_zero();
let mut v_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_72: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_73: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_74: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_77: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
{ let __nm_s = cp_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
t_5 = k_strata_kernel_segments_count_3d91d0a9_k8c2a0b47();
t_6 = k_strata_kernel_segments_count_3d91d0a9_k6c2dc6b6();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_77 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0;
t_11 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_8.clone(), cp_10.clone(), cp_9.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_12 = __f0;
x_13 = k_strata_kernel_segments_count_plan_f0a52508_u(v_8.clone(), cp_10.clone(), cp_9.clone());
t_14 = k_strata_kernel_segments_count_3d91d0a9_ke347da91();
t_15 = k_strata_kernel_segments_CountPlan_eq_eee21b9e_u(x_13, t_14);
if (t_15) != 0 {
t_16 = Tstrata_types_SegmentCount { f_0: cp_9.f_0, f_1: cp_9.f_12, f_2: 0u32 };
r_74 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C0(t_16)) };
} else {
{ let __nm_s = cp_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2613afbc::C0 => {
r_19 = k_strata_kernel_segments_count_3d91d0a9_k0931dd85();
}
__nm_Tstd_Option_2613afbc::C1(__f0) => {
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
t_21 = k_strata_kernel_segments_COUNT_SCAN_BOUND_be5a524a(0u8);
t_22 = __nm_bofu((((x_20.len() as u64)) as u128));
t_23 = __nm_blt(t_21, t_22);
if (t_23) != 0 {
t_24 = k_strata_kernel_segments_count_3d91d0a9_kc412053f();
t_25 = k_strata_kernel_segments_count_3d91d0a9_k5ebbddec();
t_26 = __nm_cat(t_25, &*{cp_9.f_1});
t_27 = k_strata_kernel_segments_count_3d91d0a9_kd7812c57();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_segments_COUNT_SCAN_BOUND_be5a524a(0u8);
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_28, &*{t_30});
t_32 = k_strata_kernel_segments_count_3d91d0a9_ka99a164a();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_intent_DomainError_new_996df661_u(t_24, t_33);
t_35 = k_strata_kernel_segments_count_3d91d0a9_k0d315dbe();
t_36 = k_strata_kernel_segments_count_3d91d0a9_k5d7dc8ad();
t_37 = cp_9.f_0.f_0;
t_38 = __nm_cat(t_36, &*{t_37.f_0});
t_39 = k_strata_kernel_segments_count_3d91d0a9_k6cd7ebb3();
t_40 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_38, t_39);
t_41 = { let mut __t = t_35; let __v = t_40; __nm_push("strata.kernel.segments.count", &mut __t, __v); __t };
t_42 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_34, t_41);
r_73 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(t_42)) };
} else {
x_43 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: cp_4.f_2 };
t_44 = k_strata_kernel_segments_count_3d91d0a9_ka81a3f62();
t_45 = t_44;
t_47 = 0u64;
t_48 = (x_20.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.segments.count");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = x_20[__nm_ix(t_47)].clone();
{ let __nm_s = t_45.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_116ea13d::C0(__f0) => {
v_50 = __f0.clone();
t_51 = k_strata_kernel_segments_count_3d91d0a9_k48b41291();
t_52 = Tstrata_kernel_segments_Target { f_0: cp_9.f_0.clone(), f_1: t_46.f_1, f_2: t_51 };
t_53 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_9.clone(), x_43.clone(), t_52);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_54 = __f0;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(v_50)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_segments_member_visible_1e130fae_u(x_43.clone(), cp_10.clone(), cp_9.clone(), v_55, a0.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_57 = __f0;
if (v_57) != 0 {
t_58 = (v_50).wrapping_add(1u64);
r_59 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(t_58)) };
} else {
r_59 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(v_50)) };
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_60 = __f0;
r_61 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_63 = __f0;
r_64 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_116ea13d::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_45 = r_66;
t_47 = (t_47).wrapping_add(1u64);
}
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_116ea13d::C0(__f0) => {
v_67 = __f0;
t_68 = __nm_bofu(((({x_20}.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_68.clone())))) != 0 {
__nm_fail("strata.kernel.segments.count", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_69 = ((__nm_btos(t_68)) as u32);
t_70 = Tstrata_types_SegmentCount { f_0: cp_9.f_0, f_1: v_67, f_2: t_69 };
r_72 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C0(t_70)) };
}
__nm_Tstrata_types_Result_116ea13d::C1(__f0) => {
v_71 = __f0;
r_72 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
r_74 = r_73;
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_75 = __f0;
r_76 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

pub fn k_strata_kernel_segments_count_plan_f0a52508(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> { k_strata_kernel_segments_count_plan_f0a52508_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>>) };
}

fn k_strata_kernel_segments_count_plan_f0a52508_k133d5db3__nm_init() -> Tstrata_kernel_segments_CountPlan {
return Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C1) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_k133d5db3() -> Tstrata_kernel_segments_CountPlan { __nm_konst(16892368244167069901u64, "k_strata_kernel_segments_count_plan_f0a52508_k133d5db3", k_strata_kernel_segments_count_plan_f0a52508_k133d5db3__nm_init) }

fn k_strata_kernel_segments_count_plan_f0a52508_k70c7fc02__nm_init() -> Tstrata_kernel_segments_CountPlan {
return Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C0) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_k70c7fc02() -> Tstrata_kernel_segments_CountPlan { __nm_konst(4716735008120814206u64, "k_strata_kernel_segments_count_plan_f0a52508_k70c7fc02", k_strata_kernel_segments_count_plan_f0a52508_k70c7fc02__nm_init) }

fn k_strata_kernel_segments_count_plan_f0a52508_k87567ba8__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_k87567ba8() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(1457791024904374766u64, "k_strata_kernel_segments_count_plan_f0a52508_k87567ba8", k_strata_kernel_segments_count_plan_f0a52508_k87567ba8__nm_init) }

fn k_strata_kernel_segments_count_plan_f0a52508_k9b294f5c__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_k9b294f5c() -> Tstrata_types_Action { __nm_konst(17350933788656785188u64, "k_strata_kernel_segments_count_plan_f0a52508_k9b294f5c", k_strata_kernel_segments_count_plan_f0a52508_k9b294f5c__nm_init) }

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_0(mut cp_30: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_CountPlan { k_strata_kernel_segments_count_plan_f0a52508_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_24: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan {
let mut x_3: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_25: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_26: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut r_29: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_4 = k_std_set_elements_78e553b6(x_3.f_0);
t_5 = k_strata_kernel_segments_count_plan_f0a52508_k87567ba8();
t_6 = { let mut __t = t_5; let __v = a0.f_9; __nm_push("strata.kernel.segments.count_plan", &mut __t, __v); __t };
x_7 = k_std_array_concat_02eb6597_u(t_4, t_6);
t_21 = { let __c0 = cp_2.f_5.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_count_plan_f0a52508_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_22 = k_std_array_any_5fb98682_u(t_21, x_7);
t_23 = ((t_22) ^ (1u8));
t_25 = k_strata_kernel_segments_count_plan_f0a52508_k9b294f5c();
t_26 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a0.f_2)) };
t_27 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2, cp_24, t_25, t_26);
t_28 = ((t_23) & (t_27));
if (t_28) != 0 {
r_29 = k_strata_kernel_segments_count_plan_f0a52508_k70c7fc02();
} else {
r_29 = k_strata_kernel_segments_count_plan_f0a52508_k133d5db3();
}
return r_29;
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_8(mut cp_9: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_72d7be2b_u(t_10, cp_9.f_1, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_13.f_2, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_16 = __f0;
{ let __nm_s = v_16.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_18 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_17 = __f0;
r_18 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_segments_decide_targets_b0650388(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_targets_b0650388_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>>) };
}

fn k_strata_kernel_segments_decide_targets_b0650388_k2d7a1d40__nm_init() -> Arc<String> {
return Arc::new(String::from(" in segment "));
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k2d7a1d40() -> Arc<String> { __nm_konst(2917985763308820218u64, "k_strata_kernel_segments_decide_targets_b0650388_k2d7a1d40", k_strata_kernel_segments_decide_targets_b0650388_k2d7a1d40__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k3824d697__nm_init() -> Arc<String> {
return Arc::new(String::from(" was not loaded"));
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k3824d697() -> Arc<String> { __nm_konst(11656051421195614794u64, "k_strata_kernel_segments_decide_targets_b0650388_k3824d697", k_strata_kernel_segments_decide_targets_b0650388_k3824d697__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k3db9385a__nm_init() -> Arc<String> {
return Arc::new(String::from("the membership of "));
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k3db9385a() -> Arc<String> { __nm_konst(14276017656487987286u64, "k_strata_kernel_segments_decide_targets_b0650388_k3db9385a", k_strata_kernel_segments_decide_targets_b0650388_k3db9385a__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8__nm_init() -> Tstrata_types_SegmentDirection {
return Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8() -> Tstrata_types_SegmentDirection { __nm_konst(12732247667553934084u64, "k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8", k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k59019b21__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k59019b21() -> Tstrata_types_ErrorKind { __nm_konst(10290918725733559879u64, "k_strata_kernel_segments_decide_targets_b0650388_k59019b21", k_strata_kernel_segments_decide_targets_b0650388_k59019b21__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k6b9de4ed__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k6b9de4ed() -> Tstrata_types_ErrorKind { __nm_konst(10522088399176637451u64, "k_strata_kernel_segments_decide_targets_b0650388_k6b9de4ed", k_strata_kernel_segments_decide_targets_b0650388_k6b9de4ed__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e__nm_init() -> Tstrata_kernel_segments_Evaluation {
let mut t_0: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
t_0 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_1 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
return Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: t_0, f_2: t_1 };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e() -> Tstrata_kernel_segments_Evaluation { __nm_konst(5163543114753075260u64, "k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e", k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2__nm_init() -> Tstrata_types_SegmentDirection {
return Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2() -> Tstrata_types_SegmentDirection { __nm_konst(5096966394531074969u64, "k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2", k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_k95abd524__nm_init() -> Tstrata_kernel_segments_Decided {
let mut t_0: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_12: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_std_map_empty_07528fba();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_4 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_7 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_9 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_10 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_11 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_12 = Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10, f_11: t_11 };
t_13 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_14 = Arc::new(Vec::<Tstrata_types_Check>::new());
return Tstrata_kernel_segments_Decided { f_0: t_12, f_1: t_13, f_2: t_14 };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k95abd524() -> Tstrata_kernel_segments_Decided { __nm_konst(5068090103163047894u64, "k_strata_kernel_segments_decide_targets_b0650388_k95abd524", k_strata_kernel_segments_decide_targets_b0650388_k95abd524__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_kafed916a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_kafed916a() -> Tstrata_types_ErrorKind { __nm_konst(3038005379254357086u64, "k_strata_kernel_segments_decide_targets_b0650388_kafed916a", k_strata_kernel_segments_decide_targets_b0650388_kafed916a__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_kba1cead8__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_kba1cead8() -> Tstd_Option_156801cc { __nm_konst(15057500607884974254u64, "k_strata_kernel_segments_decide_targets_b0650388_kba1cead8", k_strata_kernel_segments_decide_targets_b0650388_kba1cead8__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_kda700bc3__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_kda700bc3() -> Arc<String> { __nm_konst(7193231392147478054u64, "k_strata_kernel_segments_decide_targets_b0650388_kda700bc3", k_strata_kernel_segments_decide_targets_b0650388_kda700bc3__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_ke5263192__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_ke5263192() -> Tstd_Option_b2614e51 { __nm_konst(7588155287064147340u64, "k_strata_kernel_segments_decide_targets_b0650388_ke5263192", k_strata_kernel_segments_decide_targets_b0650388_ke5263192__nm_init) }

fn k_strata_kernel_segments_decide_targets_b0650388_kec268730__nm_init() -> Tstd_Option_083e88ae {
return Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_kec268730() -> Tstd_Option_083e88ae { __nm_konst(5100714850343620889u64, "k_strata_kernel_segments_decide_targets_b0650388_kec268730", k_strata_kernel_segments_decide_targets_b0650388_kec268730__nm_init) }

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_0(mut cp_408: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = a0; let __c1 = cp_408; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_targets_b0650388_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_1(mut cp_406: Tstrata_types_State, mut cp_407: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_406; let __c1 = a0; let __c2 = cp_407; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_targets_b0650388_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_2(mut cp_403: Tstrata_types_State, mut cp_404: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_405: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_403; let __c1 = a0; let __c2 = cp_404; let __c3 = cp_405; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_targets_b0650388_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3(mut cp_4: Tstrata_types_State, mut cp_11: Tstrata_kernel_segments_Rows, mut cp_12: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_10: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_13: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_14: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_15: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_16: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_17: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut v_21: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut x_22: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_31: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut x_33: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_35: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_36: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_37: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut r_42: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_43: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_44: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_45: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_46: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_47: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_48: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_50: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_53: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_54: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_57: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_60: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_62: u8 = 0u8;
let mut t_63: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_65: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_67: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_68: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_69: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_71: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_72: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_73: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_74: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_75: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_86: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_87: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut x_88: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_90: u8 = 0u8;
let mut t_91: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut x_92: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_93: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_94: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_95: u8 = 0u8;
let mut x_96: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_98: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_99: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_100: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_101: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_102: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_106: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_108: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_109: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_110: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_111: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_115: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_116: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_119: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_120: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut r_124: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_125: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_134: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_135: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_136: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_137: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_138: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_144: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_145: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_146: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_147: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_151: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_153: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_154: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_155: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_156: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_157: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_158: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_159: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_161: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_162: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_163: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_164: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_165: u64 = 0u64;
let mut t_166: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_167: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut r_168: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_169: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_170: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_171: u8 = 0u8;
let mut r_172: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_173: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_174: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_175: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_176: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_177: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_178: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_179: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_186: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_189: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_190: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_192: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_193: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_194: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_195: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_196: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_197: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_198: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_199: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_200: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_201: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_202: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_203: u8 = 0u8;
let mut t_204: u8 = 0u8;
let mut t_205: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_206: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_208: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_209: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_210: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_211: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_212: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_213: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_214: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_215: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_216: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_217: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_219: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_220: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_221: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_222: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_223: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_224: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_225: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_226: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_227: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_228: u8 = 0u8;
let mut x_229: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_230: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_231: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_232: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_233: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_234: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_235: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_236: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_237: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_238: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_239: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_240: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_241: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_242: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_243: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_244: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_245: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_246: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_248: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_249: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_250: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_251: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_252: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_253: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_254: u64 = 0u64;
let mut t_255: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_256: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut r_257: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_258: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_259: u8 = 0u8;
let mut t_260: u8 = 0u8;
let mut t_261: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_262: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_263: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_264: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_265: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_266: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_267: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_268: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_269: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_270: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_274: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_275: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_276: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_277: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_278: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_279: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_280: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_281: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_282: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_283: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_284: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_286: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_287: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_288: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_289: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_291: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_295: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_296: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_297: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_298: u64 = 0u64;
let mut t_299: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_300: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut r_301: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_302: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_303: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_304: u8 = 0u8;
let mut r_305: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_306: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_307: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_308: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_309: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_310: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_311: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_312: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_313: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_314: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_315: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_316: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_317: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_318: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_319: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_320: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_321: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_322: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_323: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_324: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_325: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_326: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_327: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_328: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_329: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_330: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_331: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_332: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_333: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_334: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_335: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_336: u8 = 0u8;
let mut t_337: u8 = 0u8;
let mut t_338: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_339: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_341: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_342: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_343: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_344: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_345: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_346: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_347: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_350: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_351: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_352: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_353: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_354: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_355: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_356: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_357: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_358: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_359: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_360: u8 = 0u8;
let mut t_361: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_362: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_363: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_364: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_365: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_367: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_368: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_369: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_370: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_371: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_372: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_373: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_374: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_375: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_376: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut r_377: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_378: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_379: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_380: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_381: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_382: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_383: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_390: Arc<String> = Arc::new(String::new());
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_394: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_395: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_396: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_397: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_398: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_399: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_400: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_401: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut r_402: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
{ let __nm_s = cp_4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_5 = k_strata_kernel_segments_decide_targets_b0650388_k59019b21();
t_6 = k_strata_kernel_segments_decide_targets_b0650388_kda700bc3();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_402 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0.clone();
x_9 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: cp_4.f_2.clone() };
x_10 = k_strata_kernel_segments_decide_targets_b0650388_k95abd524();
t_13 = k_std_set_empty_dfc58152();
t_14 = Tstd_Tuple2_fada4cb3 { f_0: x_10, f_1: t_13 };
t_15 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_14)) };
t_16 = t_15;
t_18 = 0u64;
t_19 = (cp_12.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = cp_12[__nm_ix(t_18)].clone();
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_21 = __f0;
x_22 = Tstd_Tuple2_8b48a8ec { f_0: t_17.f_0.clone(), f_1: t_17.f_1.clone() };
t_23 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_24 = k_std_Tuple2_cmp_4dab94eb(t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
t_27 = k_std_set_has_51e6e3b1_u(t_26, v_21.f_1.clone(), x_22.clone());
if (t_27) != 0 {
t_28 = Tstd_Tuple2_fada4cb3 { f_0: v_21.f_0, f_1: v_21.f_1 };
r_396 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_28)) };
} else {
t_29 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_30 = k_std_Tuple2_cmp_4dab94eb(t_29);
t_31 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_32 = (&*(t_30))(t_31);
x_33 = k_std_set_insert_0b86739c_u(t_32, v_21.f_1, x_22.clone());
t_35 = k_strata_kernel_segments_decide_targets_b0650388_kba1cead8();
t_36 = t_35;
t_38 = 0u64;
t_39 = (cp_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = cp_34[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_41 = k_strata_types_SegmentId_eq_70eafeff_u(t_37.f_0.clone(), t_17.f_0.clone());
if (t_41) != 0 {
r_42 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_37)) };
} else {
r_42 = k_strata_kernel_segments_decide_targets_b0650388_kba1cead8();
}
r_44 = r_42;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_43 = __f0.clone();
r_44 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_44;
t_38 = (t_38).wrapping_add(1u64);
}
x_45 = t_36;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
t_46 = Tstd_Tuple2_fada4cb3 { f_0: v_21.f_0, f_1: x_33 };
r_395 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_46)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_47 = __f0;
t_48 = v_21.f_0.f_0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_50 = k_std_map_has_44c3bb35_u(t_49, t_48.f_0.clone(), v_47.f_0.clone());
if (t_50) != 0 {
r_53 = t_48.f_0;
} else {
t_51 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_52 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_47.f_4.clone())) };
r_53 = k_std_map_insert_7ddb8aa8_u(t_51, t_48.f_0, v_47.f_0.clone(), t_52);
}
t_54 = Tstrata_kernel_segments_SegmentWrite { f_0: r_53, f_1: t_48.f_1, f_2: t_48.f_2, f_3: t_48.f_3, f_4: t_48.f_4, f_5: t_48.f_5, f_6: t_48.f_6, f_7: t_48.f_7, f_8: t_48.f_8, f_9: t_48.f_9, f_10: t_48.f_10, f_11: t_48.f_11 };
t_55 = v_21.f_0.f_1.clone();
t_56 = v_21.f_0.f_2;
x_57 = Tstrata_kernel_segments_Decided { f_0: t_54, f_1: t_55, f_2: t_56 };
t_58 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_59 = k_std_Tuple2_cmp_4dab94eb(t_58);
t_60 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_61 = (&*(t_59))(t_60);
t_62 = k_std_set_has_51e6e3b1_u(t_61, cp_11.f_0.clone(), x_22.clone());
if (t_62) != 0 {
t_63 = x_57.f_0.f_0.clone();
t_64 = x_57.f_0.f_1.clone();
t_65 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_66 = k_std_Tuple2_cmp_4dab94eb(t_65);
t_67 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_68 = (&*(t_66))(t_67);
t_69 = k_std_map_get_3c6714a7_u(t_68, cp_11.f_1.clone(), x_22.clone());
t_70 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_71 = k_std_Tuple2_cmp_4dab94eb(t_70);
t_72 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_73 = (&*(t_71))(t_72);
t_74 = k_std_map_get_ddb72bdb_u(t_73, cp_11.f_2.clone(), x_22.clone());
t_75 = Tstrata_kernel_segments_Seen { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_69, f_3: t_74 };
t_76 = { let mut __t = t_64; let __v = t_75; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_77 = x_57.f_0.f_2.clone();
t_78 = x_57.f_0.f_3.clone();
t_79 = x_57.f_0.f_4.clone();
t_80 = x_57.f_0.f_5.clone();
t_81 = x_57.f_0.f_6.clone();
t_82 = x_57.f_0.f_7.clone();
t_83 = x_57.f_0.f_8.clone();
t_84 = x_57.f_0.f_9.clone();
t_85 = x_57.f_0.f_10.clone();
t_86 = x_57.f_0.f_11;
t_87 = Tstrata_kernel_segments_SegmentWrite { f_0: t_63, f_1: t_76, f_2: t_77, f_3: t_78, f_4: t_79, f_5: t_80, f_6: t_81, f_7: t_82, f_8: t_83, f_9: t_84, f_10: t_85, f_11: t_86 };
x_88 = Tstrata_kernel_segments_Decided { f_0: t_87, f_1: x_57.f_1, f_2: x_57.f_2 };
t_89 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_90 = k_std_set_has_f7dc0dff_u(t_89, cp_11.f_3.clone(), t_17.f_1.clone());
if (t_90) != 0 {
t_91 = Tstd_Tuple2_fada4cb3 { f_0: x_88, f_1: x_33 };
r_382 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_91)) };
} else {
x_92 = k_strata_kernel_segments_locate_b6f1ef24_u(v_47.clone(), x_9.clone(), t_17.clone());
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_93 = __f0;
{ let __nm_s = v_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
x_94 = k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e();
x_95 = x_94.f_0;
x_96 = x_94.f_1;
t_97 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_98 = k_std_Tuple2_cmp_4dab94eb(t_97);
t_99 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_100 = (&*(t_98))(t_99);
t_101 = k_std_map_get_3c6714a7_u(t_100, cp_11.f_1.clone(), x_22.clone());
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_95) != 0 {
t_102 = x_88.f_0.f_0.clone();
t_103 = x_88.f_0.f_1.clone();
t_104 = x_88.f_0.f_2.clone();
t_105 = x_88.f_0.f_3.clone();
t_106 = x_88.f_0.f_4.clone();
t_107 = x_88.f_0.f_5.clone();
t_108 = k_strata_kernel_segments_decide_targets_b0650388_kec268730();
t_109 = Tstrata_kernel_segments_Membership { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: v_47.f_4.clone(), f_3: a0.f_3.clone() };
t_110 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_109)) };
t_111 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_108, f_3: t_110 };
t_112 = { let mut __t = t_107; let __v = t_111; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_113 = x_88.f_0.f_6.clone();
t_114 = x_88.f_0.f_7.clone();
t_115 = x_88.f_0.f_8.clone();
t_116 = x_88.f_0.f_9.clone();
t_117 = x_88.f_0.f_10.clone();
t_118 = x_88.f_0.f_11;
t_119 = Tstrata_kernel_segments_SegmentWrite { f_0: t_102, f_1: t_103, f_2: t_104, f_3: t_105, f_4: t_106, f_5: t_112, f_6: t_113, f_7: t_114, f_8: t_115, f_9: t_116, f_10: t_117, f_11: t_118 };
t_120 = k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8();
t_121 = (a0.f_1.clone()).wrapping_add(1u64);
t_122 = Tstrata_types_SegmentMembershipEvent { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_120, f_3: a0.f_0.clone(), f_4: v_47.f_4, f_5: a0.f_2.clone(), f_6: t_121 };
t_123 = { let mut __t = x_88.f_1; let __v = t_122; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_124 = Tstrata_kernel_segments_Decided { f_0: t_119, f_1: t_123, f_2: x_88.f_2 };
} else {
r_124 = x_88;
}
r_169 = r_124;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_125 = __f0;
if (x_95) != 0 {
t_126 = (((v_125.f_2.clone()) == (v_47.f_4.clone())) as u8);
t_127 = ((t_126) ^ (1u8));
if (t_127) != 0 {
t_128 = x_88.f_0.f_0.clone();
t_129 = x_88.f_0.f_1.clone();
t_130 = x_88.f_0.f_2.clone();
t_131 = x_88.f_0.f_3.clone();
t_132 = x_88.f_0.f_4.clone();
t_133 = x_88.f_0.f_5.clone();
t_134 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_125.clone())) };
t_135 = Tstrata_kernel_segments_Membership { f_0: v_125.f_0, f_1: v_125.f_1, f_2: v_47.f_4, f_3: v_125.f_3 };
t_136 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_135)) };
t_137 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_134, f_3: t_136 };
t_138 = { let mut __t = t_133; let __v = t_137; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_139 = x_88.f_0.f_6.clone();
t_140 = x_88.f_0.f_7.clone();
t_141 = x_88.f_0.f_8.clone();
t_142 = x_88.f_0.f_9.clone();
t_143 = x_88.f_0.f_10.clone();
t_144 = x_88.f_0.f_11;
t_145 = Tstrata_kernel_segments_SegmentWrite { f_0: t_128, f_1: t_129, f_2: t_130, f_3: t_131, f_4: t_132, f_5: t_138, f_6: t_139, f_7: t_140, f_8: t_141, f_9: t_142, f_10: t_143, f_11: t_144 };
r_146 = Tstrata_kernel_segments_Decided { f_0: t_145, f_1: x_88.f_1, f_2: x_88.f_2 };
} else {
r_146 = x_88;
}
r_168 = r_146;
} else {
t_147 = x_88.f_0.f_0.clone();
t_148 = x_88.f_0.f_1.clone();
t_149 = x_88.f_0.f_2.clone();
t_150 = x_88.f_0.f_3.clone();
t_151 = x_88.f_0.f_4.clone();
t_152 = x_88.f_0.f_5.clone();
t_153 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_125)) };
t_154 = k_strata_kernel_segments_decide_targets_b0650388_kec268730();
t_155 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_153, f_3: t_154 };
t_156 = { let mut __t = t_152; let __v = t_155; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_157 = x_88.f_0.f_6.clone();
t_158 = x_88.f_0.f_7.clone();
t_159 = x_88.f_0.f_8.clone();
t_160 = x_88.f_0.f_9.clone();
t_161 = x_88.f_0.f_10.clone();
t_162 = x_88.f_0.f_11;
t_163 = Tstrata_kernel_segments_SegmentWrite { f_0: t_147, f_1: t_148, f_2: t_149, f_3: t_150, f_4: t_151, f_5: t_156, f_6: t_157, f_7: t_158, f_8: t_159, f_9: t_160, f_10: t_161, f_11: t_162 };
t_164 = k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2();
t_165 = (a0.f_1.clone()).wrapping_add(1u64);
t_166 = Tstrata_types_SegmentMembershipEvent { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_164, f_3: a0.f_0.clone(), f_4: v_47.f_4, f_5: a0.f_2.clone(), f_6: t_165 };
t_167 = { let mut __t = x_88.f_1; let __v = t_166; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_168 = Tstrata_kernel_segments_Decided { f_0: t_163, f_1: t_167, f_2: x_88.f_2 };
}
r_169 = r_168;
}
_ => {
__nm_trap();
}
}
}
x_170 = r_169;
t_171 = ((v_47.f_5) & (v_47.f_6));
if (t_171) != 0 {
r_172 = x_96;
} else {
r_172 = k_strata_kernel_segments_decide_targets_b0650388_ke5263192();
}
{ let __nm_s = r_172;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
t_173 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_174 = k_std_Tuple2_cmp_4dab94eb(t_173);
t_175 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_176 = (&*(t_174))(t_175);
t_177 = k_std_map_get_ddb72bdb_u(t_176, cp_11.f_2.clone(), x_22);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_194 = x_170;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_178 = __f0;
t_179 = x_170.f_0.f_0.clone();
t_180 = x_170.f_0.f_1.clone();
t_181 = x_170.f_0.f_2.clone();
t_182 = x_170.f_0.f_3.clone();
t_183 = x_170.f_0.f_4.clone();
t_184 = x_170.f_0.f_5.clone();
t_185 = x_170.f_0.f_6.clone();
t_186 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(v_47.f_0, t_17.f_1)) };
t_187 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_188 = x_170.f_0.f_7.clone();
t_189 = x_170.f_0.f_8.clone();
t_190 = x_170.f_0.f_9.clone();
t_191 = x_170.f_0.f_10.clone();
t_192 = x_170.f_0.f_11;
t_193 = Tstrata_kernel_segments_SegmentWrite { f_0: t_179, f_1: t_180, f_2: t_181, f_3: t_182, f_4: t_183, f_5: t_184, f_6: t_187, f_7: t_188, f_8: t_189, f_9: t_190, f_10: t_191, f_11: t_192 };
r_194 = Tstrata_kernel_segments_Decided { f_0: t_193, f_1: x_170.f_1, f_2: x_170.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_194;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_195 = __f0;
t_196 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_197 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_198 = k_std_Tuple2_cmp_4dab94eb(t_197);
t_199 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_200 = (&*(t_198))(t_199);
t_201 = k_std_map_get_ddb72bdb_u(t_200, cp_11.f_2.clone(), x_22);
t_202 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_195.clone())) };
t_203 = k_std_Option_eq_39d8a494_u(t_196, t_201, t_202);
t_204 = ((t_203) ^ (1u8));
if (t_204) != 0 {
t_205 = x_170.f_0.f_0.clone();
t_206 = x_170.f_0.f_1.clone();
t_207 = x_170.f_0.f_2.clone();
t_208 = x_170.f_0.f_3.clone();
t_209 = x_170.f_0.f_4.clone();
t_210 = x_170.f_0.f_5.clone();
t_211 = x_170.f_0.f_6.clone();
t_212 = Tstrata_kernel_segments_Wake { f_0: v_47.f_0, f_1: t_17.f_1, f_2: v_195 };
t_213 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_212)) };
t_214 = { let mut __t = t_211; let __v = t_213; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_215 = x_170.f_0.f_7.clone();
t_216 = x_170.f_0.f_8.clone();
t_217 = x_170.f_0.f_9.clone();
t_218 = x_170.f_0.f_10.clone();
t_219 = x_170.f_0.f_11;
t_220 = Tstrata_kernel_segments_SegmentWrite { f_0: t_205, f_1: t_206, f_2: t_207, f_3: t_208, f_4: t_209, f_5: t_210, f_6: t_214, f_7: t_215, f_8: t_216, f_9: t_217, f_10: t_218, f_11: t_219 };
r_221 = Tstrata_kernel_segments_Decided { f_0: t_220, f_1: x_170.f_1, f_2: x_170.f_2 };
} else {
r_221 = x_170;
}
r_222 = r_221;
}
_ => {
__nm_trap();
}
}
}
x_223 = r_222;
t_224 = Tstd_Tuple2_fada4cb3 { f_0: x_223, f_1: x_33 };
r_379 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_224)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_225 = __f0;
x_226 = k_strata_kernel_segments_evaluate_4531040b_u(v_47.clone(), cp_4.clone(), v_225, t_17.f_1.clone(), a0.f_3.clone());
{ let __nm_s = x_226;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_227 = __f0;
x_228 = v_227.f_0;
x_229 = v_227.f_1;
t_230 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_231 = k_std_Tuple2_cmp_4dab94eb(t_230);
t_232 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_233 = (&*(t_231))(t_232);
t_234 = k_std_map_get_3c6714a7_u(t_233, cp_11.f_1.clone(), x_22.clone());
{ let __nm_s = t_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_228) != 0 {
t_235 = x_88.f_0.f_0.clone();
t_236 = x_88.f_0.f_1.clone();
t_237 = x_88.f_0.f_2.clone();
t_238 = x_88.f_0.f_3.clone();
t_239 = x_88.f_0.f_4.clone();
t_240 = x_88.f_0.f_5.clone();
t_241 = k_strata_kernel_segments_decide_targets_b0650388_kec268730();
t_242 = Tstrata_kernel_segments_Membership { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: v_47.f_4.clone(), f_3: a0.f_3.clone() };
t_243 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_242)) };
t_244 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_241, f_3: t_243 };
t_245 = { let mut __t = t_240; let __v = t_244; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_246 = x_88.f_0.f_6.clone();
t_247 = x_88.f_0.f_7.clone();
t_248 = x_88.f_0.f_8.clone();
t_249 = x_88.f_0.f_9.clone();
t_250 = x_88.f_0.f_10.clone();
t_251 = x_88.f_0.f_11;
t_252 = Tstrata_kernel_segments_SegmentWrite { f_0: t_235, f_1: t_236, f_2: t_237, f_3: t_238, f_4: t_239, f_5: t_245, f_6: t_246, f_7: t_247, f_8: t_248, f_9: t_249, f_10: t_250, f_11: t_251 };
t_253 = k_strata_kernel_segments_decide_targets_b0650388_k4d3ba0c8();
t_254 = (a0.f_1.clone()).wrapping_add(1u64);
t_255 = Tstrata_types_SegmentMembershipEvent { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_253, f_3: a0.f_0.clone(), f_4: v_47.f_4, f_5: a0.f_2.clone(), f_6: t_254 };
t_256 = { let mut __t = x_88.f_1; let __v = t_255; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_257 = Tstrata_kernel_segments_Decided { f_0: t_252, f_1: t_256, f_2: x_88.f_2 };
} else {
r_257 = x_88;
}
r_302 = r_257;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_258 = __f0;
if (x_228) != 0 {
t_259 = (((v_258.f_2.clone()) == (v_47.f_4.clone())) as u8);
t_260 = ((t_259) ^ (1u8));
if (t_260) != 0 {
t_261 = x_88.f_0.f_0.clone();
t_262 = x_88.f_0.f_1.clone();
t_263 = x_88.f_0.f_2.clone();
t_264 = x_88.f_0.f_3.clone();
t_265 = x_88.f_0.f_4.clone();
t_266 = x_88.f_0.f_5.clone();
t_267 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_258.clone())) };
t_268 = Tstrata_kernel_segments_Membership { f_0: v_258.f_0, f_1: v_258.f_1, f_2: v_47.f_4, f_3: v_258.f_3 };
t_269 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_268)) };
t_270 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_267, f_3: t_269 };
t_271 = { let mut __t = t_266; let __v = t_270; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_272 = x_88.f_0.f_6.clone();
t_273 = x_88.f_0.f_7.clone();
t_274 = x_88.f_0.f_8.clone();
t_275 = x_88.f_0.f_9.clone();
t_276 = x_88.f_0.f_10.clone();
t_277 = x_88.f_0.f_11;
t_278 = Tstrata_kernel_segments_SegmentWrite { f_0: t_261, f_1: t_262, f_2: t_263, f_3: t_264, f_4: t_265, f_5: t_271, f_6: t_272, f_7: t_273, f_8: t_274, f_9: t_275, f_10: t_276, f_11: t_277 };
r_279 = Tstrata_kernel_segments_Decided { f_0: t_278, f_1: x_88.f_1, f_2: x_88.f_2 };
} else {
r_279 = x_88;
}
r_301 = r_279;
} else {
t_280 = x_88.f_0.f_0.clone();
t_281 = x_88.f_0.f_1.clone();
t_282 = x_88.f_0.f_2.clone();
t_283 = x_88.f_0.f_3.clone();
t_284 = x_88.f_0.f_4.clone();
t_285 = x_88.f_0.f_5.clone();
t_286 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_258)) };
t_287 = k_strata_kernel_segments_decide_targets_b0650388_kec268730();
t_288 = Tstrata_kernel_segments_MembershipChange { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_286, f_3: t_287 };
t_289 = { let mut __t = t_285; let __v = t_288; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_290 = x_88.f_0.f_6.clone();
t_291 = x_88.f_0.f_7.clone();
t_292 = x_88.f_0.f_8.clone();
t_293 = x_88.f_0.f_9.clone();
t_294 = x_88.f_0.f_10.clone();
t_295 = x_88.f_0.f_11;
t_296 = Tstrata_kernel_segments_SegmentWrite { f_0: t_280, f_1: t_281, f_2: t_282, f_3: t_283, f_4: t_284, f_5: t_289, f_6: t_290, f_7: t_291, f_8: t_292, f_9: t_293, f_10: t_294, f_11: t_295 };
t_297 = k_strata_kernel_segments_decide_targets_b0650388_k859ed5c2();
t_298 = (a0.f_1.clone()).wrapping_add(1u64);
t_299 = Tstrata_types_SegmentMembershipEvent { f_0: v_47.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_297, f_3: a0.f_0.clone(), f_4: v_47.f_4, f_5: a0.f_2.clone(), f_6: t_298 };
t_300 = { let mut __t = x_88.f_1; let __v = t_299; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_301 = Tstrata_kernel_segments_Decided { f_0: t_296, f_1: t_300, f_2: x_88.f_2 };
}
r_302 = r_301;
}
_ => {
__nm_trap();
}
}
}
x_303 = r_302;
t_304 = ((v_47.f_5) & (v_47.f_6));
if (t_304) != 0 {
r_305 = x_229;
} else {
r_305 = k_strata_kernel_segments_decide_targets_b0650388_ke5263192();
}
{ let __nm_s = r_305;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
t_306 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_307 = k_std_Tuple2_cmp_4dab94eb(t_306);
t_308 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_309 = (&*(t_307))(t_308);
t_310 = k_std_map_get_ddb72bdb_u(t_309, cp_11.f_2.clone(), x_22);
{ let __nm_s = t_310;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_327 = x_303;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_311 = __f0;
t_312 = x_303.f_0.f_0.clone();
t_313 = x_303.f_0.f_1.clone();
t_314 = x_303.f_0.f_2.clone();
t_315 = x_303.f_0.f_3.clone();
t_316 = x_303.f_0.f_4.clone();
t_317 = x_303.f_0.f_5.clone();
t_318 = x_303.f_0.f_6.clone();
t_319 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(v_47.f_0, t_17.f_1)) };
t_320 = { let mut __t = t_318; let __v = t_319; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_321 = x_303.f_0.f_7.clone();
t_322 = x_303.f_0.f_8.clone();
t_323 = x_303.f_0.f_9.clone();
t_324 = x_303.f_0.f_10.clone();
t_325 = x_303.f_0.f_11;
t_326 = Tstrata_kernel_segments_SegmentWrite { f_0: t_312, f_1: t_313, f_2: t_314, f_3: t_315, f_4: t_316, f_5: t_317, f_6: t_320, f_7: t_321, f_8: t_322, f_9: t_323, f_10: t_324, f_11: t_325 };
r_327 = Tstrata_kernel_segments_Decided { f_0: t_326, f_1: x_303.f_1, f_2: x_303.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_355 = r_327;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_328 = __f0;
t_329 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_330 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_331 = k_std_Tuple2_cmp_4dab94eb(t_330);
t_332 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_333 = (&*(t_331))(t_332);
t_334 = k_std_map_get_ddb72bdb_u(t_333, cp_11.f_2.clone(), x_22);
t_335 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_328.clone())) };
t_336 = k_std_Option_eq_39d8a494_u(t_329, t_334, t_335);
t_337 = ((t_336) ^ (1u8));
if (t_337) != 0 {
t_338 = x_303.f_0.f_0.clone();
t_339 = x_303.f_0.f_1.clone();
t_340 = x_303.f_0.f_2.clone();
t_341 = x_303.f_0.f_3.clone();
t_342 = x_303.f_0.f_4.clone();
t_343 = x_303.f_0.f_5.clone();
t_344 = x_303.f_0.f_6.clone();
t_345 = Tstrata_kernel_segments_Wake { f_0: v_47.f_0, f_1: t_17.f_1, f_2: v_328 };
t_346 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_345)) };
t_347 = { let mut __t = t_344; let __v = t_346; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_348 = x_303.f_0.f_7.clone();
t_349 = x_303.f_0.f_8.clone();
t_350 = x_303.f_0.f_9.clone();
t_351 = x_303.f_0.f_10.clone();
t_352 = x_303.f_0.f_11;
t_353 = Tstrata_kernel_segments_SegmentWrite { f_0: t_338, f_1: t_339, f_2: t_340, f_3: t_341, f_4: t_342, f_5: t_343, f_6: t_347, f_7: t_348, f_8: t_349, f_9: t_350, f_10: t_351, f_11: t_352 };
r_354 = Tstrata_kernel_segments_Decided { f_0: t_353, f_1: x_303.f_1, f_2: x_303.f_2 };
} else {
r_354 = x_303;
}
r_355 = r_354;
}
_ => {
__nm_trap();
}
}
}
x_356 = r_355;
t_357 = Tstd_Tuple2_fada4cb3 { f_0: x_356, f_1: x_33 };
r_378 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_357)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_358 = __f0;
t_359 = k_strata_kernel_segments_decide_targets_b0650388_kafed916a();
t_360 = k_strata_types_ErrorKind_eq_2f326402_u(v_358.f_0.clone(), t_359);
if (t_360) != 0 {
t_361 = x_88.f_0.f_0.clone();
t_362 = x_88.f_0.f_1.clone();
t_363 = x_88.f_0.f_2.clone();
t_364 = x_88.f_0.f_3.clone();
t_365 = x_88.f_0.f_4.clone();
t_366 = x_88.f_0.f_5.clone();
t_367 = x_88.f_0.f_6.clone();
t_368 = x_88.f_0.f_7.clone();
t_369 = x_88.f_0.f_8.clone();
t_370 = x_88.f_0.f_9.clone();
t_371 = x_88.f_0.f_10.clone();
t_372 = x_88.f_0.f_11;
t_373 = Tstrata_kernel_segments_SegmentWrite { f_0: t_361, f_1: t_362, f_2: t_363, f_3: t_364, f_4: t_365, f_5: t_366, f_6: t_367, f_7: t_368, f_8: t_369, f_9: t_370, f_10: t_371, f_11: t_372 };
t_374 = k_std_array_concat_a022c4f7_u(x_88.f_2, v_358.f_2);
t_375 = Tstrata_kernel_segments_Decided { f_0: t_373, f_1: x_88.f_1, f_2: t_374 };
t_376 = Tstd_Tuple2_fada4cb3 { f_0: t_375, f_1: x_33 };
r_377 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_376)) };
} else {
r_377 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_358)) };
}
r_378 = r_377;
}
_ => {
__nm_trap();
}
}
}
r_379 = r_378;
}
_ => {
__nm_trap();
}
}
}
r_381 = r_379;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_380 = __f0;
r_381 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_380)) };
}
_ => {
__nm_trap();
}
}
}
r_382 = r_381;
}
r_394 = r_382;
} else {
t_383 = k_strata_kernel_segments_decide_targets_b0650388_k6b9de4ed();
t_384 = k_strata_kernel_segments_decide_targets_b0650388_k3db9385a();
t_385 = t_17.f_1.f_0;
t_386 = __nm_cat(t_384, &*{t_385});
t_387 = k_strata_kernel_segments_decide_targets_b0650388_k2d7a1d40();
t_388 = __nm_cat(t_386, &*{t_387});
t_389 = v_47.f_0.f_0;
t_390 = __nm_cat(t_388, &*{t_389.f_0});
t_391 = k_strata_kernel_segments_decide_targets_b0650388_k3824d697();
t_392 = __nm_cat(t_390, &*{t_391});
t_393 = k_strata_kernel_intent_DomainError_new_996df661_u(t_383, t_392);
r_394 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(t_393)) };
}
r_395 = r_394;
}
_ => {
__nm_trap();
}
}
}
r_396 = r_395;
}
r_398 = r_396;
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_397 = __f0;
r_398 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_397)) };
}
_ => {
__nm_trap();
}
}
}
t_16 = r_398;
t_18 = (t_18).wrapping_add(1u64);
}
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_399 = __f0;
r_401 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(v_399.f_0)) };
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_400 = __f0;
r_401 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_400)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_401;
}
_ => {
__nm_trap();
}
}
}
return r_402;
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_0(mut cp_37: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = cp_37; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_1(mut cp_35: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_36: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_35; let __c1 = cp_36; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_write_7e44a47d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_2(mut cp_32: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Tstrata_types_State, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = cp_34; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_write_7e44a47d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_3(mut cp_28: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_29: Tstrata_types_State, mut cp_30: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_31: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_28; let __c1 = cp_29; let __c2 = cp_30; let __c3 = cp_31; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_write_7e44a47d_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_4(mut cp_5: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_6: Tstrata_types_State, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_8: Tstrata_kernel_segments_Rows, mut cp_9: Tstrata_kernel_segments_Occasion, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
let mut t_10: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut v_11: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_12: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_24: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_27: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_10 = k_strata_kernel_segments_decide_targets_b0650388_u(cp_5, cp_6, cp_7, cp_8, cp_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3861bb73::C0(__f0) => {
v_11 = __f0;
t_12 = v_11.f_0.f_0.clone();
t_13 = v_11.f_0.f_1.clone();
t_14 = k_strata_kernel_segments_stamp_cc652fbc_u(v_11.f_1.clone(), a0);
t_15 = v_11.f_0.f_3.clone();
t_16 = v_11.f_0.f_4.clone();
t_17 = v_11.f_0.f_5.clone();
t_18 = v_11.f_0.f_6.clone();
t_19 = v_11.f_0.f_7.clone();
t_20 = v_11.f_0.f_8.clone();
t_21 = v_11.f_0.f_9.clone();
t_22 = v_11.f_0.f_10.clone();
t_23 = v_11.f_0.f_11;
t_24 = Tstrata_kernel_segments_SegmentWrite { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: t_16, f_5: t_17, f_6: t_18, f_7: t_19, f_8: t_20, f_9: t_21, f_10: t_22, f_11: t_23 };
t_25 = Tstrata_kernel_segments_Decided { f_0: t_24, f_1: v_11.f_1, f_2: v_11.f_2 };
r_27 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_25)) };
}
__nm_Tstrata_types_Result_3861bb73::C1(__f0) => {
v_26 = __f0;
r_27 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_segments_define_33ed1fd6_k00164bb4__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k00164bb4() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(17652024211396015524u64, "k_strata_kernel_segments_define_33ed1fd6_k00164bb4", k_strata_kernel_segments_define_33ed1fd6_k00164bb4__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k0ed803bb__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k0ed803bb() -> Tstd_Option_52fe3950 { __nm_konst(12029576739547288296u64, "k_strata_kernel_segments_define_33ed1fd6_k0ed803bb", k_strata_kernel_segments_define_33ed1fd6_k0ed803bb__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k120674ae__nm_init() -> Arc<String> {
return Arc::new(String::from(" segments (SEG-029)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k120674ae() -> Arc<String> { __nm_konst(16254335785386727581u64, "k_strata_kernel_segments_define_33ed1fd6_k120674ae", k_strata_kernel_segments_define_33ed1fd6_k120674ae__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k1bb13520__nm_init() -> Arc<String> {
return Arc::new(String::from("no refresh interval"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k1bb13520() -> Arc<String> { __nm_konst(18315241314889669041u64, "k_strata_kernel_segments_define_33ed1fd6_k1bb13520", k_strata_kernel_segments_define_33ed1fd6_k1bb13520__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k21a1572f__nm_init() -> Arc<String> {
return Arc::new(String::from(" time-dependent segments that are not indexable (SEG-1547)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k21a1572f() -> Arc<String> { __nm_konst(9085228315705535049u64, "k_strata_kernel_segments_define_33ed1fd6_k21a1572f", k_strata_kernel_segments_define_33ed1fd6_k21a1572f__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k2cda4788__nm_init() -> Arc<String> {
return Arc::new(String::from("a name has 1 to 120 characters"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k2cda4788() -> Arc<String> { __nm_konst(17636734078341727436u64, "k_strata_kernel_segments_define_33ed1fd6_k2cda4788", k_strata_kernel_segments_define_33ed1fd6_k2cda4788__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k300ce344__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k300ce344() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(4786423645221900327u64, "k_strata_kernel_segments_define_33ed1fd6_k300ce344", k_strata_kernel_segments_define_33ed1fd6_k300ce344__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k32000cd6__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k32000cd6() -> Tstd_Option_dc91a3d8 { __nm_konst(15086795630847294210u64, "k_strata_kernel_segments_define_33ed1fd6_k32000cd6", k_strata_kernel_segments_define_33ed1fd6_k32000cd6__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k3467e6c8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k3467e6c8() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(870024781364792784u64, "k_strata_kernel_segments_define_33ed1fd6_k3467e6c8", k_strata_kernel_segments_define_33ed1fd6_k3467e6c8__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k35652103__nm_init() -> Arc<String> {
return Arc::new(String::from(" is taken"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k35652103() -> Arc<String> { __nm_konst(11253328213291555273u64, "k_strata_kernel_segments_define_33ed1fd6_k35652103", k_strata_kernel_segments_define_33ed1fd6_k35652103__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:refresh"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1() -> Arc<String> { __nm_konst(1181405198482927804u64, "k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1", k_strata_kernel_segments_define_33ed1fd6_k3e8dfcc1__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k41665294__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:segments-per-object"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k41665294() -> Arc<String> { __nm_konst(10977575641036064747u64, "k_strata_kernel_segments_define_33ed1fd6_k41665294", k_strata_kernel_segments_define_33ed1fd6_k41665294__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k419fd19b__nm_init() -> Arc<String> {
return Arc::new(String::from("a predicate that does not read the time has no refresh interval (SEG-020)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k419fd19b() -> Arc<String> { __nm_konst(4714192774450367567u64, "k_strata_kernel_segments_define_33ed1fd6_k419fd19b", k_strata_kernel_segments_define_33ed1fd6_k419fd19b__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k441a527e__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k441a527e() -> Tstd_Option_6699705b { __nm_konst(10422182254334098338u64, "k_strata_kernel_segments_define_33ed1fd6_k441a527e", k_strata_kernel_segments_define_33ed1fd6_k441a527e__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k448327b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SEG-029)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k448327b2() -> Arc<String> { __nm_konst(7939876797314109009u64, "k_strata_kernel_segments_define_33ed1fd6_k448327b2", k_strata_kernel_segments_define_33ed1fd6_k448327b2__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k470a6f27__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k470a6f27() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __nm_konst(3304665037750869028u64, "k_strata_kernel_segments_define_33ed1fd6_k470a6f27", k_strata_kernel_segments_define_33ed1fd6_k470a6f27__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k549c388a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k549c388a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(10405115023297886238u64, "k_strata_kernel_segments_define_33ed1fd6_k549c388a", k_strata_kernel_segments_define_33ed1fd6_k549c388a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k55db8741__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:segments"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k55db8741() -> Arc<String> { __nm_konst(8086479568884292087u64, "k_strata_kernel_segments_define_33ed1fd6_k55db8741", k_strata_kernel_segments_define_33ed1fd6_k55db8741__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k58b24510__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k58b24510() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(8333607381294753011u64, "k_strata_kernel_segments_define_33ed1fd6_k58b24510", k_strata_kernel_segments_define_33ed1fd6_k58b24510__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k58c40dce__nm_init() -> Arc<String> {
return Arc::new(String::from(" segments read "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k58c40dce() -> Arc<String> { __nm_konst(17969748262330852344u64, "k_strata_kernel_segments_define_33ed1fd6_k58c40dce", k_strata_kernel_segments_define_33ed1fd6_k58c40dce__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k5cb9d2a3__nm_init() -> Arc<String> {
return Arc::new(String::from(" s is outside "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k5cb9d2a3() -> Arc<String> { __nm_konst(15582000024922481724u64, "k_strata_kernel_segments_define_33ed1fd6_k5cb9d2a3", k_strata_kernel_segments_define_33ed1fd6_k5cb9d2a3__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k64e6b6bb__nm_init() -> Arc<String> {
return Arc::new(String::from("the refresh interval of this predicate is from "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k64e6b6bb() -> Arc<String> { __nm_konst(6171755950798054120u64, "k_strata_kernel_segments_define_33ed1fd6_k64e6b6bb", k_strata_kernel_segments_define_33ed1fd6_k64e6b6bb__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k68e8b844__nm_init() -> Arc<String> {
return Arc::new(String::from("the subject type and principal field of a segment do not change; remove it and define another"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k68e8b844() -> Arc<String> { __nm_konst(5230479443880159586u64, "k_strata_kernel_segments_define_33ed1fd6_k68e8b844", k_strata_kernel_segments_define_33ed1fd6_k68e8b844__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k6d3052e2__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k6d3052e2() -> Tstd_Option_b2614e51 { __nm_konst(6322876763704397903u64, "k_strata_kernel_segments_define_33ed1fd6_k6d3052e2", k_strata_kernel_segments_define_33ed1fd6_k6d3052e2__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k6f905195__nm_init() -> Arc<String> {
return Arc::new(String::from("a predicate that reads the time declares a refresh interval (SEG-017)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k6f905195() -> Arc<String> { __nm_konst(12230860132290605159u64, "k_strata_kernel_segments_define_33ed1fd6_k6f905195", k_strata_kernel_segments_define_33ed1fd6_k6f905195__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k70d952b4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k70d952b4() -> Tstd_Option_ac72a09a { __nm_konst(10314266432000059644u64, "k_strata_kernel_segments_define_33ed1fd6_k70d952b4", k_strata_kernel_segments_define_33ed1fd6_k70d952b4__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k70ee7c73__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:full-refresh"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k70ee7c73() -> Arc<String> { __nm_konst(6497241022988064073u64, "k_strata_kernel_segments_define_33ed1fd6_k70ee7c73", k_strata_kernel_segments_define_33ed1fd6_k70ee7c73__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k77e53047__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k77e53047() -> Tstd_Option_9c2dd50d { __nm_konst(10998209898523656465u64, "k_strata_kernel_segments_define_33ed1fd6_k77e53047", k_strata_kernel_segments_define_33ed1fd6_k77e53047__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k79254f65__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k79254f65() -> Arc<String> { __nm_konst(5071528893716568869u64, "k_strata_kernel_segments_define_33ed1fd6_k79254f65", k_strata_kernel_segments_define_33ed1fd6_k79254f65__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k7a8bb9ab__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k7a8bb9ab() -> Tstrata_types_SegmentReason { __nm_konst(11641071625317087357u64, "k_strata_kernel_segments_define_33ed1fd6_k7a8bb9ab", k_strata_kernel_segments_define_33ed1fd6_k7a8bb9ab__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k84bc7b6b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k84bc7b6b() -> Tstrata_types_ErrorKind { __nm_konst(10046508229281249427u64, "k_strata_kernel_segments_define_33ed1fd6_k84bc7b6b", k_strata_kernel_segments_define_33ed1fd6_k84bc7b6b__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k86315189__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate does not read the time"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k86315189() -> Arc<String> { __nm_konst(12175547634528280175u64, "k_strata_kernel_segments_define_33ed1fd6_k86315189", k_strata_kernel_segments_define_33ed1fd6_k86315189__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k936eb1cb__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:bounds"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k936eb1cb() -> Arc<String> { __nm_konst(6260136367628238148u64, "k_strata_kernel_segments_define_33ed1fd6_k936eb1cb", k_strata_kernel_segments_define_33ed1fd6_k936eb1cb__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k94ac172e__nm_init() -> Arc<String> {
return Arc::new(String::from(" s"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k94ac172e() -> Arc<String> { __nm_konst(5439151736879204630u64, "k_strata_kernel_segments_define_33ed1fd6_k94ac172e", k_strata_kernel_segments_define_33ed1fd6_k94ac172e__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k955d1e8a__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k955d1e8a() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __nm_konst(10607569631098047152u64, "k_strata_kernel_segments_define_33ed1fd6_k955d1e8a", k_strata_kernel_segments_define_33ed1fd6_k955d1e8a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k9b828a72__nm_init() -> Arc<String> {
return Arc::new(String::from("within the tenant's bounds"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k9b828a72() -> Arc<String> { __nm_konst(6342614454347348573u64, "k_strata_kernel_segments_define_33ed1fd6_k9b828a72", k_strata_kernel_segments_define_33ed1fd6_k9b828a72__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_k9d731c41__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k9d731c41() -> Arc<String> { __nm_konst(10954212767643866222u64, "k_strata_kernel_segments_define_33ed1fd6_k9d731c41", k_strata_kernel_segments_define_33ed1fd6_k9d731c41__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kafcfef2a__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kafcfef2a() -> Tstd_Option_1e1b3699 { __nm_konst(1630383133660817832u64, "k_strata_kernel_segments_define_33ed1fd6_kafcfef2a", k_strata_kernel_segments_define_33ed1fd6_kafcfef2a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kb1957dcf__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:principal-field"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kb1957dcf() -> Arc<String> { __nm_konst(4809963666667620605u64, "k_strata_kernel_segments_define_33ed1fd6_kb1957dcf", k_strata_kernel_segments_define_33ed1fd6_kb1957dcf__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kb5dbacf1__nm_init() -> Arc<String> {
return Arc::new(String::from("; "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kb5dbacf1() -> Arc<String> { __nm_konst(15101248841946630973u64, "k_strata_kernel_segments_define_33ed1fd6_kb5dbacf1", k_strata_kernel_segments_define_33ed1fd6_kb5dbacf1__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kba6106a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" already"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kba6106a9() -> Arc<String> { __nm_konst(9582241342425037848u64, "k_strata_kernel_segments_define_33ed1fd6_kba6106a9", k_strata_kernel_segments_define_33ed1fd6_kba6106a9__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kc02948fa__nm_init() -> Arc<String> {
return Arc::new(String::from(" segments refresh in full"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kc02948fa() -> Arc<String> { __nm_konst(6365395506656317093u64, "k_strata_kernel_segments_define_33ed1fd6_kc02948fa", k_strata_kernel_segments_define_33ed1fd6_kc02948fa__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kc7c9f90d__nm_init() -> Arc<String> {
return Arc::new(String::from(" seconds (SEG-017, SEG-1546)"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kc7c9f90d() -> Arc<String> { __nm_konst(9938771851232757742u64, "k_strata_kernel_segments_define_33ed1fd6_kc7c9f90d", k_strata_kernel_segments_define_33ed1fd6_kc7c9f90d__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kd35117e6__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kd35117e6() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(11827380331251221151u64, "k_strata_kernel_segments_define_33ed1fd6_kd35117e6", k_strata_kernel_segments_define_33ed1fd6_kd35117e6__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kd5893387__nm_init() -> Arc<String> {
return Arc::new(String::from("the snapshot is of another tenant"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kd5893387() -> Arc<String> { __nm_konst(3921442283976152188u64, "k_strata_kernel_segments_define_33ed1fd6_kd5893387", k_strata_kernel_segments_define_33ed1fd6_kd5893387__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kd918132a__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:subject"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kd918132a() -> Arc<String> { __nm_konst(18444476342796643208u64, "k_strata_kernel_segments_define_33ed1fd6_kd918132a", k_strata_kernel_segments_define_33ed1fd6_kd918132a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kdd847cb8__nm_init() -> Arc<String> {
return Arc::new(String::from(" s to "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kdd847cb8() -> Arc<String> { __nm_konst(13975254666535913831u64, "k_strata_kernel_segments_define_33ed1fd6_kdd847cb8", k_strata_kernel_segments_define_33ed1fd6_kdd847cb8__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_ke19598ae__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ke19598ae() -> Tstd_Option_156801cc { __nm_konst(7255886342241267037u64, "k_strata_kernel_segments_define_33ed1fd6_ke19598ae", k_strata_kernel_segments_define_33ed1fd6_ke19598ae__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a() -> Tstrata_types_ErrorKind { __nm_konst(8529943667596428814u64, "k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a", k_strata_kernel_segments_define_33ed1fd6_ke2dd7b5a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_ke88b65cb__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ke88b65cb() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(2134168183774232847u64, "k_strata_kernel_segments_define_33ed1fd6_ke88b65cb", k_strata_kernel_segments_define_33ed1fd6_ke88b65cb__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_keb1e8485__nm_init() -> Arc<String> {
return Arc::new(String::from("at most "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_keb1e8485() -> Arc<String> { __nm_konst(5843886007778839966u64, "k_strata_kernel_segments_define_33ed1fd6_keb1e8485", k_strata_kernel_segments_define_33ed1fd6_keb1e8485__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a__nm_init() -> Arc<String> {
return Arc::new(String::from("a tenant holds at most "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a() -> Arc<String> { __nm_konst(15238365716857630341u64, "k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a", k_strata_kernel_segments_define_33ed1fd6_kec8dbf8a__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kecc97e0d__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:name"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kecc97e0d() -> Arc<String> { __nm_konst(2750714517431348902u64, "k_strata_kernel_segments_define_33ed1fd6_kecc97e0d", k_strata_kernel_segments_define_33ed1fd6_kecc97e0d__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_ked298165__nm_init() -> Arc<String> {
return Arc::new(String::from("another segment is named "));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ked298165() -> Arc<String> { __nm_konst(15186248601372139919u64, "k_strata_kernel_segments_define_33ed1fd6_ked298165", k_strata_kernel_segments_define_33ed1fd6_ked298165__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_ked317a00__nm_init() -> Arc<String> {
return Arc::new(String::from("the subject type and principal field of a segment do not change"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ked317a00() -> Arc<String> { __nm_konst(15724937637698288090u64, "k_strata_kernel_segments_define_33ed1fd6_ked317a00", k_strata_kernel_segments_define_33ed1fd6_ked317a00__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kf28c4978__nm_init() -> Arc<String> {
return Arc::new(String::from("a segment name has 1 to 120 characters"));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kf28c4978() -> Arc<String> { __nm_konst(7350167172581424249u64, "k_strata_kernel_segments_define_33ed1fd6_kf28c4978", k_strata_kernel_segments_define_33ed1fd6_kf28c4978__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kf6b7092b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kf6b7092b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(2511549282127456030u64, "k_strata_kernel_segments_define_33ed1fd6_kf6b7092b", k_strata_kernel_segments_define_33ed1fd6_kf6b7092b__nm_init) }

fn k_strata_kernel_segments_define_33ed1fd6_kfe8a54df__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kfe8a54df() -> Tstrata_kernel_segments_BatchScope { __nm_konst(14044287316403995051u64, "k_strata_kernel_segments_define_33ed1fd6_kfe8a54df", k_strata_kernel_segments_define_33ed1fd6_kfe8a54df__nm_init) }

pub fn k_strata_kernel_segments_define_33ed1fd6_l_175(mut cp_176: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_177: u8 = 0u8;
t_177 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_176);
return ((t_177) ^ (1u8));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_213(mut cp_215: Tstrata_types_TenantSchema, mut cp_218: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_214: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_216: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_217: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_214 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_216 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_215, a0.clone());
t_217 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_216, a0.f_2);
return k_std_set_has_8a7a6b7d_u(t_214, t_217, cp_218);
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_252(mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_253: u8 = 0u8;
t_253 = ((a0.f_6) ^ (1u8));
return ((a0.f_5) & (t_253));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_31(mut cp_32: Tstrata_types_SegmentId, mut cp_35: Arc<String>, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_36: u8 = 0u8;
t_33 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_32);
t_34 = ((t_33) ^ (1u8));
t_36 = k_std_eq_str_3d2bf7a2_u(a0.f_1, cp_35);
return ((t_34) & (t_36));
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_0: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_2: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_3: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_8: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_9: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_10: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_17: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_18: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: u8 = 0u8;
let mut v_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_23: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_35: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_41: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_43: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_44: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_45: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_46: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_47: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_48: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_49: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_51: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_52: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut x_56: u8 = 0u8;
let mut t_57: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_58: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_59: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_60: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_61: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_62: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_63: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_64: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_65: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_68: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_69: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_70: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_71: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_72: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_75: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_76: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_77: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_78: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_79: u8 = 0u8;
let mut r_80: u8 = 0u8;
let mut x_81: u8 = 0u8;
let mut t_82: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_83: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_84: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_85: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_86: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_87: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_88: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_89: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_90: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_91: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_92: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_94: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_95: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_96: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_97: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_98: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut v_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_101: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_102: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_103: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_104: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_105: u8 = 0u8;
let mut r_106: u8 = 0u8;
let mut x_107: u8 = 0u8;
let mut t_108: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_109: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_110: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_111: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_112: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_113: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_114: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_115: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_116: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut t_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_121: u8 = 0u8;
let mut t_125: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_126: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_127: u8 = 0u8;
let mut t_128: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_129: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_131: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_132: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_133: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut v_134: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_135: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_136: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_137: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_139: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_140: u64 = 0u64;
let mut t_141: u64 = 0u64;
let mut t_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: u8 = 0u8;
let mut t_148: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_149: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_150: u8 = 0u8;
let mut t_151: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_152: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_154: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_155: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_156: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_157: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_158: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_159: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_161: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut v_165: Arc<String> = Arc::new(String::new());
let mut v_166: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_168: u64 = 0u64;
let mut v_169: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_170: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_171: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_172: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_173: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_174: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_175: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_176: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_177: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_178: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_179: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_180: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut v_182: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_183: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_184: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_185: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_186: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_187: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_188: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_189: u64 = 0u64;
let mut v_190: Arc<String> = Arc::new(String::new());
let mut r_191: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_194: u64 = 0u64;
let mut t_195: u64 = 0u64;
let mut t_199: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_200: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_201: u8 = 0u8;
let mut t_202: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_203: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_204: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_205: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_206: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_207: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_208: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_209: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_210: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_211: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_212: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_213: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_segments_changes_14599c0f(a2.clone());
t_1 = k_strata_kernel_segments_plan_change_7c6bc03f_u_ke2e268fc();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
x_7 = k_strata_kernel_segments_reads_of_21f88d02_u(a1.clone(), t_3.clone());
t_8 = k_strata_kernel_segments_plan_change_7c6bc03f_u_ka51dc28c();
t_9 = t_8;
t_11 = 0u64;
t_12 = (x_0.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = x_0[__nm_ix(t_11)].clone();
{ let __nm_s = t_10.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_15 = k_strata_kernel_segments_plan_change_7c6bc03f_u_kdc972d62();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_14.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_16.f_1)) };
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = x_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_157 = Tstd_Tuple2_8a3fb8e3 { f_0: t_9.f_0, f_1: t_9.f_1 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_19.clone(), t_3.f_2.clone());
if (t_20) != 0 {
{ let __nm_s = t_10.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_21 = __f0.clone();
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_37 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_22 = __f0.clone();
x_23 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_21, v_22);
t_34 = { let __c0 = t_3.f_9.clone(); let __c1 = x_7.f_0.clone(); let __c2 = x_7.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_24(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_35 = k_std_set_elements_78e553b6(x_23);
t_36 = k_std_array_any_5fb98682_u(t_34, t_35);
r_37 = ((x_7.f_1.clone()) | (t_36));
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
if (r_38) != 0 {
{ let __nm_s = t_10.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_46 = t_9.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_39.clone(), t_3.f_9.clone());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_45 = t_9.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_43 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_39.f_0)) };
t_44 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_41, f_2: t_43 };
r_45 = k_std_set_insert_4f68949e_u(t_42, t_9.f_0, t_44);
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
{ let __nm_s = t_10.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = x_47;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_48, t_3.f_9.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_61 = x_47;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_50 = __f0;
{ let __nm_s = t_10.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_51, t_3.f_9.clone());
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_54 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_53 = __f0;
r_54 = k_strata_types_PrincipalId_eq_f32e258b_u(v_53, v_50.clone());
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
if (x_56) != 0 {
r_60 = x_47;
} else {
t_57 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e();
t_59 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_50, f_2: t_58 };
r_60 = k_std_set_insert_4f68949e_u(t_57, x_47, t_59);
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
r_132 = Tstd_Tuple2_8a3fb8e3 { f_0: r_62, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_63 = __f0.clone();
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_71 = t_9.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_64.clone(), t_3.f_9.clone());
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_70 = t_9.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_66 = __f0;
t_67 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_68 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_64.f_0)) };
t_69 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_66, f_2: t_68 };
r_70 = k_std_set_insert_4f68949e_u(t_67, t_9.f_0, t_69);
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = t_10.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = x_72;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_73 = __f0;
t_74 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_73, t_3.f_9.clone());
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_86 = x_72;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_75 = __f0;
{ let __nm_s = t_10.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_80 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_76 = __f0;
t_77 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_76, t_3.f_9.clone());
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_78 = __f0;
r_79 = k_strata_types_PrincipalId_eq_f32e258b_u(v_78, v_75.clone());
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
if (x_81) != 0 {
r_85 = x_72;
} else {
t_82 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e();
t_84 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_75, f_2: t_83 };
r_85 = k_std_set_insert_4f68949e_u(t_82, x_72, t_84);
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
r_131 = Tstd_Tuple2_8a3fb8e3 { f_0: r_87, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_88 = __f0.clone();
x_89 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_63, v_88.clone());
{ let __nm_s = t_10.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_97 = t_9.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_90 = __f0.clone();
t_91 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_90.clone(), t_3.f_9.clone());
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_96 = t_9.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_92 = __f0;
t_93 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_94 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_90.f_0)) };
t_95 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_92, f_2: t_94 };
r_96 = k_std_set_insert_4f68949e_u(t_93, t_9.f_0, t_95);
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = t_10.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_113 = x_98;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_99, t_3.f_9.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_112 = x_98;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_101 = __f0;
{ let __nm_s = t_10.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_102, t_3.f_9.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_105 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_104 = __f0;
r_105 = k_strata_types_PrincipalId_eq_f32e258b_u(v_104, v_101.clone());
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
if (x_107) != 0 {
r_111 = x_98;
} else {
t_108 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e();
t_110 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: v_101, f_2: t_109 };
r_111 = k_std_set_insert_4f68949e_u(t_108, x_98, t_110);
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
t_114 = k_std_map_entries_72674ccf(x_7.f_2.clone());
t_115 = t_9.f_1;
t_117 = 0u64;
t_118 = (t_114.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_114[__nm_ix(t_117)].clone();
t_120 = t_116.f_1.f_0.clone();
t_121 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_120, v_19.clone());
if (t_121) != 0 {
t_125 = { let __c0 = t_116.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_122(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_126 = k_std_set_elements_78e553b6(x_89.clone());
t_127 = k_std_array_any_5fb98682_u(t_125, t_126);
if (t_127) != 0 {
t_128 = Tstrata_kernel_segments_Referencing { f_0: t_3.f_0.clone(), f_1: t_3.f_2.clone(), f_2: t_116.f_0, f_3: v_88.f_0.clone() };
r_129 = { let mut __t = t_115; let __v = t_128; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_129 = t_115;
}
r_130 = r_129;
} else {
r_130 = t_115;
}
t_115 = r_130;
t_117 = (t_117).wrapping_add(1u64);
}
r_131 = Tstd_Tuple2_8a3fb8e3 { f_0: r_113, f_1: t_115 };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
} else {
r_133 = Tstd_Tuple2_8a3fb8e3 { f_0: t_9.f_0, f_1: t_9.f_1 };
}
r_156 = r_133;
} else {
{ let __nm_s = t_10.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_155 = Tstd_Tuple2_8a3fb8e3 { f_0: t_9.f_0, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_134 = __f0;
{ let __nm_s = t_10.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_154 = Tstd_Tuple2_8a3fb8e3 { f_0: t_9.f_0, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_135 = __f0;
x_136 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_134, v_135.clone());
t_137 = k_std_map_entries_72674ccf(x_7.f_2.clone());
t_138 = t_9.f_1;
t_140 = 0u64;
t_141 = (t_137.len() as u64);
'l_L_142: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_140) >= (t_141)) as u8)) != 0 {
break 'l_L_142;
} else {
}
t_139 = t_137[__nm_ix(t_140)].clone();
t_143 = t_139.f_1.f_0.clone();
t_144 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_143, v_19.clone());
if (t_144) != 0 {
t_148 = { let __c0 = t_139.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_145(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_149 = k_std_set_elements_78e553b6(x_136.clone());
t_150 = k_std_array_any_5fb98682_u(t_148, t_149);
if (t_150) != 0 {
t_151 = Tstrata_kernel_segments_Referencing { f_0: t_3.f_0.clone(), f_1: t_3.f_2.clone(), f_2: t_139.f_0, f_3: v_135.f_0.clone() };
r_152 = { let mut __t = t_138; let __v = t_151; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_152 = t_138;
}
r_153 = r_152;
} else {
r_153 = t_138;
}
t_138 = r_153;
t_140 = (t_140).wrapping_add(1u64);
}
r_154 = Tstd_Tuple2_8a3fb8e3 { f_0: t_9.f_0, f_1: t_138 };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
}
_ => {
__nm_trap();
}
}
}
r_156 = r_155;
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_157;
t_11 = (t_11).wrapping_add(1u64);
}
x_158 = t_9;
if (x_7.f_4) != 0 {
t_159 = k_strata_kernel_segments_plan_change_7c6bc03f_u_kc58f36bc();
t_160 = t_159;
t_162 = 0u64;
t_163 = (a2.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
t_161 = a2[__nm_ix(t_162)].clone();
{ let __nm_s = t_161.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_165 = __f0;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_166 = __f0;
v_167 = __f1;
v_168 = __f2;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_169 = __f0;
v_170 = __f1;
r_191 = { let mut __t = t_160; let __v = v_169; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_171 = __f0;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_172 = __f0;
v_173 = __f1;
v_174 = __f2;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_175 = __f0;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_179 = __f0;
v_180 = __f1;
v_181 = __f2;
r_191 = t_160;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_182 = __f0;
v_183 = __f1;
v_184 = __f2;
v_185 = __f3;
v_186 = __f4;
v_187 = __f5;
v_188 = __f6;
v_189 = __f7;
v_190 = __f8;
r_191 = t_160;
}
_ => {
__nm_trap();
}
}
}
t_160 = r_191;
t_162 = (t_162).wrapping_add(1u64);
}
t_192 = x_158.f_0;
t_194 = 0u64;
t_195 = (t_160.len() as u64);
'l_L_196: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_194) >= (t_195)) as u8)) != 0 {
break 'l_L_196;
} else {
}
t_193 = t_160[__nm_ix(t_194)].clone();
t_199 = { let __c0 = t_193.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_197(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_200 = k_std_set_elements_c3cea6e8(t_192.clone());
t_201 = k_std_array_any_4deb9a73_u(t_199, t_200);
if (t_201) != 0 {
r_205 = t_192;
} else {
t_202 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_203 = k_strata_kernel_segments_plan_change_7c6bc03f_u_k52d1faf6();
t_204 = Tstrata_kernel_segments_Target { f_0: t_3.f_0.clone(), f_1: t_193, f_2: t_203 };
r_205 = k_std_set_insert_4f68949e_u(t_202, t_192, t_204);
}
t_192 = r_205;
t_194 = (t_194).wrapping_add(1u64);
}
r_206 = t_192;
} else {
r_206 = x_158.f_0;
}
x_207 = r_206;
x_208 = k_std_set_elements_c3cea6e8(x_207);
t_209 = k_std_array_concat_85ba4464_u(t_2.f_0, x_208);
t_210 = k_std_array_concat_5dae7524_u(t_2.f_1, x_158.f_1);
t_2 = Tstd_Tuple2_a9e8399a { f_0: t_209, f_1: t_210 };
t_4 = (t_4).wrapping_add(1u64);
}
t_211 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_212 = k_std_set_of_array_dfdbf636_u(t_211, t_2.f_1);
t_213 = k_std_set_elements_605ceef8(t_212);
return Tstrata_kernel_segments_ChangePlan { f_0: t_2.f_0, f_1: t_213 };
}

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e() -> Tstrata_kernel_segments_Locate { __nm_konst(2648461776347728948u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e", k_strata_kernel_segments_plan_change_7c6bc03f_u_k4b7e1c7e__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_k52d1faf6__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_k52d1faf6() -> Tstrata_kernel_segments_Locate { __nm_konst(8044520880403918205u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_k52d1faf6", k_strata_kernel_segments_plan_change_7c6bc03f_u_k52d1faf6__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_ka51dc28c__nm_init() -> Tstd_Tuple2_8a3fb8e3 {
let mut t_0: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = k_std_set_empty_1d526e9c();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_8a3fb8e3 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_ka51dc28c() -> Tstd_Tuple2_8a3fb8e3 { __nm_konst(10530930303123153290u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_ka51dc28c", k_strata_kernel_segments_plan_change_7c6bc03f_u_ka51dc28c__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_kc58f36bc__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_kc58f36bc() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(7127913459620573127u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_kc58f36bc", k_strata_kernel_segments_plan_change_7c6bc03f_u_kc58f36bc__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_kdc972d62__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_kdc972d62() -> Tstd_Option_e247e6e2 { __nm_konst(7676912194441809787u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_kdc972d62", k_strata_kernel_segments_plan_change_7c6bc03f_u_kdc972d62__nm_init) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_u_ke2e268fc__nm_init() -> Tstd_Tuple2_a9e8399a {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_a9e8399a { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_ke2e268fc() -> Tstd_Tuple2_a9e8399a { __nm_konst(12316454024111814890u64, "k_strata_kernel_segments_plan_change_7c6bc03f_u_ke2e268fc", k_strata_kernel_segments_plan_change_7c6bc03f_u_ke2e268fc__nm_init) }

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_122(mut cp_124: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_123, cp_124, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_145(mut cp_147: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_146, cp_147, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_197(mut cp_198: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_198);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_24(mut cp_25: Tstrata_types_FieldId, mut cp_28: Tstd_Set_9f8c6afd, mut cp_31: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
t_26 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_set_has_f402d93c_u(t_27, cp_28, a0.clone());
t_30 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = k_std_map_has_8cbd1594_u(t_30, cp_31, a0);
t_33 = ((t_29) | (t_32));
return ((t_26) | (t_33));
}

pub fn k_strata_kernel_segments_preview_d431df6f_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_types_Record>>, mut a4: u32, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u32 = 0u32;
let mut t_7: u8 = 0u8;
let mut r_8: u32 = 0u32;
let mut r_9: u32 = 0u32;
let mut x_10: u32 = 0u32;
let mut x_11: Big = Big::default();
let mut x_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_20: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut v_25: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_27: u8 = 0u8;
let mut t_28: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_29: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_31: u32 = 0u32;
let mut t_32: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_33: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_34: u32 = 0u32;
let mut t_35: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_36: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_37: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_42: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_43: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_44: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_45: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_46: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_51: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_52: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_58: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_59: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_62: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_segments_preview_d431df6f_u_k670f953f();
t_1 = k_strata_kernel_segments_preview_d431df6f_u_k4c70c087();
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_1);
r_62 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
x_4 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: a0.f_2.clone() };
t_5 = (((a4) < (1u32)) as u8);
if (t_5) != 0 {
r_9 = 1u32;
} else {
t_6 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_7 = (((t_6) < (a4)) as u8);
if (t_7) != 0 {
r_8 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_8 = a4;
}
r_9 = r_8;
}
x_10 = r_9;
x_11 = __nm_bofu(((x_10) as u128));
x_12 = __nm_bofu((((a3.len() as u64)) as u128));
t_13 = __nm_blt(x_11.clone(), x_12.clone());
if (t_13) != 0 {
r_14 = x_11.clone();
} else {
r_14 = x_12.clone();
}
x_15 = r_14;
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(x_15.clone(), Big::S(0i64))) | (((__nm_blt(t_17.clone(), t_16.clone())) | (__nm_blt(__nm_bsub(t_17.clone(), t_16.clone()), x_15.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_18 = __nm_arr_slice("strata.kernel.segments.preview", a3.clone(), ((__nm_btos(t_16)) as u64), ((__nm_btos(x_15)) as u64));
t_19 = k_strata_kernel_segments_preview_d431df6f_u_k7d7ea50f();
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_18[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_read_visible_in_a16c2a52_u(x_4.clone(), a1.clone(), t_21.clone(), a5.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_27 = __f0;
if (v_27) != 0 {
t_28 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_21.clone(), a2.f_9.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
t_29 = Tstd_Tuple2_135984bc { f_0: v_25.f_0, f_1: v_25.f_1 };
r_44 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_29)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_30 = __f0;
x_31 = (v_25.f_1).wrapping_add(1u32);
t_32 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0.clone(), t_21, v_30, a5.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_33 = __f0;
if (v_33.f_0) != 0 {
t_34 = (v_25.f_0).wrapping_add(1u32);
t_35 = Tstd_Tuple2_135984bc { f_0: t_34, f_1: x_31 };
r_37 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_35)) };
} else {
t_36 = Tstd_Tuple2_135984bc { f_0: v_25.f_0, f_1: x_31 };
r_37 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_36)) };
}
r_43 = r_37;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_38 = __f0;
t_39 = k_strata_kernel_segments_preview_d431df6f_u_k5d873036();
t_40 = k_strata_types_ErrorKind_eq_2f326402_u(v_38.f_0.clone(), t_39);
if (t_40) != 0 {
t_41 = Tstd_Tuple2_135984bc { f_0: v_25.f_0, f_1: x_31 };
r_42 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_41)) };
} else {
r_42 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_38)) };
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
} else {
t_45 = Tstd_Tuple2_135984bc { f_0: v_25.f_0, f_1: v_25.f_1 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_45)) };
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_47 = __f0;
r_48 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_49 = __f0.clone();
r_50 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_50;
t_22 = (t_22).wrapping_add(1u64);
}
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_51 = __f0;
t_52 = Tstrata_types_SegmentPreview { f_0: v_51.f_0, f_1: v_51.f_1 };
t_53 = __nm_blt(x_11.clone(), x_12);
if (t_53) != 0 {
t_54 = Big::S(1i64);
t_55 = __nm_bsub(x_11, t_54);
t_56 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_55.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = {a3}[__nm_ix(((__nm_btos(t_55)) as u64))].clone();
r_58 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_57.f_0)) };
} else {
r_58 = k_strata_kernel_segments_preview_d431df6f_u_kd94e1261();
}
t_59 = Tstd_Tuple2_2e484fb6 { f_0: t_52, f_1: r_58 };
r_61 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_59)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_60 = __f0;
r_61 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
return r_62;
}

fn k_strata_kernel_segments_preview_d431df6f_u_k4c70c087__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_preview_d431df6f_u_k4c70c087() -> Arc<String> { __nm_konst(6280572781980865255u64, "k_strata_kernel_segments_preview_d431df6f_u_k4c70c087", k_strata_kernel_segments_preview_d431df6f_u_k4c70c087__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_u_k5d873036__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_u_k5d873036() -> Tstrata_types_ErrorKind { __nm_konst(1427507759061067579u64, "k_strata_kernel_segments_preview_d431df6f_u_k5d873036", k_strata_kernel_segments_preview_d431df6f_u_k5d873036__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_u_k670f953f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_u_k670f953f() -> Tstrata_types_ErrorKind { __nm_konst(8630727048276994358u64, "k_strata_kernel_segments_preview_d431df6f_u_k670f953f", k_strata_kernel_segments_preview_d431df6f_u_k670f953f__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_u_k7d7ea50f__nm_init() -> Tstrata_types_Result_957c1b66 {
let mut t_0: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
t_0 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
return Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_0)) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_u_k7d7ea50f() -> Tstrata_types_Result_957c1b66 { __nm_konst(3589977772215023021u64, "k_strata_kernel_segments_preview_d431df6f_u_k7d7ea50f", k_strata_kernel_segments_preview_d431df6f_u_k7d7ea50f__nm_init) }

fn k_strata_kernel_segments_preview_d431df6f_u_kd94e1261__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_u_kd94e1261() -> Tstd_Option_9c2dd50d { __nm_konst(13649712748455915175u64, "k_strata_kernel_segments_preview_d431df6f_u_kd94e1261", k_strata_kernel_segments_preview_d431df6f_u_kd94e1261__nm_init) }

pub fn k_strata_kernel_segments_record_needs_61eed0a7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_11: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_12: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_segments_record_needs_61eed0a7_u_k21fd174d();
t_1 = { let mut __t = t_0; let __v = a0.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_2 = k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.record_needs");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_4.clone(), a0.f_9.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_14 = t_3;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5();
t_11 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_4.f_0)) };
t_12 = Tstrata_kernel_segments_Target { f_0: a0.f_0.clone(), f_1: v_9, f_2: t_11 };
t_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_14 = k_std_array_concat_85ba4464_u(t_3, t_13);
}
_ => {
__nm_trap();
}
}
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_1, a1, t_3);
}

fn k_strata_kernel_segments_record_needs_61eed0a7_u_k21fd174d__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_u_k21fd174d() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(13031361286215701535u64, "k_strata_kernel_segments_record_needs_61eed0a7_u_k21fd174d", k_strata_kernel_segments_record_needs_61eed0a7_u_k21fd174d__nm_init) }

fn k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5() -> Arc<Vec<Tstrata_kernel_segments_Target>> { __nm_konst(12571543037210247161u64, "k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5", k_strata_kernel_segments_record_needs_61eed0a7_u_k972c0ac5__nm_init) }

pub fn k_strata_kernel_segments_remove_68458c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_types_SegmentId, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_5: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_12: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_13: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_19: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_20: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_21: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_33: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_34: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_35: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_37: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_0 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_1 = k_strata_kernel_segments_remove_68458c0f_u_k241359cb();
t_2 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0, a3.f_1, t_0, t_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_segments_remove_68458c0f_u_k04974c1b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_10 = k_strata_types_SegmentId_eq_70eafeff_u(t_6.f_0.clone(), a2.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_6)) };
} else {
r_11 = k_strata_kernel_segments_remove_68458c0f_u_k04974c1b();
}
r_13 = r_11;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
t_14 = k_strata_kernel_segments_remove_68458c0f_u_k00a49e2c();
t_15 = k_strata_kernel_segments_remove_68458c0f_u_k48a32f02();
t_16 = a2.f_0.f_0;
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, t_17);
r_35 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_18)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_19 = __f0;
t_20 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_19.f_4)) };
t_21 = k_std_map_singleton_ba3275ef_u(a2.clone(), t_20);
t_22 = k_strata_kernel_segments_remove_68458c0f_u_kbde1f4ef();
t_23 = k_strata_kernel_segments_remove_68458c0f_u_kd3558bf9();
t_24 = k_strata_kernel_segments_remove_68458c0f_u_kbd12e4b9();
t_25 = k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b();
t_26 = { let mut __t = t_25; let __v = a2; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_27 = k_strata_kernel_segments_remove_68458c0f_u_k679ee457();
t_28 = k_strata_kernel_segments_remove_68458c0f_u_k12aa2e52();
t_29 = k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b();
t_30 = k_strata_kernel_segments_remove_68458c0f_u_k47654809();
t_31 = k_strata_kernel_segments_remove_68458c0f_u_k4cf3da3f();
t_32 = k_strata_kernel_segments_remove_68458c0f_u_kf71e01ea();
t_33 = k_strata_kernel_segments_remove_68458c0f_u_k2d191a06();
t_34 = Tstrata_kernel_segments_SegmentWrite { f_0: t_21, f_1: t_22, f_2: t_23, f_3: t_24, f_4: t_26, f_5: t_27, f_6: t_28, f_7: t_29, f_8: t_30, f_9: t_31, f_10: t_32, f_11: t_33 };
r_35 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_36 = __f0;
r_37 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

fn k_strata_kernel_segments_remove_68458c0f_u_k00a49e2c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k00a49e2c() -> Tstrata_types_ErrorKind { __nm_konst(6385295674798602908u64, "k_strata_kernel_segments_remove_68458c0f_u_k00a49e2c", k_strata_kernel_segments_remove_68458c0f_u_k00a49e2c__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k04974c1b__nm_init() -> Tstd_Option_156801cc {
return Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k04974c1b() -> Tstd_Option_156801cc { __nm_konst(720810399126322662u64, "k_strata_kernel_segments_remove_68458c0f_u_k04974c1b", k_strata_kernel_segments_remove_68458c0f_u_k04974c1b__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k12aa2e52__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k12aa2e52() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __nm_konst(8241777613114023419u64, "k_strata_kernel_segments_remove_68458c0f_u_k12aa2e52", k_strata_kernel_segments_remove_68458c0f_u_k12aa2e52__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k241359cb__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k241359cb() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(16984218114168564189u64, "k_strata_kernel_segments_remove_68458c0f_u_k241359cb", k_strata_kernel_segments_remove_68458c0f_u_k241359cb__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k2d191a06__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k2d191a06() -> Tstd_Option_52fe3950 { __nm_konst(14153483551918921170u64, "k_strata_kernel_segments_remove_68458c0f_u_k2d191a06", k_strata_kernel_segments_remove_68458c0f_u_k2d191a06__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k47654809__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k47654809() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(12046862885140332986u64, "k_strata_kernel_segments_remove_68458c0f_u_k47654809", k_strata_kernel_segments_remove_68458c0f_u_k47654809__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k48a32f02__nm_init() -> Arc<String> {
return Arc::new(String::from("no segment "));
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k48a32f02() -> Arc<String> { __nm_konst(3835232669231943287u64, "k_strata_kernel_segments_remove_68458c0f_u_k48a32f02", k_strata_kernel_segments_remove_68458c0f_u_k48a32f02__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k4cf3da3f__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k4cf3da3f() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(13501835289117383113u64, "k_strata_kernel_segments_remove_68458c0f_u_k4cf3da3f", k_strata_kernel_segments_remove_68458c0f_u_k4cf3da3f__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_k679ee457__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_k679ee457() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __nm_konst(467165760325716278u64, "k_strata_kernel_segments_remove_68458c0f_u_k679ee457", k_strata_kernel_segments_remove_68458c0f_u_k679ee457__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_kbd12e4b9__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_kbd12e4b9() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(14192430567012070189u64, "k_strata_kernel_segments_remove_68458c0f_u_kbd12e4b9", k_strata_kernel_segments_remove_68458c0f_u_kbd12e4b9__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_kbde1f4ef__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_kbde1f4ef() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(847389828704156309u64, "k_strata_kernel_segments_remove_68458c0f_u_kbde1f4ef", k_strata_kernel_segments_remove_68458c0f_u_kbde1f4ef__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_kd3558bf9__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_kd3558bf9() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(6160161958818204964u64, "k_strata_kernel_segments_remove_68458c0f_u_kd3558bf9", k_strata_kernel_segments_remove_68458c0f_u_kd3558bf9__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_kf71e01ea__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_kf71e01ea() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(3429625960059555915u64, "k_strata_kernel_segments_remove_68458c0f_u_kf71e01ea", k_strata_kernel_segments_remove_68458c0f_u_kf71e01ea__nm_init) }

fn k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(5545860216014778967u64, "k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b", k_strata_kernel_segments_remove_68458c0f_u_kfa458b2b__nm_init) }

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_12: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_19: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_27: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_38: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_41: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_47: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut r_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_77: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_83: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_100: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_segments_reads_of_21f88d02_u(a1.clone(), t_2.clone());
t_7 = k_std_map_values_3b09f76e(t_6.f_2);
t_8 = k_std_set_elements_78e553b6(t_6.f_0);
t_11 = { let __c0 = t_2.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_12 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_13 = 0u64;
t_14 = (t_8.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_8[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
t_16 = Tstd_Tuple2_8f02d251 { f_0: t_2.f_2.clone(), f_1: t_2.f_9.clone() };
t_17 = { let mut __t = t_12; let __v = t_16; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_7.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_7[__nm_ix(t_20)].clone();
t_23 = k_std_set_elements_78e553b6(t_19.f_1);
t_26 = { let __c0 = t_19.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_27 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_28 = 0u64;
t_29 = (t_23.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(t_23[__nm_ix(t_28)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
t_18 = k_std_array_concat_b1c4d4b8_u(t_18, t_27);
t_20 = (t_20).wrapping_add(1u64);
}
t_31 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_18.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_18[__nm_ix(t_34)].clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = k_std_map_get_72d7be2b_u(t_37, a1.f_1.clone(), t_33.f_0.clone());
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_41 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_41 = k_std_map_get_57f6cd71_u(t_40, v_39.f_2, t_33.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_77 = t_32;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_72d7be2b_u(t_43, a2.f_1.clone(), t_33.f_0.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_47 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_47 = k_std_map_get_57f6cd71_u(t_46, v_45.f_2, t_33.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_48 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d();
t_49 = __nm_cat(t_48, &*{t_2.f_1.clone()});
t_50 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = t_33.f_0.f_0;
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = t_33.f_1.f_0;
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k78dc5032();
t_59 = __nm_cat(t_57, &*{t_58});
r_76 = { let mut __t = t_32; let __v = t_59; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_60 = __f0;
t_61 = k_strata_types_FieldType_eq_ed28b960_u(v_42.f_2, v_60.f_2);
t_62 = ((t_61) ^ (1u8));
if (t_62) != 0 {
t_63 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d();
t_64 = __nm_cat(t_63, &*{t_2.f_1.clone()});
t_65 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = t_33.f_0.f_0;
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = t_33.f_1.f_0;
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_ke0b0fea2();
t_74 = __nm_cat(t_72, &*{t_73});
r_75 = { let mut __t = t_32; let __v = t_74; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_75 = t_32;
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_77;
t_34 = (t_34).wrapping_add(1u64);
}
x_78 = t_32;
t_79 = __nm_bofu((((x_78.len() as u64)) as u128));
t_80 = Big::S(0i64);
t_81 = __nm_beq(t_79, t_80);
if (t_81) != 0 {
t_82 = k_strata_kernel_segments_analyze_3fa0f092_u(a2.clone(), t_2.f_2.clone(), t_2.f_3);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_83 = __f0;
r_98 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9();
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_84 = __f0;
t_85 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9();
t_86 = t_85;
t_88 = 0u64;
t_89 = (v_84.len() as u64);
'l_L_90: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_88) >= (t_89)) as u8)) != 0 {
break 'l_L_90;
} else {
}
t_87 = v_84[__nm_ix(t_88)].clone();
t_91 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d();
t_92 = __nm_cat(t_91, &*{t_2.f_1.clone()});
t_93 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k3fea98af();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = __nm_cat(t_94, &*{t_87});
t_96 = k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k02385c84();
t_97 = __nm_cat(t_95, &*{t_96});
{ let __v = t_97; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_86, __v); }
t_88 = (t_88).wrapping_add(1u64);
}
r_98 = t_86;
}
_ => {
__nm_trap();
}
}
}
t_99 = k_strata_kernel_segments_principal_field_p_ce588556_u(a2.clone(), t_2.f_2, t_2.f_9);
r_100 = k_std_array_concat_2da9cacc_u(r_98, t_99);
} else {
r_100 = x_78;
}
t_1 = k_std_array_concat_2da9cacc_u(t_1, r_100);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k02385c84__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k02385c84() -> Arc<String> { __nm_konst(1994296107795703158u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k02385c84", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k02385c84__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9() -> Arc<Vec<Arc<String>>> { __nm_konst(14201160943591556268u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k22f223a9__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k3fea98af__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k3fea98af() -> Arc<String> { __nm_konst(11529562877454709864u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k3fea98af", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k3fea98af__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k78dc5032__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the change removes (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k78dc5032() -> Arc<String> { __nm_konst(12573433743085160223u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k78dc5032", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k78dc5032__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" names "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea() -> Arc<String> { __nm_konst(11850548494439154953u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_k7b92b9ea__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614() -> Tstd_Option_0e9265c3 { __nm_konst(12349308132501342746u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kbefd6614__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc() -> Arc<String> { __nm_konst(5336080352700545252u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kc20761bc__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d__nm_init() -> Arc<String> {
return Arc::new(String::from("segment "));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d() -> Arc<String> { __nm_konst(7416992172459576483u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_kda75eb1d__nm_init) }

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_ke0b0fea2__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the change retypes (SEG-006)"));
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_ke0b0fea2() -> Arc<String> { __nm_konst(2146098867160509486u64, "k_strata_kernel_segments_schema_change_pro_41fe6d64_u_ke0b0fea2", k_strata_kernel_segments_schema_change_pro_41fe6d64_u_ke0b0fea2__nm_init) }

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_24(mut cp_25: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_25, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_9(mut cp_10: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_10, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_0 = k_std_map_empty_07528fba();
t_1 = k_strata_kernel_segments_skip_refresh_01351cbc_u_kbef82978();
t_2 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k8bc7770e();
t_3 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k93ce9b3a();
t_4 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545();
t_5 = k_strata_kernel_segments_skip_refresh_01351cbc_u_kb90ab7e8();
t_6 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k9783c22e();
t_7 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545();
t_8 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k38bdcf89();
t_9 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k8a5d571d();
t_10 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k53320f9d();
t_11 = Tstd_Tuple2_34d9bee5 { f_0: a0.f_0, f_1: a1 };
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_13 = k_strata_kernel_segments_skip_refresh_01351cbc_u_k91e4d632();
return Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_12, f_11: t_13 };
}

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k38bdcf89__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k38bdcf89() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __nm_konst(14591714703207413805u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k38bdcf89", k_strata_kernel_segments_skip_refresh_01351cbc_u_k38bdcf89__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(2671566278302042463u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545", k_strata_kernel_segments_skip_refresh_01351cbc_u_k4a2fe545__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k53320f9d__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k53320f9d() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __nm_konst(16430347829210439131u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k53320f9d", k_strata_kernel_segments_skip_refresh_01351cbc_u_k53320f9d__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k8a5d571d__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k8a5d571d() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(3348085095461261339u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k8a5d571d", k_strata_kernel_segments_skip_refresh_01351cbc_u_k8a5d571d__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k8bc7770e__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k8bc7770e() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __nm_konst(238615794232925878u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k8bc7770e", k_strata_kernel_segments_skip_refresh_01351cbc_u_k8bc7770e__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k91e4d632__nm_init() -> Tstd_Option_52fe3950 {
return Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k91e4d632() -> Tstd_Option_52fe3950 { __nm_konst(489635454572668742u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k91e4d632", k_strata_kernel_segments_skip_refresh_01351cbc_u_k91e4d632__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k93ce9b3a__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k93ce9b3a() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __nm_konst(705568435729383005u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k93ce9b3a", k_strata_kernel_segments_skip_refresh_01351cbc_u_k93ce9b3a__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k9783c22e__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_k9783c22e() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __nm_konst(14302326509948440408u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_k9783c22e", k_strata_kernel_segments_skip_refresh_01351cbc_u_k9783c22e__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_kb90ab7e8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_kb90ab7e8() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __nm_konst(16023001929621795825u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_kb90ab7e8", k_strata_kernel_segments_skip_refresh_01351cbc_u_kb90ab7e8__nm_init) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_u_kbef82978__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u_kbef82978() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __nm_konst(12712623091005716275u64, "k_strata_kernel_segments_skip_refresh_01351cbc_u_kbef82978", k_strata_kernel_segments_skip_refresh_01351cbc_u_kbef82978__nm_init) }

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a2: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_0: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_10: u8 = 0u8;
let mut r_11: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_12: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_13: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_15: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_16: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_0 = ((a0.f_5) ^ (1u8));
if (t_0) != 0 {
r_16 = k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04();
} else {
t_9 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_10 = k_std_array_any_a50ee0a0_u(t_9, a1);
if (x_10) != 0 {
r_15 = k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04();
} else {
if (a0.f_6) != 0 {
r_11 = k_strata_kernel_segments_start_refresh_5da8e833_u_k00a271c5();
} else {
r_11 = k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240();
}
t_12 = k_strata_kernel_segments_start_refresh_5da8e833_u_k2823a206();
t_13 = k_strata_kernel_segments_start_refresh_5da8e833_u_k1e6e1491();
t_14 = Tstrata_kernel_segments_Batch { f_0: a0.f_0, f_1: r_11, f_2: a0.f_4, f_3: t_12, f_4: t_13, f_5: 0u64, f_6: a2 };
r_15 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_14)) };
}
r_16 = r_15;
}
return r_16;
}

fn k_strata_kernel_segments_start_refresh_5da8e833_u_k00a271c5__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_k00a271c5() -> Tstrata_kernel_segments_BatchScope { __nm_konst(4517305552969079936u64, "k_strata_kernel_segments_start_refresh_5da8e833_u_k00a271c5", k_strata_kernel_segments_start_refresh_5da8e833_u_k00a271c5__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_u_k1e6e1491__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_k1e6e1491() -> Tstrata_types_SegmentReason { __nm_konst(9061836601268040246u64, "k_strata_kernel_segments_start_refresh_5da8e833_u_k1e6e1491", k_strata_kernel_segments_start_refresh_5da8e833_u_k1e6e1491__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_u_k2823a206__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_k2823a206() -> Tstd_Option_9c2dd50d { __nm_konst(1006024119187582432u64, "k_strata_kernel_segments_start_refresh_5da8e833_u_k2823a206", k_strata_kernel_segments_start_refresh_5da8e833_u_k2823a206__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240() -> Tstrata_kernel_segments_BatchScope { __nm_konst(612368864841612002u64, "k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240", k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240__nm_init) }

fn k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04__nm_init() -> Tstd_Option_c96297e8 {
return Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04() -> Tstd_Option_c96297e8 { __nm_konst(14071336853320282133u64, "k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04", k_strata_kernel_segments_start_refresh_5da8e833_u_k649c5e04__nm_init) }

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_l_1(mut cp_2: Tstrata_types_SegmentId, mut cp_4: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_3: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_8: u8 = 0u8;
t_3 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_2);
t_5 = (((a0.f_2) == (cp_4)) as u8);
t_6 = ((t_3) & (t_5));
t_7 = k_strata_kernel_segments_start_refresh_5da8e833_u_k29a3e240();
t_8 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(a0.f_1, t_7);
return ((t_6) & (t_8));
}

pub fn k_strata_kernel_segments_targets_99f1badf_u(mut a0: Tstrata_kernel_segments_ChangePlan, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a3: Tstd_Map_3aa39e81, mut a4: u64, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_1: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut x_9: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_20: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_21: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_22: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_28: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut x_32: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_33: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_35: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_36: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_37: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_46: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_47: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut x_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_58: Big = Big::default();
let mut x_59: Big = Big::default();
let mut t_60: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_62: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_64: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_65: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_66: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_67: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_68: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_72: u8 = 0u8;
let mut t_73: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_74: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_75: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_76: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_78: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_79: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_80: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_81: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_82: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_83: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_87: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_89: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_90: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
t_0 = k_strata_kernel_segments_targets_99f1badf_u_kf2e240ca();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
x_9 = k_std_array_filter_95bb7281_u(t_8, a0.f_0.clone());
t_10 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_11 = __nm_bofu((((x_9.len() as u64)) as u128));
x_12 = __nm_blt(t_10, t_11);
if (x_12) != 0 {
t_13 = Big::S(0i64);
t_14 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_15 = __nm_bofu((((x_9.len() as u64)) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_13.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_16 = __nm_arr_slice("strata.kernel.segments.targets", x_9, ((__nm_btos(t_13)) as u64), ((__nm_btos(t_14)) as u64));
} else {
r_16 = x_9;
}
x_17 = r_16;
if (x_12) != 0 {
t_18 = k_strata_kernel_segments_targets_99f1badf_u_kfadef597();
t_19 = k_strata_kernel_segments_targets_99f1badf_u_kc3ebc839();
t_20 = k_strata_kernel_segments_targets_99f1badf_u_ka98e075c();
t_21 = k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c();
t_22 = Tstrata_kernel_segments_Batch { f_0: t_2.f_0.clone(), f_1: t_19, f_2: t_2.f_4.clone(), f_3: t_20, f_4: t_21, f_5: a4, f_6: a5.clone() };
r_23 = { let mut __t = t_18; let __v = t_22; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_23 = k_strata_kernel_segments_targets_99f1badf_u_kfadef597();
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_u_l_26(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_28 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_29 = 0u64;
t_30 = (x_17.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
{ let __v = (&*(t_27.clone()))(x_17[__nm_ix(t_29)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_28, __v); }
t_29 = (t_29).wrapping_add(1u64);
}
x_32 = k_std_set_of_array_c128c3e2_u(t_25, t_28);
x_33 = k_std_array_concat_85ba4464_u(t_1.f_0, x_17);
x_34 = k_std_array_concat_27633ede_u(t_1.f_1, x_24);
x_35 = Tstd_Tuple3_ac63af33 { f_0: x_32, f_1: x_33, f_2: x_34 };
t_36 = x_35;
t_38 = 0u64;
t_39 = (a2.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = a2[__nm_ix(t_38)].clone();
t_41 = t_37.f_0.f_0.clone();
t_42 = k_strata_types_SegmentId_eq_70eafeff_u(t_41, t_2.f_0.clone());
if (t_42) != 0 {
t_43 = k_strata_kernel_segments_targets_99f1badf_u_ka98e075c();
t_44 = Big::S(0i64);
t_45 = Tstd_Tuple5_6d2c9438 { f_0: t_36.f_0, f_1: t_36.f_1, f_2: t_43, f_3: 0u8, f_4: t_44 };
t_46 = t_45;
t_48 = 0u64;
t_49 = (t_37.f_1.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = t_37.f_1[__nm_ix(t_48)].clone();
if (t_46.f_3.clone()) != 0 {
r_82 = Tstd_Tuple5_6d2c9438 { f_0: t_46.f_0, f_1: t_46.f_1, f_2: t_46.f_2, f_3: t_46.f_3, f_4: t_46.f_4 };
} else {
t_51 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_52 = k_std_set_size_fe7323d7(t_46.f_0.clone());
t_53 = __nm_ble(t_51, t_52);
t_54 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_55 = __nm_ble(t_54, t_46.f_4.clone());
t_56 = ((t_53) | (t_55));
if (t_56) != 0 {
r_81 = Tstd_Tuple5_6d2c9438 { f_0: t_46.f_0, f_1: t_46.f_1, f_2: t_46.f_2, f_3: 1u8, f_4: t_46.f_4 };
} else {
x_57 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_47.f_0.clone())) };
t_58 = Big::S(1i64);
x_59 = __nm_badd(t_46.f_4, t_58);
t_60 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_61 = k_std_Tuple2_cmp_5f72b2af(t_60);
t_62 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_63 = (&*(t_61))(t_62);
t_64 = Tstd_Tuple2_da862ef4 { f_0: t_47.f_1.clone(), f_1: t_47.f_0.clone() };
t_65 = k_std_map_get_b9492ba8_u(t_63, a3.clone(), t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_67 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_47.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_66 = __f0;
r_67 = v_66;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_80 = Tstd_Tuple5_6d2c9438 { f_0: t_46.f_0, f_1: t_46.f_1, f_2: x_57, f_3: 0u8, f_4: x_59 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_68, t_2.f_9.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_79 = Tstd_Tuple5_6d2c9438 { f_0: t_46.f_0, f_1: t_46.f_1, f_2: x_57, f_3: 0u8, f_4: x_59 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_70 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_72 = k_std_set_has_f7dc0dff_u(t_71, t_46.f_0.clone(), v_70.clone());
if (t_72) != 0 {
r_78 = Tstd_Tuple5_6d2c9438 { f_0: t_46.f_0, f_1: t_46.f_1, f_2: x_57, f_3: 0u8, f_4: x_59 };
} else {
t_73 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_74 = k_std_set_insert_76d61f50_u(t_73, t_46.f_0, v_70.clone());
t_75 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_47.f_0)) };
t_76 = Tstrata_kernel_segments_Target { f_0: t_2.f_0.clone(), f_1: v_70, f_2: t_75 };
t_77 = { let mut __t = t_46.f_1; let __v = t_76; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_78 = Tstd_Tuple5_6d2c9438 { f_0: t_74, f_1: t_77, f_2: x_57, f_3: 0u8, f_4: x_59 };
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
r_82 = r_81;
}
t_46 = r_82;
t_48 = (t_48).wrapping_add(1u64);
}
x_83 = t_46;
if (x_83.f_3) != 0 {
t_84 = t_37.f_0.f_2.clone();
t_85 = t_37.f_0.f_3;
t_86 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_84, t_85)) };
t_87 = k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c();
t_88 = Tstrata_kernel_segments_Batch { f_0: t_2.f_0.clone(), f_1: t_86, f_2: t_2.f_4.clone(), f_3: x_83.f_2, f_4: t_87, f_5: a4, f_6: a5.clone() };
r_89 = { let mut __t = t_36.f_2; let __v = t_88; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_89 = t_36.f_2;
}
r_90 = Tstd_Tuple3_ac63af33 { f_0: x_83.f_0, f_1: x_83.f_1, f_2: r_89 };
} else {
r_90 = t_36;
}
t_36 = r_90;
t_38 = (t_38).wrapping_add(1u64);
}
t_1 = Tstd_Tuple2_9fae6ad9 { f_0: t_36.f_1, f_1: t_36.f_2 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c() -> Tstrata_types_SegmentReason { __nm_konst(6742836942677757583u64, "k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c", k_strata_kernel_segments_targets_99f1badf_u_k7fb2528c__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_u_ka98e075c__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_ka98e075c() -> Tstd_Option_9c2dd50d { __nm_konst(18193818108231874587u64, "k_strata_kernel_segments_targets_99f1badf_u_ka98e075c", k_strata_kernel_segments_targets_99f1badf_u_ka98e075c__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_u_kc3ebc839__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_kc3ebc839() -> Tstrata_kernel_segments_BatchScope { __nm_konst(15206355677932611245u64, "k_strata_kernel_segments_targets_99f1badf_u_kc3ebc839", k_strata_kernel_segments_targets_99f1badf_u_kc3ebc839__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_u_kf2e240ca__nm_init() -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
return Tstd_Tuple2_9fae6ad9 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_kf2e240ca() -> Tstd_Tuple2_9fae6ad9 { __nm_konst(4965739286108931667u64, "k_strata_kernel_segments_targets_99f1badf_u_kf2e240ca", k_strata_kernel_segments_targets_99f1badf_u_kf2e240ca__nm_init) }

fn k_strata_kernel_segments_targets_99f1badf_u_kfadef597__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Batch>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_kfadef597() -> Arc<Vec<Tstrata_kernel_segments_Batch>> { __nm_konst(11428484897671421215u64, "k_strata_kernel_segments_targets_99f1badf_u_kfadef597", k_strata_kernel_segments_targets_99f1badf_u_kfadef597__nm_init) }

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_26(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1;
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_6(mut cp_7: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_7);
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_kernel_segments_Reads, mut a4: Tstrata_types_PrincipalId, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_6: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_7: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_20: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_21: u8 = 0u8;
let mut v_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_25: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_30: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_40: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_41: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_44: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_segments_test_predicate_29f63135_u_k93bba766();
t_1 = k_strata_kernel_segments_test_predicate_29f63135_u_kfccaec97();
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_1);
r_44 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
x_4 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: a0.f_2.clone() };
t_5 = k_strata_kernel_segments_test_predicate_29f63135_u_k92c22255();
x_6 = Tstrata_kernel_segments_Target { f_0: a2.f_0.clone(), f_1: a4.clone(), f_2: t_5 };
t_7 = k_strata_kernel_segments_locate_b6f1ef24_u(a2.clone(), x_4.clone(), x_6);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_8 = __f0;
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_9 = k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76();
t_10 = k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c();
t_11 = a2.f_2.f_0;
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a4.f_0});
t_16 = k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_intent_DomainError_new_996df661_u(t_9, t_17);
r_41 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_18)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_read_visible_in_a16c2a52_u(x_4, a1, v_19.clone(), a5.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_21 = __f0;
r_23 = v_21;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_22 = __f0;
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0, v_19, a4, a5);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(a3, a2.f_2);
t_27 = Tstrata_types_SegmentTestResult { f_0: v_25.f_0, f_1: t_26 };
r_29 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_27)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_28 = __f0;
r_29 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_29;
} else {
t_30 = k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76();
t_31 = k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c();
t_32 = a2.f_2.f_0;
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_cat(t_35, &*{a4.f_0});
t_37 = k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_intent_DomainError_new_996df661_u(t_30, t_38);
r_40 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_39)) };
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_42 = __f0;
r_43 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

fn k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e__nm_init() -> Arc<String> {
return Arc::new(String::from(" record of "));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e() -> Arc<String> { __nm_konst(5206591614495075550u64, "k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e", k_strata_kernel_segments_test_predicate_29f63135_u_k3262a17e__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_k92c22255__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_k92c22255() -> Tstrata_kernel_segments_Locate { __nm_konst(13534951731517309404u64, "k_strata_kernel_segments_test_predicate_29f63135_u_k92c22255", k_strata_kernel_segments_test_predicate_29f63135_u_k92c22255__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_k93bba766__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_k93bba766() -> Tstrata_types_ErrorKind { __nm_konst(8113250894992283689u64, "k_strata_kernel_segments_test_predicate_29f63135_u_k93bba766", k_strata_kernel_segments_test_predicate_29f63135_u_k93bba766__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9__nm_init() -> Arc<String> {
return Arc::new(String::from(" that the caller may read"));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9() -> Arc<String> { __nm_konst(4008083760234685495u64, "k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9", k_strata_kernel_segments_test_predicate_29f63135_u_kf5c9bce9__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76() -> Tstrata_types_ErrorKind { __nm_konst(8679579133855821396u64, "k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76", k_strata_kernel_segments_test_predicate_29f63135_u_kf7e37a76__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c() -> Arc<String> { __nm_konst(13635891528250791873u64, "k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c", k_strata_kernel_segments_test_predicate_29f63135_u_kf8b6d26c__nm_init) }

fn k_strata_kernel_segments_test_predicate_29f63135_u_kfccaec97__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u_kfccaec97() -> Arc<String> { __nm_konst(14477381747132059593u64, "k_strata_kernel_segments_test_predicate_29f63135_u_kfccaec97", k_strata_kernel_segments_test_predicate_29f63135_u_kfccaec97__nm_init) }

pub fn k_strata_kernel_settings_CopyDependency_ke_1c039856(mut a0: Tstrata_kernel_settings_CopyDependency) -> Arc<String> {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
x_0 = a0.f_0.f_0;
t_1 = k_strata_kernel_settings_CopyDependency_ke_1c039856_kb5a2b977();
t_2 = __nm_bofu(((a0.f_1) as u128));
t_3 = __nm_bdec(t_2);
t_4 = k_strata_kernel_settings_CopyDependency_ke_1c039856_k8f560714();
t_5 = __nm_bofu(((a0.f_2) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = __nm_cat(t_3, &*{t_7});
t_9 = __nm_cat(t_1, &*{t_8});
return __nm_cat(x_0, &*{t_9});
}

fn k_strata_kernel_settings_CopyDependency_ke_1c039856_k8f560714__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_settings_CopyDependency_ke_1c039856_k8f560714() -> Arc<String> { __nm_konst(7345248229258691787u64, "k_strata_kernel_settings_CopyDependency_ke_1c039856_k8f560714", k_strata_kernel_settings_CopyDependency_ke_1c039856_k8f560714__nm_init) }

fn k_strata_kernel_settings_CopyDependency_ke_1c039856_kb5a2b977__nm_init() -> Arc<String> {
return Arc::new(String::from("@"));
}

pub fn k_strata_kernel_settings_CopyDependency_ke_1c039856_kb5a2b977() -> Arc<String> { __nm_konst(2911428993850385282u64, "k_strata_kernel_settings_CopyDependency_ke_1c039856_kb5a2b977", k_strata_kernel_settings_CopyDependency_ke_1c039856_kb5a2b977__nm_init) }

pub fn k_strata_kernel_settings_SETTING_READ_8daebf9f(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_READ_8daebf9f_k073404a6();
}

fn k_strata_kernel_settings_SETTING_READ_8daebf9f_k073404a6__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-read"));
}

pub fn k_strata_kernel_settings_SETTING_READ_8daebf9f_k073404a6() -> Arc<String> { __nm_konst(11132474157985171662u64, "k_strata_kernel_settings_SETTING_READ_8daebf9f_k073404a6", k_strata_kernel_settings_SETTING_READ_8daebf9f_k073404a6__nm_init) }

pub fn k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6_kb9f85ec9();
}

fn k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6_kb9f85ec9__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-write-person"));
}

pub fn k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6_kb9f85ec9() -> Arc<String> { __nm_konst(7932847033885093293u64, "k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6_kb9f85ec9", k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6_kb9f85ec9__nm_init) }

pub fn k_strata_kernel_settings_all_definitions_5b01acd2(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut v_0: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_7: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_12: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_1 = k_strata_kernel_settings_all_definitions_5b01acd2_k5dfdcb10();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_edc60eb6(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
x_4 = k_std_array_concat_60d00c2e_u(t_3, x_2);
t_5 = k_std_map_empty_a2c469c7();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.settings.all_definitions");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_6 = k_std_map_insert_7019178c_u(t_11, t_6, t_7.f_0.clone(), t_7.clone());
t_8 = (t_8).wrapping_add(1u64);
}
x_12 = t_6;
return k_std_map_values_edc60eb6(x_12);
}

fn k_strata_kernel_settings_all_definitions_5b01acd2_k5dfdcb10__nm_init() -> Arc<Vec<Tstrata_types_SettingDef>> {
return Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}

pub fn k_strata_kernel_settings_all_definitions_5b01acd2_k5dfdcb10() -> Arc<Vec<Tstrata_types_SettingDef>> { __nm_konst(7439738025886323031u64, "k_strata_kernel_settings_all_definitions_5b01acd2_k5dfdcb10", k_strata_kernel_settings_all_definitions_5b01acd2_k5dfdcb10__nm_init) }

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_10: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut v_11: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_12: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_14: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_15: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_16: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_17: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_171b1d66(a2);
t_1 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k6220c80f();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), t_3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_17 = t_2;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_8 = __f0;
t_9 = k_std_map_empty_5c451277();
x_10 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0.clone(), v_8, a1.clone(), t_9);
{ let __nm_s = x_10.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingSource::C0 => {
r_15 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstrata_types_SettingSource::C1 => {
r_15 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstrata_types_SettingSource::C2 => {
r_15 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstrata_types_SettingSource::C3 => {
{ let __nm_s = x_10.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_12 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_11 = __f0;
r_12 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_12;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_14 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstrata_types_Principal::C1 => {
r_14 = k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_13)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = Tstrata_kernel_settings_CopyDependency { f_0: t_3, f_1: x_10.f_4, f_2: x_10.f_5, f_3: r_15 };
r_17 = { let mut __t = t_2; let __v = t_16; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_17;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9__nm_init() -> Tstrata_kernel_settings_Refinement {
return Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9() -> Tstrata_kernel_settings_Refinement { __nm_konst(4572983716028249929u64, "k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9", k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k162daeb9__nm_init) }

fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k6220c80f__nm_init() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
return Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k6220c80f() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { __nm_konst(16136325484352576897u64, "k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k6220c80f", k_strata_kernel_settings_copy_dependencies_b1d0a440_u_k6220c80f__nm_init) }

pub fn k_strata_kernel_settings_may_read_effbd5bd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_7: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_8: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_automation_automation_role_d889f745_u(a0.f_5.clone(), v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_2 = __f0;
r_3 = 0u8;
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
if (r_4) != 0 {
r_8 = 1u8;
} else {
t_5 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_6 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_5)) };
t_7 = k_std_set_singleton_448112f6(t_6);
r_8 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_7);
}
return r_8;
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1(mut a0: Tstrata_types_SettingDef) -> Tstd_Set_be3942e6 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_4: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_3 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_open_levels_af3d69f1_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_4 = k_std_set_elements_f70c683a(a0.f_4);
t_5 = k_std_array_filter_6476f870_u(t_3, t_4);
return k_std_set_of_array_98c26e36_u(t_0, t_5);
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_SettingLevel) -> u8 {
return k_strata_kernel_settings_is_open_4b796051_u(cp_2, a0);
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: u8 = 0u8;
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: i64 = 0i64;
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_12: i64 = 0i64;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_0 = k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c();
t_1 = k_strata_kernel_settings_platform_value_pr_df88270a_k23d06ccc();
t_2 = k_strata_kernel_types_Value_kind_9a8444fc(t_1);
t_3 = k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_0, &*{t_4});
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0;
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_6)) };
r_33 = k_strata_kernel_limits_value_problem_5fb13762(t_7);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0;
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_8)) };
r_33 = k_strata_kernel_limits_value_problem_5fb13762(t_9);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0;
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_10)) };
r_33 = k_strata_kernel_limits_value_problem_5fb13762(t_11);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c();
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_12)) };
t_15 = k_strata_kernel_types_Value_kind_9a8444fc(t_14);
t_16 = k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_13, &*{t_17});
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_18)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c();
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_19)) };
t_22 = k_strata_kernel_types_Value_kind_9a8444fc(t_21);
t_23 = k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = __nm_cat(t_20, &*{t_24});
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_25)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_26 = __f0;
t_27 = k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c();
t_28 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_26)) };
t_29 = k_strata_kernel_types_Value_kind_9a8444fc(t_28);
t_30 = k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = __nm_cat(t_27, &*{t_31});
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_32)) };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

fn k_strata_kernel_settings_platform_value_pr_df88270a_k23d06ccc__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a_k23d06ccc() -> Tstrata_types_Value { __nm_konst(8010978395915187560u64, "k_strata_kernel_settings_platform_value_pr_df88270a_k23d06ccc", k_strata_kernel_settings_platform_value_pr_df88270a_k23d06ccc__nm_init) }

fn k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c() -> Arc<String> { __nm_konst(991318303100539256u64, "k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c", k_strata_kernel_settings_platform_value_pr_df88270a_k70f14a0c__nm_init) }

fn k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of a setting: a flag, a whole number or text is"));
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68() -> Arc<String> { __nm_konst(8725510101009738599u64, "k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68", k_strata_kernel_settings_platform_value_pr_df88270a_kf06b5f68__nm_init) }

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(a0, a1, t_0);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_6: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
t_0 = k_strata_kernel_settings_all_definitions_5b01acd2(a0.f_5.clone());
t_5 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_1(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_6 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_7 = 0u64;
t_8 = (t_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_0[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut cp_4: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_2, a0, cp_3, cp_4);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_6: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = k_std_map_has_364f4ccb_u(t_0, a0.f_6.clone(), a1.clone());
t_5 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_6 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.f_5.clone());
t_7 = k_std_array_any_501939f6_u(t_5, t_6);
t_8 = ((t_1) | (t_7));
if (t_8) != 0 {
t_9 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1)) };
r_21 = k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, t_9, a2, a3);
} else {
t_10 = k_strata_kernel_settings_resolve_for_with_10a75151_u_k6df3bd32();
t_11 = k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4();
t_12 = __nm_cat(t_11, &*{a1.f_0.clone()});
t_13 = k_strata_kernel_intent_DomainError_new_996df661_u(t_10, t_12);
t_14 = k_strata_kernel_settings_resolve_for_with_10a75151_u_k3b5f8765();
t_15 = k_strata_kernel_settings_resolve_for_with_10a75151_u_k28b8f837();
t_16 = k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4();
t_17 = __nm_cat(t_16, &*{a1.f_0});
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_15, t_17);
t_19 = { let mut __t = t_14; let __v = t_18; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_20 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_13, t_19);
r_21 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_20)) };
}
return r_21;
}

fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant has no principal "));
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4() -> Arc<String> { __nm_konst(9158919370165590507u64, "k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4", k_strata_kernel_settings_resolve_for_with_10a75151_u_k2721f8e4__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k28b8f837__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:recipient_is_a_person"));
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k28b8f837() -> Arc<String> { __nm_konst(11532836944337850367u64, "k_strata_kernel_settings_resolve_for_with_10a75151_u_k28b8f837", k_strata_kernel_settings_resolve_for_with_10a75151_u_k28b8f837__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k3b5f8765__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k3b5f8765() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(3920918288341029411u64, "k_strata_kernel_settings_resolve_for_with_10a75151_u_k3b5f8765", k_strata_kernel_settings_resolve_for_with_10a75151_u_k3b5f8765__nm_init) }

fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k6df3bd32__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_k6df3bd32() -> Tstrata_types_ErrorKind { __nm_konst(13896017604685875214u64, "k_strata_kernel_settings_resolve_for_with_10a75151_u_k6df3bd32", k_strata_kernel_settings_resolve_for_with_10a75151_u_k6df3bd32__nm_init) }

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_l_2(mut cp_4: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
return k_std_set_has_f7dc0dff_u(t_3, a0.f_2, cp_4);
}

pub fn k_strata_kernel_settings_shareable_88912117(mut a0: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8> = (Arc::new(|_p0: Tstrata_kernel_settings_CopyDependency| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>);
t_4 = { (Arc::new(move |_a0: Tstrata_kernel_settings_CopyDependency| -> u8 { k_strata_kernel_settings_shareable_88912117_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>) };
return k_std_array_all_9f9adb6c_u(t_4, a0);
}

pub fn k_strata_kernel_settings_shareable_88912117_l_0(mut a0: Tstrata_kernel_settings_CopyDependency) -> u8 {
let mut v_1: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_3: u8 = 0u8;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_settings_Refinement::C0 => {
r_3 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C1(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C2(__f0) => {
v_2 = __f0;
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_settings_views_for_044f5176_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_59: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_60: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
t_0 = k_strata_kernel_settings_all_definitions_5b01acd2(a0.f_5.clone());
t_59 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_u_l_1(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_60 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_61 = 0u64;
t_62 = (t_0.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
{ let __v = (&*(t_59.clone()))(t_0[__nm_ix(t_61)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_60, __v); }
t_61 = (t_61).wrapping_add(1u64);
}
return t_60;
}

fn k_strata_kernel_settings_views_for_044f5176_u_k15d469a0__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_k15d469a0() -> Tstrata_types_SettingLevel { __nm_konst(8938268566265316420u64, "k_strata_kernel_settings_views_for_044f5176_u_k15d469a0", k_strata_kernel_settings_views_for_044f5176_u_k15d469a0__nm_init) }

fn k_strata_kernel_settings_views_for_044f5176_u_k2e046655__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_k2e046655() -> Tstd_Option_deb35bda { __nm_konst(7876274536537690300u64, "k_strata_kernel_settings_views_for_044f5176_u_k2e046655", k_strata_kernel_settings_views_for_044f5176_u_k2e046655__nm_init) }

fn k_strata_kernel_settings_views_for_044f5176_u_kc69b1c01__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_kc69b1c01() -> Tstrata_types_SettingLevel { __nm_konst(8499380822954170140u64, "k_strata_kernel_settings_views_for_044f5176_u_kc69b1c01", k_strata_kernel_settings_views_for_044f5176_u_kc69b1c01__nm_init) }

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut cp_4: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_5: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_38: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_41: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut v_42: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_48: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_49: u64 = 0u64;
let mut v_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_51: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_53: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_57: u64 = 0u64;
let mut r_58: u64 = 0u64;
t_5 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_2.clone(), a0.clone(), cp_3.clone(), cp_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_37 = { let __c0 = cp_3.clone(); let __c1 = cp_2.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_38 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_39 = k_std_set_elements_f70c683a(t_38);
t_40 = k_std_array_filter_6476f870_u(t_37, t_39);
t_41 = k_std_set_of_array_98c26e36_u(t_6, t_40);
{ let __nm_s = cp_2.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_47 = k_strata_kernel_settings_views_for_044f5176_u_k2e046655();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_settings_views_for_044f5176_u_k15d469a0();
t_45 = cp_2.f_0.f_0;
t_46 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_44, t_45);
r_47 = k_std_map_get_13336c4e_u(t_43, v_42.f_0, t_46);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_49 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_48 = __f0;
r_49 = v_48.f_4;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_58 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_58 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_50 = __f0;
{ let __nm_s = cp_2.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = k_strata_kernel_settings_views_for_044f5176_u_k2e046655();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_51 = __f0;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_strata_kernel_settings_views_for_044f5176_u_kc69b1c01();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_53, v_50.f_0);
r_55 = k_std_map_get_13336c4e_u(t_52, v_51.f_0, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_57 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_56 = __f0;
r_57 = v_56.f_4;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_5, f_2: t_41, f_3: r_49, f_4: r_58 };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_7(mut cp_8: Tstrata_types_Principal, mut cp_13: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_10: u8 = 0u8;
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_15: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut v_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_19: u8 = 0u8;
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_23: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_27: u8 = 0u8;
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_31: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_10 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_10 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_9 = __f0.clone();
r_10 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_10) != 0 {
t_11 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0;
t_14 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_12)) };
t_15 = k_std_set_singleton_448112f6(t_14);
r_16 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_13, cp_8, t_15);
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
} else {
r_17 = 0u8;
}
r_36 = r_17;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_18 = __f0.clone();
r_19 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_19) != 0 {
t_20 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_21 = __f0;
t_22 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_21)) };
t_23 = k_std_set_singleton_448112f6(t_22);
r_24 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_13, cp_8, t_23);
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
} else {
r_25 = 0u8;
}
r_36 = r_25;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_26 = __f0.clone();
r_27 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_27) != 0 {
t_28 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0;
t_30 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_29)) };
t_31 = k_std_set_singleton_448112f6(t_30);
r_32 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_13, cp_8, t_31);
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
} else {
r_33 = 0u8;
}
r_36 = r_33;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_35 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_35 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_34 = __f0;
r_35 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

pub fn k_strata_kernel_settings_write_capability_0a43624e(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut r_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_3 = k_strata_kernel_settings_write_capability_0a43624e_kc9c5755a();
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_0 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_0)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_1 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_2 = k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_settings_write_capability_0a43624e_kc9c5755a__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_settings_write_capability_0a43624e_kc9c5755a() -> Tstd_Option_ac72a09a { __nm_konst(14673916955959878319u64, "k_strata_kernel_settings_write_capability_0a43624e_kc9c5755a", k_strata_kernel_settings_write_capability_0a43624e_kc9c5755a__nm_init) }

pub fn k_strata_kernel_summary_differences_fdc31a59_u(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_keys_5340edd8(a0.f_2.clone());
t_2 = k_std_map_keys_5340edd8(a1.f_2.clone());
t_3 = k_std_array_concat_2da9cacc_u(t_1, t_2);
t_4 = k_std_set_of_array_7ceb5b19_u(t_0, t_3);
x_5 = k_std_set_elements_d9bfcab4(t_4);
t_15 = { let __c0 = a0.f_2; let __c1 = a1.f_2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_u_l_6(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_15, x_5);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_u_l_6(mut cp_9: Tstd_Map_37b1562c, mut cp_12: Tstd_Map_37b1562c, mut a0: Arc<String>) -> u8 {
let mut t_7: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_14: u8 = 0u8;
t_7 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_4d6dc625_u(t_8, cp_9, a0.clone());
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_4d6dc625_u(t_11, cp_12, a0);
t_14 = k_std_Option_eq_21f47bbb_u(t_7, t_10, t_13);
return ((t_14) ^ (1u8));
}

pub fn k_strata_kernel_summary_may_see_f194e755_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<String>, mut a2: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_2: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_6: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_20: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_21: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.f_5.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
t_3 = k_strata_kernel_summary_may_see_f194e755_u_k29ec2624();
t_4 = __nm_cat(a1, &*{t_3});
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_5 = __f0;
x_6 = v_5.f_2.clone();
t_7 = k_strata_kernel_summary_in_audience_17598c2d_u(a0.clone(), x_6, a2);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_summary_may_see_f194e755_u_k5727883a();
t_10 = __nm_cat(t_9, &*{a1});
t_11 = k_strata_kernel_summary_may_see_f194e755_u_k4f7a8ef1();
t_12 = __nm_cat(t_10, &*{t_11});
r_20 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_12)) };
} else {
t_13 = k_strata_kernel_summary_eligibility_aee1c6dd_u(a0.f_5, v_5);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_14 = __f0;
r_19 = k_strata_kernel_summary_may_see_f194e755_u_k3c9b5cdd();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_summary_may_see_f194e755_u_k06b71d79();
t_17 = __nm_cat(a1, &*{t_16});
t_18 = __nm_cat(t_17, &*{v_15});
r_19 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_summary_may_see_f194e755_u_k06b71d79__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not served: "));
}

pub fn k_strata_kernel_summary_may_see_f194e755_u_k06b71d79() -> Arc<String> { __nm_konst(6614628347239961050u64, "k_strata_kernel_summary_may_see_f194e755_u_k06b71d79", k_strata_kernel_summary_may_see_f194e755_u_k06b71d79__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_u_k29ec2624__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a maintained summary"));
}

pub fn k_strata_kernel_summary_may_see_f194e755_u_k29ec2624() -> Arc<String> { __nm_konst(10443348541545661802u64, "k_strata_kernel_summary_may_see_f194e755_u_k29ec2624", k_strata_kernel_summary_may_see_f194e755_u_k29ec2624__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_u_k3c9b5cdd__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_u_k3c9b5cdd() -> Tstrata_types_Result_6525f067 { __nm_konst(16737789252209133140u64, "k_strata_kernel_summary_may_see_f194e755_u_k3c9b5cdd", k_strata_kernel_summary_may_see_f194e755_u_k3c9b5cdd__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_u_k4f7a8ef1__nm_init() -> Arc<String> {
return Arc::new(String::from(" sees its state"));
}

pub fn k_strata_kernel_summary_may_see_f194e755_u_k4f7a8ef1() -> Arc<String> { __nm_konst(9391133058550690129u64, "k_strata_kernel_summary_may_see_f194e755_u_k4f7a8ef1", k_strata_kernel_summary_may_see_f194e755_u_k4f7a8ef1__nm_init) }

fn k_strata_kernel_summary_may_see_f194e755_u_k5727883a__nm_init() -> Arc<String> {
return Arc::new(String::from("only the audience of "));
}

pub fn k_strata_kernel_summary_may_see_f194e755_u_k5727883a() -> Arc<String> { __nm_konst(2315898432993040792u64, "k_strata_kernel_summary_may_see_f194e755_u_k5727883a", k_strata_kernel_summary_may_see_f194e755_u_k5727883a__nm_init) }

pub fn k_strata_kernel_summary_merge_group_93fb00f1_u(mut a0: Tstd_Option_bf1896d2, mut a1: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
let mut t_0: Big = Big::default();
let mut t_1: i128 = 0i128;
let mut t_2: Big = Big::default();
let mut t_3: i128 = 0i128;
let mut t_4: Big = Big::default();
let mut t_5: i128 = 0i128;
let mut t_6: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_7: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_8: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_9: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_10: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_11: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_15: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
t_0 = Big::S(0i64);
if (((__nm_blt(t_0.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as i128);
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = k_std_map_empty_7a2b7f79();
r_8 = Tstrata_kernel_summary_Acc { f_0: t_1, f_1: t_3, f_2: t_5, f_3: t_6 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_7 = __f0;
r_8 = k_strata_kernel_summary_Acc_of_e3839de6(v_7);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = k_strata_kernel_summary_Acc_of_e3839de6(a1.clone());
x_11 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_9, t_10);
t_12 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_11.clone());
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_11, a1.f_0);
r_15 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_14)) };
} else {
r_15 = k_strata_kernel_summary_merge_group_93fb00f1_u_kb21a0e1f();
}
return r_15;
}

fn k_strata_kernel_summary_merge_group_93fb00f1_u_kb21a0e1f__nm_init() -> Tstd_Option_bf1896d2 {
return Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_u_kb21a0e1f() -> Tstd_Option_bf1896d2 { __nm_konst(7256654842716492623u64, "k_strata_kernel_summary_merge_group_93fb00f1_u_kb21a0e1f", k_strata_kernel_summary_merge_group_93fb00f1_u_kb21a0e1f__nm_init) }

pub fn k_strata_kernel_summary_plan_bceb590f_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_3: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut x_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_15: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_16: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_21: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_22: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_23: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_25: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut x_26: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_32: u8 = 0u8;
let mut v_33: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_34: u8 = 0u8;
let mut r_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_43: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: u64 = 0u64;
let mut t_50: Big = Big::default();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Big = Big::default();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_63: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_65: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut v_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_68: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_75: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut r_76: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut t_77: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut x_78: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: u32 = 0u32;
let mut t_85: u32 = 0u32;
let mut t_86: Big = Big::default();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: u32 = 0u32;
let mut t_98: Big = Big::default();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut x_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Big = Big::default();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut r_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_117: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_118: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_119 = k_strata_kernel_summary_plan_bceb590f_u_k24bf31c8();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0;
x_1 = v_0.f_5.clone();
x_2 = a1.f_0.clone();
x_3 = a1.f_1.clone();
x_4 = a1.f_2.clone();
x_5 = a2.f_1;
t_6 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_44a7418e_u(t_6, x_1.f_8.clone(), x_2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_8 = k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9();
t_9 = k_strata_kernel_summary_plan_bceb590f_u_k545b0086();
t_10 = __nm_cat(t_9, &*{x_2.f_0});
r_118 = { let mut __t = t_8; let __v = t_10; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_11 = __f0;
x_12 = k_strata_kernel_summary_key_fbce29db_u(x_2.f_0, x_3.f_0);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_summary_declared_36903441(x_1.clone());
t_15 = k_std_map_get_fde456ee_u(t_13, t_14, x_12.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
t_16 = k_strata_kernel_summary_plan_bceb590f_u_k99505d2b();
t_17 = k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9();
t_18 = k_strata_kernel_summary_plan_bceb590f_u_kd8402296();
t_19 = __nm_cat(x_12, &*{t_18});
t_20 = { let mut __t = t_17; let __v = t_19; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_76 = Tstd_Tuple2_cb990376 { f_0: t_16, f_1: t_20 };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_21 = __f0;
x_22 = v_21.f_2.clone();
{ let __nm_s = v_0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_25 = k_strata_kernel_summary_plan_bceb590f_u_ka3f28ef1();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_25 = k_std_map_get_38819e79_u(t_24, v_23, x_12.clone());
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = k_strata_kernel_summary_served_key_98acb0bd_u(x_1.clone(), a1);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_42 = k_strata_kernel_summary_plan_bceb590f_u_kfcca4781();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_summary_in_audience_17598c2d_u(v_0, x_22, x_5.clone());
t_30 = ((t_29) ^ (1u8));
if (t_30) != 0 {
r_41 = k_strata_kernel_summary_plan_bceb590f_u_ka1d6e0d4();
} else {
t_31 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_1.clone(), v_21);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_32 = __f0;
{ let __nm_s = x_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_36 = k_strata_kernel_summary_plan_bceb590f_u_k6d5cf6b0();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_33 = __f0.clone();
t_34 = ((v_33.f_1) ^ (1u8));
if (t_34) != 0 {
r_35 = k_strata_kernel_summary_plan_bceb590f_u_k666ecef8();
} else {
r_35 = k_strata_kernel_summary_plan_bceb590f_u_k33926edd();
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
r_40 = r_36;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_summary_plan_bceb590f_u_kd1ed64f7();
t_39 = __nm_cat(t_38, &*{v_37});
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_39)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_65 = k_strata_kernel_summary_plan_bceb590f_u_k630920f2();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9();
t_45 = k_strata_kernel_summary_plan_bceb590f_u_k08556984();
t_46 = __nm_cat(t_45, &*{x_12});
t_47 = k_strata_kernel_summary_plan_bceb590f_u_k9486adf8();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = v_43.f_0.f_0;
t_50 = __nm_bofu(((t_49) as u128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(t_48, &*{t_51});
t_53 = k_strata_kernel_summary_plan_bceb590f_u_k82fa2f96();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_std_map_size_cea9dac4(v_43.f_2);
t_56 = __nm_bdec(t_55);
t_57 = __nm_cat(t_54, &*{t_56});
t_58 = k_strata_kernel_summary_plan_bceb590f_u_k13867222();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = { let mut __t = t_44; let __v = t_59; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_61 = k_strata_kernel_summary_plan_bceb590f_u_kf9b55367();
t_62 = { let mut __t = t_60; let __v = t_61; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_63 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_62)) };
t_64 = k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9();
r_65 = Tstd_Tuple2_cb990376 { f_0: t_63, f_1: t_64 };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_65;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_66 = __f0;
t_67 = k_strata_kernel_summary_plan_bceb590f_u_k99505d2b();
t_68 = k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9();
t_69 = k_strata_kernel_summary_plan_bceb590f_u_k643df2a4();
t_70 = __nm_cat(t_69, &*{x_12});
t_71 = k_strata_kernel_summary_plan_bceb590f_u_k0102e224();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{v_66});
t_74 = { let mut __t = t_68; let __v = t_73; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_75 = Tstd_Tuple2_cb990376 { f_0: t_67, f_1: t_74 };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_76.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
t_77 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_5)) };
x_78 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_1, v_11.clone(), x_4, t_77);
t_79 = k_strata_kernel_summary_plan_bceb590f_u_k77155a48();
t_80 = v_11.f_1.f_0;
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = k_strata_kernel_summary_plan_bceb590f_u_kc59f03a1();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_85 = (t_84).wrapping_add(1u32);
if ((((t_85) < (t_84)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.plan", &*{Arc::new(String::from("u32 overflow"))});
} else {
}
t_86 = __nm_bofu(((t_85) as u128));
t_87 = __nm_bdec(t_86);
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5();
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = { let mut __t = r_76.f_1.clone(); let __v = t_90; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_92 = k_strata_kernel_summary_plan_bceb590f_u_kc38cca9a();
t_93 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_summary_plan_bceb590f_u_k83d0f9de();
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_98 = __nm_bofu(((t_97) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(t_96, &*{t_99});
t_101 = k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5();
t_102 = __nm_cat(t_100, &*{t_101});
x_103 = { let mut __t = t_91; let __v = t_102; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
r_115 = x_103;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_115 = x_103;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
t_106 = k_strata_kernel_summary_plan_bceb590f_u_k3ed32bcf();
t_107 = __nm_cat(t_106, &*{v_104.f_0});
t_108 = k_strata_kernel_summary_plan_bceb590f_u_k2a2642a2();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = __nm_bofu(((({v_105}.len() as u64)) as u128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(t_109, &*{t_111});
t_113 = k_strata_kernel_summary_plan_bceb590f_u_k57147db2();
t_114 = __nm_cat(t_112, &*{t_113});
r_115 = { let mut __t = r_76.f_1; let __v = t_114; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_116 = __f0;
r_117 = v_116;
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
}
_ => {
__nm_trap();
}
}
}
return r_119;
}

fn k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5__nm_init() -> Arc<String> {
return Arc::new(String::from(" records"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5() -> Arc<String> { __nm_konst(8844706155462124789u64, "k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5", k_strata_kernel_summary_plan_bceb590f_u_k00e6b0f5__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k0102e224__nm_init() -> Arc<String> {
return Arc::new(String::from(" not used: "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k0102e224() -> Arc<String> { __nm_konst(4790074991358978916u64, "k_strata_kernel_summary_plan_bceb590f_u_k0102e224", k_strata_kernel_summary_plan_bceb590f_u_k0102e224__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k08556984__nm_init() -> Arc<String> {
return Arc::new(String::from("read summary "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k08556984() -> Arc<String> { __nm_konst(18121323779884027095u64, "k_strata_kernel_summary_plan_bceb590f_u_k08556984", k_strata_kernel_summary_plan_bceb590f_u_k08556984__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k13867222__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k13867222() -> Arc<String> { __nm_konst(16286363342448615793u64, "k_strata_kernel_summary_plan_bceb590f_u_k13867222", k_strata_kernel_summary_plan_bceb590f_u_k13867222__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k24bf31c8__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("no such tenant")); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k24bf31c8() -> Arc<Vec<Arc<String>>> { __nm_konst(8776748069164432167u64, "k_strata_kernel_summary_plan_bceb590f_u_k24bf31c8", k_strata_kernel_summary_plan_bceb590f_u_k24bf31c8__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k2a2642a2__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds for "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k2a2642a2() -> Arc<String> { __nm_konst(5910534171460633854u64, "k_strata_kernel_summary_plan_bceb590f_u_k2a2642a2", k_strata_kernel_summary_plan_bceb590f_u_k2a2642a2__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k33926edd__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k33926edd() -> Tstd_Option_ac72a09a { __nm_konst(625838349827022142u64, "k_strata_kernel_summary_plan_bceb590f_u_k33926edd", k_strata_kernel_summary_plan_bceb590f_u_k33926edd__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k3ed32bcf__nm_init() -> Arc<String> {
return Arc::new(String::from("read the records the index of "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k3ed32bcf() -> Arc<String> { __nm_konst(3566309902567215560u64, "k_strata_kernel_summary_plan_bceb590f_u_k3ed32bcf", k_strata_kernel_summary_plan_bceb590f_u_k3ed32bcf__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k545b0086__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k545b0086() -> Arc<String> { __nm_konst(6860791898424532278u64, "k_strata_kernel_summary_plan_bceb590f_u_k545b0086", k_strata_kernel_summary_plan_bceb590f_u_k545b0086__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k57147db2__nm_init() -> Arc<String> {
return Arc::new(String::from(" value(s)"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k57147db2() -> Arc<String> { __nm_konst(1098642024349672724u64, "k_strata_kernel_summary_plan_bceb590f_u_k57147db2", k_strata_kernel_summary_plan_bceb590f_u_k57147db2__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k630920f2__nm_init() -> Tstd_Tuple2_cb990376 {
let mut t_0: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_cb990376 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k630920f2() -> Tstd_Tuple2_cb990376 { __nm_konst(9429070549183673377u64, "k_strata_kernel_summary_plan_bceb590f_u_k630920f2", k_strata_kernel_summary_plan_bceb590f_u_k630920f2__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k643df2a4__nm_init() -> Arc<String> {
return Arc::new(String::from("summary "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k643df2a4() -> Arc<String> { __nm_konst(16346643035993164107u64, "k_strata_kernel_summary_plan_bceb590f_u_k643df2a4", k_strata_kernel_summary_plan_bceb590f_u_k643df2a4__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k666ecef8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it has no ready commit")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k666ecef8() -> Tstd_Option_ac72a09a { __nm_konst(9517773874590601476u64, "k_strata_kernel_summary_plan_bceb590f_u_k666ecef8", k_strata_kernel_summary_plan_bceb590f_u_k666ecef8__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9() -> Arc<Vec<Arc<String>>> { __nm_konst(1787615466890104628u64, "k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9", k_strata_kernel_summary_plan_bceb590f_u_k676d6fe9__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k6d5cf6b0__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the store holds no state for it")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k6d5cf6b0() -> Tstd_Option_ac72a09a { __nm_konst(9043955803855256954u64, "k_strata_kernel_summary_plan_bceb590f_u_k6d5cf6b0", k_strata_kernel_summary_plan_bceb590f_u_k6d5cf6b0__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k77155a48__nm_init() -> Arc<String> {
return Arc::new(String::from("scan "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k77155a48() -> Arc<String> { __nm_konst(16377888381659892094u64, "k_strata_kernel_summary_plan_bceb590f_u_k77155a48", k_strata_kernel_summary_plan_bceb590f_u_k77155a48__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k82fa2f96__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k82fa2f96() -> Arc<String> { __nm_konst(16228032808533425304u64, "k_strata_kernel_summary_plan_bceb590f_u_k82fa2f96", k_strata_kernel_summary_plan_bceb590f_u_k82fa2f96__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k83d0f9de__nm_init() -> Arc<String> {
return Arc::new(String::from(" when the type holds more than "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k83d0f9de() -> Arc<String> { __nm_konst(12503431952511397775u64, "k_strata_kernel_summary_plan_bceb590f_u_k83d0f9de", k_strata_kernel_summary_plan_bceb590f_u_k83d0f9de__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k9486adf8__nm_init() -> Arc<String> {
return Arc::new(String::from(": ready, built at schema version "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k9486adf8() -> Arc<String> { __nm_konst(1391423065132342438u64, "k_strata_kernel_summary_plan_bceb590f_u_k9486adf8", k_strata_kernel_summary_plan_bceb590f_u_k9486adf8__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_k99505d2b__nm_init() -> Tstd_Option_fc93d43d {
return Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_k99505d2b() -> Tstd_Option_fc93d43d { __nm_konst(3500258346513517870u64, "k_strata_kernel_summary_plan_bceb590f_u_k99505d2b", k_strata_kernel_summary_plan_bceb590f_u_k99505d2b__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_ka1d6e0d4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the reader holds no role of its audience")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_ka1d6e0d4() -> Tstd_Option_ac72a09a { __nm_konst(1196537859816115118u64, "k_strata_kernel_summary_plan_bceb590f_u_ka1d6e0d4", k_strata_kernel_summary_plan_bceb590f_u_ka1d6e0d4__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_ka3f28ef1__nm_init() -> Tstd_Option_987ee14d {
return Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_ka3f28ef1() -> Tstd_Option_987ee14d { __nm_konst(13585044870374684427u64, "k_strata_kernel_summary_plan_bceb590f_u_ka3f28ef1", k_strata_kernel_summary_plan_bceb590f_u_ka3f28ef1__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kc38cca9a__nm_init() -> Arc<String> {
return Arc::new(String::from("refused with "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kc38cca9a() -> Arc<String> { __nm_konst(841817981881980621u64, "k_strata_kernel_summary_plan_bceb590f_u_kc38cca9a", k_strata_kernel_summary_plan_bceb590f_u_kc38cca9a__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kc59f03a1__nm_init() -> Arc<String> {
return Arc::new(String::from(" in id order: one window of "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kc59f03a1() -> Arc<String> { __nm_konst(4919873565786719664u64, "k_strata_kernel_summary_plan_bceb590f_u_kc59f03a1", k_strata_kernel_summary_plan_bceb590f_u_kc59f03a1__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kd1ed64f7__nm_init() -> Arc<String> {
return Arc::new(String::from("its audience is not eligible: "));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kd1ed64f7() -> Arc<String> { __nm_konst(13072864915720990881u64, "k_strata_kernel_summary_plan_bceb590f_u_kd1ed64f7", k_strata_kernel_summary_plan_bceb590f_u_kd1ed64f7__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kd8402296__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a maintained summary"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kd8402296() -> Arc<String> { __nm_konst(9054433518619678900u64, "k_strata_kernel_summary_plan_bceb590f_u_kd8402296", k_strata_kernel_summary_plan_bceb590f_u_kd8402296__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kf9b55367__nm_init() -> Arc<String> {
return Arc::new(String::from("records read: 0"));
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kf9b55367() -> Arc<String> { __nm_konst(886781244665792203u64, "k_strata_kernel_summary_plan_bceb590f_u_kf9b55367", k_strata_kernel_summary_plan_bceb590f_u_kf9b55367__nm_init) }

fn k_strata_kernel_summary_plan_bceb590f_u_kfcca4781__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the request has parameters or a filter")))) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_u_kfcca4781() -> Tstd_Option_ac72a09a { __nm_konst(14108182844738403385u64, "k_strata_kernel_summary_plan_bceb590f_u_kfcca4781", k_strata_kernel_summary_plan_bceb590f_u_kfcca4781__nm_init) }

pub fn k_strata_kernel_summary_same_groups_7db59c8d_u(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_1: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
return k_std_Map_eq_9fcea270_u(t_0, t_1, a0.f_2, a1.f_2);
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_35: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_36: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_37: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_38: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_39: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_48: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_49: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_50: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_51: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_54: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_56: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_58: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_59: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_61: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_62: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_63: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_64: u64 = 0u64;
let mut v_65: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_66: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut v_68: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_70: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_71: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_76: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_77: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_79: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_80: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_81: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_82: u64 = 0u64;
let mut v_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_85: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_86: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_88: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_90: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a1: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.refine_needs");
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_91 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
v_11 = __f3;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_27 = __f0;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_28 = __f0;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
t_35 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_0.clone(), v_31.clone(), v_32);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_51 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_36 = __f0;
t_37 = k_std_map_entries_53c3aff2(v_33);
t_38 = v_36.f_6;
t_40 = 0u64;
t_41 = (t_37.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_37[__nm_ix(t_40)].clone();
t_43 = k_strata_kernel_types_Value_is_null_1f043704(t_39.f_1.clone());
t_44 = ((t_43) ^ (1u8));
if (t_44) != 0 {
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_47 = k_std_map_insert_a112722b_u(t_45, t_38, t_39.f_0, t_39.f_1);
} else {
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_47 = k_std_map_remove_2e3a8cee_u(t_46, t_38, t_39.f_0);
}
t_38 = r_47;
t_40 = (t_40).wrapping_add(1u64);
}
x_48 = t_38;
x_49 = k_std_set_empty_e303dcfe();
t_50 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0.f_5, x_49, v_31, x_48);
r_51 = k_std_set_elements_51b64cf8(t_50);
}
_ => {
__nm_trap();
}
}
}
r_90 = r_51;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
v_58 = __f3;
v_59 = __f4;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_60 = __f0;
v_61 = __f1;
v_62 = __f2;
v_63 = __f3;
v_64 = __f4;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
r_90 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_0, v_65, v_66);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_68 = __f0;
r_90 = k_strata_kernel_ledger_intent_needs_b95cc166_u(v_0.f_0, v_68);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_69 = __f0;
r_90 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(v_0.f_0, v_69);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_90 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_70, v_71);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_74 = __f0;
v_75 = __f1;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_76 = __f0;
v_77 = __f1;
v_78 = __f2;
t_79 = k_strata_kernel_holds_intent_of_c57e0e9d(v_76);
tcp_a0 = a0;
tcp_a1 = t_79;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
v_83 = __f3;
t_84 = k_strata_kernel_holds_needs_of_f44f386c_u(v_0.f_5, v_80);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_86 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_85 = __f0;
tcp_a0 = a0;
tcp_a1 = v_85;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_86;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
r_90 = k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d();
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
return r_91;
}
}

fn k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(12217566604879904174u64, "k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d", k_strata_kernel_transition_refine_needs_69ac52d8_u_k4772150d__nm_init) }

