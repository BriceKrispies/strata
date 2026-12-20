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
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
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
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_8da33cbf {
pub f_0: Arc<Vec<Tstd_Tuple2_a62a73c8>>,
}

impl Tstd_Map_8da33cbf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_8da33cbf { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_6916384a {
C0,
C1(Tstrata_kernel_query_plan_FilterAccess),
}
#[derive(Clone)]
pub struct Tstd_Option_6916384a { pub v: Arc<__nm_Tstd_Option_6916384a> }

impl Tstd_Option_6916384a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_6a090b69 {
C0,
C1(Arc<Vec<Tstrata_kernel_aggregates_Row>>),
}
#[derive(Clone)]
pub struct Tstd_Option_6a090b69 { pub v: Arc<__nm_Tstd_Option_6a090b69> }

impl Tstd_Option_6a090b69 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C0) } }
}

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
pub fn __nm_zero() -> Self { Tstd_Tuple2_9c80922e { f_0: Tstrata_kernel_segments_Referencing { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_RecordId { f_0: 0u64 } }, f_1: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_a62a73c8 {
pub f_0: Arc<Vec<Tstd_Tuple2_07de8b64>>,
pub f_1: Arc<Vec<Tstrata_kernel_aggregates_Row>>,
}

impl Tstd_Tuple2_a62a73c8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a62a73c8 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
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
pub struct Tstrata_kernel_aggregates_Row {
pub f_0: Tstrata_types_RecordId,
pub f_1: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>>,
pub f_2: Tstd_Option_c822ccc5,
}

impl Tstrata_kernel_aggregates_Row {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_aggregates_Row { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Arc::new(Vec::new()), f_2: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_FilterAccess {
C0,
C1,
C2(Tstrata_types_FieldId, Arc<Vec<Tstrata_types_Value>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_FilterAccess { pub v: Arc<__nm_Tstrata_kernel_query_plan_FilterAccess> }

impl Tstrata_kernel_query_plan_FilterAccess {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_CopyDependency { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: 0u64, f_2: 0u64, f_3: Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_SettingView { f_0: Tstrata_types_SettingDef { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_SettingType { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_4: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_5: Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) }, f_6: Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) } }, f_1: Tstrata_types_SettingResolution { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_2: Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) }, f_3: Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) }, f_4: 0u64, f_5: 0u64 }, f_2: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_world_World {
pub f_0: Tstd_Map_5d3037b4,
}

impl Tstrata_kernel_world_World {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } } }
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

pub fn k_std_array_bsearch_4d5a2c94_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>, mut a2: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a3: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9ed2e08e_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_go_9ed2e08e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>, mut a2: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a3: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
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
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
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
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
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
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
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

pub fn k_std_array_concat_df6ec246_u(mut a0: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a1: Arc<Vec<Tstd_Tuple2_a62a73c8>>) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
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
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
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
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_5dae7524_u(t_3, t_7);
}

pub fn k_std_array_insert_at_1285e1b4_u(mut a0: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a1: Big, mut a2: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_df6ec246_u(t_3, t_7);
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
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_85ba4464_u(t_3, t_7);
}

pub fn k_std_fst_16c2b486(mut a0: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
return a0.f_0.clone();
}

fn k_std_map_empty_c8f857b8__nm_init() -> Tstd_Map_8da33cbf {
let mut t_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a62a73c8>::new());
return Tstd_Map_8da33cbf { f_0: t_0 };
}

pub fn k_std_map_empty_c8f857b8() -> Tstd_Map_8da33cbf {
thread_local! { static __NM_C: Tstd_Map_8da33cbf = k_std_map_empty_c8f857b8__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_d69e4caf(mut a0: Tstd_Map_8da33cbf) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_3eba894e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Option_6a090b69 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut r_7: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
x_0 = k_std_map_search_7aa4ee6e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_d69e4caf(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C1(t_6)) };
} else {
r_7 = Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C0) };
}
return r_7;
}

pub fn k_std_map_insert_254e1cdc_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a3: Arc<Vec<Tstrata_kernel_aggregates_Row>>) -> Tstd_Map_8da33cbf {
let mut x_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_d69e4caf(a1.clone());
x_1 = k_std_map_search_7aa4ee6e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_a62a73c8 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_a62a73c8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1285e1b4_u(x_0, t_8, t_9);
}
return Tstd_Map_8da33cbf { f_0: r_10 };
}

pub fn k_std_map_search_7aa4ee6e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_std_fst_16c2b486(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_1 = k_std_map_entries_d69e4caf(a1);
return k_std_array_bsearch_4d5a2c94_u(a0, t_0, t_1, a2);
}

fn k_std_set_empty_f7be649e__nm_init() -> Tstd_Set_20622254 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Set_20622254 { f_0: t_0 };
}

pub fn k_std_set_empty_f7be649e() -> Tstd_Set_20622254 {
thread_local! { static __NM_C: Tstd_Set_20622254 = k_std_set_empty_f7be649e__nm_init(); }
__NM_C.with(|c| c.clone())
}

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

pub fn k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("group-bound-exceeded");
}

pub fn k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("scan-bound-exceeded");
}

pub fn k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("sum-overflow");
}

pub fn k_strata_kernel_aggregates_dependencies_15d4c558_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_0035ef32 {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut x_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_7: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_14: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_15: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_16: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_18: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_19: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut r_20: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
x_2 = k_std_map_get_44a7418e_u(t_0, t_1, a1);
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_20 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_3.clone());
t_5 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.aggregates.dependencies");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_11 = t_7.f_0.clone();
t_12 = k_strata_types_AggregateId_eq_ff20ac64_u(t_11, a2.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_7)) };
} else {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_15 = r_13;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_15;
t_8 = (t_8).wrapping_add(1u64);
}
x_16 = t_6;
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_19 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a0, v_3, v_17);
r_19 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C1(t_18)) };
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

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Set_ea0251ef {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_2: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_6: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_126: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_128: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_138: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_141: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_143: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_145: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_148: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_149: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_150: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_151: u64 = 0u64;
let mut t_152: u64 = 0u64;
let mut t_154: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_156: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_157: u8 = 0u8;
let mut t_158: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_159: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_160: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_166: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_167: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_168: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_170: u64 = 0u64;
let mut t_171: u64 = 0u64;
let mut t_173: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_175: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_176: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_177: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_178: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_179: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_180: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_181: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
x_0 = a1.f_1.clone();
x_1 = a0.f_1.clone();
x_2 = k_std_set_singleton_d1d78338(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_72d7be2b_u(t_3, x_1, x_0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_181 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
x_6 = v_5.f_2.clone();
x_126 = { let __c0 = x_6.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
t_127 = k_strata_kernel_aggregates_declared_of_bb9a615b(a1.clone());
t_128 = a2.f_2.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_131 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_129 = __f0.clone();
t_130 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_131 = { let mut __t = t_130; let __v = v_129; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_132 = k_std_array_concat_02eb6597_u(t_127, r_131);
t_133 = a2.f_3.clone();
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_134 = __f0.clone();
t_135 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_136 = { let mut __t = t_135; let __v = v_134; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_137 = k_std_array_concat_02eb6597_u(t_132, r_136);
t_138 = a2.f_4.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_141 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_139 = __f0.clone();
t_140 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_141 = { let mut __t = t_140; let __v = v_139; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_142 = k_std_array_concat_02eb6597_u(t_137, r_141);
t_143 = a0.f_6.clone();
t_144 = k_std_map_values_8f64977d(t_143);
t_145 = a1.f_2.clone();
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_148 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_146 = __f0.clone();
t_147 = (&*(x_126.clone()))(v_146);
r_148 = (&*(t_147))(x_2);
}
_ => {
__nm_trap();
}
}
}
t_149 = r_148;
t_151 = 0u64;
t_152 = (t_144.len() as u64);
'l_L_153: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
t_150 = t_144[__nm_ix(t_151)].clone();
t_154 = t_150.f_2.clone();
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_155 = __f0.clone();
r_157 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_155, x_0.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_157 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_157 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_157 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_156 = __f0.clone();
r_157 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_158 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_159 = t_150.f_3.clone();
t_160 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_161 = k_std_set_has_996aac9e_u(t_158, t_159, t_160);
t_162 = ((r_157) & (t_161));
if (t_162) != 0 {
t_163 = t_150.f_4.clone();
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_166 = t_149;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_164 = __f0.clone();
t_165 = (&*(x_126.clone()))(v_164);
r_166 = (&*(t_165))(t_149);
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
} else {
r_167 = t_149;
}
t_149 = r_167;
t_151 = (t_151).wrapping_add(1u64);
}
t_168 = t_149;
t_170 = 0u64;
t_171 = (t_142.len() as u64);
'l_L_172: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
t_169 = t_142[__nm_ix(t_170)].clone();
t_173 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_174 = k_std_map_get_57f6cd71_u(t_173, x_6.clone(), t_169);
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_180 = t_168;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_175 = __f0.clone();
t_176 = v_175.f_6.clone();
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_179 = t_168;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_177 = __f0.clone();
t_178 = (&*(x_126.clone()))(v_177);
r_179 = (&*(t_178))(t_168);
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
}
_ => {
__nm_trap();
}
}
}
t_168 = r_180;
t_170 = (t_170).wrapping_add(1u64);
}
r_181 = t_168;
}
_ => {
__nm_trap();
}
}
}
return r_181;
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(mut cp_125: Tstd_Map_32c06dab, mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> {
let mut slf: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
slf = { let __c0 = cp_125.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
return { let __c0 = a0; let __c1 = cp_125; let __c2 = slf; (Arc::new(move |_a0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(mut cp_9: Tstrata_types_Expr, mut cp_22: Tstd_Map_32c06dab, mut cp_35: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>, mut a0: Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef {
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_19: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_25: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_26: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_27: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_30: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_31: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_38: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_43: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_44: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_51: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_55: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_56: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_60: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_61: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_71: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_72: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_76: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_77: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_89: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_90: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_91: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_92: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_93: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_94: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_99: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_100: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_101: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_102: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_103: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_107: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_108: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_112: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_113: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_114: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_116: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_120: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_121: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_124: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_10 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
t_16 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_14);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_17 = __f0.clone();
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_17)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_19;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_23 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_23 = k_std_map_get_57f6cd71_u(t_21, cp_22, v_20);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_23;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_31 = a0;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
t_26 = k_strata_kernel_types_FieldType_ref_target_01044950(t_25);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_30 = a0;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_29 = v_27.f_0.clone();
r_30 = k_std_set_insert_05310601_u(t_28, a0, t_29);
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_124 = r_31;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_32 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_124 = a0;
}
__nm_Tstrata_types_Expr::C5 => {
r_124 = a0;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_33 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_34 = __f0.clone();
t_36 = (&*(cp_35))(v_34);
r_124 = (&*(t_36))(a0);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_37 = __f0.clone();
t_38 = a0;
t_40 = 0u64;
t_41 = (v_37.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = v_37[__nm_ix(t_40)].clone();
t_43 = (&*(cp_35.clone()))(t_39);
t_38 = (&*(t_43))(t_38);
t_40 = (t_40).wrapping_add(1u64);
}
r_124 = t_38;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_44 = __f0.clone();
t_45 = a0;
t_47 = 0u64;
t_48 = (v_44.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = v_44[__nm_ix(t_47)].clone();
t_50 = (&*(cp_35.clone()))(t_46);
t_45 = (&*(t_50))(t_45);
t_47 = (t_47).wrapping_add(1u64);
}
r_124 = t_45;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
t_54 = (&*(cp_35.clone()))(v_52);
t_55 = (&*(cp_35))(v_53);
t_56 = (&*(t_55))(a0);
r_124 = (&*(t_54))(t_56);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = (&*(cp_35.clone()))(v_57);
t_60 = (&*(cp_35))(v_58);
t_61 = (&*(t_60))(a0);
r_124 = (&*(t_59))(t_61);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_62 = __f0.clone();
t_63 = (&*(cp_35))(v_62);
r_124 = (&*(t_63))(a0);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_64 = __f0.clone();
t_65 = (&*(cp_35))(v_64);
r_124 = (&*(t_65))(a0);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_66 = __f0.clone();
t_67 = (&*(cp_35))(v_66);
r_124 = (&*(t_67))(a0);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = (&*(cp_35.clone()))(v_68);
t_71 = (&*(cp_35))(v_69);
t_72 = (&*(t_71))(a0);
r_124 = (&*(t_70))(t_72);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
t_75 = (&*(cp_35.clone()))(v_73);
t_76 = (&*(cp_35))(v_74);
t_77 = (&*(t_76))(a0);
r_124 = (&*(t_75))(t_77);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_78 = __f0.clone();
t_79 = (&*(cp_35))(v_78);
r_124 = (&*(t_79))(a0);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_80 = __f0.clone();
t_81 = (&*(cp_35))(v_80);
r_124 = (&*(t_81))(a0);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_82 = __f0.clone();
t_83 = (&*(cp_35))(v_82);
r_124 = (&*(t_83))(a0);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
v_87 = __f3.clone();
t_88 = (&*(cp_35.clone()))(v_84);
t_89 = (&*(cp_35.clone()))(v_85);
t_90 = (&*(cp_35.clone()))(v_86);
t_91 = (&*(cp_35))(v_87);
t_92 = (&*(t_91))(a0);
t_93 = (&*(t_90))(t_92);
t_94 = (&*(t_89))(t_93);
r_124 = (&*(t_88))(t_94);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
t_98 = (&*(cp_35.clone()))(v_95);
t_99 = (&*(cp_35.clone()))(v_96);
t_100 = (&*(cp_35))(v_97);
t_101 = (&*(t_100))(a0);
t_102 = (&*(t_99))(t_101);
r_124 = (&*(t_98))(t_102);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
t_106 = (&*(cp_35.clone()))(v_104);
t_107 = (&*(cp_35))(v_105);
t_108 = (&*(t_107))(a0);
r_124 = (&*(t_106))(t_108);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
t_111 = (&*(cp_35.clone()))(v_109);
t_112 = (&*(cp_35))(v_110);
t_113 = (&*(t_112))(a0);
r_124 = (&*(t_111))(t_113);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
t_116 = (&*(cp_35))(v_115);
r_124 = (&*(t_116))(a0);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
t_119 = (&*(cp_35.clone()))(v_117);
t_120 = (&*(cp_35))(v_118);
t_121 = (&*(t_120))(a0);
r_124 = (&*(t_119))(t_121);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_122 = __f0.clone();
t_123 = (&*(cp_35))(v_122);
r_124 = (&*(t_123))(a0);
}
_ => {
__nm_trap();
}
}
}
return r_124;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u(mut a0: Tstrata_types_AggregateDef, mut a1: Arc<Vec<Tstrata_kernel_aggregates_Row>>) -> Tstrata_types_Result_9f885fb7 {
let mut t_0: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: i64 = 0i64;
let mut t_17: Big = Big::default();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: i64 = 0i64;
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_22: Big = Big::default();
let mut r_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: i64 = 0i64;
let mut t_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_33: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut t_53: Big = Big::default();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: i64 = 0i64;
let mut v_56: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_58: Big = Big::default();
let mut r_59: Big = Big::default();
let mut x_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_69: u8 = 0u8;
let mut v_70: i64 = 0i64;
let mut t_71: Big = Big::default();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: i64 = 0i64;
let mut v_74: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_76: Big = Big::default();
let mut r_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_83: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut x_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: i64 = 0i64;
let mut t_92: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_93: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_95: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_96: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut r_100: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_101: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_102: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_103: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut t_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_109: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_110: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_111: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_112: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_113: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_114: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_116: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_117: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_118: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_119: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_120: u64 = 0u64;
let mut t_121: u64 = 0u64;
let mut t_123: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_125: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_126: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_127: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_128: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_129: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_130: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_132: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_133: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_135: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut t_139: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_141: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_142: Tstd_Tuple2_ff752859 = Tstd_Tuple2_ff752859::__nm_zero();
let mut r_143: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut x_144: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_159: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>);
let mut x_160: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_161: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_162: u32 = 0u32;
let mut r_163: Big = Big::default();
let mut x_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut x_169: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_170: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_183: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>);
let mut t_184: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_185: u64 = 0u64;
let mut t_186: u64 = 0u64;
let mut t_188: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut r_189: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_2 = ((__nm_btos(t_1)) as i64);
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_2)) };
t_4 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_3)) };
t_5 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_6 = Tstd_Tuple2_dc06b7c6 { f_0: t_4, f_1: t_5 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_6)) };
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_7 = Big::S(0i64);
t_8 = t_7;
t_10 = 0u64;
t_11 = (a1.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = a1[__nm_ix(t_10)].clone();
t_13 = t_9.f_2.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_23 = t_8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_14 = __f0.clone();
{ let __nm_s = v_14;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_22 = t_8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_15 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_16 = __f0.clone();
t_17 = __nm_bofs(((v_16) as i128));
r_22 = __nm_badd(t_8, t_17);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_18 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_23;
t_10 = (t_10).wrapping_add(1u64);
}
x_24 = t_8;
t_25 = __nm_blit("9223372036854775808");
t_26 = __nm_bneg(t_25);
t_27 = __nm_ble(t_26, x_24.clone());
t_28 = Big::S(9223372036854775807i64);
t_29 = __nm_ble(x_24.clone(), t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
if (((__nm_blt(x_24.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_24.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_31 = ((__nm_btos(x_24)) as i64);
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_31)) };
t_33 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_32)) };
t_34 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_35 = Tstd_Tuple2_dc06b7c6 { f_0: t_33, f_1: t_34 };
r_42 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_35)) };
} else {
t_36 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_37 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_38 = __nm_bdec(x_24);
t_39 = __nm_cat(&*(Arc::<str>::from("a sum of ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" does not fit the type of its field")));
t_41 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_36, t_37, t_40);
r_42 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_41)) };
}
r_189 = r_42;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_43 = Big::S(0i64);
t_44 = t_43;
t_46 = 0u64;
t_47 = (a1.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = a1[__nm_ix(t_46)].clone();
t_49 = t_45.f_2.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_59 = t_44;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_50 = __f0.clone();
{ let __nm_s = v_50;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_58 = t_44;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0.clone();
t_53 = __nm_bofs(((v_52) as i128));
r_58 = __nm_badd(t_44, t_53);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_54 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_55 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_56 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_57 = __f0.clone();
r_58 = t_44;
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_59;
t_46 = (t_46).wrapping_add(1u64);
}
x_60 = t_44;
t_61 = Big::S(0i64);
t_62 = t_61;
t_64 = 0u64;
t_65 = (a1.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = a1[__nm_ix(t_64)].clone();
t_67 = t_63.f_2.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_77 = t_62;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0.clone();
{ let __nm_s = v_68;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_76 = t_62;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_69 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_70 = __f0.clone();
t_71 = Big::S(1i64);
r_76 = __nm_badd(t_62, t_71);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_72 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_73 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_74 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_75 = __f0.clone();
r_76 = t_62;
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
t_62 = r_77;
t_64 = (t_64).wrapping_add(1u64);
}
x_78 = t_62;
t_79 = Big::S(0i64);
t_80 = __nm_beq(x_78.clone(), t_79);
if (t_80) != 0 {
t_81 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_82 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_83 = Tstd_Tuple2_dc06b7c6 { f_0: t_81, f_1: t_82 };
r_100 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_83)) };
} else {
x_84 = k_std_int_div_trunc_aa261f63_u(x_60, x_78);
t_85 = __nm_blit("9223372036854775808");
t_86 = __nm_bneg(t_85);
t_87 = __nm_ble(t_86, x_84.clone());
t_88 = Big::S(9223372036854775807i64);
t_89 = __nm_ble(x_84.clone(), t_88);
t_90 = ((t_87) & (t_89));
if (t_90) != 0 {
if (((__nm_blt(x_84.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_84.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_91 = ((__nm_btos(x_84)) as i64);
t_92 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_91)) };
t_93 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_92)) };
t_94 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_95 = Tstd_Tuple2_dc06b7c6 { f_0: t_93, f_1: t_94 };
r_99 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_95)) };
} else {
t_96 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_97 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_98 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_96, t_97, Arc::<str>::from("an average does not fit the type of its field"));
r_99 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_98)) };
}
r_100 = r_99;
}
r_189 = r_100;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_101 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_102 = t_101;
t_104 = 0u64;
t_105 = (a1.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = a1[__nm_ix(t_104)].clone();
t_107 = t_103.f_2.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_113 = t_102;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_112 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_108)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_types_Value_cmp_bb1e0072_u(v_108.clone(), v_109.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_108)) };
}
__nm_Tstd_Ordering::C1 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_109)) };
}
__nm_Tstd_Ordering::C2 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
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
t_102 = r_113;
t_104 = (t_104).wrapping_add(1u64);
}
x_114 = t_102;
t_115 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_116 = Tstd_Tuple2_dc06b7c6 { f_0: x_114, f_1: t_115 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_116)) };
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_117 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_118 = t_117;
t_120 = 0u64;
t_121 = (a1.len() as u64);
'l_L_122: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_120) >= (t_121)) as u8)) != 0 {
break 'l_L_122;
} else {
}
t_119 = a1[__nm_ix(t_120)].clone();
t_123 = t_119.f_2.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_129 = t_118;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_124 = __f0.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_128 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_types_Value_cmp_bb1e0072_u(v_124.clone(), v_125.clone());
{ let __nm_s = t_126;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_125)) };
}
__nm_Tstd_Ordering::C1 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
__nm_Tstd_Ordering::C2 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
t_118 = r_129;
t_120 = (t_120).wrapping_add(1u64);
}
x_130 = t_118;
t_131 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_132 = Tstd_Tuple2_dc06b7c6 { f_0: x_130, f_1: t_131 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_132)) };
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_133 = Arc::new(Vec::<Tstd_Tuple2_ff752859>::new());
t_134 = t_133;
t_136 = 0u64;
t_137 = (a1.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = a1[__nm_ix(t_136)].clone();
t_139 = t_135.f_2.clone();
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_143 = t_134;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_140 = __f0.clone();
t_141 = t_135.f_0.clone();
t_142 = Tstd_Tuple2_ff752859 { f_0: v_140, f_1: t_141 };
r_143 = { let mut __t = t_134; let __v = t_142; __nm_push("strata.kernel.aggregates.finish", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_134 = r_143;
t_136 = (t_136).wrapping_add(1u64);
}
x_144 = t_134;
t_159 = { let __c0 = a0.f_6.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { k_strata_kernel_aggregates_finish_c05260f7_u_l_145(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>) };
x_160 = k_std_array_sort_9bde1ecb_u(t_159, x_144);
t_161 = a0.f_5.clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_163 = Big::S(1i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_162 = __f0.clone();
r_163 = __nm_bofu(((v_162) as u128));
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = Big::S(0i64);
t_166 = __nm_bofu((((x_160.len() as u64)) as u128));
t_167 = k_std_int_min_dc475d91_u(x_164, t_166);
t_168 = __nm_bofu((((x_160.len() as u64)) as u128));
if (((__nm_blt(t_165.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), Big::S(0i64))) | (((__nm_blt(t_168.clone(), t_165.clone())) | (__nm_blt(__nm_bsub(t_168.clone(), t_165.clone()), t_167.clone())))))))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_169 = __nm_arr_slice("strata.kernel.aggregates.finish", x_160, ((__nm_btos(t_165)) as u64), ((__nm_btos(t_167)) as u64));
t_170 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_183 = { (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { k_strata_kernel_aggregates_finish_c05260f7_u_l_171(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>) };
t_184 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_185 = 0u64;
t_186 = (x_169.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
{ let __v = (&*(t_183.clone()))(x_169[__nm_ix(t_185)].clone()); __nm_push("strata.kernel.aggregates.finish", &mut t_184, __v); }
t_185 = (t_185).wrapping_add(1u64);
}
t_188 = Tstd_Tuple2_dc06b7c6 { f_0: t_170, f_1: t_184 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_188)) };
}
_ => {
__nm_trap();
}
}
}
return r_189;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_145(mut cp_158: u8, mut a0: Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_158; (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstd_Ordering { k_strata_kernel_aggregates_finish_c05260f7_u_l_146(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_146(mut cp_147: Tstd_Tuple2_ff752859, mut cp_151: u8, mut a0: Tstd_Tuple2_ff752859) -> Tstd_Ordering {
let mut t_148: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_149: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_150: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_152: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_153: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut x_154: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_155: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_156: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_157: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_148 = cp_147.f_0.clone();
t_149 = a0.f_0.clone();
x_150 = k_strata_types_Value_cmp_bb1e0072_u(t_148, t_149);
if (cp_151) != 0 {
{ let __nm_s = x_150;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
__nm_Tstd_Ordering::C1 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
} else {
r_153 = x_150;
}
x_154 = r_153;
{ let __nm_s = x_154;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_157 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_155 = cp_147.f_1.clone();
t_156 = a0.f_1.clone();
r_157 = k_strata_types_RecordId_cmp_56318dd7_u(t_155, t_156);
}
__nm_Tstd_Ordering::C2 => {
r_157 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_157;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_171(mut a0: Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap {
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_178: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_179: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_180: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_181: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_182: Arc<str> = Arc::<str>::from("");
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = a0.f_1.clone();
t_176 = k_strata_kernel_json_types_RecordId_5bd2d2d8(t_175);
t_177 = k_std_map_insert_a965dc39_u(t_173, t_174, Arc::<str>::from("id"), t_176);
t_178 = a0.f_0.clone();
t_179 = k_strata_kernel_aggregates_plain_ea276c16(t_178);
t_180 = k_std_map_insert_a965dc39_u(t_172, t_177, Arc::<str>::from("value"), t_179);
t_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_180)) };
t_182 = k_strata_kernel_json_text_9f83c7e0(t_181);
return Tstrata_types_ValueMap { f_0: t_182 };
}

pub fn k_strata_kernel_aggregates_group_value_2dc3309f_u(mut a0: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a1: Big) -> Tstd_Option_c822ccc5 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a1.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.group_value", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a1)) as u64))].clone();
t_4 = x_3.f_0.clone();
t_5 = (((t_4) == (0u8)) as u8);
if (t_5) != 0 {
t_6 = x_3.f_1.clone();
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_8 = r_7;
} else {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
return r_8;
}

pub fn k_strata_kernel_aggregates_matches_0beed152_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
if (x_7) != 0 {
r_16 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
} else {
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_8 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_types_Value_eq_f48447d0(a1);
r_15 = k_std_array_any_8ead2542_u(t_14, v_13);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_aggregates_plain_ea276c16(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_14: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofs(((v_1) as i128));
t_3 = __nm_bdec(t_2);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_3)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_4)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
t_6 = __nm_bofs(((v_5) as i128));
t_7 = __nm_bdec(t_6);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_7)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
t_10 = __nm_bofu(((t_9) as u128));
t_11 = __nm_bdec(t_10);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_11)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_aggregates_plain_ea276c16(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_14 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_15 = 0u64;
t_16 = (v_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.aggregates.plain");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(v_12[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.aggregates.plain", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_14)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_14: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_16: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_21: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_24: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_32: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_33: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_38: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_39: u8 = 0u8;
let mut r_40: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_41: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_42: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_51: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_52: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut r_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_79: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_80: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_85: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_86: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_102: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_105: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_109: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_112: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_114: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_115: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_117: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_119: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_120: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_124: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_126: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_127: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_128: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_129: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_130: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut v_135: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_136: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_137: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_138: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_139: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_146: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_147: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_148: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_150: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_151: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_153: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_154: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_155: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_156: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_157: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_158: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_159: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_160: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_161: u32 = 0u32;
let mut t_162: Big = Big::default();
let mut t_163: u32 = 0u32;
let mut t_164: Big = Big::default();
let mut t_165: u8 = 0u8;
let mut t_166: u32 = 0u32;
let mut t_167: u32 = 0u32;
let mut r_168: Big = Big::default();
let mut x_169: Big = Big::default();
let mut t_170: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_171: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_173: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_174: u32 = 0u32;
let mut t_175: u32 = 0u32;
let mut t_176: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_177: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_178: u32 = 0u32;
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: u8 = 0u8;
let mut t_182: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: u32 = 0u32;
let mut t_196: Big = Big::default();
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_201: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_202: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_203: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_204: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_205: u32 = 0u32;
let mut t_206: u32 = 0u32;
let mut t_207: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_208: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_209: u32 = 0u32;
let mut t_210: Big = Big::default();
let mut t_211: Big = Big::default();
let mut t_212: u8 = 0u8;
let mut t_213: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: u32 = 0u32;
let mut t_227: Big = Big::default();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_231: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_232: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_233: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_235: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_238: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_239: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_240: u64 = 0u64;
let mut t_241: u64 = 0u64;
let mut v_243: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_244: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_245: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_246: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_249: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_250: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_251: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_252: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_253: u32 = 0u32;
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: u8 = 0u8;
let mut t_257: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Big = Big::default();
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: u32 = 0u32;
let mut t_274: Big = Big::default();
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_283: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_284: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_285: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_286: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_287: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_288: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_289: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_647: Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>> = (Arc::new(|_p0: Big| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>>);
let mut t_648: Big = Big::default();
let mut t_649: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut t_650: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_651: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_652: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_653: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_654: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_655: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_656: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_657: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_658: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_659: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_660: Arc<str> = Arc::<str>::from("");
let mut t_661: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_662: Arc<str> = Arc::<str>::from("");
let mut t_663: Arc<str> = Arc::<str>::from("");
let mut t_664: Arc<str> = Arc::<str>::from("");
let mut t_665: Arc<str> = Arc::<str>::from("");
let mut t_666: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_667: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_668: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_669: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_670: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_671: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_672: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_673: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_674: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a2.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, Arc::<str>::from("snapshot is of another tenant"));
r_674 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_5)) };
} else {
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_673 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
if (t_12) != 0 {
t_13 = a0.f_2.clone();
x_14 = Tstrata_kernel_rules_Lookup { f_0: v_9.clone(), f_1: t_13 };
x_15 = v_9.f_5.clone();
x_16 = a1.f_0.clone();
x_17 = a2.f_1.clone();
x_18 = a2.f_3.clone();
x_19 = a1.f_2.clone();
t_20 = a2.f_1.clone();
x_21 = k_strata_kernel_rules_roles_of_b70b3808_u(v_9.clone(), t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_23 = x_15.f_8.clone();
t_24 = k_std_map_get_44a7418e_u(t_22, t_23, x_16.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_26 = x_16.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_26));
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_27);
r_669 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_28)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_29.clone());
t_31 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_37 = t_33.f_0.clone();
t_38 = a1.f_1.clone();
t_39 = k_strata_types_AggregateId_eq_ff20ac64_u(t_37, t_38);
if (t_39) != 0 {
r_40 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_33)) };
} else {
r_40 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_42 = r_40;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_42;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_44 = x_16.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" declares no aggregate ")));
t_47 = a1.f_1.clone();
t_48 = t_47.f_0.clone();
t_49 = __nm_cat(&*(t_46), &*(t_48));
t_50 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_49);
r_668 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_50)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_51 = __f0.clone();
t_52 = a1.f_2.clone();
t_53 = k_std_map_keys_28cb092c(t_52);
t_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = v_29.f_3.clone();
t_62 = k_std_set_has_d3ea80de_u(t_60, t_61, t_56.clone());
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
r_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
} else {
r_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_66 = r_64;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_55;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_66;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_67 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_68 = x_15.f_1.clone();
t_69 = v_29.f_1.clone();
t_70 = k_std_map_get_72d7be2b_u(t_67, t_68, t_69);
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_71 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_72 = v_29.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_73));
t_75 = k_strata_kernel_intent_DomainError_new_996df661_u(t_71, t_74);
r_659 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_75)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_76 = __f0.clone();
t_77 = a1.f_3.clone();
t_78 = k_std_map_keys_4df52101(t_77);
t_79 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_85 = k_strata_types_FieldId_eq_929a38f5(t_81.clone());
t_86 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_29.clone());
t_87 = k_std_array_any_5fb98682_u(t_85, t_86);
t_88 = ((t_87) ^ (1u8));
if (t_88) != 0 {
t_89 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_90 = x_16.f_0.clone();
t_91 = __nm_cat(&*(Arc::<str>::from("aggregate-filter:")), &*(t_90));
t_92 = __nm_cat(&*(t_91), &*(Arc::<str>::from(".")));
t_93 = t_81.f_0.clone();
t_94 = __nm_cat(&*(t_92), &*(t_93));
t_95 = x_16.f_0.clone();
t_96 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" does not declare ")));
t_98 = t_81.f_0.clone();
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" as a field to filter on")));
t_101 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_89, t_94, t_100);
r_102 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_101)) };
} else {
r_102 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_104 = r_102;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_103 = __f0.clone();
r_104 = t_80;
}
_ => {
__nm_trap();
}
}
}
t_80 = r_104;
t_82 = (t_82).wrapping_add(1u64);
}
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_105 = k_strata_kernel_summary_answer_94a35133_u(a0, a1.clone(), a2);
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_a43afa2c::C0 => {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = a1.f_3.clone();
t_108 = k_std_map_keys_4df52101(t_107);
t_109 = v_51.f_2.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_112 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_110 = __f0.clone();
t_111 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_112 = { let mut __t = t_111; let __v = v_110; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_113 = k_std_array_concat_02eb6597_u(t_108, r_112);
t_114 = v_51.f_3.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_117 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_115 = __f0.clone();
t_116 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_117 = { let mut __t = t_116; let __v = v_115; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_std_array_concat_02eb6597_u(t_113, r_117);
t_119 = v_51.f_4.clone();
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_122 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_120 = __f0.clone();
t_121 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_122 = { let mut __t = t_121; let __v = v_120; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_123 = k_std_array_concat_02eb6597_u(t_118, r_122);
t_124 = k_std_set_of_array_9490bc44_u(t_106, t_123);
t_125 = k_std_set_elements_78e553b6(t_124);
t_126 = k_std_map_empty_7d07b3a5();
t_127 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_128 = Tstd_Tuple2_a62a8eea { f_0: t_126, f_1: t_127 };
t_129 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_128)) };
t_130 = t_129;
t_132 = 0u64;
t_133 = (t_125.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_125[__nm_ix(t_132)].clone();
{ let __nm_s = t_130.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_135 = __f0.clone();
t_136 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_137 = v_76.f_2.clone();
t_138 = k_std_map_get_57f6cd71_u(t_136, t_137, t_131.clone());
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_139 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_140 = v_76.f_0.clone();
t_141 = t_140.f_0.clone();
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" has no field ")));
t_143 = t_131.f_0.clone();
t_144 = __nm_cat(&*(t_142), &*(t_143));
t_145 = k_strata_kernel_intent_DomainError_new_996df661_u(t_139, t_144);
r_157 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_145)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_146 = __f0.clone();
x_147 = v_146.f_2.clone();
x_148 = v_146.f_6.clone();
t_149 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_150 = v_135.f_0.clone();
t_151 = k_std_map_insert_2ccd6ed1_u(t_149, t_150, t_131.clone(), x_147);
{ let __nm_s = x_148;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_155 = v_135.f_1.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_152 = __f0.clone();
t_153 = v_135.f_1.clone();
t_154 = Tstd_Tuple2_a2ca5eaf { f_0: t_131, f_1: v_152 };
r_155 = { let mut __t = t_153; let __v = t_154; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_156 = Tstd_Tuple2_a62a8eea { f_0: t_151, f_1: r_155 };
r_157 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_156)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_158 = __f0.clone();
r_159 = t_130;
}
_ => {
__nm_trap();
}
}
}
t_130 = r_159;
t_132 = (t_132).wrapping_add(1u64);
}
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_160 = __f0.clone();
t_161 = v_51.f_7.clone();
t_162 = __nm_bofu(((t_161) as u128));
t_163 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_164 = __nm_bofu(((t_163) as u128));
t_165 = __nm_blt(t_162, t_164);
if (t_165) != 0 {
t_166 = v_51.f_7.clone();
r_168 = __nm_bofu(((t_166) as u128));
} else {
t_167 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_168 = __nm_bofu(((t_167) as u128));
}
x_169 = r_168;
t_170 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_17.clone())) };
t_171 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_15.clone(), v_29.clone(), x_19.clone(), t_170);
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_172 = v_29.f_1.clone();
t_173 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_174 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_175 = (t_174).wrapping_add(1u32);
t_176 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_14.clone(), t_172, t_173, t_175);
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_177 = __f0.clone();
t_178 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_179 = __nm_bofu(((t_178) as u128));
t_180 = __nm_bofu((((v_177.len() as u64)) as u128));
t_181 = __nm_blt(t_179, t_180);
if (t_181) != 0 {
t_182 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_183 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_184 = v_51.f_0.clone();
t_185 = t_184.f_0.clone();
t_186 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(" of query ")));
t_188 = x_16.f_0.clone();
t_189 = __nm_cat(&*(t_187), &*(t_188));
t_190 = __nm_cat(&*(t_189), &*(Arc::<str>::from(" reads ")));
t_191 = v_29.f_1.clone();
t_192 = t_191.f_0.clone();
t_193 = __nm_cat(&*(t_190), &*(t_192));
t_194 = __nm_cat(&*(t_193), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_195 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_196 = __nm_bofu(((t_195) as u128));
t_197 = __nm_bdec(t_196);
t_198 = __nm_cat(&*(t_194), &*(t_197));
t_199 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_182, t_183, t_198);
r_200 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_199)) };
} else {
r_200 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_177)) };
}
r_202 = r_200;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_201 = __f0.clone();
r_202 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_201)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_202;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_203 = v_29.f_1.clone();
t_204 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_205 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_206 = (t_205).wrapping_add(1u32);
t_207 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_14.clone(), t_203, t_204, t_206);
{ let __nm_s = t_207;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_210 = __nm_bofu(((t_209) as u128));
t_211 = __nm_bofu((((v_208.len() as u64)) as u128));
t_212 = __nm_blt(t_210, t_211);
if (t_212) != 0 {
t_213 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_214 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_215 = v_51.f_0.clone();
t_216 = t_215.f_0.clone();
t_217 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_216));
t_218 = __nm_cat(&*(t_217), &*(Arc::<str>::from(" of query ")));
t_219 = x_16.f_0.clone();
t_220 = __nm_cat(&*(t_218), &*(t_219));
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" reads ")));
t_222 = v_29.f_1.clone();
t_223 = t_222.f_0.clone();
t_224 = __nm_cat(&*(t_221), &*(t_223));
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_226 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_227 = __nm_bofu(((t_226) as u128));
t_228 = __nm_bdec(t_227);
t_229 = __nm_cat(&*(t_225), &*(t_228));
t_230 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_213, t_214, t_229);
r_231 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_230)) };
} else {
r_231 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_208)) };
}
r_233 = r_231;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_232 = __f0.clone();
r_233 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_232)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_233;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_234 = __f0.clone();
v_235 = __f1.clone();
t_236 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_236)) };
t_238 = t_237;
t_240 = 0u64;
t_241 = (v_235.len() as u64);
'l_L_242: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_240) >= (t_241)) as u8)) != 0 {
break 'l_L_242;
} else {
}
t_239 = v_235[__nm_ix(t_240)].clone();
{ let __nm_s = t_238.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_243 = __f0.clone();
t_244 = v_29.f_1.clone();
t_245 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_14.clone(), t_244, v_234.clone(), t_239);
{ let __nm_s = t_245;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_246 = __f0.clone();
t_247 = k_std_array_concat_4edfa6b5_u(v_243, v_246);
r_249 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_247)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_248 = __f0.clone();
r_249 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_250 = __f0.clone();
r_251 = t_238;
}
_ => {
__nm_trap();
}
}
}
t_238 = r_251;
t_240 = (t_240).wrapping_add(1u64);
}
{ let __nm_s = t_238;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_252 = __f0.clone();
t_253 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_254 = __nm_bofu(((t_253) as u128));
t_255 = __nm_bofu((((v_252.len() as u64)) as u128));
t_256 = __nm_blt(t_254, t_255);
if (t_256) != 0 {
t_257 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_258 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_259 = v_51.f_0.clone();
t_260 = t_259.f_0.clone();
t_261 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_260));
t_262 = __nm_cat(&*(t_261), &*(Arc::<str>::from(" of query ")));
t_263 = x_16.f_0.clone();
t_264 = __nm_cat(&*(t_262), &*(t_263));
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" matches ")));
t_266 = __nm_bofu((((v_252.len() as u64)) as u128));
t_267 = __nm_bdec(t_266);
t_268 = __nm_cat(&*(t_265), &*(t_267));
t_269 = __nm_cat(&*(t_268), &*(Arc::<str>::from(" records through the index of ")));
t_270 = v_234.f_0.clone();
t_271 = __nm_cat(&*(t_269), &*(t_270));
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(", more than the scan window of ")));
t_273 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_274 = __nm_bofu(((t_273) as u128));
t_275 = __nm_bdec(t_274);
t_276 = __nm_cat(&*(t_272), &*(t_275));
t_277 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_257, t_258, t_276);
r_285 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_277)) };
} else {
t_283 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_u_l_278(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_284 = k_std_array_sort_35bf9234_u(t_283, v_252);
r_285 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_284)) };
}
r_287 = r_285;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_286 = __f0.clone();
r_287 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_286)) };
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
{ let __nm_s = r_288;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_289 = __f0.clone();
t_647 = { let __c0 = v_289; let __c1 = x_14; let __c2 = x_17; let __c3 = x_18; let __c4 = v_29; let __c5 = a1; let __c6 = x_21; let __c7 = v_160.f_1.clone(); let __c8 = x_19; let __c9 = x_169; let __c10 = v_51; let __c11 = x_16; let __c12 = v_160.f_0.clone(); let __c13 = x_15; let __c14 = v_9; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_u_l_290(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), __c11.clone(), __c12.clone(), __c13.clone(), __c14.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>>) };
t_648 = Big::S(0i64);
t_649 = (&*(t_647))(t_648);
t_650 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_652 = (&*(t_649))(t_650);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_651 = __f0.clone();
r_652 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_651)) };
}
_ => {
__nm_trap();
}
}
}
r_654 = r_652;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_653 = __f0.clone();
r_654 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_653)) };
}
_ => {
__nm_trap();
}
}
}
r_656 = r_654;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_655 = __f0.clone();
r_656 = v_655;
}
_ => {
__nm_trap();
}
}
}
r_658 = r_656;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_657 = __f0.clone();
r_658 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_657)) };
}
_ => {
__nm_trap();
}
}
}
r_659 = r_658;
}
_ => {
__nm_trap();
}
}
}
r_667 = r_659;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_660 = __f0.clone();
t_661 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_662 = x_16.f_0.clone();
t_663 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_662));
t_664 = __nm_cat(&*(t_663), &*(Arc::<str>::from(" has no parameter ")));
t_665 = __nm_cat(&*(t_664), &*(v_660));
t_666 = k_strata_kernel_intent_DomainError_new_996df661_u(t_661, t_665);
r_667 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_666)) };
}
_ => {
__nm_trap();
}
}
}
r_668 = r_667;
}
_ => {
__nm_trap();
}
}
}
r_669 = r_668;
}
_ => {
__nm_trap();
}
}
}
r_672 = r_669;
} else {
t_670 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_671 = k_strata_kernel_intent_DomainError_new_996df661_u(t_670, Arc::<str>::from("no such tenant"));
r_672 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_671)) };
}
r_673 = r_672;
}
_ => {
__nm_trap();
}
}
}
r_674 = r_673;
}
return r_674;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_278(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_u_l_279(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_279(mut cp_280: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_281: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_282: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_281 = cp_280.f_0.clone();
t_282 = a0.f_0.clone();
return k_strata_types_RecordId_cmp_56318dd7_u(t_281, t_282);
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_290(mut cp_632: Arc<Vec<Tstrata_types_Record>>, mut cp_633: Tstrata_kernel_rules_Lookup, mut cp_634: Tstrata_types_Principal, mut cp_635: Tstrata_types_Timestamp, mut cp_636: Tstrata_types_QueryDef, mut cp_637: Tstrata_types_AggregateRequest, mut cp_638: Tstd_Set_a4e5261e, mut cp_639: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut cp_640: Tstd_Map_7ba94ddd, mut cp_641: Big, mut cp_642: Tstrata_types_AggregateDef, mut cp_643: Tstrata_types_QueryId, mut cp_644: Tstd_Map_a09e0c29, mut cp_645: Tstrata_types_TenantSchema, mut cp_646: Tstrata_types_TenantState, mut a0: Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> {
let mut slf: Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>> = (Arc::new(|_p0: Big| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>>);
slf = { let __c0 = cp_632.clone(); let __c1 = cp_633.clone(); let __c2 = cp_634.clone(); let __c3 = cp_635.clone(); let __c4 = cp_636.clone(); let __c5 = cp_637.clone(); let __c6 = cp_638.clone(); let __c7 = cp_639.clone(); let __c8 = cp_640.clone(); let __c9 = cp_641.clone(); let __c10 = cp_642.clone(); let __c11 = cp_643.clone(); let __c12 = cp_644.clone(); let __c13 = cp_645.clone(); let __c14 = cp_646.clone(); (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_u_l_290(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), __c11.clone(), __c12.clone(), __c13.clone(), __c14.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>>) };
return { let __c0 = a0; let __c1 = cp_632; let __c2 = cp_633; let __c3 = cp_634; let __c4 = cp_635; let __c5 = cp_636; let __c6 = cp_637; let __c7 = slf; let __c8 = cp_638; let __c9 = cp_639; let __c10 = cp_640; let __c11 = cp_641; let __c12 = cp_642; let __c13 = cp_643; let __c14 = cp_644; let __c15 = cp_645; let __c16 = cp_646; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_u_l_291(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), __c11.clone(), __c12.clone(), __c13.clone(), __c14.clone(), __c15.clone(), __c16.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_291(mut cp_292: Big, mut cp_293: Arc<Vec<Tstrata_types_Record>>, mut cp_298: Tstrata_kernel_rules_Lookup, mut cp_299: Tstrata_types_Principal, mut cp_300: Tstrata_types_Timestamp, mut cp_303: Tstrata_types_QueryDef, mut cp_311: Tstrata_types_AggregateRequest, mut cp_317: Arc<dyn Fn(Big) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>>, mut cp_326: Tstd_Set_a4e5261e, mut cp_329: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut cp_369: Tstd_Map_7ba94ddd, mut cp_449: Big, mut cp_454: Tstrata_types_AggregateDef, mut cp_459: Tstrata_types_QueryId, mut cp_489: Tstd_Map_a09e0c29, mut cp_534: Tstrata_types_TenantSchema, mut cp_536: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24 {
let mut t_294: Big = Big::default();
let mut t_295: u8 = 0u8;
let mut t_296: Big = Big::default();
let mut x_297: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_301: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_302: u8 = 0u8;
let mut t_304: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_310: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_312: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_313: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_314: u8 = 0u8;
let mut v_315: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_316: u8 = 0u8;
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut t_321: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_322: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_323: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_324: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_325: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_327: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_328: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_330: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_331: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_332: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_333: u64 = 0u64;
let mut t_334: u64 = 0u64;
let mut v_336: u8 = 0u8;
let mut t_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_338: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_339: u8 = 0u8;
let mut v_340: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_341: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_342: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_343: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_344: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_345: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_346: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_347: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_348: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_349: u8 = 0u8;
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut t_352: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut t_353: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_354: Big = Big::default();
let mut t_355: Big = Big::default();
let mut t_356: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_357: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_358: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_359: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_360: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_364: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_365: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_366: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_367: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_368: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_370: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_371: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_372: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_373: u8 = 0u8;
let mut t_379: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_380: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_381: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_382: u8 = 0u8;
let mut v_383: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_384: u8 = 0u8;
let mut t_385: Big = Big::default();
let mut t_386: Big = Big::default();
let mut t_387: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut t_388: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_389: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_390: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_391: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_392: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_393: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_394: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_395: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_396: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_397: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_398: u64 = 0u64;
let mut t_399: u64 = 0u64;
let mut v_401: u8 = 0u8;
let mut t_402: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_403: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_404: u8 = 0u8;
let mut v_405: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_406: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_407: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_408: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_409: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_410: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_411: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_412: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_413: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_414: u8 = 0u8;
let mut t_415: Big = Big::default();
let mut t_416: Big = Big::default();
let mut t_417: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut t_418: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_419: Big = Big::default();
let mut t_420: Big = Big::default();
let mut t_421: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_422: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_423: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_424: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_425: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_426: Big = Big::default();
let mut t_427: Big = Big::default();
let mut t_428: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_429: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_430: Big = Big::default();
let mut t_431: Big = Big::default();
let mut t_432: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_433: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_434: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_435: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_436: Big = Big::default();
let mut t_437: Big = Big::default();
let mut t_438: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut v_439: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_440: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_441: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_442: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_443: Big = Big::default();
let mut t_444: Big = Big::default();
let mut t_445: Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Record>>| -> Tstrata_types_Result_3a3c1d24 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24>);
let mut r_446: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_447: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_448: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_450: Big = Big::default();
let mut t_451: u8 = 0u8;
let mut t_452: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_453: Arc<str> = Arc::<str>::from("");
let mut t_455: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_490: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>);
let mut t_491: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_492: u64 = 0u64;
let mut t_493: u64 = 0u64;
let mut x_495: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_496: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_497: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_498: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_499: u8 = 0u8;
let mut v_500: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_501: u8 = 0u8;
let mut t_502: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_503: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_504: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_505: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_506: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_507: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_508: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_509: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut x_510: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_511: Big = Big::default();
let mut t_512: Big = Big::default();
let mut t_513: u8 = 0u8;
let mut t_514: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_515: Arc<str> = Arc::<str>::from("");
let mut t_516: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_517: Arc<str> = Arc::<str>::from("");
let mut t_518: Arc<str> = Arc::<str>::from("");
let mut t_519: Arc<str> = Arc::<str>::from("");
let mut t_520: Arc<str> = Arc::<str>::from("");
let mut t_521: Arc<str> = Arc::<str>::from("");
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Big = Big::default();
let mut t_524: Arc<str> = Arc::<str>::from("");
let mut t_525: Arc<str> = Arc::<str>::from("");
let mut t_526: Arc<str> = Arc::<str>::from("");
let mut t_527: Big = Big::default();
let mut t_528: Arc<str> = Arc::<str>::from("");
let mut t_529: Arc<str> = Arc::<str>::from("");
let mut t_530: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_531: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_532: Big = Big::default();
let mut t_533: u32 = 0u32;
let mut t_535: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_537: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_538: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_539: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_540: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_541: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_542: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_543: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_544: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_545: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_546: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_547: u64 = 0u64;
let mut t_548: u64 = 0u64;
let mut t_550: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>> = Arc::new(Vec::new());
let mut t_551: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_552: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_553: u64 = 0u64;
let mut t_554: u64 = 0u64;
let mut t_556: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_557: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_558: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_559: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_560: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_561: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_562: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_563: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_564: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_565: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_566: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
let mut v_567: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut r_568: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_569: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_570: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_571: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_572: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_573: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_574: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_575: u64 = 0u64;
let mut t_576: u64 = 0u64;
let mut v_578: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_579: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_580: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_581: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_582: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_583: Big = Big::default();
let mut t_584: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_585: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_586: Big = Big::default();
let mut t_587: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_588: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_589: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_590: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_591: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_592: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_593: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_594: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_595: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_596: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut x_597: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_598: Big = Big::default();
let mut t_599: Big = Big::default();
let mut t_600: u8 = 0u8;
let mut t_601: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_602: Arc<str> = Arc::<str>::from("");
let mut t_603: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_604: Arc<str> = Arc::<str>::from("");
let mut t_605: Arc<str> = Arc::<str>::from("");
let mut t_606: Arc<str> = Arc::<str>::from("");
let mut t_607: Arc<str> = Arc::<str>::from("");
let mut t_608: Arc<str> = Arc::<str>::from("");
let mut t_609: Arc<str> = Arc::<str>::from("");
let mut t_610: Big = Big::default();
let mut t_611: Arc<str> = Arc::<str>::from("");
let mut t_612: Arc<str> = Arc::<str>::from("");
let mut t_613: Arc<str> = Arc::<str>::from("");
let mut t_614: Big = Big::default();
let mut t_615: Arc<str> = Arc::<str>::from("");
let mut t_616: Arc<str> = Arc::<str>::from("");
let mut t_617: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_618: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_619: Big = Big::default();
let mut t_620: u32 = 0u32;
let mut t_621: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_622: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_623: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_624: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_625: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_626: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_627: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_628: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_629: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_630: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_631: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_294 = __nm_bofu((((cp_293.len() as u64)) as u128));
t_295 = __nm_blt(cp_292.clone(), t_294);
if (t_295) != 0 {
t_296 = __nm_bofu((((cp_293.len() as u64)) as u128));
if (((__nm_blt(cp_292.clone(), Big::S(0i64))) | (__nm_ble(t_296, cp_292.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_297 = cp_293[__nm_ix(((__nm_btos(cp_292.clone())) as u64))].clone();
t_301 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_298.clone(), cp_299.clone(), x_297.clone(), cp_300.clone());
{ let __nm_s = t_301;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_302 = __f0.clone();
if (v_302) != 0 {
t_304 = cp_303.f_2.clone();
{ let __nm_s = t_304;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_310 = { let __c0 = x_297.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_aae142fb_u_l_305(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_312 = cp_311.f_3.clone();
t_313 = k_std_map_entries_53c3aff2(t_312);
t_314 = k_std_array_all_ed145705_u(t_310, t_313);
if (t_314) != 0 {
{ let __nm_s = cp_299.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_316 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_316 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_315 = __f0.clone();
r_316 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_316) != 0 {
t_318 = Big::S(1i64);
t_319 = __nm_badd(cp_292, t_318);
t_320 = (&*(cp_317))(t_319);
t_321 = { let mut __t = a0; let __v = x_297; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
r_360 = (&*(t_320))(t_321);
} else {
t_322 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_323 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_324 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_325 = k_std_map_empty_a5915e25();
t_327 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_298)) };
x_328 = Tstrata_kernel_expr_Env { f_0: t_322, f_1: t_323, f_2: t_324, f_3: t_325, f_4: cp_300, f_5: cp_299, f_6: cp_326, f_7: t_327 };
t_330 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
t_331 = t_330;
t_333 = 0u64;
t_334 = (cp_329.len() as u64);
'l_L_335: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_333) >= (t_334)) as u8)) != 0 {
break 'l_L_335;
} else {
}
t_332 = cp_329[__nm_ix(t_333)].clone();
{ let __nm_s = t_331.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_336 = __f0.clone();
if (v_336) != 0 {
t_337 = t_332.f_1.clone();
t_338 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_337, x_328.clone());
{ let __nm_s = t_338;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_339 = __f0.clone();
r_345 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_339)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_340 = __f0.clone();
t_341 = t_332.f_1.clone();
t_342 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_341, x_328.clone());
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_344 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_343 = __f0.clone();
r_344 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_343)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_344;
}
_ => {
__nm_trap();
}
}
}
r_346 = r_345;
} else {
r_346 = t_331;
}
r_348 = r_346;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_347 = __f0.clone();
r_348 = t_331;
}
_ => {
__nm_trap();
}
}
}
t_331 = r_348;
t_333 = (t_333).wrapping_add(1u64);
}
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_349 = __f0.clone();
if (v_349) != 0 {
t_350 = Big::S(1i64);
t_351 = __nm_badd(cp_292, t_350);
t_352 = (&*(cp_317))(t_351);
t_353 = { let mut __t = a0; let __v = x_297; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
r_357 = (&*(t_352))(t_353);
} else {
t_354 = Big::S(1i64);
t_355 = __nm_badd(cp_292, t_354);
t_356 = (&*(cp_317))(t_355);
r_357 = (&*(t_356))(a0);
}
r_359 = r_357;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_358 = __f0.clone();
r_359 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_358)) };
}
_ => {
__nm_trap();
}
}
}
r_360 = r_359;
}
r_364 = r_360;
} else {
t_361 = Big::S(1i64);
t_362 = __nm_badd(cp_292, t_361);
t_363 = (&*(cp_317))(t_362);
r_364 = (&*(t_363))(a0);
}
r_442 = r_364;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_365 = __f0.clone();
t_366 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_367 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_368 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_370 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_298.clone())) };
x_371 = Tstrata_kernel_expr_Env { f_0: t_366, f_1: t_367, f_2: t_368, f_3: cp_369, f_4: cp_300.clone(), f_5: cp_299.clone(), f_6: cp_326.clone(), f_7: t_370 };
t_372 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_365.clone(), x_371.clone());
{ let __nm_s = t_372;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_373 = __f0.clone();
if (v_373) != 0 {
t_379 = { let __c0 = x_297.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_aae142fb_u_l_374(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_380 = cp_311.f_3.clone();
t_381 = k_std_map_entries_53c3aff2(t_380);
t_382 = k_std_array_all_ed145705_u(t_379, t_381);
if (t_382) != 0 {
{ let __nm_s = cp_299.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_384 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_384 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_383 = __f0.clone();
r_384 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_384) != 0 {
t_385 = Big::S(1i64);
t_386 = __nm_badd(cp_292, t_385);
t_387 = (&*(cp_317))(t_386);
t_388 = { let mut __t = a0; let __v = x_297; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
r_425 = (&*(t_387))(t_388);
} else {
t_389 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_390 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_391 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_297.clone())) };
t_392 = k_std_map_empty_a5915e25();
t_393 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_298)) };
x_394 = Tstrata_kernel_expr_Env { f_0: t_389, f_1: t_390, f_2: t_391, f_3: t_392, f_4: cp_300, f_5: cp_299, f_6: cp_326, f_7: t_393 };
t_395 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
t_396 = t_395;
t_398 = 0u64;
t_399 = (cp_329.len() as u64);
'l_L_400: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_398) >= (t_399)) as u8)) != 0 {
break 'l_L_400;
} else {
}
t_397 = cp_329[__nm_ix(t_398)].clone();
{ let __nm_s = t_396.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_401 = __f0.clone();
if (v_401) != 0 {
t_402 = t_397.f_1.clone();
t_403 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_402, x_394.clone());
{ let __nm_s = t_403;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_404 = __f0.clone();
r_410 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_404)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_405 = __f0.clone();
t_406 = t_397.f_1.clone();
t_407 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_406, x_394.clone());
{ let __nm_s = t_407;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_409 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_408 = __f0.clone();
r_409 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_408)) };
}
_ => {
__nm_trap();
}
}
}
r_410 = r_409;
}
_ => {
__nm_trap();
}
}
}
r_411 = r_410;
} else {
r_411 = t_396;
}
r_413 = r_411;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_412 = __f0.clone();
r_413 = t_396;
}
_ => {
__nm_trap();
}
}
}
t_396 = r_413;
t_398 = (t_398).wrapping_add(1u64);
}
{ let __nm_s = t_396;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_414 = __f0.clone();
if (v_414) != 0 {
t_415 = Big::S(1i64);
t_416 = __nm_badd(cp_292, t_415);
t_417 = (&*(cp_317))(t_416);
t_418 = { let mut __t = a0; let __v = x_297; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
r_422 = (&*(t_417))(t_418);
} else {
t_419 = Big::S(1i64);
t_420 = __nm_badd(cp_292, t_419);
t_421 = (&*(cp_317))(t_420);
r_422 = (&*(t_421))(a0);
}
r_424 = r_422;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_423 = __f0.clone();
r_424 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_423)) };
}
_ => {
__nm_trap();
}
}
}
r_425 = r_424;
}
r_429 = r_425;
} else {
t_426 = Big::S(1i64);
t_427 = __nm_badd(cp_292, t_426);
t_428 = (&*(cp_317))(t_427);
r_429 = (&*(t_428))(a0);
}
r_433 = r_429;
} else {
t_430 = Big::S(1i64);
t_431 = __nm_badd(cp_292, t_430);
t_432 = (&*(cp_317))(t_431);
r_433 = (&*(t_432))(a0);
}
r_441 = r_433;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_434 = __f0.clone();
t_435 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_365, x_371);
{ let __nm_s = t_435;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_436 = Big::S(1i64);
t_437 = __nm_badd(cp_292, t_436);
t_438 = (&*(cp_317))(t_437);
r_440 = (&*(t_438))(a0);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_439 = __f0.clone();
r_440 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_439)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_440;
}
_ => {
__nm_trap();
}
}
}
r_442 = r_441;
}
_ => {
__nm_trap();
}
}
}
r_446 = r_442;
} else {
t_443 = Big::S(1i64);
t_444 = __nm_badd(cp_292, t_443);
t_445 = (&*(cp_317))(t_444);
r_446 = (&*(t_445))(a0);
}
r_448 = r_446;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_447 = __f0.clone();
r_448 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_447)) };
}
_ => {
__nm_trap();
}
}
}
r_631 = r_448;
} else {
t_450 = __nm_bofu((((a0.len() as u64)) as u128));
t_451 = __nm_blt(cp_449.clone(), t_450);
if (t_451) != 0 {
t_452 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_453 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_455 = cp_454.f_0.clone();
t_456 = t_455.f_0.clone();
t_457 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_456));
t_458 = __nm_cat(&*(t_457), &*(Arc::<str>::from(" of query ")));
t_460 = cp_459.f_0.clone();
t_461 = __nm_cat(&*(t_458), &*(t_460));
t_462 = __nm_cat(&*(t_461), &*(Arc::<str>::from(" would examine more than its scan bound of ")));
t_463 = __nm_bdec(cp_449);
t_464 = __nm_cat(&*(t_462), &*(t_463));
t_465 = __nm_cat(&*(t_464), &*(Arc::<str>::from(" records")));
t_466 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_452, t_453, t_465);
r_630 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_466)) };
} else {
t_490 = { let __c0 = cp_454.clone(); let __c1 = cp_489; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { k_strata_kernel_aggregates_run_aae142fb_u_l_467(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>) };
t_491 = Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
t_492 = 0u64;
t_493 = (a0.len() as u64);
'l_L_494: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_492) >= (t_493)) as u8)) != 0 {
break 'l_L_494;
} else {
}
{ let __v = (&*(t_490.clone()))(a0[__nm_ix(t_492)].clone()); __nm_push("strata.kernel.aggregates.run", &mut t_491, __v); }
t_492 = (t_492).wrapping_add(1u64);
}
x_495 = t_491;
t_496 = cp_454.f_3.clone();
{ let __nm_s = t_496;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_497 = cp_454.f_4.clone();
{ let __nm_s = t_497;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_499 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_498 = __f0.clone();
r_499 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_501 = r_499;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_500 = __f0.clone();
r_501 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_501) != 0 {
t_502 = k_strata_kernel_aggregates_finish_c05260f7_u(cp_454.clone(), x_495);
{ let __nm_s = t_502;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_503 = __f0.clone();
t_504 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_505 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_506 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_507 = v_503.f_0.clone();
t_508 = v_503.f_1.clone();
t_509 = Tstrata_types_AggregateGroup { f_0: t_505, f_1: t_506, f_2: t_507, f_3: t_508 };
x_510 = { let mut __t = t_504; let __v = t_509; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
t_511 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_512 = __nm_bofu((((x_510.len() as u64)) as u128));
t_513 = __nm_blt(t_511, t_512);
if (t_513) != 0 {
t_514 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_515 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_516 = cp_454.f_0.clone();
t_517 = t_516.f_0.clone();
t_518 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_517));
t_519 = __nm_cat(&*(t_518), &*(Arc::<str>::from(" of query ")));
t_520 = cp_459.f_0.clone();
t_521 = __nm_cat(&*(t_519), &*(t_520));
t_522 = __nm_cat(&*(t_521), &*(Arc::<str>::from(" has ")));
t_523 = __nm_bofu((((x_510.len() as u64)) as u128));
t_524 = __nm_bdec(t_523);
t_525 = __nm_cat(&*(t_522), &*(t_524));
t_526 = __nm_cat(&*(t_525), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_527 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_528 = __nm_bdec(t_527);
t_529 = __nm_cat(&*(t_526), &*(t_528));
t_530 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_514, t_515, t_529);
r_541 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_530)) };
} else {
t_531 = cp_454.f_0.clone();
t_532 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_532.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_532.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_533 = ((__nm_btos(t_532)) as u32);
t_535 = k_strata_kernel_aggregates_depends_on_e19dde97_u(cp_534.clone(), cp_303, cp_454);
t_537 = cp_536.f_2.clone();
t_538 = cp_534.f_0.clone();
t_539 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_540 = Tstrata_types_AggregateResult { f_0: cp_459, f_1: t_531, f_2: x_510, f_3: t_533, f_4: t_535, f_5: t_537, f_6: t_538, f_7: t_539 };
r_541 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_540)) };
}
r_543 = r_541;
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_542 = __f0.clone();
r_543 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_542)) };
}
_ => {
__nm_trap();
}
}
}
r_629 = r_543;
} else {
t_544 = k_std_map_empty_c8f857b8();
t_545 = t_544;
t_547 = 0u64;
t_548 = (x_495.len() as u64);
'l_L_549: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_547) >= (t_548)) as u8)) != 0 {
break 'l_L_549;
} else {
}
t_546 = x_495[__nm_ix(t_547)].clone();
t_550 = t_546.f_1.clone();
t_551 = t_545;
t_553 = 0u64;
t_554 = (t_550.len() as u64);
'l_L_555: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_553) >= (t_554)) as u8)) != 0 {
break 'l_L_555;
} else {
}
t_552 = t_550[__nm_ix(t_553)].clone();
t_556 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_557 = k_std_Tuple2_cmp_0fb8e521(t_556);
t_558 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_559 = (&*(t_557))(t_558);
t_560 = k_std_cmp_array_408a4842(t_559);
t_561 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_562 = k_std_Tuple2_cmp_0fb8e521(t_561);
t_563 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_564 = (&*(t_562))(t_563);
t_565 = k_std_cmp_array_408a4842(t_564);
t_566 = k_std_map_get_3eba894e_u(t_565, t_551.clone(), t_552.clone());
{ let __nm_s = t_566;
match &*__nm_s.v {
__nm_Tstd_Option_6a090b69::C0 => {
r_568 = Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
}
__nm_Tstd_Option_6a090b69::C1(__f0) => {
v_567 = __f0.clone();
r_568 = v_567;
}
_ => {
__nm_trap();
}
}
}
t_569 = { let mut __t = r_568; let __v = t_546.clone(); __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
t_551 = k_std_map_insert_254e1cdc_u(t_560, t_551, t_552, t_569);
t_553 = (t_553).wrapping_add(1u64);
}
t_545 = t_551;
t_547 = (t_547).wrapping_add(1u64);
}
t_570 = k_std_map_entries_d69e4caf(t_545);
t_571 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_572 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_571)) };
t_573 = t_572;
t_575 = 0u64;
t_576 = (t_570.len() as u64);
'l_L_577: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_575) >= (t_576)) as u8)) != 0 {
break 'l_L_577;
} else {
}
t_574 = t_570[__nm_ix(t_575)].clone();
{ let __nm_s = t_573.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_578 = __f0.clone();
t_579 = t_574.f_1.clone();
t_580 = k_strata_kernel_aggregates_finish_c05260f7_u(cp_454.clone(), t_579);
{ let __nm_s = t_580;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_581 = __f0.clone();
t_582 = t_574.f_0.clone();
t_583 = Big::S(0i64);
t_584 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_582, t_583);
t_585 = t_574.f_0.clone();
t_586 = Big::S(1i64);
t_587 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_585, t_586);
t_588 = v_581.f_0.clone();
t_589 = v_581.f_1.clone();
t_590 = Tstrata_types_AggregateGroup { f_0: t_584, f_1: t_587, f_2: t_588, f_3: t_589 };
t_591 = { let mut __t = v_578; let __v = t_590; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
r_593 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_591)) };
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_592 = __f0.clone();
r_593 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_592)) };
}
_ => {
__nm_trap();
}
}
}
r_595 = r_593;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_594 = __f0.clone();
r_595 = t_573;
}
_ => {
__nm_trap();
}
}
}
t_573 = r_595;
t_575 = (t_575).wrapping_add(1u64);
}
{ let __nm_s = t_573;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_596 = __f0.clone();
x_597 = v_596;
t_598 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_599 = __nm_bofu((((x_597.len() as u64)) as u128));
t_600 = __nm_blt(t_598, t_599);
if (t_600) != 0 {
t_601 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_602 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_603 = cp_454.f_0.clone();
t_604 = t_603.f_0.clone();
t_605 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_604));
t_606 = __nm_cat(&*(t_605), &*(Arc::<str>::from(" of query ")));
t_607 = cp_459.f_0.clone();
t_608 = __nm_cat(&*(t_606), &*(t_607));
t_609 = __nm_cat(&*(t_608), &*(Arc::<str>::from(" has ")));
t_610 = __nm_bofu((((x_597.len() as u64)) as u128));
t_611 = __nm_bdec(t_610);
t_612 = __nm_cat(&*(t_609), &*(t_611));
t_613 = __nm_cat(&*(t_612), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_614 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_615 = __nm_bdec(t_614);
t_616 = __nm_cat(&*(t_613), &*(t_615));
t_617 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_601, t_602, t_616);
r_626 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_617)) };
} else {
t_618 = cp_454.f_0.clone();
t_619 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_619.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_619.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_620 = ((__nm_btos(t_619)) as u32);
t_621 = k_strata_kernel_aggregates_depends_on_e19dde97_u(cp_534.clone(), cp_303, cp_454);
t_622 = cp_536.f_2.clone();
t_623 = cp_534.f_0.clone();
t_624 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_625 = Tstrata_types_AggregateResult { f_0: cp_459, f_1: t_618, f_2: x_597, f_3: t_620, f_4: t_621, f_5: t_622, f_6: t_623, f_7: t_624 };
r_626 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_625)) };
}
r_628 = r_626;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_627 = __f0.clone();
r_628 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_627)) };
}
_ => {
__nm_trap();
}
}
}
r_629 = r_628;
}
r_630 = r_629;
}
r_631 = r_630;
}
return r_631;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_305(mut cp_306: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_307: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_308: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_309: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_307 = a0.f_0.clone();
t_308 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_306, t_307);
t_309 = a0.f_1.clone();
return k_strata_kernel_aggregates_matches_0beed152_u(t_308, t_309);
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_374(mut cp_375: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_376: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_377: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_378: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_376 = a0.f_0.clone();
t_377 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_375, t_376);
t_378 = a0.f_1.clone();
return k_strata_kernel_aggregates_matches_0beed152_u(t_377, t_378);
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_467(mut cp_469: Tstrata_types_AggregateDef, mut cp_470: Tstd_Map_a09e0c29, mut a0: Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row {
let mut t_468: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_471: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_482: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_483: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>> = Arc::new(Vec::new());
let mut t_484: u64 = 0u64;
let mut t_485: u64 = 0u64;
let mut t_487: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_488: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_468 = a0.f_0.clone();
t_471 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a0.clone(), cp_469.clone(), cp_470.clone());
t_482 = { (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_strata_kernel_aggregates_run_aae142fb_u_l_472(_a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_483 = Arc::new(Vec::<Arc<Vec<Tstd_Tuple2_07de8b64>>>::new());
t_484 = 0u64;
t_485 = (t_471.len() as u64);
'l_L_486: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_484) >= (t_485)) as u8)) != 0 {
break 'l_L_486;
} else {
}
{ let __v = (&*(t_482.clone()))(t_471[__nm_ix(t_484)].clone()); __nm_push("strata.kernel.aggregates.run", &mut t_483, __v); }
t_484 = (t_484).wrapping_add(1u64);
}
t_487 = cp_469.f_2.clone();
t_488 = k_strata_kernel_aggregates_value_in_a4b03f67_u(a0, t_487, cp_470);
return Tstrata_kernel_aggregates_Row { f_0: t_468, f_1: t_483, f_2: t_488 };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_472(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
let mut t_477: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_478: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_479: u64 = 0u64;
let mut t_480: u64 = 0u64;
t_477 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_aggregates_run_aae142fb_u_l_473(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_478 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_479 = 0u64;
t_480 = (a0.len() as u64);
'l_L_481: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_479) >= (t_480)) as u8)) != 0 {
break 'l_L_481;
} else {
}
{ let __v = (&*(t_477.clone()))(a0[__nm_ix(t_479)].clone()); __nm_push("strata.kernel.aggregates.run", &mut t_478, __v); }
t_479 = (t_479).wrapping_add(1u64);
}
return t_478;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_473(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_474: u8 = 0u8;
let mut t_475: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_476: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_474 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_474) != 0 {
t_475 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_476 = Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_475 };
} else {
r_476 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_476;
}

pub fn k_strata_kernel_aggregates_value_in_a4b03f67_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Option_e67dac91, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_265ff280 = Tstd_Option_265ff280::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: u8 = 0u8;
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_0 = __f0.clone();
x_1 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_0.clone());
t_2 = k_strata_kernel_types_Value_is_null_1f043704(x_1.clone());
if (t_2) != 0 {
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
} else {
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_3a4410c1_u(t_3, a2, v_0);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_265ff280::C0 => {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_5, x_1.clone());
if (t_6) != 0 {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_1)) };
} else {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_json_map_0033c8be_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_c971934e) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_1310d60f(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_01bc2135_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_a25d6b91) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_df1ad85a(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_12d437c6_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_32c06dab) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c5154c12(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_19039ce1_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a2: Tstd_Map_ce0fae1e) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_4149ab7c(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_23c976a1_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_190c4ff7) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_1a9a23c6 = Tstd_Tuple2_1a9a23c6::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_97213535(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_28a7cdd7_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_RoleDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_d57eb5a3) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_26f318e7(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_2c0f97aa_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_UniqueDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_0cc11342) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_b0fbc41a(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_34efe6c3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_2d8a65c3) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_1ebcd521(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_3f5798e5_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ConstraintDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_59763ed2) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a45aadf9(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_3f8495b9_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_Json>, mut a2: Tstd_Map_b34b1416) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_2fe3e1f8(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_45c71280_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_ca3cda9c) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_f6179a58(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4b928bc1_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_8000f1a8) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_bb2985d5 = Tstd_Tuple2_bb2985d5::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_f3fd00aa(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_5e2b9c74_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_PolicyDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_c09b7cca) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_a242547d = Tstd_Tuple2_a242547d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_07ada26e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_6bf8ce4b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_19a9c94d) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_b3d51411(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_7be6a3c4_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_InstalledProduct) -> Tstrata_types_Json>, mut a2: Tstd_Map_876041ad) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_eae4229a(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_99aa09fc_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_918c0c4a) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_3eabed40(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a2e5e392_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstrata_types_Json>, mut a2: Tstd_Map_074347ad) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c6eef0b2(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a5a64abc_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_d4f4b733) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_8f7f0b54(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a6fa6410_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_InvitationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_ba2d27d0) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_b2b1ccab>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_b2b1ccab = Tstd_Tuple2_b2b1ccab::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_d55b8157(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b29fcc43_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json>, mut a2: Tstd_Map_31574068) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_36f3a1b3(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b7d19481_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_4319e4a8) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_b25383ff(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b81e169a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_RowJoin) -> Tstrata_types_Json>, mut a2: Tstd_Map_55f0dfeb) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_45c2102e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_ba34a056_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>, mut a2: Tstd_Map_be31dcb4) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_1d1ceaac(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_bac07959_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ViewSection) -> Tstrata_types_Json>, mut a2: Tstd_Map_fbadeb07) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c42aab45(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_c262ea03_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_2cf67cf9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_54e8a46d(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_cbc92e82_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>, mut a2: Tstd_Map_b6eb4a85) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_00560616(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d0e81648_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a2: Tstd_Map_f7883c28) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_6e086e87(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d1a28214_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_HeldOperation) -> Tstrata_types_Json>, mut a2: Tstd_Map_1df81b76) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_8e3646ce(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d7103070_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_19741f96) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_e2bdb017(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_e003f43c_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_6067714f) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c50de35e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_e33d6657_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_f76c967d) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a313cfc4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_ef3e82d1_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_89c59361) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_7e9dbede(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_f6d2ae58_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_RowMark) -> Tstrata_types_Json>, mut a2: Tstd_Map_cca7c101) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_9d6fd27b(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_f72190cb_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_24ea284f) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_34121954(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_fec35c16_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_83000ed9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_0d6dd72b(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_types_Action_bb5011fe(mut a0: Tstrata_types_Action) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Read"))) };
}
__nm_Tstrata_types_Action::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Create"))) };
}
__nm_Tstrata_types_Action::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Update"))) };
}
__nm_Tstrata_types_Action::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Delete"))) };
}
__nm_Tstrata_types_Action::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Manage"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_ArgSource_b2201918(mut a0: Tstrata_types_ArgSource) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_28: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_str_a5e0b490(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Route"), t_3);
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_json_str_a5e0b490(v_5);
t_9 = k_std_map_insert_a965dc39_u(t_6, t_7, Arc::<str>::from("Request"), t_8);
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = k_strata_kernel_json_types_Value_9f8198f0(v_10);
t_14 = k_std_map_insert_a965dc39_u(t_11, t_12, Arc::<str>::from("Const"), t_13);
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_std_map_empty_0cbb3f3c();
x_19 = k_std_map_empty_0cbb3f3c();
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = k_strata_kernel_json_str_a5e0b490(v_15);
x_22 = k_std_map_insert_a965dc39_u(t_20, x_19, Arc::<str>::from("section"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_str_a5e0b490(v_16);
x_25 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("attribute"), t_24);
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
t_27 = k_std_map_insert_a965dc39_u(t_17, t_18, Arc::<str>::from("Section"), t_26);
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_27)) };
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_28 = __f0.clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_std_map_empty_0cbb3f3c();
t_31 = k_strata_kernel_json_types_SettingId_1233f38a(v_28);
t_32 = k_std_map_insert_a965dc39_u(t_29, t_30, Arc::<str>::from("Setting"), t_31);
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_32)) };
}
__nm_Tstrata_types_ArgSource::C5 => {
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Principal"))) };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

pub fn k_strata_kernel_json_types_AutomationDef_647acb02(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>);
let mut t_25: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>);
let mut t_26: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_36: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut v_48: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_WorkflowId_7f9b853d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_RunAs_9877328b(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("run_as"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_Expr_91450e05(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("run_key"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_StepName_c4c26f95(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("start"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Tstrata_types_Json { k_strata_kernel_json_types_StepName_c4c26f95(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AutomationStepD_28ecec1f(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>) };
t_26 = a0.f_5.clone();
t_27 = k_strata_kernel_json_map_f72190cb_u(t_24, t_25, t_26);
x_28 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("steps"), t_27);
t_29 = a0.f_6.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("defined_by"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = a0.f_7.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_Timestamp_85bf3549(v_36);
r_39 = k_std_map_insert_a965dc39_u(t_37, x_34, Arc::<str>::from("defined_at"), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a0.f_8.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_RoleId_1a2b3752(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("suspended_for"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = a0.f_9.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_AutomationState_a74923f7(v_48);
r_51 = k_std_map_insert_a965dc39_u(t_49, x_46, Arc::<str>::from("state"), t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
}

pub fn k_strata_kernel_json_types_AutomationState_a74923f7(mut a0: Tstrata_types_AutomationState) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("draft"))) };
}
__nm_Tstrata_types_AutomationState::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("active"))) };
}
__nm_Tstrata_types_AutomationState::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("suspended"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_AutomationStepD_28ecec1f(mut a0: Tstrata_types_AutomationStepDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_6: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut v_12: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_18: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_24: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_AutomationStep_ab59c4a5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("action"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_StepName_c4c26f95(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("next"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_StepRetry_d12ab9b3(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("retry"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = a0.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_21 = x_16;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_18);
r_21 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("timeout"), t_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = a0.f_4.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_StepName_c4c26f95(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("compensate"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_28)) };
}

pub fn k_strata_kernel_json_types_AutomationStep_ab59c4a5(mut a0: Tstrata_types_AutomationStep) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_29: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_70: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_71: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_81: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_83: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_89: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_91: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_92: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_98: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_101: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_102: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_103: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_104: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_105: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_110: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_116: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_117: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_124: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_127: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_128: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_129: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_130: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_131: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_132: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_133: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_137: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_138: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_139: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_140: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_141: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_142: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_143: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_144: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_145: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_146: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_147: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_148: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_149: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_150: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut t_151: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_153: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_154: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_155: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut t_156: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_158: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_162: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_163: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_164: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_165: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_166: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_167: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_168: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_169: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_170: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_176: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_177: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_178: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_179: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_180: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_181: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_182: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_183: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_184: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_185: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_186: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_187: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_188: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_189: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_190: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_192: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_193: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_194: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_195: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_196: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_197: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_198: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_199: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_201: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_202: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_203: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_204: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_205: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_206: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_207: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_208: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_209: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_210: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_212: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_213: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_214: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_215: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_218: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_219: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_220: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_221: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_222: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_223: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_224: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_225: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_226: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_227: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_228: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_229: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_230: u32 = 0u32;
let mut v_231: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_232: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_233: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_234: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_235: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_236: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_237: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_238: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_239: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_240: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_241: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_242: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_243: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_244: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_245: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_246: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_247: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_248: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_249: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_250: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_251: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_252: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_253: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_254: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_255: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_256: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_257: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_258: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_259: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_260: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_261: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_262: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_263: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_264: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_265: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_266: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_267: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_268: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_269: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_270: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_271: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_272: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_273: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_274: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_275: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_276: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_277: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_278: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_279: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_280: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_281: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_282: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = k_std_map_empty_0cbb3f3c();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_7 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("object"), t_6);
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_11 = k_strata_kernel_json_map_4ec21cea_u(t_9, t_10, v_1);
x_12 = k_std_map_insert_a965dc39_u(t_8, x_7, Arc::<str>::from("fields"), t_11);
t_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
t_14 = k_std_map_insert_a965dc39_u(t_2, t_3, Arc::<str>::from("CreateRecord"), t_13);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_std_map_empty_0cbb3f3c();
x_20 = k_std_map_empty_0cbb3f3c();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_15);
x_23 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("object"), t_22);
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_Expr_91450e05(v_16);
x_26 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("record"), t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_30 = k_strata_kernel_json_map_4ec21cea_u(t_28, t_29, v_17);
x_31 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("fields"), t_30);
t_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_31)) };
t_33 = k_std_map_insert_a965dc39_u(t_18, t_19, Arc::<str>::from("UpdateRecord"), t_32);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_33)) };
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
x_38 = k_std_map_empty_0cbb3f3c();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_34);
x_41 = k_std_map_insert_a965dc39_u(t_39, x_38, Arc::<str>::from("object"), t_40);
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_Expr_91450e05(v_35);
x_44 = k_std_map_insert_a965dc39_u(t_42, x_41, Arc::<str>::from("record"), t_43);
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_44)) };
t_46 = k_std_map_insert_a965dc39_u(t_36, t_37, Arc::<str>::from("DeleteRecord"), t_45);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_46)) };
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
v_50 = __f3.clone();
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_std_map_empty_0cbb3f3c();
x_53 = k_std_map_empty_0cbb3f3c();
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_Expr_91450e05(v_47);
x_56 = k_std_map_insert_a965dc39_u(t_54, x_53, Arc::<str>::from("owner"), t_55);
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_48);
x_59 = k_std_map_insert_a965dc39_u(t_57, x_56, Arc::<str>::from("unit"), t_58);
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = k_strata_kernel_json_types_Expr_91450e05(v_49);
x_62 = k_std_map_insert_a965dc39_u(t_60, x_59, Arc::<str>::from("amount"), t_61);
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_str_a5e0b490(v_50);
x_65 = k_std_map_insert_a965dc39_u(t_63, x_62, Arc::<str>::from("reason"), t_64);
t_66 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_65)) };
t_67 = k_std_map_insert_a965dc39_u(t_51, t_52, Arc::<str>::from("PostLedger"), t_66);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_67)) };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
v_71 = __f3.clone();
v_72 = __f4.clone();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
x_75 = k_std_map_empty_0cbb3f3c();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_types_TemplateId_9996230d(v_68);
x_78 = k_std_map_insert_a965dc39_u(t_76, x_75, Arc::<str>::from("template"), t_77);
{ let __nm_s = v_69;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_82 = x_78;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_79 = __f0.clone();
t_80 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_types_Expr_91450e05(v_79);
r_82 = k_std_map_insert_a965dc39_u(t_80, x_78, Arc::<str>::from("to"), t_81);
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = v_70;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_87 = x_83;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_json_types_Expr_91450e05(v_84);
r_87 = k_std_map_insert_a965dc39_u(t_85, x_83, Arc::<str>::from("address"), t_86);
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
{ let __nm_s = v_71;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_92 = x_88;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_89 = __f0.clone();
t_90 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_89);
r_92 = k_std_map_insert_a965dc39_u(t_90, x_88, Arc::<str>::from("segment"), t_91);
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
{ let __nm_s = v_72;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_97 = x_93;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_94 = __f0.clone();
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = k_strata_kernel_json_str_a5e0b490(v_94);
r_97 = k_std_map_insert_a965dc39_u(t_95, x_93, Arc::<str>::from("category"), t_96);
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
t_99 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_98)) };
t_100 = k_std_map_insert_a965dc39_u(t_73, t_74, Arc::<str>::from("SendMail"), t_99);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_100)) };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
t_105 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
x_107 = k_std_map_empty_0cbb3f3c();
t_108 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_types_TemplateId_9996230d(v_101);
x_110 = k_std_map_insert_a965dc39_u(t_108, x_107, Arc::<str>::from("template"), t_109);
{ let __nm_s = v_102;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_114 = x_110;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_111 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_json_types_Expr_91450e05(v_111);
r_114 = k_std_map_insert_a965dc39_u(t_112, x_110, Arc::<str>::from("to"), t_113);
}
_ => {
__nm_trap();
}
}
}
x_115 = r_114;
{ let __nm_s = v_103;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_119 = x_115;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_116 = __f0.clone();
t_117 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_118 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_116);
r_119 = k_std_map_insert_a965dc39_u(t_117, x_115, Arc::<str>::from("segment"), t_118);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
{ let __nm_s = v_104;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_124 = x_120;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_121 = __f0.clone();
t_122 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_types_Expr_91450e05(v_121);
r_124 = k_std_map_insert_a965dc39_u(t_122, x_120, Arc::<str>::from("record"), t_123);
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_125)) };
t_127 = k_std_map_insert_a965dc39_u(t_105, t_106, Arc::<str>::from("CreateNotice"), t_126);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_127)) };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
v_130 = __f2.clone();
v_131 = __f3.clone();
v_132 = __f4.clone();
v_133 = __f5.clone();
v_134 = __f6.clone();
t_135 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_136 = k_std_map_empty_0cbb3f3c();
x_137 = k_std_map_empty_0cbb3f3c();
t_138 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_139 = k_strata_kernel_json_types_MessageCategory_7cb9df28(v_128);
x_140 = k_std_map_insert_a965dc39_u(t_138, x_137, Arc::<str>::from("category"), t_139);
t_141 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_142 = k_strata_kernel_json_types_TemplateId_9996230d(v_129);
x_143 = k_std_map_insert_a965dc39_u(t_141, x_140, Arc::<str>::from("template"), t_142);
t_144 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_145 = k_strata_kernel_json_types_Timestamp_85bf3549(v_130);
x_146 = k_std_map_insert_a965dc39_u(t_144, x_143, Arc::<str>::from("since"), t_145);
t_147 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_148 = k_strata_kernel_json_types_Timestamp_85bf3549(v_131);
x_149 = k_std_map_insert_a965dc39_u(t_147, x_146, Arc::<str>::from("until"), t_148);
{ let __nm_s = v_132;
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_153 = x_149;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_types_SendRecipient_25820faa(v_150);
r_153 = k_std_map_insert_a965dc39_u(t_151, x_149, Arc::<str>::from("recipient"), t_152);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
{ let __nm_s = v_133;
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_158 = x_154;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_155 = __f0.clone();
t_156 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_157 = k_strata_kernel_json_types_SendReference_89a97ea2(v_155);
r_158 = k_std_map_insert_a965dc39_u(t_156, x_154, Arc::<str>::from("reference"), t_157);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
{ let __nm_s = v_134;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_163 = x_159;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_160 = __f0.clone();
t_161 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_162 = k_strata_kernel_json_str_a5e0b490(v_160);
r_163 = k_std_map_insert_a965dc39_u(t_161, x_159, Arc::<str>::from("idempotency_key"), t_162);
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_164)) };
t_166 = k_std_map_insert_a965dc39_u(t_135, t_136, Arc::<str>::from("SendDigest"), t_165);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_166)) };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_170 = k_std_map_empty_0cbb3f3c();
x_171 = k_std_map_empty_0cbb3f3c();
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = k_strata_kernel_json_types_Identifier_9170008b(v_167);
x_174 = k_std_map_insert_a965dc39_u(t_172, x_171, Arc::<str>::from("subscription"), t_173);
t_175 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_176 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_177 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_178 = k_strata_kernel_json_map_19039ce1_u(t_176, t_177, v_168);
x_179 = k_std_map_insert_a965dc39_u(t_175, x_174, Arc::<str>::from("body"), t_178);
t_180 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_179)) };
t_181 = k_std_map_insert_a965dc39_u(t_169, t_170, Arc::<str>::from("CallWebhook"), t_180);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_181)) };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_182 = __f0.clone();
t_183 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_184 = k_std_map_empty_0cbb3f3c();
x_185 = k_std_map_empty_0cbb3f3c();
t_186 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_187 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_182);
x_188 = k_std_map_insert_a965dc39_u(t_186, x_185, Arc::<str>::from("duration"), t_187);
t_189 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_188)) };
t_190 = k_std_map_insert_a965dc39_u(t_183, t_184, Arc::<str>::from("WaitFor"), t_189);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_190)) };
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_191 = __f0.clone();
t_192 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_193 = k_std_map_empty_0cbb3f3c();
x_194 = k_std_map_empty_0cbb3f3c();
t_195 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_196 = k_strata_kernel_json_types_Expr_91450e05(v_191);
x_197 = k_std_map_insert_a965dc39_u(t_195, x_194, Arc::<str>::from("at"), t_196);
t_198 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_197)) };
t_199 = k_std_map_insert_a965dc39_u(t_192, t_193, Arc::<str>::from("WaitUntil"), t_198);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_199)) };
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
v_202 = __f2.clone();
v_203 = __f3.clone();
v_204 = __f4.clone();
t_205 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_206 = k_std_map_empty_0cbb3f3c();
x_207 = k_std_map_empty_0cbb3f3c();
t_208 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_209 = k_strata_kernel_json_types_Expr_91450e05(v_200);
x_210 = k_std_map_insert_a965dc39_u(t_208, x_207, Arc::<str>::from("condition"), t_209);
{ let __nm_s = v_201;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_214 = x_210;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_211 = __f0.clone();
t_212 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_213 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_211);
r_214 = k_std_map_insert_a965dc39_u(t_212, x_210, Arc::<str>::from("object"), t_213);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = v_202;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_219 = x_215;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_216 = __f0.clone();
t_217 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_218 = k_strata_kernel_json_types_Expr_91450e05(v_216);
r_219 = k_std_map_insert_a965dc39_u(t_217, x_215, Arc::<str>::from("record"), t_218);
}
_ => {
__nm_trap();
}
}
}
x_220 = r_219;
t_221 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_222 = k_strata_kernel_json_types_StepName_c4c26f95(v_203);
x_223 = k_std_map_insert_a965dc39_u(t_221, x_220, Arc::<str>::from("then"), t_222);
t_224 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_225 = k_strata_kernel_json_types_StepName_c4c26f95(v_204);
x_226 = k_std_map_insert_a965dc39_u(t_224, x_223, Arc::<str>::from("else"), t_225);
t_227 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_226)) };
t_228 = k_std_map_insert_a965dc39_u(t_205, t_206, Arc::<str>::from("Branch"), t_227);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_228)) };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_229 = __f0.clone();
v_230 = __f1.clone();
v_231 = __f2.clone();
t_232 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_233 = k_std_map_empty_0cbb3f3c();
x_234 = k_std_map_empty_0cbb3f3c();
t_235 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_236 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_229);
x_237 = k_std_map_insert_a965dc39_u(t_235, x_234, Arc::<str>::from("segment"), t_236);
t_238 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_239 = k_strata_kernel_json_u32_b573195b(v_230);
x_240 = k_std_map_insert_a965dc39_u(t_238, x_237, Arc::<str>::from("batch"), t_239);
t_241 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_242 = k_strata_kernel_json_types_StepName_c4c26f95(v_231);
x_243 = k_std_map_insert_a965dc39_u(t_241, x_240, Arc::<str>::from("each"), t_242);
t_244 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_243)) };
t_245 = k_std_map_insert_a965dc39_u(t_232, t_233, Arc::<str>::from("FanOut"), t_244);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_245)) };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
v_248 = __f2.clone();
v_249 = __f3.clone();
t_250 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_251 = k_std_map_empty_0cbb3f3c();
x_252 = k_std_map_empty_0cbb3f3c();
t_253 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_254 = k_strata_kernel_json_types_PolicyId_29f515d4(v_246);
x_255 = k_std_map_insert_a965dc39_u(t_253, x_252, Arc::<str>::from("policy"), t_254);
t_256 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_257 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_247);
x_258 = k_std_map_insert_a965dc39_u(t_256, x_255, Arc::<str>::from("timeout"), t_257);
t_259 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_260 = k_strata_kernel_json_types_StepName_c4c26f95(v_248);
x_261 = k_std_map_insert_a965dc39_u(t_259, x_258, Arc::<str>::from("approved"), t_260);
t_262 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_263 = k_strata_kernel_json_types_StepName_c4c26f95(v_249);
x_264 = k_std_map_insert_a965dc39_u(t_262, x_261, Arc::<str>::from("refused"), t_263);
t_265 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_264)) };
t_266 = k_std_map_insert_a965dc39_u(t_250, t_251, Arc::<str>::from("RequestApproval"), t_265);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_266)) };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("End"))) };
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_267 = __f0.clone();
v_268 = __f1.clone();
t_269 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_270 = k_std_map_empty_0cbb3f3c();
x_271 = k_std_map_empty_0cbb3f3c();
t_272 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_273 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_267);
x_274 = k_std_map_insert_a965dc39_u(t_272, x_271, Arc::<str>::from("operation"), t_273);
t_275 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_276 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_277 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_278 = k_strata_kernel_json_map_19039ce1_u(t_276, t_277, v_268);
x_279 = k_std_map_insert_a965dc39_u(t_275, x_274, Arc::<str>::from("inputs"), t_278);
t_280 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_279)) };
t_281 = k_std_map_insert_a965dc39_u(t_269, t_270, Arc::<str>::from("InvokeOperation"), t_280);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_281)) };
}
_ => {
__nm_trap();
}
}
}
return r_282;
}

pub fn k_strata_kernel_json_types_CapabilityDef_10567c1d(mut a0: Tstrata_types_CapabilityDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("name"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("description"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_CapabilityName_a23e3d7f(mut a0: Tstrata_types_CapabilityName) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_ConstraintDef_343df4ff(mut a0: Tstrata_types_ConstraintDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ConstraintId_cfa99450(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Expr_91450e05(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("expr"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("message"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_ConstraintId_cfa99450(mut a0: Tstrata_types_ConstraintId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_DataSubject_7ee77e87(mut a0: Tstrata_types_DataSubject) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Creator"))) };
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("field"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Field"), t_7);
r_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_types_DurationMs_3a466b6a(mut a0: Tstrata_types_DurationMs) -> Tstrata_types_Json {
let mut t_0: u64 = 0u64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_u64_08c95e84(t_0);
}

pub fn k_strata_kernel_json_types_EmailAddress_5e6c1426(mut a0: Tstrata_types_EmailAddress) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb(mut a0: Tstrata_types_EntityKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("object"))) };
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("role"))) };
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("capability"))) };
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("policy"))) };
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("workflow"))) };
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("query"))) };
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("view"))) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("segment"))) };
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("setting"))) };
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-unit"))) };
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-pool"))) };
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-limit"))) };
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("mail-template"))) };
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice-template"))) };
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("token"))) };
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("trigger"))) };
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("automation"))) };
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("operation"))) };
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ui-element"))) };
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hold-rule"))) };
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("separation"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_EntityRef_07448af9(mut a0: Tstrata_types_EntityRef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_EntityKind_855dc9bb(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("kind"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("id"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_EventKind_aef25949(mut a0: Tstrata_types_EventKind) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_Expression_a0487e84(mut a0: Tstrata_types_Expression) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_FieldDef_e1b52f48(mut a0: Tstrata_types_FieldDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_33: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut v_39: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut t_40: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_43: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_44: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_FieldId_83f6a6f5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_FieldType_82f7fbc6(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("ty"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_bool_34b91b0e(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("required"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_bool_34b91b0e(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("unique"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_option_267e642b_u(t_22, t_23);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("default"), t_24);
t_26 = a0.f_6.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_30 = x_25;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_types_Expr_91450e05(v_27);
r_30 = k_std_map_insert_a965dc39_u(t_28, x_25, Arc::<str>::from("read"), t_29);
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
t_32 = a0.f_7.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_36 = x_31;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_33 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_json_types_PersonalDeclara_f2bbb109(v_33);
r_36 = k_std_map_insert_a965dc39_u(t_34, x_31, Arc::<str>::from("personal"), t_35);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = a0.f_8.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_42 = x_37;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_39 = __f0.clone();
t_40 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_41 = k_strata_kernel_json_types_Normalisation_b87810f3(v_39);
r_42 = k_std_map_insert_a965dc39_u(t_40, x_37, Arc::<str>::from("normalise"), t_41);
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = a0.f_9.clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_48 = x_43;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_types_Expr_91450e05(v_45);
r_48 = k_std_map_insert_a965dc39_u(t_46, x_43, Arc::<str>::from("computed"), t_47);
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_49)) };
}

pub fn k_strata_kernel_json_types_HeldOperationId_2993dcf3(mut a0: Tstrata_types_HeldOperationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_HeldOperation_96f3ea5c(mut a0: Tstrata_types_HeldOperation) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut v_6: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: u64 = 0u64;
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_56: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_67: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_HeldOperationId_2993dcf3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_HoldRuleId_6134bcf7(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("rule"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_12);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("approver"), t_13);
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_HeldChange_dcea72e7(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("change"), t_17);
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("requester"), t_21);
t_23 = a0.f_5.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("on_behalf_of"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_json_types_Timestamp_85bf3549(t_30);
x_32 = k_std_map_insert_a965dc39_u(t_29, x_28, Arc::<str>::from("filed_at"), t_31);
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = a0.f_7.clone();
t_35 = k_strata_kernel_json_types_Timestamp_85bf3549(t_34);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, Arc::<str>::from("expires_at"), t_35);
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_json_str_a5e0b490(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("input_hash"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_9.clone();
t_43 = k_strata_kernel_json_u64_08c95e84(t_42);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("revision"), t_43);
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = a0.f_10.clone();
t_47 = k_strata_kernel_json_types_HoldState_0e014b70(t_46);
x_48 = k_std_map_insert_a965dc39_u(t_45, x_44, Arc::<str>::from("state"), t_47);
t_49 = a0.f_11.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_53 = x_48;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_50);
r_53 = k_std_map_insert_a965dc39_u(t_51, x_48, Arc::<str>::from("decided_by"), t_52);
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = a0.f_12.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_59 = x_54;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_56 = __f0.clone();
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_types_Timestamp_85bf3549(v_56);
r_59 = k_std_map_insert_a965dc39_u(t_57, x_54, Arc::<str>::from("decided_at"), t_58);
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
t_61 = a0.f_13.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = x_60;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_str_a5e0b490(v_62);
r_65 = k_std_map_insert_a965dc39_u(t_63, x_60, Arc::<str>::from("reason"), t_64);
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = a0.f_14.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_71 = x_66;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_68 = __f0.clone();
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_68);
r_71 = k_std_map_insert_a965dc39_u(t_69, x_66, Arc::<str>::from("agent"), t_70);
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_72)) };
}

pub fn k_strata_kernel_json_types_HoldRuleId_6134bcf7(mut a0: Tstrata_types_HoldRuleId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_HoldRule_855bc25d(mut a0: Tstrata_types_HoldRule) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_HoldRuleId_6134bcf7(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_HoldTarget_6ce391d7(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("target"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_Expr_91450e05(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("when"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("approver"), t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

pub fn k_strata_kernel_json_types_HoldState_0e014b70(mut a0: Tstrata_types_HoldState) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("pending"))) };
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("applied"))) };
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("rejected"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_HoldTarget_6ce391d7(mut a0: Tstrata_types_HoldTarget) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("operation"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Operation"), t_7);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_RoleId_1a2b3752(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("role"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Role"), t_16);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
x_21 = k_std_map_empty_0cbb3f3c();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_SettingId_1233f38a(v_18);
x_24 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("setting"), t_23);
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_24)) };
t_26 = k_std_map_insert_a965dc39_u(t_19, t_20, Arc::<str>::from("Setting"), t_25);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_json_types_Identifier_9170008b(mut a0: Tstrata_types_Identifier) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return k_strata_kernel_json_types_Uuid_5d938ad9(t_0);
}

pub fn k_strata_kernel_json_types_InstalledProduc_38ad39d5(mut a0: Tstrata_types_InstalledProduct) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut v_10: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json>);
let mut t_17: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ProductId_f7debfd3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("product"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("version"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_eecd993a::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_PlatformCompat_9ce0fcae(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("platform"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Tstrata_types_Json { k_strata_kernel_json_types_EntityRef_07448af9(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json>) };
t_17 = a0.f_3.clone();
t_18 = k_strata_kernel_json_array_b42372ea_u(t_16, t_17);
x_19 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("owns"), t_18);
t_20 = a0.f_4.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_5fb31810::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(v_21);
r_24 = k_std_map_insert_a965dc39_u(t_22, x_19, Arc::<str>::from("schema_version"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

pub fn k_strata_kernel_json_types_InvitationDef_02e7b961(mut a0: Tstrata_types_InvitationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_20: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_InvitationId_50323595(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("address"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_set_31bb4736_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("roles"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("created_by"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_option_a17bb4f0_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("redeemed_by"), t_21);
t_23 = a0.f_5.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_Timestamp_85bf3549(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("expires_at"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = a0.f_6.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("revoked_by"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_34)) };
}

pub fn k_strata_kernel_json_types_LedgerDeclarati_04d04c53(mut a0: Tstrata_types_LedgerDeclarations) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>);
let mut t_4: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>);
let mut t_10: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>);
let mut t_15: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnitDecl_81d3c2c1(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>) };
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_json_map_99aa09fc_u(t_2, t_3, t_4);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("units"), t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPoolName_3dad6675(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPoolDecl_717cf79b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>) };
t_10 = a0.f_1.clone();
t_11 = k_strata_kernel_json_map_d7103070_u(t_8, t_9, t_10);
x_12 = k_std_map_insert_a965dc39_u(t_7, x_6, Arc::<str>::from("pools"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLimit_529a8119(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>) };
t_15 = a0.f_2.clone();
t_16 = k_strata_kernel_json_array_2469ccc9_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("limits"), t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

pub fn k_strata_kernel_json_types_LedgerExpiry_b064d939(mut a0: Tstrata_types_LedgerExpiry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("period"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u32_b573195b(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("periods"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_LedgerLimit_529a8119(mut a0: Tstrata_types_LedgerLimit) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_12: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_18: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_24: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_30: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_36: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_42: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("unit"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("owner"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("floor"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = a0.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_21 = x_16;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_18);
r_21 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("cap"), t_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = a0.f_4.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_u64_08c95e84(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("period_cap"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = a0.f_5.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("period"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = a0.f_6.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_36);
r_39 = k_std_map_insert_a965dc39_u(t_37, x_34, Arc::<str>::from("scope"), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a0.f_7.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_bool_34b91b0e(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("additions_only"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_46)) };
}

pub fn k_strata_kernel_json_types_LedgerPeriod_d7e465da(mut a0: Tstrata_types_LedgerPeriod) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hour"))) };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("day"))) };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("week"))) };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("month"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_LedgerPoolDecl_717cf79b(mut a0: Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_10: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("pool"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("description"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("parent"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_LedgerTransferL_84b62bdf(mut a0: Tstrata_types_LedgerTransferLimits) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_8: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = a0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_2);
r_5 = k_std_map_insert_a965dc39_u(t_3, x_0, Arc::<str>::from("min"), t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = a0.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_8);
r_11 = k_std_map_insert_a965dc39_u(t_9, x_6, Arc::<str>::from("max"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_LedgerUnitDecl_81d3c2c1(mut a0: Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_10: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut v_16: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("unit"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("description"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerExpiry_b064d939(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("expiry"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = a0.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_19 = x_14;
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_LedgerTransferL_84b62bdf(v_16);
r_19 = k_std_map_insert_a965dc39_u(t_17, x_14, Arc::<str>::from("transfer"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_MailTemplateDec_9c24554f(mut a0: Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TemplateId_9996230d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("template"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("subject"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_StructuredBlock_edec1b84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("body"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_MessageCategory_7cb9df28(mut a0: Tstrata_types_MessageCategoryId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_Normalisation_b87810f3(mut a0: Tstrata_types_Normalisation) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Nfc"))) };
}
__nm_Tstrata_types_Normalisation::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Emoji"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_NoticeTemplateD_3716bb57(mut a0: Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TemplateId_9996230d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("template"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("title"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_StructuredBlock_edec1b84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("body"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_ObjectAction_99dc3df8(mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ObjectAction::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("read"))) };
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("create"))) };
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("update"))) };
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("delete"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_ObjectTypeDef_f6ee81ec(mut a0: Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>);
let mut t_12: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>);
let mut t_17: Arc<dyn Fn(Tstrata_types_ConstraintDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ConstraintDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintDef) -> Tstrata_types_Json>);
let mut t_18: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_22: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_28: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_43: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_46: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>);
let mut t_49: Arc<dyn Fn(Tstrata_types_UniqueDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UniqueDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UniqueDef) -> Tstrata_types_Json>);
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_55: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_56: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_61: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldDef_e1b52f48(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_json_map_12d437c6_u(t_10, t_11, t_12);
x_14 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fields"), t_13);
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Tstrata_types_Json { k_strata_kernel_json_types_ConstraintId_cfa99450(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ConstraintDef| -> Tstrata_types_Json { k_strata_kernel_json_types_ConstraintDef_343df4ff(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintDef) -> Tstrata_types_Json>) };
t_18 = a0.f_3.clone();
t_19 = k_strata_kernel_json_map_3f5798e5_u(t_16, t_17, t_18);
x_20 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("constraints"), t_19);
t_21 = a0.f_4.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_25 = x_20;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_RetentionRule_c91c9204(v_22);
r_25 = k_std_map_insert_a965dc39_u(t_23, x_20, Arc::<str>::from("retention"), t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = a0.f_5.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_31 = x_26;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_28 = __f0.clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_PublicationDef_b62c4353(v_28);
r_31 = k_std_map_insert_a965dc39_u(t_29, x_26, Arc::<str>::from("publication"), t_30);
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
t_33 = a0.f_6.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_37 = x_32;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_34);
r_37 = k_std_map_insert_a965dc39_u(t_35, x_32, Arc::<str>::from("language_field"), t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = a0.f_7.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_43 = x_38;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_40);
r_43 = k_std_map_insert_a965dc39_u(t_41, x_38, Arc::<str>::from("translation_group"), t_42);
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
t_45 = a0.f_8.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_51 = x_44;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Tstrata_types_Json { k_strata_kernel_json_types_ConstraintId_cfa99450(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstrata_types_Json>) };
t_49 = { (Arc::new(move |_a0: Tstrata_types_UniqueDef| -> Tstrata_types_Json { k_strata_kernel_json_types_UniqueDef_6330beca(_a0) }) as Arc<dyn Fn(Tstrata_types_UniqueDef) -> Tstrata_types_Json>) };
t_50 = k_strata_kernel_json_map_2c0f97aa_u(t_48, t_49, v_46);
r_51 = k_std_map_insert_a965dc39_u(t_47, x_44, Arc::<str>::from("unique"), t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
t_53 = a0.f_9.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_56 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_57 = k_strata_kernel_json_array_8f9fb9c4_u(t_56, v_54);
r_58 = k_std_map_insert_a965dc39_u(t_55, x_52, Arc::<str>::from("searchable"), t_57);
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = a0.f_10.clone();
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_64 = x_59;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_61 = __f0.clone();
t_62 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_63 = k_strata_kernel_json_bool_34b91b0e(v_61);
r_64 = k_std_map_insert_a965dc39_u(t_62, x_59, Arc::<str>::from("append_only"), t_63);
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_65)) };
}

pub fn k_strata_kernel_json_types_OrderKey_c7ee5123(mut a0: Tstrata_types_OrderKey) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("field"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_bool_34b91b0e(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("descending"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_Permission_dd9f90f0(mut a0: Tstrata_types_Permission) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectAction| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Json>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_str_a5e0b490(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Capability"), t_3);
r_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
x_9 = k_std_map_empty_0cbb3f3c();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_5);
x_12 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("object"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectAction_99dc3df8(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_set_45e06ab7_u(t_14, v_6);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("actions"), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_7, t_8, Arc::<str>::from("Object"), t_17);
r_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_json_types_PersonalDeclara_f2bbb109(mut a0: Tstrata_types_PersonalDeclaration) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_PersonalKind = Tstrata_types_PersonalKind::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_PersonalKind_cef538a0(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("kind"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_DataSubject_7ee77e87(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("subject"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_bool_34b91b0e(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("searchable"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_PersonalKind_cef538a0(mut a0: Tstrata_types_PersonalKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_PersonalKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("name"))) };
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("email-address"))) };
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("phone-number"))) };
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("postal-address"))) };
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("identifier"))) };
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date-of-birth"))) };
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("location"))) };
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("financial"))) };
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("special-category"))) };
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("free-text"))) };
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("file"))) };
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("other"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_PlatformCompat_9ce0fcae(mut a0: Tstrata_types_PlatformCompat) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("min"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_str_a5e0b490(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("below"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_10)) };
}

pub fn k_strata_kernel_json_types_PolicyDef_87dc27d2(mut a0: Tstrata_types_PolicyDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_Action) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Action| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstrata_types_Json>);
let mut t_15: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_PolicyId_29f515d4(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_RoleId_1a2b3752(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("role"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_Resource_44563658(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("resource"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Tstrata_types_Json { k_strata_kernel_json_types_Action_bb5011fe(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstrata_types_Json>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_set_d0aadafa_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("actions"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_option_267e642b_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("condition"), t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

pub fn k_strata_kernel_json_types_PolicyId_29f515d4(mut a0: Tstrata_types_PolicyId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_ProductId_f7debfd3(mut a0: Tstrata_types_ProductId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_PublicationDef_b62c4353(mut a0: Tstrata_types_PublicationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_FieldId_83f6a6f5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("state_field"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("draft"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("published"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("withdrawn"), t_15);
t_17 = a0.f_4.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = x_16;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_str_a5e0b490(v_18);
r_21 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("in_review"), t_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = a0.f_5.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_str_a5e0b490(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("approved"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = a0.f_6.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("time_field"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = a0.f_7.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_WorkflowId_7f9b853d(v_36);
r_39 = k_std_map_insert_a965dc39_u(t_37, x_34, Arc::<str>::from("review_workflow"), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a0.f_8.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("review_run_field"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_46)) };
}

pub fn k_strata_kernel_json_types_QueryDef_bc83295c(mut a0: Tstrata_types_QueryDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_11: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_16: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_OrderKey) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Tstrata_types_Json>);
let mut t_21: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(u32) -> Tstrata_types_Json> = (Arc::new(|_p0: u32| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u32) -> Tstrata_types_Json>);
let mut t_26: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>);
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut v_44: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_QueryId_6a6741b9(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("object"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_option_267e642b_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("filter"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_set_c76955f2_u(t_15, t_16);
x_18 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("params"), t_17);
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_OrderKey| -> Tstrata_types_Json { k_strata_kernel_json_types_OrderKey_c7ee5123(_a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Tstrata_types_Json>) };
t_21 = a0.f_4.clone();
t_22 = k_strata_kernel_json_array_881dceff_u(t_20, t_21);
x_23 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("order"), t_22);
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: u32| -> Tstrata_types_Json { k_strata_kernel_json_u32_b573195b(_a0) }) as Arc<dyn Fn(u32) -> Tstrata_types_Json>) };
t_26 = a0.f_5.clone();
t_27 = k_strata_kernel_json_option_08851ab2_u(t_25, t_26);
x_28 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("limit"), t_27);
t_29 = a0.f_6.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_34 = x_28;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_33 = k_strata_kernel_json_array_4a1571ed_u(t_32, v_30);
r_34 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("aggregates"), t_33);
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
t_36 = a0.f_7.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_41 = x_35;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_40 = k_strata_kernel_json_array_8f9fb9c4_u(t_39, v_37);
r_41 = k_std_map_insert_a965dc39_u(t_38, x_35, Arc::<str>::from("declared_fields"), t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = a0.f_8.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_47 = x_42;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_types_TreeDef_fa9f8888(v_44);
r_47 = k_std_map_insert_a965dc39_u(t_45, x_42, Arc::<str>::from("tree"), t_46);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
}

pub fn k_strata_kernel_json_types_QueryId_6a6741b9(mut a0: Tstrata_types_QueryId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_Resource_44563658(mut a0: Tstrata_types_Resource) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Object"), t_3);
r_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_Resource::C1 => {
r_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("AnyObject"))) };
}
__nm_Tstrata_types_Resource::C2 => {
r_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Schema"))) };
}
__nm_Tstrata_types_Resource::C3 => {
r_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Members"))) };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
x_8 = k_std_map_empty_0cbb3f3c();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_12 = x_8;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_9);
r_12 = k_std_map_insert_a965dc39_u(t_10, x_8, Arc::<str>::from("unit"), t_11);
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_6, t_7, Arc::<str>::from("Ledger"), t_14);
r_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_15)) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_json_types_RetentionRule_c91c9204(mut a0: Tstrata_types_RetentionRule) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: u32 = 0u32;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_u32_b573195b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("days"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_RetentionStart_38769970(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("from"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_RetentionStart_38769970(mut a0: Tstrata_types_RetentionStart) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Created"))) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("LastChanged"))) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("field"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Field"), t_7);
r_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_types_RoleDef_f440e8b4(mut a0: Tstrata_types_RoleDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_RoleId_1a2b3752(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_RowJoin_94800a00(mut a0: Tstrata_types_RowJoin) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut v_14: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_17: Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_QueryId_6a6741b9(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("query"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_AggregateId_664294fe(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("aggregate"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("key"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_19 = x_12;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Tstrata_types_Json { k_strata_kernel_json_types_ArgSource_b2201918(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_map_ba34a056_u(t_16, t_17, v_14);
r_19 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("args"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_RowMark_353585a2(mut a0: Tstrata_types_RowMark) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut v_14: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_17: Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_QueryId_6a6741b9(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("query"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_AggregateId_664294fe(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("aggregate"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("key"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_19 = x_12;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Tstrata_types_Json { k_strata_kernel_json_types_ArgSource_b2201918(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_map_ba34a056_u(t_16, t_17, v_14);
r_19 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("args"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_RunAs_9877328b(mut a0: Tstrata_types_RunAs) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_json_set_31bb4736_u(t_2, t_3);
x_5 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("roles"), t_4);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_5)) };
}

pub fn k_strata_kernel_json_types_ScheduleId_164a5e26(mut a0: Tstrata_types_ScheduleId) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return k_strata_kernel_json_types_Uuid_5d938ad9(t_0);
}

pub fn k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(mut a0: Tstrata_types_SchemaVersion) -> Tstrata_types_Json {
let mut t_0: u64 = 0u64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_u64_08c95e84(t_0);
}

pub fn k_strata_kernel_json_types_ScopedRole_29984c8b(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("principal"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_RoleId_1a2b3752(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("role"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("object"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_Expr_91450e05(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("scope"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_SegmentId_66a4f0ce(mut a0: Tstrata_types_SegmentId) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return k_strata_kernel_json_types_Uuid_5d938ad9(t_0);
}

pub fn k_strata_kernel_json_types_SendRecipient_25820faa(mut a0: Tstrata_types_SendRecipient) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("principal"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Principal"), t_7);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_EmailAddress_5e6c1426(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("address"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Address"), t_16);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
x_21 = k_std_map_empty_0cbb3f3c();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_18);
x_24 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("segment"), t_23);
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_24)) };
t_26 = k_std_map_insert_a965dc39_u(t_19, t_20, Arc::<str>::from("Segment"), t_25);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_json_types_SendReference_89a97ea2(mut a0: Tstrata_types_SendReference) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SeparationDef_1da36d58(mut a0: Tstrata_types_SeparationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SeparationId_af17e700(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("left"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("left_duty"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("right"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_str_a5e0b490(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("right_duty"), t_19);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_SeparationId_af17e700(mut a0: Tstrata_types_SeparationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SettingAllowed_7374c357(mut a0: Tstrata_types_SettingAllowed) -> Tstrata_types_Json {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: i64 = 0i64;
let mut v_11: i64 = 0i64;
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_array_36516a42_u(t_5, v_0);
x_7 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("values"), t_6);
t_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_7)) };
t_9 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("closed"), t_8);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
x_14 = k_std_map_empty_0cbb3f3c();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_i64_7274323c(v_10);
x_17 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("min"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_i64_7274323c(v_11);
x_20 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("max"), t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_12, t_13, Arc::<str>::from("range"), t_21);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_std_map_empty_0cbb3f3c();
x_26 = k_std_map_empty_0cbb3f3c();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_23);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("object"), t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
t_31 = k_std_map_insert_a965dc39_u(t_24, t_25, Arc::<str>::from("reference"), t_30);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_json_types_SettingDef_114f3860(mut a0: Tstrata_types_SettingDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json>);
let mut t_19: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_23: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_29: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut v_41: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SettingId_1233f38a(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_SettingType_034730a4(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("type"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_Value_9f8198f0(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("default"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingLevel_3fd15606(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_set_1109a5ec_u(t_18, t_19);
x_21 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("levels"), t_20);
t_22 = a0.f_5.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_26 = x_21;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_23);
r_26 = k_std_map_insert_a965dc39_u(t_24, x_21, Arc::<str>::from("locked_by"), t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = a0.f_6.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
r_32 = x_27;
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_31 = k_strata_kernel_json_types_ProductId_f7debfd3(v_29);
r_32 = k_std_map_insert_a965dc39_u(t_30, x_27, Arc::<str>::from("area"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = a0.f_7.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = x_33;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_strata_kernel_json_str_a5e0b490(v_35);
r_38 = k_std_map_insert_a965dc39_u(t_36, x_33, Arc::<str>::from("description"), t_37);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = a0.f_8.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
r_44 = x_39;
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_SettingAllowed_7374c357(v_41);
r_44 = k_std_map_insert_a965dc39_u(t_42, x_39, Arc::<str>::from("allowed"), t_43);
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_45)) };
}

pub fn k_strata_kernel_json_types_SettingType_034730a4(mut a0: Tstrata_types_SettingType) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_StateRevision_b16367cb(mut a0: Tstrata_types_StateRevision) -> Tstrata_types_Json {
let mut t_0: u64 = 0u64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_u64_08c95e84(t_0);
}

pub fn k_strata_kernel_json_types_StepName_c4c26f95(mut a0: Tstrata_types_StepName) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_StepRetry_d12ab9b3(mut a0: Tstrata_types_StepRetry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: u32 = 0u32;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_6: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_12: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_u32_b573195b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("attempts"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("first_delay"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("max_delay"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_StructuredBlock_edec1b84(mut a0: Tstrata_types_StructuredBlocks) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TemplateId_9996230d(mut a0: Tstrata_types_TemplateId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TokenDecl_7346909c(mut a0: Tstrata_types_TokenDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Expression_a0487e84(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("expression"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fallback"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_TreeDef_fa9f8888(mut a0: Tstrata_types_TreeDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u32 = 0u32;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("via"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("root"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_u32_b573195b(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("max_depth"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_TriggerDef_fe0321c7(mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TriggerId_a7b55356(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_TriggerEvent_27a20b35(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("on"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_Expr_91450e05(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("condition"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_WorkflowId_7f9b853d(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("automation"), t_17);
t_19 = a0.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_bool_34b91b0e(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_18, Arc::<str>::from("paused"), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = a0.f_5.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_29 = x_24;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_26);
r_29 = k_std_map_insert_a965dc39_u(t_27, x_24, Arc::<str>::from("defined_by"), t_28);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_types_Timestamp_85bf3549(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("defined_at"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_36)) };
}

pub fn k_strata_kernel_json_types_TriggerEvent_27a20b35(mut a0: Tstrata_types_TriggerEvent) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_33: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_42: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_51: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_52: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_63: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_64: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_65: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_69: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_70: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_77: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_87: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_90: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_91: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_95: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("object"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("RecordCreated"), t_7);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
x_13 = k_std_map_empty_0cbb3f3c();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_9);
x_16 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("object"), t_15);
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = x_16;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_str_a5e0b490(v_17);
r_20 = k_std_map_insert_a965dc39_u(t_18, x_16, Arc::<str>::from("transition"), t_19);
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_21)) };
t_23 = k_std_map_insert_a965dc39_u(t_11, t_12, Arc::<str>::from("RecordUpdated"), t_22);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_23)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
x_27 = k_std_map_empty_0cbb3f3c();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_24);
x_30 = k_std_map_insert_a965dc39_u(t_28, x_27, Arc::<str>::from("object"), t_29);
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_25, t_26, Arc::<str>::from("RecordDeleted"), t_31);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_32)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_33 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
x_36 = k_std_map_empty_0cbb3f3c();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_33);
x_39 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("segment"), t_38);
t_40 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_39)) };
t_41 = k_std_map_insert_a965dc39_u(t_34, t_35, Arc::<str>::from("SegmentEntered"), t_40);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_41)) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_std_map_empty_0cbb3f3c();
x_45 = k_std_map_empty_0cbb3f3c();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_42);
x_48 = k_std_map_insert_a965dc39_u(t_46, x_45, Arc::<str>::from("segment"), t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
t_50 = k_std_map_insert_a965dc39_u(t_43, t_44, Arc::<str>::from("SegmentExited"), t_49);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_53 = k_std_map_empty_0cbb3f3c();
x_54 = k_std_map_empty_0cbb3f3c();
t_55 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_56 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_51);
x_57 = k_std_map_insert_a965dc39_u(t_55, x_54, Arc::<str>::from("unit"), t_56);
t_58 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_57)) };
t_59 = k_std_map_insert_a965dc39_u(t_52, t_53, Arc::<str>::from("LedgerPosted"), t_58);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_59)) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = k_std_map_empty_0cbb3f3c();
x_63 = k_std_map_empty_0cbb3f3c();
t_64 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_65 = k_strata_kernel_json_types_SettingId_1233f38a(v_60);
x_66 = k_std_map_insert_a965dc39_u(t_64, x_63, Arc::<str>::from("setting"), t_65);
t_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_66)) };
t_68 = k_std_map_insert_a965dc39_u(t_61, t_62, Arc::<str>::from("SettingChanged"), t_67);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_68)) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_69 = __f0.clone();
t_70 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_71 = k_std_map_empty_0cbb3f3c();
x_72 = k_std_map_empty_0cbb3f3c();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_strata_kernel_json_types_ScheduleId_164a5e26(v_69);
x_75 = k_std_map_insert_a965dc39_u(t_73, x_72, Arc::<str>::from("schedule"), t_74);
t_76 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_75)) };
t_77 = k_std_map_insert_a965dc39_u(t_70, t_71, Arc::<str>::from("ScheduleDue"), t_76);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_77)) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_78 = __f0.clone();
t_79 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_80 = k_std_map_empty_0cbb3f3c();
x_81 = k_std_map_empty_0cbb3f3c();
t_82 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_str_a5e0b490(v_78);
x_84 = k_std_map_insert_a965dc39_u(t_82, x_81, Arc::<str>::from("endpoint"), t_83);
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_84)) };
t_86 = k_std_map_insert_a965dc39_u(t_79, t_80, Arc::<str>::from("InboundWebhook"), t_85);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_87 = __f0.clone();
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = k_std_map_empty_0cbb3f3c();
x_90 = k_std_map_empty_0cbb3f3c();
t_91 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_92 = k_strata_kernel_json_types_EventKind_aef25949(v_87);
x_93 = k_std_map_insert_a965dc39_u(t_91, x_90, Arc::<str>::from("kind"), t_92);
t_94 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_93)) };
t_95 = k_std_map_insert_a965dc39_u(t_88, t_89, Arc::<str>::from("DeclaredEvent"), t_94);
r_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_95)) };
}
_ => {
__nm_trap();
}
}
}
return r_96;
}

pub fn k_strata_kernel_json_types_TriggerId_a7b55356(mut a0: Tstrata_types_TriggerId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c(mut a0: Tstrata_types_UiAction) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstd_Option_3624ff86 = Tstd_Option_3624ff86::__nm_zero();
let mut v_46: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("operation"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_str_a5e0b490(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("form"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = a0.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_str_a5e0b490(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_18, Arc::<str>::from("row"), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_map_d0e81648_u(t_26, t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_25, x_24, Arc::<str>::from("arguments"), t_29);
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_str_a5e0b490(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("confirm"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_7.clone();
t_39 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("on_success"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_8.clone();
t_43 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_42);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("on_error"), t_43);
t_45 = a0.f_9.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_3624ff86::C0 => {
r_49 = x_44;
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_json_types_UiWhenRefused_851389c3(v_46);
r_49 = k_std_map_insert_a965dc39_u(t_47, x_44, Arc::<str>::from("when_refused"), t_48);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_50)) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064(mut a0: Tstrata_types_UiAuth) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("anyone"))) };
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92(mut a0: Tstrata_types_UiControl) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("textarea"))) };
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("password"))) };
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("checkbox"))) };
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("select"))) };
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("radio"))) };
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd(mut a0: Tstrata_types_UiDisplayType) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("rich-text"))) };
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("datetime"))) };
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("duration"))) };
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("count"))) };
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("money"))) };
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("percent"))) };
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("boolean"))) };
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("status"))) };
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("choice"))) };
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("reference"))) };
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("references"))) };
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tags"))) };
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("language"))) };
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("media"))) };
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("url"))) };
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("email"))) };
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("code"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiElement_1219f63d(mut a0: Tstrata_types_UiElement) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_25: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_UiScreen_94ceb609(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Screen"), t_3);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_json_types_UiForm_3b7013e9(v_5);
t_9 = k_std_map_insert_a965dc39_u(t_6, t_7, Arc::<str>::from("Form"), t_8);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = k_strata_kernel_json_types_UiAction_c921e25c(v_10);
t_14 = k_std_map_insert_a965dc39_u(t_11, t_12, Arc::<str>::from("Action"), t_13);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_empty_0cbb3f3c();
t_18 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_15);
t_19 = k_std_map_insert_a965dc39_u(t_16, t_17, Arc::<str>::from("LiveBinding"), t_18);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_19)) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(v_20);
t_24 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("ErrorMessage"), t_23);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_empty_0cbb3f3c();
t_28 = k_strata_kernel_json_types_UiPresentation_2bb6d776(v_25);
t_29 = k_std_map_insert_a965dc39_u(t_26, t_27, Arc::<str>::from("Presentation"), t_28);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb(mut a0: Tstrata_types_UiErrorDisplay) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("inline"))) };
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("toast"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc(mut a0: Tstrata_types_UiErrorField) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("name"))) };
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("prefix"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(mut a0: Tstrata_types_UiErrorMessage) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut v_21: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_UiErrorOn_42412ff3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("on"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_array_fdd6fec1_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("kinds"), t_8);
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_str_a5e0b490(t_11);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("text"), t_12);
t_14 = a0.f_3.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_str_a5e0b490(v_15);
r_18 = k_std_map_insert_a965dc39_u(t_16, x_13, Arc::<str>::from("fallback"), t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = a0.f_4.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_d20b2e08::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_UiErrorField_e24e87bc(v_21);
r_24 = k_std_map_insert_a965dc39_u(t_22, x_19, Arc::<str>::from("field"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_array_fdd6fec1_u(t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("applies_to"), t_29);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3(mut a0: Tstrata_types_UiErrorOn) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("check"))) };
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("error"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiFieldDisplay_2c793187(mut a0: Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_6: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("display"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_11 = x_4;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_map_d0e81648_u(t_8, t_9, v_6);
r_11 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("props"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca(mut a0: Tstrata_types_UiField) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiControl = Tstrata_types_UiControl::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_7b468963 = Tstd_Option_7b468963::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("input"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("label"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiControl_f0589c92(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("control"), t_15);
t_17 = a0.f_4.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
r_22 = x_16;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Tstrata_types_Json { k_strata_kernel_json_types_UiOption_bc1df152(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_496eba6b_u(t_20, v_18);
r_22 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("options"), t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = a0.f_5.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_28 = x_23;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_bool_34b91b0e(v_25);
r_28 = k_std_map_insert_a965dc39_u(t_26, x_23, Arc::<str>::from("trim"), t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9(mut a0: Tstrata_types_UiForm) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiField| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_27: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_30: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("operation"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Tstrata_types_Json { k_strata_kernel_json_types_UiField_0eabdfca(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_592effdc_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fields"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_a5e0b490(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("submit_label"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_19);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("on_success"), t_20);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_23);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("on_error"), t_24);
t_26 = a0.f_6.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_d0e81648_u(t_29, t_30, v_27);
r_32 = k_std_map_insert_a965dc39_u(t_28, x_25, Arc::<str>::from("prefill"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30(mut a0: Tstrata_types_UiLiveBinding) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_UiLiveEvent_413e86fc(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("event"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_fdd6fec1_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("kinds"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_bool_34b91b0e(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("objects"), t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc(mut a0: Tstrata_types_UiLiveEvent) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice"))) };
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session-ended"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152(mut a0: Tstrata_types_UiOption) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("value"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9(mut a0: Tstrata_types_UiOutcome) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = a0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_json_str_a5e0b490(v_2);
r_5 = k_std_map_insert_a965dc39_u(t_3, x_0, Arc::<str>::from("toast"), t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = a0.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_str_a5e0b490(v_8);
r_11 = k_std_map_insert_a965dc39_u(t_9, x_6, Arc::<str>::from("navigate"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiPresentation_2bb6d776(mut a0: Tstrata_types_UiPresentation) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_13: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiFieldDisplay| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>);
let mut t_14: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("object"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("title"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_UiFieldDisplay| -> Tstrata_types_Json { k_strata_kernel_json_types_UiFieldDisplay_2c793187(_a0) }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>) };
t_14 = a0.f_2.clone();
t_15 = k_strata_kernel_json_map_cbc92e82_u(t_12, t_13, t_14);
x_16 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("fields"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9(mut a0: Tstrata_types_UiScreenKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("list"))) };
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("detail"))) };
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("editor"))) };
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("settings"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609(mut a0: Tstrata_types_UiScreen) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiScreenKind = Tstrata_types_UiScreenKind::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("route"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ViewId_5a4298e2(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("view"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("title"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("kind"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_types_UiAuth_d0fd9064(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("auth"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_array_fdd6fec1_u(t_22, t_23);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("query"), t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3(mut a0: Tstrata_types_UiWhenRefused) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hide"))) };
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("disable"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UniqueDef_6330beca(mut a0: Tstrata_types_UniqueDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ConstraintId_cfa99450(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_array_8f9fb9c4_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("fields"), t_8);
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_str_a5e0b490(t_11);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("message"), t_12);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_13)) };
}

pub fn k_strata_kernel_json_types_ViewDef_b6f293f3(mut a0: Tstrata_types_ViewDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_15: Arc<dyn Fn(Tstrata_types_ViewSection) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Tstrata_types_Json>);
let mut t_16: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ViewId_5a4298e2(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("route"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("title"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_15 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> Tstrata_types_Json { k_strata_kernel_json_types_ViewSection_7f5e6f04(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Tstrata_types_Json>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_map_bac07959_u(t_14, t_15, t_16);
x_18 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("sections"), t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_ViewId_5a4298e2(mut a0: Tstrata_types_ViewId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_ViewSection_7f5e6f04(mut a0: Tstrata_types_ViewSection) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>);
let mut t_8: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_18: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_26: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_32: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_35: Arc<dyn Fn(Tstrata_types_RowMark) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RowMark| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Tstrata_types_Json>);
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_40: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_43: Arc<dyn Fn(Tstrata_types_RowJoin) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Tstrata_types_Json>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_QueryId_6a6741b9(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("query"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Tstrata_types_Json { k_strata_kernel_json_types_ArgSource_b2201918(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Tstrata_types_Json>) };
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_json_map_ba34a056_u(t_6, t_7, t_8);
x_10 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("args"), t_9);
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_13 = a0.f_2.clone();
t_14 = k_strata_kernel_json_array_8f9fb9c4_u(t_12, t_13);
x_15 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("include"), t_14);
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_18 = a0.f_3.clone();
t_19 = k_strata_kernel_json_array_8f9fb9c4_u(t_17, t_18);
x_20 = k_std_map_insert_a965dc39_u(t_16, x_15, Arc::<str>::from("markdown"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = a0.f_4.clone();
t_23 = k_strata_kernel_json_bool_34b91b0e(t_22);
x_24 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("single"), t_23);
t_25 = a0.f_5.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_29 = x_24;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_AggregateId_664294fe(v_26);
r_29 = k_std_map_insert_a965dc39_u(t_27, x_24, Arc::<str>::from("aggregate"), t_28);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_37 = x_30;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_RowMark| -> Tstrata_types_Json { k_strata_kernel_json_types_RowMark_353585a2(_a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Tstrata_types_Json>) };
t_36 = k_strata_kernel_json_map_f6d2ae58_u(t_34, t_35, v_32);
r_37 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("marks"), t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = a0.f_7.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_45 = x_38;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_RowJoin| -> Tstrata_types_Json { k_strata_kernel_json_types_RowJoin_94800a00(_a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Tstrata_types_Json>) };
t_44 = k_strata_kernel_json_map_b81e169a_u(t_42, t_43, v_40);
r_45 = k_std_map_insert_a965dc39_u(t_41, x_38, Arc::<str>::from("joins"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_46)) };
}

pub fn k_strata_kernel_json_types_WorkflowDef_515469a8(mut a0: Tstrata_types_WorkflowDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Tstrata_types_Json>);
let mut t_20: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_WorkflowId_7f9b853d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("object"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_FieldId_83f6a6f5(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("field"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_set_c76955f2_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("initial"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> Tstrata_types_Json { k_strata_kernel_json_types_WorkflowTransit_4a4146e7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_array_9f8c296a_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("transitions"), t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

pub fn k_strata_kernel_json_types_WorkflowId_7f9b853d(mut a0: Tstrata_types_WorkflowId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_WorkflowTransit_4a4146e7(mut a0: Tstrata_types_WorkflowTransition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_15: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_20: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_21: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("from"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("to"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_option_267e642b_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("guard"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_21 = a0.f_4.clone();
t_22 = k_strata_kernel_json_map_4ec21cea_u(t_19, t_20, t_21);
x_23 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("set"), t_22);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_23)) };
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut x_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_14: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = Big::S(0i64);
t_1 = a1.f_4.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
x_3 = k_std_array_range_b5e8a0dd_u(t_0, t_2);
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
t_12 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a1.clone(), t_6);
t_13 = k_strata_kernel_ledger_posting_needs_ea575041_u(a0.clone(), t_12);
t_14 = k_std_set_of_array_e6506419_u(t_11, t_13);
t_5 = k_std_set_union_14dbc0a2_u(t_10, t_5, t_14);
t_7 = (t_7).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_5);
}

pub fn k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_16: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_17: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_21: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_26: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_27: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_28: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_29: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_30: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_34: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_38: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_39: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_40: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_41: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_42: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_43: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_45: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_50: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_51: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_52: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_53: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_54: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_56: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_57: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_58: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_64: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_65: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_66: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_67: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_68: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut v_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut v_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut v_79: i64 = 0i64;
let mut t_80: u8 = 0u8;
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut t_82: u8 = 0u8;
let mut v_83: i64 = 0i64;
let mut t_84: u8 = 0u8;
let mut v_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: u8 = 0u8;
let mut v_87: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_88: u8 = 0u8;
let mut r_89: u8 = 0u8;
let mut x_90: u8 = 0u8;
let mut t_91: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_94: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: u8 = 0u8;
let mut v_99: i64 = 0i64;
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut v_101: i64 = 0i64;
let mut v_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_103: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_104: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_105: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_106: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_107: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: u8 = 0u8;
let mut t_111: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_114: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_115: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_116: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_117: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_118: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_119: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_122: u8 = 0u8;
let mut t_123: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut v_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut v_129: i64 = 0i64;
let mut t_130: u8 = 0u8;
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut t_132: u8 = 0u8;
let mut v_133: i64 = 0i64;
let mut t_134: u8 = 0u8;
let mut v_135: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_136: u8 = 0u8;
let mut v_137: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_138: u8 = 0u8;
let mut r_139: u8 = 0u8;
let mut x_140: u8 = 0u8;
let mut t_141: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut v_148: u8 = 0u8;
let mut v_149: i64 = 0i64;
let mut v_150: Arc<str> = Arc::<str>::from("");
let mut v_151: i64 = 0i64;
let mut v_152: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_153: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_154: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_155: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_156: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_157: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_162: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_163: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_164: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_165: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_166: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_169: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_170: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_171: u8 = 0u8;
let mut v_172: i64 = 0i64;
let mut v_173: Arc<str> = Arc::<str>::from("");
let mut v_174: i64 = 0i64;
let mut v_175: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_177: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_178: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_179: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_180: u8 = 0u8;
let mut t_181: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_182: u64 = 0u64;
let mut t_183: u64 = 0u64;
let mut v_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut v_187: i64 = 0i64;
let mut t_188: u8 = 0u8;
let mut v_189: Arc<str> = Arc::<str>::from("");
let mut t_190: u8 = 0u8;
let mut v_191: i64 = 0i64;
let mut t_192: u8 = 0u8;
let mut v_193: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_194: u8 = 0u8;
let mut v_195: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_196: u8 = 0u8;
let mut r_197: u8 = 0u8;
let mut x_198: u8 = 0u8;
let mut t_199: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_200: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_201: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_202: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: u8 = 0u8;
let mut v_207: i64 = 0i64;
let mut v_208: Arc<str> = Arc::<str>::from("");
let mut v_209: i64 = 0i64;
let mut v_210: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_211: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_212: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_214: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_215: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_216: Big = Big::default();
let mut t_217: Big = Big::default();
let mut t_218: u8 = 0u8;
let mut t_219: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_222: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_223: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_224: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_225: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_226: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_227: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_228: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_229: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut r_231: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_232: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_233: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_234: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_235: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_236: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_237: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
t_0 = a1.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_237 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_std_map_get_72d7be2b_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_236 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_8 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_1, t_7);
t_9 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_11, a1.clone());
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_17 = t_10;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_16 = __f0.clone();
r_17 = { let mut __t = t_10; let __v = v_16; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_17;
t_12 = (t_12).wrapping_add(1u64);
}
x_18 = t_10;
t_19 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_18[__nm_ix(t_22)].clone();
t_25 = t_21.f_1.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_26 = __f0.clone();
r_30 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_27 = __f0.clone();
r_30 = t_20;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_30 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_30;
t_22 = (t_22).wrapping_add(1u64);
}
x_31 = t_20;
t_32 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_33 = t_32;
t_35 = 0u64;
t_36 = (x_18.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = x_18[__nm_ix(t_35)].clone();
t_38 = t_34.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_39 = __f0.clone();
r_43 = { let mut __t = t_33; let __v = t_34; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_40 = __f0.clone();
r_43 = t_33;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_43 = t_33;
}
_ => {
__nm_trap();
}
}
}
t_33 = r_43;
t_35 = (t_35).wrapping_add(1u64);
}
t_44 = t_33;
t_46 = 0u64;
t_47 = (x_18.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = x_18[__nm_ix(t_46)].clone();
t_49 = t_45.f_1.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_50 = __f0.clone();
r_54 = t_44;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_51 = __f0.clone();
r_54 = { let mut __t = t_44; let __v = t_45; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_54 = t_44;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_54;
t_46 = (t_46).wrapping_add(1u64);
}
x_55 = t_44;
t_56 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
t_57 = t_56;
t_59 = 0u64;
t_60 = (x_55.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = x_55[__nm_ix(t_59)].clone();
{ let __nm_s = t_57.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
t_62 = t_58.f_0.clone();
t_63 = k_strata_kernel_query_plan_indexable_e8945287_u(v_6.clone(), t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_64 = __f0.clone();
t_65 = t_58.f_1.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_66, a2.clone(), a3.clone());
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_68 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C1) };
r_117 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_68)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Arc::new(Vec::<Tstrata_types_Value>::new());
x_71 = { let mut __t = t_70; let __v = v_69; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
t_72 = 0u8;
t_74 = 0u64;
t_75 = (x_71.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = x_71[__nm_ix(t_74)].clone();
if (t_72) != 0 {
r_89 = 1u8;
} else {
{ let __nm_s = t_73.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_88 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_77 = __f0.clone();
t_78 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_78) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_80) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_81 = __f0.clone();
t_82 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_82) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_84) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_86) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_87 = __f0.clone();
r_88 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
t_72 = r_89;
t_74 = (t_74).wrapping_add(1u64);
}
x_90 = t_72;
if (x_90) != 0 {
t_91 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_116 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_91)) };
} else {
t_92 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_93 = t_92;
t_95 = 0u64;
t_96 = (x_71.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = x_71[__nm_ix(t_95)].clone();
{ let __nm_s = t_94.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_104 = t_93;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_98 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_99 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_100 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_101 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_102 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_103 = __f0.clone();
r_104 = t_93;
}
_ => {
__nm_trap();
}
}
}
t_93 = r_104;
t_95 = (t_95).wrapping_add(1u64);
}
x_105 = t_93;
t_106 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_107 = k_std_set_of_array_d383da05_u(t_106, x_105);
t_108 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_109 = k_std_set_size_94ca06e5(x_107.clone());
t_110 = __nm_blt(t_108, t_109);
if (t_110) != 0 {
t_111 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_115 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_111)) };
} else {
t_112 = v_64.f_0.clone();
t_113 = k_std_set_elements_3363022d(x_107);
t_114 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_112, t_113)) };
r_115 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_114)) };
}
r_116 = r_115;
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_117;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_118 = __f0.clone();
{ let __nm_s = v_118;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_119 = __f0.clone();
r_226 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_120 = __f0.clone();
x_121 = v_120;
t_122 = 0u8;
t_124 = 0u64;
t_125 = (x_121.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_121[__nm_ix(t_124)].clone();
if (t_122) != 0 {
r_139 = 1u8;
} else {
{ let __nm_s = t_123.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_138 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_127 = __f0.clone();
t_128 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_128) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_130) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_131 = __f0.clone();
t_132 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_132) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_134) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_135 = __f0.clone();
t_136 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_136) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_137 = __f0.clone();
r_138 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
t_122 = r_139;
t_124 = (t_124).wrapping_add(1u64);
}
x_140 = t_122;
if (x_140) != 0 {
t_141 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_166 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_141)) };
} else {
t_142 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_143 = t_142;
t_145 = 0u64;
t_146 = (x_121.len() as u64);
'l_L_147: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = x_121[__nm_ix(t_145)].clone();
{ let __nm_s = t_144.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_154 = t_143;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_148 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_149 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_150 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_151 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_152 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_153 = __f0.clone();
r_154 = t_143;
}
_ => {
__nm_trap();
}
}
}
t_143 = r_154;
t_145 = (t_145).wrapping_add(1u64);
}
x_155 = t_143;
t_156 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_157 = k_std_set_of_array_d383da05_u(t_156, x_155);
t_158 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_159 = k_std_set_size_94ca06e5(x_157.clone());
t_160 = __nm_blt(t_158, t_159);
if (t_160) != 0 {
t_161 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_165 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_161)) };
} else {
t_162 = v_64.f_0.clone();
t_163 = k_std_set_elements_3363022d(x_157);
t_164 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_162, t_163)) };
r_165 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_164)) };
}
r_166 = r_165;
}
r_226 = r_166;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_167 = __f0.clone();
t_168 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_169 = k_std_map_get_ede6dc89_u(t_168, a2.clone(), v_167);
{ let __nm_s = t_169;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_178 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_170 = __f0.clone();
{ let __nm_s = v_170;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_171 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_172 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_173 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_174 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_175 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_176 = __f0.clone();
r_177 = v_176;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
t_180 = 0u8;
t_182 = 0u64;
t_183 = (x_179.len() as u64);
'l_L_184: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_182) >= (t_183)) as u8)) != 0 {
break 'l_L_184;
} else {
}
t_181 = x_179[__nm_ix(t_182)].clone();
if (t_180) != 0 {
r_197 = 1u8;
} else {
{ let __nm_s = t_181.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_196 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_185 = __f0.clone();
t_186 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_186) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_187 = __f0.clone();
t_188 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_188) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_189 = __f0.clone();
t_190 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_190) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_191 = __f0.clone();
t_192 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_192) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_193 = __f0.clone();
t_194 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_194) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_195 = __f0.clone();
r_196 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
}
t_180 = r_197;
t_182 = (t_182).wrapping_add(1u64);
}
x_198 = t_180;
if (x_198) != 0 {
t_199 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_224 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_199)) };
} else {
t_200 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_201 = t_200;
t_203 = 0u64;
t_204 = (x_179.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = x_179[__nm_ix(t_203)].clone();
{ let __nm_s = t_202.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_212 = t_201;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_206 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_207 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_208 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_209 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_210 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_211 = __f0.clone();
r_212 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_212;
t_203 = (t_203).wrapping_add(1u64);
}
x_213 = t_201;
t_214 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_215 = k_std_set_of_array_d383da05_u(t_214, x_213);
t_216 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_217 = k_std_set_size_94ca06e5(x_215.clone());
t_218 = __nm_blt(t_216, t_217);
if (t_218) != 0 {
t_219 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_223 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_219)) };
} else {
t_220 = v_64.f_0.clone();
t_221 = k_std_set_elements_3363022d(x_215);
t_222 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_220, t_221)) };
r_223 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_222)) };
}
r_224 = r_223;
}
r_226 = r_224;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_225 = __f0.clone();
r_226 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_229 = r_226;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_227 = __f0.clone();
v_228 = __f1.clone();
r_229 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_229;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_230 = __f0.clone();
r_231 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_231;
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_232 = __f0.clone();
r_233 = t_57;
}
_ => {
__nm_trap();
}
}
}
t_57 = r_233;
t_59 = (t_59).wrapping_add(1u64);
}
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
r_235 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_234 = __f0.clone();
r_235 = v_234;
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
}
_ => {
__nm_trap();
}
}
}
r_237 = r_236;
}
_ => {
__nm_trap();
}
}
}
return r_237;
}

pub fn k_strata_kernel_segments_MAX_PREVIEW_43c65c28(mut a0: u8) -> u32 {
return 1000u32;
}

pub fn k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(mut a0: Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Tstd_Ordering { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_segments_Referencing_cmp_d4c5d6d4_l_0(mut cp_1: Tstrata_kernel_segments_Referencing, mut a0: Tstrata_kernel_segments_Referencing) -> Tstd_Ordering {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_17: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_cmp_c8179957_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_17 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_strata_types_FieldId_cmp_4d61d8d6_u(t_8, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_11 = cp_1.f_3.clone();
t_12 = a0.f_3.clone();
t_13 = k_strata_types_RecordId_cmp_56318dd7_u(t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
__nm_Tstd_Ordering::C2 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
__nm_Tstd_Ordering::C2 => {
r_17 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_Record) -> Tstd_Set_9f8c6afd {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = { let __c0 = a0.f_6.clone(); let __c1 = a1.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_12 = a0.f_6.clone();
t_13 = k_std_map_keys_4df52101(t_12);
t_14 = a1.f_6.clone();
t_15 = k_std_map_keys_4df52101(t_14);
t_16 = k_std_array_concat_02eb6597_u(t_13, t_15);
t_17 = k_std_array_filter_39d6e810_u(t_11, t_16);
return k_std_set_of_array_9490bc44_u(t_0, t_17);
}

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(mut cp_3: Tstd_Map_53439446, mut cp_7: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_5 = k_std_map_get_or_f4cc90b5_u(t_2, cp_3, a0.clone(), t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_9 = k_std_map_get_or_f4cc90b5_u(t_6, cp_7, a0, t_8);
t_10 = k_strata_types_Value_eq_f48447d0_u(t_5, t_9);
return ((t_10) ^ (1u8));
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_0: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_4: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut x_9: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_10: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_13: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_14: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_22: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_25: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_27: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_36: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_49: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut t_53: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_60: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_61: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_63: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_64: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_65: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_66: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_67: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_68: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut x_80: u8 = 0u8;
let mut t_81: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_83: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_84: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_85: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_86: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_87: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_90: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_91: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_92: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_95: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_97: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_98: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_100: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_101: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_102: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_103: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_104: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_106: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_108: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_109: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_110: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_115: u8 = 0u8;
let mut r_116: u8 = 0u8;
let mut x_117: u8 = 0u8;
let mut t_118: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_119: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_120: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_121: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_122: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_123: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_124: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_126: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_127: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_128: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_129: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_132: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_134: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_135: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_136: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_137: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_138: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_139: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_140: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_141: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_142: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_143: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_145: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_146: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_147: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_151: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_152: u8 = 0u8;
let mut r_153: u8 = 0u8;
let mut x_154: u8 = 0u8;
let mut t_155: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_156: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_157: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_158: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_159: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_160: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_161: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_162: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_163: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_165: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_166: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut t_170: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_171: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_172: u8 = 0u8;
let mut t_176: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_177: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_178: u8 = 0u8;
let mut t_179: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_182: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_183: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_184: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_185: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_186: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_187: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_188: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_189: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_190: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_191: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_194: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_195: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_199: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_200: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_201: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_202: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_205: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut t_209: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_215: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_216: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_217: u8 = 0u8;
let mut t_218: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_222: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_223: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_224: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_225: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_226: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_227: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_228: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_229: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_230: u8 = 0u8;
let mut t_231: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_234: u64 = 0u64;
let mut t_235: u64 = 0u64;
let mut t_237: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_238: Arc<str> = Arc::<str>::from("");
let mut v_239: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_240: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_241: u64 = 0u64;
let mut v_242: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_243: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_244: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_245: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_246: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_247: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_248: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_249: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_251: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_252: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_253: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_254: Arc<str> = Arc::<str>::from("");
let mut v_255: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_256: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_257: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_258: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_259: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_260: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_261: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_262: u64 = 0u64;
let mut v_263: Arc<str> = Arc::<str>::from("");
let mut r_264: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_265: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_266: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_267: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_268: u64 = 0u64;
let mut t_269: u64 = 0u64;
let mut t_274: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_275: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_276: u8 = 0u8;
let mut t_277: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_278: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_279: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_280: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_281: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_282: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_283: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_284: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_286: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_287: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_291: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_292: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_293: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_294: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_segments_changes_14599c0f(a2.clone());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_3 = Tstd_Tuple2_a9e8399a { f_0: t_1, f_1: t_2 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
x_9 = k_strata_kernel_segments_reads_of_21f88d02_u(a1.clone(), t_5.clone());
t_10 = k_std_set_empty_1d526e9c();
t_11 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_12 = Tstd_Tuple2_8a3fb8e3 { f_0: t_10, f_1: t_11 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_0[__nm_ix(t_15)].clone();
t_18 = t_14.f_0.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_19 = t_14.f_1.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_1.clone();
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_22;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_1.clone();
r_25 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = x_26;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_27 = t_13.f_0.clone();
t_28 = t_13.f_1.clone();
r_228 = Tstd_Tuple2_8a3fb8e3 { f_0: t_27, f_1: t_28 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_29 = __f0.clone();
t_30 = t_5.f_2.clone();
t_31 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_29.clone(), t_30);
if (t_31) != 0 {
t_32 = t_14.f_0.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_52 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_33 = __f0.clone();
t_34 = t_14.f_1.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_51 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
x_36 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_33, v_35);
t_37 = x_9.f_1.clone();
t_48 = { let __c0 = t_5.f_9.clone(); let __c1 = x_9.f_0.clone(); let __c2 = x_9.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_38(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_49 = k_std_set_elements_78e553b6(x_36);
t_50 = k_std_array_any_5fb98682_u(t_48, t_49);
r_51 = ((t_37) | (t_50));
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
if (r_52) != 0 {
t_53 = t_14.f_0.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_54 = t_14.f_1.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_66 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_55 = __f0.clone();
t_56 = t_5.f_9.clone();
t_57 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_55.clone(), t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_65 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_58 = __f0.clone();
t_59 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_60 = t_13.f_0.clone();
t_61 = t_5.f_0.clone();
t_62 = v_55.f_0.clone();
t_63 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_62)) };
t_64 = Tstrata_kernel_segments_Target { f_0: t_61, f_1: v_58, f_2: t_63 };
r_65 = k_std_set_insert_4f68949e_u(t_59, t_60, t_64);
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = t_14.f_0.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = x_67;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_69 = __f0.clone();
t_70 = t_5.f_9.clone();
t_71 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_69, t_70);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_86 = x_67;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_72 = __f0.clone();
t_73 = t_14.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_74 = __f0.clone();
t_75 = t_5.f_9.clone();
t_76 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_74, t_75);
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_78 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_77 = __f0.clone();
r_78 = k_strata_types_PrincipalId_eq_f32e258b_u(v_77, v_72.clone());
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
if (x_80) != 0 {
r_85 = x_67;
} else {
t_81 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_82 = t_5.f_0.clone();
t_83 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_84 = Tstrata_kernel_segments_Target { f_0: t_82, f_1: v_72, f_2: t_83 };
r_85 = k_std_set_insert_4f68949e_u(t_81, x_67, t_84);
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
t_88 = t_13.f_1.clone();
r_187 = Tstd_Tuple2_8a3fb8e3 { f_0: r_87, f_1: t_88 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_89 = __f0.clone();
t_90 = t_14.f_1.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_91 = t_14.f_1.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_103 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_92 = __f0.clone();
t_93 = t_5.f_9.clone();
t_94 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_92.clone(), t_93);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_102 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_95 = __f0.clone();
t_96 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_97 = t_13.f_0.clone();
t_98 = t_5.f_0.clone();
t_99 = v_92.f_0.clone();
t_100 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_99)) };
t_101 = Tstrata_kernel_segments_Target { f_0: t_98, f_1: v_95, f_2: t_100 };
r_102 = k_std_set_insert_4f68949e_u(t_96, t_97, t_101);
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
}
_ => {
__nm_trap();
}
}
}
x_104 = r_103;
t_105 = t_14.f_0.clone();
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_124 = x_104;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_106 = __f0.clone();
t_107 = t_5.f_9.clone();
t_108 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_106, t_107);
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_123 = x_104;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_109 = __f0.clone();
t_110 = t_14.f_1.clone();
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_116 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_111 = __f0.clone();
t_112 = t_5.f_9.clone();
t_113 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_111, t_112);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_115 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_114 = __f0.clone();
r_115 = k_strata_types_PrincipalId_eq_f32e258b_u(v_114, v_109.clone());
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
if (x_117) != 0 {
r_122 = x_104;
} else {
t_118 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_119 = t_5.f_0.clone();
t_120 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_121 = Tstrata_kernel_segments_Target { f_0: t_119, f_1: v_109, f_2: t_120 };
r_122 = k_std_set_insert_4f68949e_u(t_118, x_104, t_121);
}
r_123 = r_122;
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
t_125 = t_13.f_1.clone();
r_186 = Tstd_Tuple2_8a3fb8e3 { f_0: r_124, f_1: t_125 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_126 = __f0.clone();
x_127 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_89, v_126.clone());
t_128 = t_14.f_1.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_140 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_129 = __f0.clone();
t_130 = t_5.f_9.clone();
t_131 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_129.clone(), t_130);
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_139 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_132 = __f0.clone();
t_133 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_134 = t_13.f_0.clone();
t_135 = t_5.f_0.clone();
t_136 = v_129.f_0.clone();
t_137 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_136)) };
t_138 = Tstrata_kernel_segments_Target { f_0: t_135, f_1: v_132, f_2: t_137 };
r_139 = k_std_set_insert_4f68949e_u(t_133, t_134, t_138);
}
_ => {
__nm_trap();
}
}
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = t_14.f_0.clone();
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_161 = x_141;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_143 = __f0.clone();
t_144 = t_5.f_9.clone();
t_145 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_143, t_144);
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_160 = x_141;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_146 = __f0.clone();
t_147 = t_14.f_1.clone();
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_153 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_148 = __f0.clone();
t_149 = t_5.f_9.clone();
t_150 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_148, t_149);
{ let __nm_s = t_150;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_152 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_151 = __f0.clone();
r_152 = k_strata_types_PrincipalId_eq_f32e258b_u(v_151, v_146.clone());
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
if (x_154) != 0 {
r_159 = x_141;
} else {
t_155 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_156 = t_5.f_0.clone();
t_157 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_158 = Tstrata_kernel_segments_Target { f_0: t_156, f_1: v_146, f_2: t_157 };
r_159 = k_std_set_insert_4f68949e_u(t_155, x_141, t_158);
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
t_162 = x_9.f_2.clone();
t_163 = k_std_map_entries_72674ccf(t_162);
t_164 = t_13.f_1.clone();
t_165 = t_164;
t_167 = 0u64;
t_168 = (t_163.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = t_163[__nm_ix(t_167)].clone();
t_170 = t_166.f_1.clone();
t_171 = t_170.f_0.clone();
t_172 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_171, v_29.clone());
if (t_172) != 0 {
t_176 = { let __c0 = t_170.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_173(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_177 = k_std_set_elements_78e553b6(x_127.clone());
t_178 = k_std_array_any_5fb98682_u(t_176, t_177);
if (t_178) != 0 {
t_179 = t_5.f_0.clone();
t_180 = t_5.f_2.clone();
t_181 = t_166.f_0.clone();
t_182 = v_126.f_0.clone();
t_183 = Tstrata_kernel_segments_Referencing { f_0: t_179, f_1: t_180, f_2: t_181, f_3: t_182 };
r_184 = { let mut __t = t_165; let __v = t_183; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_184 = t_165;
}
r_185 = r_184;
} else {
r_185 = t_165;
}
t_165 = r_185;
t_167 = (t_167).wrapping_add(1u64);
}
r_186 = Tstd_Tuple2_8a3fb8e3 { f_0: r_161, f_1: t_165 };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
r_190 = r_187;
} else {
t_188 = t_13.f_0.clone();
t_189 = t_13.f_1.clone();
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: t_188, f_1: t_189 };
}
r_227 = r_190;
} else {
t_191 = t_14.f_0.clone();
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_192 = t_13.f_0.clone();
t_193 = t_13.f_1.clone();
r_226 = Tstd_Tuple2_8a3fb8e3 { f_0: t_192, f_1: t_193 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_194 = __f0.clone();
t_195 = t_14.f_1.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_196 = t_13.f_0.clone();
t_197 = t_13.f_1.clone();
r_225 = Tstd_Tuple2_8a3fb8e3 { f_0: t_196, f_1: t_197 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_198 = __f0.clone();
x_199 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_194, v_198.clone());
t_200 = t_13.f_0.clone();
t_201 = x_9.f_2.clone();
t_202 = k_std_map_entries_72674ccf(t_201);
t_203 = t_13.f_1.clone();
t_204 = t_203;
t_206 = 0u64;
t_207 = (t_202.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_202[__nm_ix(t_206)].clone();
t_209 = t_205.f_1.clone();
t_210 = t_209.f_0.clone();
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_210, v_29.clone());
if (t_211) != 0 {
t_215 = { let __c0 = t_209.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_212(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_216 = k_std_set_elements_78e553b6(x_199.clone());
t_217 = k_std_array_any_5fb98682_u(t_215, t_216);
if (t_217) != 0 {
t_218 = t_5.f_0.clone();
t_219 = t_5.f_2.clone();
t_220 = t_205.f_0.clone();
t_221 = v_198.f_0.clone();
t_222 = Tstrata_kernel_segments_Referencing { f_0: t_218, f_1: t_219, f_2: t_220, f_3: t_221 };
r_223 = { let mut __t = t_204; let __v = t_222; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_223 = t_204;
}
r_224 = r_223;
} else {
r_224 = t_204;
}
t_204 = r_224;
t_206 = (t_206).wrapping_add(1u64);
}
r_225 = Tstd_Tuple2_8a3fb8e3 { f_0: t_200, f_1: t_204 };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
r_228 = r_227;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_228;
t_15 = (t_15).wrapping_add(1u64);
}
x_229 = t_13;
t_230 = x_9.f_4.clone();
if (t_230) != 0 {
t_231 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_232 = t_231;
t_234 = 0u64;
t_235 = (a2.len() as u64);
'l_L_236: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_234) >= (t_235)) as u8)) != 0 {
break 'l_L_236;
} else {
}
t_233 = a2[__nm_ix(t_234)].clone();
t_237 = t_233.f_6.clone();
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_238 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_239 = __f0.clone();
v_240 = __f1.clone();
v_241 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
r_264 = { let mut __t = t_232; let __v = v_242; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_244 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_245 = __f0.clone();
v_246 = __f1.clone();
v_247 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_248 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
v_254 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_255 = __f0.clone();
v_256 = __f1.clone();
v_257 = __f2.clone();
v_258 = __f3.clone();
v_259 = __f4.clone();
v_260 = __f5.clone();
v_261 = __f6.clone();
v_262 = __f7.clone();
v_263 = __f8.clone();
r_264 = t_232;
}
_ => {
__nm_trap();
}
}
}
t_232 = r_264;
t_234 = (t_234).wrapping_add(1u64);
}
t_265 = x_229.f_0.clone();
t_266 = t_265;
t_268 = 0u64;
t_269 = (t_232.len() as u64);
'l_L_270: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_268) >= (t_269)) as u8)) != 0 {
break 'l_L_270;
} else {
}
t_267 = t_232[__nm_ix(t_268)].clone();
t_274 = { let __c0 = t_267.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_271(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_275 = k_std_set_elements_c3cea6e8(t_266.clone());
t_276 = k_std_array_any_4deb9a73_u(t_274, t_275);
if (t_276) != 0 {
r_281 = t_266;
} else {
t_277 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_278 = t_5.f_0.clone();
t_279 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_280 = Tstrata_kernel_segments_Target { f_0: t_278, f_1: t_267, f_2: t_279 };
r_281 = k_std_set_insert_4f68949e_u(t_277, t_266, t_280);
}
t_266 = r_281;
t_268 = (t_268).wrapping_add(1u64);
}
r_282 = t_266;
} else {
r_282 = x_229.f_0.clone();
}
x_283 = r_282;
x_284 = k_std_set_elements_c3cea6e8(x_283);
t_285 = t_4.f_0.clone();
t_286 = k_std_array_concat_85ba4464_u(t_285, x_284);
t_287 = t_4.f_1.clone();
t_288 = x_229.f_1.clone();
t_289 = k_std_array_concat_5dae7524_u(t_287, t_288);
t_4 = Tstd_Tuple2_a9e8399a { f_0: t_286, f_1: t_289 };
t_6 = (t_6).wrapping_add(1u64);
}
t_290 = t_4.f_0.clone();
t_291 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_292 = t_4.f_1.clone();
t_293 = k_std_set_of_array_dfdbf636_u(t_291, t_292);
t_294 = k_std_set_elements_605ceef8(t_293);
return Tstrata_kernel_segments_ChangePlan { f_0: t_290, f_1: t_294 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_173(mut cp_175: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_174: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_174 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_174, cp_175, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_212(mut cp_214: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_213: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_213 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_213, cp_214, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_271(mut cp_273: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_272: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_272 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_272, cp_273);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_38(mut cp_39: Tstrata_types_FieldId, mut cp_42: Tstd_Set_9f8c6afd, mut cp_45: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_40: u8 = 0u8;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_43: u8 = 0u8;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
t_40 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = k_std_set_has_f402d93c_u(t_41, cp_42, a0.clone());
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_46 = k_std_map_has_8cbd1594_u(t_44, cp_45, a0);
t_47 = ((t_43) | (t_46));
return ((t_40) | (t_47));
}

pub fn k_strata_kernel_segments_preview_d431df6f_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_types_Record>>, mut a4: u32, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut r_9: u32 = 0u32;
let mut r_10: u32 = 0u32;
let mut x_11: u32 = 0u32;
let mut x_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut r_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut x_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_21: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_22: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_28: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_32: u32 = 0u32;
let mut t_33: u32 = 0u32;
let mut t_34: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_36: u32 = 0u32;
let mut x_37: u32 = 0u32;
let mut t_38: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_39: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: u32 = 0u32;
let mut t_42: u32 = 0u32;
let mut t_43: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_44: u32 = 0u32;
let mut t_45: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_46: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_49: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u32 = 0u32;
let mut t_52: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_53: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_54: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_55: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_56: u32 = 0u32;
let mut t_57: u32 = 0u32;
let mut t_58: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_59: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_64: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_65: u32 = 0u32;
let mut t_66: u32 = 0u32;
let mut t_67: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_73: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_74: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_75: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_78: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_78 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_2.clone();
x_5 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_4 };
t_6 = (((a4) < (1u32)) as u8);
if (t_6) != 0 {
r_10 = 1u32;
} else {
t_7 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_8 = (((t_7) < (a4)) as u8);
if (t_8) != 0 {
r_9 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_9 = a4;
}
r_10 = r_9;
}
x_11 = r_10;
x_12 = __nm_bofu(((x_11) as u128));
x_13 = __nm_bofu((((a3.len() as u64)) as u128));
t_14 = __nm_blt(x_12.clone(), x_13.clone());
if (t_14) != 0 {
r_15 = x_12.clone();
} else {
r_15 = x_13.clone();
}
x_16 = r_15;
t_17 = Big::S(0i64);
t_18 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(x_16.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_18.clone(), t_17.clone()), x_16.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_19 = __nm_arr_slice("strata.kernel.segments.preview", a3.clone(), ((__nm_btos(t_17)) as u64), ((__nm_btos(x_16)) as u64));
t_20 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
t_21 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_20)) };
t_22 = t_21;
t_24 = 0u64;
t_25 = (x_19.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = x_19[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_27 = __f0.clone();
t_28 = k_strata_kernel_read_visible_in_a16c2a52_u(x_5.clone(), a1.clone(), t_23.clone(), a5.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_29 = __f0.clone();
if (v_29) != 0 {
t_30 = a2.f_9.clone();
t_31 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_23.clone(), t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_32 = v_27.f_0.clone();
t_33 = v_27.f_1.clone();
t_34 = Tstd_Tuple2_135984bc { f_0: t_32, f_1: t_33 };
r_55 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_34)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_27.f_1.clone();
x_37 = (t_36).wrapping_add(1u32);
t_38 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0.clone(), t_23, v_35, a5.clone());
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_39 = __f0.clone();
t_40 = v_39.f_0.clone();
if (t_40) != 0 {
t_41 = v_27.f_0.clone();
t_42 = (t_41).wrapping_add(1u32);
t_43 = Tstd_Tuple2_135984bc { f_0: t_42, f_1: x_37 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_43)) };
} else {
t_44 = v_27.f_0.clone();
t_45 = Tstd_Tuple2_135984bc { f_0: t_44, f_1: x_37 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_45)) };
}
r_54 = r_46;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_0.clone();
t_49 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_50 = k_strata_types_ErrorKind_eq_2f326402_u(t_48, t_49);
if (t_50) != 0 {
t_51 = v_27.f_0.clone();
t_52 = Tstd_Tuple2_135984bc { f_0: t_51, f_1: x_37 };
r_53 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_52)) };
} else {
r_53 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_47)) };
}
r_54 = r_53;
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
r_59 = r_55;
} else {
t_56 = v_27.f_0.clone();
t_57 = v_27.f_1.clone();
t_58 = Tstd_Tuple2_135984bc { f_0: t_56, f_1: t_57 };
r_59 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_58)) };
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_62 = __f0.clone();
r_63 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_63;
t_24 = (t_24).wrapping_add(1u64);
}
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_64 = __f0.clone();
t_65 = v_64.f_0.clone();
t_66 = v_64.f_1.clone();
t_67 = Tstrata_types_SegmentPreview { f_0: t_65, f_1: t_66 };
t_68 = __nm_blt(x_12.clone(), x_13);
if (t_68) != 0 {
t_69 = Big::S(1i64);
t_70 = __nm_bsub(x_12, t_69);
t_71 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_72 = a3[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = t_72.f_0.clone();
r_74 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_73)) };
} else {
r_74 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_75 = Tstd_Tuple2_2e484fb6 { f_0: t_67, f_1: r_74 };
r_77 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_75)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_76 = __f0.clone();
r_77 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_15: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_1 = { let mut __t = t_0; let __v = a0.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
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
t_8 = a0.f_9.clone();
t_9 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_4.clone(), t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_17 = t_3;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_10 = __f0.clone();
t_11 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_12 = a0.f_0.clone();
t_13 = t_4.f_0.clone();
t_14 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_13)) };
t_15 = Tstrata_kernel_segments_Target { f_0: t_12, f_1: v_10, f_2: t_14 };
t_16 = { let mut __t = t_11; let __v = t_15; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_17 = k_std_array_concat_85ba4464_u(t_3, t_16);
}
_ => {
__nm_trap();
}
}
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_1, a1, t_3);
}

pub fn k_strata_kernel_segments_remove_68458c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_types_SegmentId, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_4: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_15: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_16: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_25: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_38: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_39: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_0 = a3.f_1.clone();
t_1 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0, t_0, t_1, t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_12 = t_8.f_0.clone();
t_13 = k_strata_types_SegmentId_eq_70eafeff_u(t_12, a2.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_8)) };
} else {
r_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_16;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_18 = a2.f_0.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("no segment ")), &*(t_19));
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_17, t_20);
r_39 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_21)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_4.clone();
t_24 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_23)) };
t_25 = k_std_map_singleton_ba3275ef_u(a2.clone(), t_24);
t_26 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_27 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_28 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_29 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_30 = { let mut __t = t_29; let __v = a2; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_31 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_32 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_33 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_34 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_35 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_36 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_37 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_38 = Tstrata_kernel_segments_SegmentWrite { f_0: t_25, f_1: t_26, f_2: t_27, f_3: t_28, f_4: t_30, f_5: t_31, f_6: t_32, f_7: t_33, f_8: t_34, f_9: t_35, f_10: t_36, f_11: t_37 };
r_39 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_7: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_14: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_20: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_32: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_50: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_51: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_58: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_60: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut v_72: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_73: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_74: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut r_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_98: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut r_111: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_113: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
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
t_7 = t_6.f_2.clone();
t_8 = k_std_map_values_3b09f76e(t_7);
t_9 = t_6.f_0.clone();
t_10 = k_std_set_elements_78e553b6(t_9);
t_13 = { let __c0 = t_2.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_14 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_15 = 0u64;
t_16 = (t_10.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(t_10[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
t_18 = t_2.f_2.clone();
t_19 = t_2.f_9.clone();
t_20 = Tstd_Tuple2_8f02d251 { f_0: t_18, f_1: t_19 };
t_21 = { let mut __t = t_14; let __v = t_20; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_8.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_8[__nm_ix(t_24)].clone();
t_27 = t_23.f_1.clone();
t_28 = k_std_set_elements_78e553b6(t_27);
t_31 = { let __c0 = t_23.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_32 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_33 = 0u64;
t_34 = (t_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
{ let __v = (&*(t_31.clone()))(t_28[__nm_ix(t_33)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_32, __v); }
t_33 = (t_33).wrapping_add(1u64);
}
t_22 = k_std_array_concat_b1c4d4b8_u(t_22, t_32);
t_24 = (t_24).wrapping_add(1u64);
}
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_22.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_22[__nm_ix(t_39)].clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = a1.f_1.clone();
t_44 = t_38.f_0.clone();
t_45 = k_std_map_get_72d7be2b_u(t_42, t_43, t_44);
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_50 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_48 = v_46.f_2.clone();
t_49 = t_38.f_1.clone();
r_50 = k_std_map_get_57f6cd71_u(t_47, t_48, t_49);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_50;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_90 = t_37;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = a2.f_1.clone();
t_54 = t_38.f_0.clone();
t_55 = k_std_map_get_72d7be2b_u(t_52, t_53, t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_56 = __f0.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_58 = v_56.f_2.clone();
t_59 = t_38.f_1.clone();
r_60 = k_std_map_get_57f6cd71_u(t_57, t_58, t_59);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_60;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_61 = t_2.f_1.clone();
t_62 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" names ")));
t_64 = t_38.f_0.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(t_63), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(".")));
t_68 = t_38.f_1.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", which the change removes (SEG-006)")));
r_89 = { let mut __t = t_37; let __v = t_71; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_51.f_2.clone();
t_74 = v_72.f_2.clone();
t_75 = k_strata_types_FieldType_eq_ed28b960_u(t_73, t_74);
t_76 = ((t_75) ^ (1u8));
if (t_76) != 0 {
t_77 = t_2.f_1.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" names ")));
t_80 = t_38.f_0.clone();
t_81 = t_80.f_0.clone();
t_82 = __nm_cat(&*(t_79), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(".")));
t_84 = t_38.f_1.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", which the change retypes (SEG-006)")));
r_88 = { let mut __t = t_37; let __v = t_87; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_88 = t_37;
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_90;
t_39 = (t_39).wrapping_add(1u64);
}
x_91 = t_37;
t_92 = __nm_bofu((((x_91.len() as u64)) as u128));
t_93 = Big::S(0i64);
t_94 = __nm_beq(t_92, t_93);
if (t_94) != 0 {
t_95 = t_2.f_2.clone();
t_96 = t_2.f_3.clone();
t_97 = k_strata_kernel_segments_analyze_3fa0f092_u(a2.clone(), t_95, t_96);
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_98 = __f0.clone();
r_111 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_99 = __f0.clone();
t_100 = Arc::new(Vec::<Arc<str>>::new());
t_101 = t_100;
t_103 = 0u64;
t_104 = (v_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = v_99[__nm_ix(t_103)].clone();
t_106 = t_2.f_1.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": ")));
t_109 = __nm_cat(&*(t_108), &*(t_102));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(" (SEG-006)")));
{ let __v = t_110; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_101, __v); }
t_103 = (t_103).wrapping_add(1u64);
}
r_111 = t_101;
}
_ => {
__nm_trap();
}
}
}
t_112 = t_2.f_2.clone();
t_113 = t_2.f_9.clone();
t_114 = k_strata_kernel_segments_principal_field_p_ce588556_u(a2.clone(), t_112, t_113);
r_115 = k_std_array_concat_2da9cacc_u(r_111, t_114);
} else {
r_115 = x_91;
}
t_1 = k_std_array_concat_2da9cacc_u(t_1, r_115);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_11(mut cp_12: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_12, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_29(mut cp_30: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_30, f_1: a0 };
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
let mut t_11: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_12: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_13: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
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
t_11 = a0.f_0.clone();
t_12 = Tstd_Tuple2_34d9bee5 { f_0: t_11, f_1: a1 };
t_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_14 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
return Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_13, f_11: t_14 };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a2: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_14: u8 = 0u8;
let mut t_15: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut r_17: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_20: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_21: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_22: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_23: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_23 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_13 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_u_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_14 = k_std_array_any_a50ee0a0_u(t_13, a1);
if (x_14) != 0 {
r_22 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_15 = a0.f_0.clone();
t_16 = a0.f_6.clone();
if (t_16) != 0 {
r_17 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
} else {
r_17 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}
t_18 = a0.f_4.clone();
t_19 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_20 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
t_21 = Tstrata_kernel_segments_Batch { f_0: t_15, f_1: r_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: 0u64, f_6: a2 };
r_22 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_21)) };
}
r_23 = r_22;
}
return r_23;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_l_2(mut cp_4: Tstrata_types_SegmentId, mut cp_7: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_11: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_12: u8 = 0u8;
t_3 = a0.f_0.clone();
t_5 = k_strata_types_SegmentId_eq_70eafeff_u(t_3, cp_4);
t_6 = a0.f_2.clone();
t_8 = (((t_6) == (cp_7)) as u8);
t_9 = ((t_5) & (t_8));
t_10 = a0.f_1.clone();
t_11 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_12 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_10, t_11);
return ((t_9) & (t_12));
}

pub fn k_strata_kernel_segments_targets_99f1badf_u(mut a0: Tstrata_kernel_segments_ChangePlan, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a3: Tstd_Map_3aa39e81, mut a4: u64, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_3: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_4: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_24: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_27: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_28: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_29: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_34: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut x_38: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_43: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_44: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_45: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_50: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_54: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_56: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_59: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_83: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut x_86: Big = Big::default();
let mut t_87: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_89: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_93: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_94: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_95: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_96: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_97: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_101: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_102: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_110: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_112: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_114: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_115: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_116: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_117: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_118: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_119: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_120: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_121: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_122: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_123: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_124: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_125: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_127: u8 = 0u8;
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_132: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_135: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_136: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_137: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_138: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_2 = Tstd_Tuple2_9fae6ad9 { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
t_11 = { let __c0 = t_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_12 = a0.f_0.clone();
x_13 = k_std_array_filter_95bb7281_u(t_11, t_12);
t_14 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_15 = __nm_bofu((((x_13.len() as u64)) as u128));
x_16 = __nm_blt(t_14, t_15);
if (x_16) != 0 {
t_17 = Big::S(0i64);
t_18 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_19 = __nm_bofu((((x_13.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), t_17.clone()), t_18.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_20 = __nm_arr_slice("strata.kernel.segments.targets", x_13, ((__nm_btos(t_17)) as u64), ((__nm_btos(t_18)) as u64));
} else {
r_20 = x_13;
}
x_21 = r_20;
if (x_16) != 0 {
t_22 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_23 = t_4.f_0.clone();
t_24 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_25 = t_4.f_4.clone();
t_26 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_27 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_28 = Tstrata_kernel_segments_Batch { f_0: t_23, f_1: t_24, f_2: t_25, f_3: t_26, f_4: t_27, f_5: a4, f_6: a5.clone() };
r_29 = { let mut __t = t_22; let __v = t_28; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_29 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}
x_30 = r_29;
t_31 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_u_l_32(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_34 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_35 = 0u64;
t_36 = (x_21.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
{ let __v = (&*(t_33.clone()))(x_21[__nm_ix(t_35)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_34, __v); }
t_35 = (t_35).wrapping_add(1u64);
}
x_38 = k_std_set_of_array_c128c3e2_u(t_31, t_34);
t_39 = t_3.f_0.clone();
x_40 = k_std_array_concat_85ba4464_u(t_39, x_21);
t_41 = t_3.f_1.clone();
x_42 = k_std_array_concat_27633ede_u(t_41, x_30);
x_43 = Tstd_Tuple3_ac63af33 { f_0: x_38, f_1: x_40, f_2: x_42 };
t_44 = x_43;
t_46 = 0u64;
t_47 = (a2.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = a2[__nm_ix(t_46)].clone();
t_49 = t_45.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = t_4.f_0.clone();
t_52 = k_strata_types_SegmentId_eq_70eafeff_u(t_50, t_51);
if (t_52) != 0 {
t_53 = t_45.f_1.clone();
t_54 = t_44.f_0.clone();
t_55 = t_44.f_1.clone();
t_56 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_57 = Big::S(0i64);
t_58 = Tstd_Tuple5_6d2c9438 { f_0: t_54, f_1: t_55, f_2: t_56, f_3: 0u8, f_4: t_57 };
t_59 = t_58;
t_61 = 0u64;
t_62 = (t_53.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_53[__nm_ix(t_61)].clone();
t_64 = t_59.f_3.clone();
if (t_64) != 0 {
t_65 = t_59.f_0.clone();
t_66 = t_59.f_1.clone();
t_67 = t_59.f_2.clone();
t_68 = t_59.f_3.clone();
t_69 = t_59.f_4.clone();
r_123 = Tstd_Tuple5_6d2c9438 { f_0: t_65, f_1: t_66, f_2: t_67, f_3: t_68, f_4: t_69 };
} else {
t_70 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_71 = t_59.f_0.clone();
t_72 = k_std_set_size_fe7323d7(t_71);
t_73 = __nm_ble(t_70, t_72);
t_74 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_75 = t_59.f_4.clone();
t_76 = __nm_ble(t_74, t_75);
t_77 = ((t_73) | (t_76));
if (t_77) != 0 {
t_78 = t_59.f_0.clone();
t_79 = t_59.f_1.clone();
t_80 = t_59.f_2.clone();
t_81 = t_59.f_4.clone();
r_122 = Tstd_Tuple5_6d2c9438 { f_0: t_78, f_1: t_79, f_2: t_80, f_3: 1u8, f_4: t_81 };
} else {
t_82 = t_60.f_0.clone();
x_83 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_82)) };
t_84 = t_59.f_4.clone();
t_85 = Big::S(1i64);
x_86 = __nm_badd(t_84, t_85);
t_87 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_88 = k_std_Tuple2_cmp_5f72b2af(t_87);
t_89 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_90 = (&*(t_88))(t_89);
t_91 = t_60.f_1.clone();
t_92 = t_60.f_0.clone();
t_93 = Tstd_Tuple2_da862ef4 { f_0: t_91, f_1: t_92 };
t_94 = k_std_map_get_b9492ba8_u(t_90, a3.clone(), t_93);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_96 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_60.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_95 = __f0.clone();
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_96;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_97 = t_59.f_0.clone();
t_98 = t_59.f_1.clone();
r_121 = Tstd_Tuple5_6d2c9438 { f_0: t_97, f_1: t_98, f_2: x_83, f_3: 0u8, f_4: x_86 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_99 = __f0.clone();
t_100 = t_4.f_9.clone();
t_101 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_99, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_102 = t_59.f_0.clone();
t_103 = t_59.f_1.clone();
r_120 = Tstd_Tuple5_6d2c9438 { f_0: t_102, f_1: t_103, f_2: x_83, f_3: 0u8, f_4: x_86 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_104 = __f0.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_106 = t_59.f_0.clone();
t_107 = k_std_set_has_f7dc0dff_u(t_105, t_106, v_104.clone());
if (t_107) != 0 {
t_108 = t_59.f_0.clone();
t_109 = t_59.f_1.clone();
r_119 = Tstd_Tuple5_6d2c9438 { f_0: t_108, f_1: t_109, f_2: x_83, f_3: 0u8, f_4: x_86 };
} else {
t_110 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_111 = t_59.f_0.clone();
t_112 = k_std_set_insert_76d61f50_u(t_110, t_111, v_104.clone());
t_113 = t_59.f_1.clone();
t_114 = t_4.f_0.clone();
t_115 = t_60.f_0.clone();
t_116 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_115)) };
t_117 = Tstrata_kernel_segments_Target { f_0: t_114, f_1: v_104, f_2: t_116 };
t_118 = { let mut __t = t_113; let __v = t_117; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_119 = Tstd_Tuple5_6d2c9438 { f_0: t_112, f_1: t_118, f_2: x_83, f_3: 0u8, f_4: x_86 };
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
r_121 = r_120;
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
r_123 = r_122;
}
t_59 = r_123;
t_61 = (t_61).wrapping_add(1u64);
}
x_124 = t_59;
t_125 = x_124.f_0.clone();
t_126 = x_124.f_1.clone();
t_127 = x_124.f_3.clone();
if (t_127) != 0 {
t_128 = t_44.f_2.clone();
t_129 = t_4.f_0.clone();
t_130 = t_49.f_2.clone();
t_131 = t_49.f_3.clone();
t_132 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_130, t_131)) };
t_133 = t_4.f_4.clone();
t_134 = x_124.f_2.clone();
t_135 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_136 = Tstrata_kernel_segments_Batch { f_0: t_129, f_1: t_132, f_2: t_133, f_3: t_134, f_4: t_135, f_5: a4, f_6: a5.clone() };
r_137 = { let mut __t = t_128; let __v = t_136; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_137 = t_44.f_2.clone();
}
r_138 = Tstd_Tuple3_ac63af33 { f_0: t_125, f_1: t_126, f_2: r_137 };
} else {
r_138 = t_44;
}
t_44 = r_138;
t_46 = (t_46).wrapping_add(1u64);
}
t_139 = t_44.f_1.clone();
t_140 = t_44.f_2.clone();
t_3 = Tstd_Tuple2_9fae6ad9 { f_0: t_139, f_1: t_140 };
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_32(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1.clone();
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_8(mut cp_10: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_9 = a0.f_0.clone();
return k_strata_types_SegmentId_eq_70eafeff_u(t_9, cp_10);
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_kernel_segments_Reads, mut a4: Tstrata_types_PrincipalId, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_8: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_9: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_21: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: u8 = 0u8;
let mut t_25: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_26: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_43: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_46: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_46 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_2.clone();
x_5 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_4 };
t_6 = a2.f_0.clone();
t_7 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_8 = Tstrata_kernel_segments_Target { f_0: t_6, f_1: a4.clone(), f_2: t_7 };
t_9 = k_strata_kernel_segments_locate_b6f1ef24_u(a2.clone(), x_5.clone(), x_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_10 = __f0.clone();
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_12 = a2.f_2.clone();
t_13 = t_12.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" record of ")));
t_16 = a4.f_0.clone();
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" that the caller may read")));
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_18);
r_43 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_19)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_read_visible_in_a16c2a52_u(x_5, a1, v_20.clone(), a5.clone());
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_22 = __f0.clone();
r_24 = v_22;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_23 = __f0.clone();
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
t_25 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0, v_20, a4, a5);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_0.clone();
t_28 = a2.f_2.clone();
t_29 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(a3, t_28);
t_30 = Tstrata_types_SegmentTestResult { f_0: t_27, f_1: t_29 };
r_32 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_30)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_32;
} else {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_34 = a2.f_2.clone();
t_35 = t_34.f_0.clone();
t_36 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(" record of ")));
t_38 = a4.f_0.clone();
t_39 = __nm_cat(&*(t_37), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" that the caller may read")));
t_41 = k_strata_kernel_intent_DomainError_new_996df661_u(t_33, t_40);
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_41)) };
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_44)) };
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
return r_46;
}

pub fn k_strata_kernel_settings_CopyDependency_ke_1c039856(mut a0: Tstrata_kernel_settings_CopyDependency) -> Arc<str> {
let mut t_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: Big = Big::default();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
x_1 = t_0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = __nm_bofu(((t_2) as u128));
t_4 = __nm_bdec(t_3);
t_5 = a0.f_2.clone();
t_6 = __nm_bofu(((t_5) as u128));
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_7));
t_9 = __nm_cat(&*(t_4), &*(t_8));
t_10 = __nm_cat(&*(Arc::<str>::from("@")), &*(t_9));
return __nm_cat(&*(x_1), &*(t_10));
}

pub fn k_strata_kernel_settings_SETTING_READ_8daebf9f(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-read");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-person");
}

pub fn k_strata_kernel_settings_all_definitions_5b01acd2(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_5: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_7: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_14: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
t_0 = a0.f_13.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_edc60eb6(v_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
x_5 = k_std_array_concat_60d00c2e_u(t_4, x_3);
t_6 = k_std_map_empty_a2c469c7();
t_7 = t_6;
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.all_definitions");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = x_5[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_13 = t_8.f_0.clone();
t_7 = k_std_map_insert_7019178c_u(t_12, t_7, t_13, t_8);
t_9 = (t_9).wrapping_add(1u64);
}
x_14 = t_7;
return k_std_map_values_edc60eb6(x_14);
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_8: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_9: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_10: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_11: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_15: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_17: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_19: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_20: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_21: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_22: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_171b1d66(a2);
t_1 = Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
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
t_7 = a0.f_5.clone();
t_8 = k_strata_kernel_settings_definition_4873b07d_u(t_7, t_3.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_22 = t_2;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_9 = __f0.clone();
t_10 = k_std_map_empty_5c451277();
x_11 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0.clone(), v_9, a1.clone(), t_10);
t_12 = x_11.f_4.clone();
t_13 = x_11.f_5.clone();
t_14 = x_11.f_2.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_SettingSource::C0 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C1 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C2 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C3 => {
t_15 = x_11.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_17 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_17;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_18 = __f0.clone();
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_18)) };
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
t_21 = Tstrata_kernel_settings_CopyDependency { f_0: t_3, f_1: t_12, f_2: t_13, f_3: r_20 };
r_22 = { let mut __t = t_2; let __v = t_21; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_22;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_9: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_5 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = a0.f_5.clone();
t_2 = k_strata_kernel_automation_automation_role_d889f745_u(t_1, v_0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
if (r_5) != 0 {
r_9 = 1u8;
} else {
t_6 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_7 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_6)) };
t_8 = k_std_set_singleton_448112f6(t_7);
r_9 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_8);
}
return r_9;
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1(mut a0: Tstrata_types_SettingDef) -> Tstd_Set_be3942e6 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_4: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_3 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_open_levels_af3d69f1_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_4 = a0.f_4.clone();
t_5 = k_std_set_elements_f70c683a(t_4);
t_6 = k_std_array_filter_6476f870_u(t_3, t_5);
return k_std_set_of_array_98c26e36_u(t_0, t_6);
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_SettingLevel) -> u8 {
return k_strata_kernel_settings_is_open_4b796051_u(cp_2, a0);
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: i64 = 0i64;
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_1 = k_strata_kernel_types_Value_kind_9a8444fc(t_0);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_3 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_2));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_4)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_5);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_6)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_7);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_8)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_9);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_10)) };
t_12 = k_strata_kernel_types_Value_kind_9a8444fc(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_14 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_13));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_15)) };
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(t_16);
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_19 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_18));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_20 = __f0.clone();
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_20)) };
t_22 = k_strata_kernel_types_Value_kind_9a8444fc(t_21);
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_24 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_23));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(a0, a1, t_0);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_7: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_settings_all_definitions_5b01acd2(t_0);
t_6 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_7 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_1[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_3, a0, cp_4, cp_5);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_23: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = a0.f_6.clone();
t_2 = k_std_map_has_364f4ccb_u(t_0, t_1, a1.clone());
t_7 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_8 = a0.f_5.clone();
t_9 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_8);
t_10 = k_std_array_any_501939f6_u(t_7, t_9);
t_11 = ((t_2) | (t_10));
if (t_11) != 0 {
t_12 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1)) };
r_23 = k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, t_12, a2, a3);
} else {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_14 = a1.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_14));
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_13, t_15);
t_17 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_18 = a1.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_18));
t_20 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:recipient_is_a_person"), t_19);
t_21 = { let mut __t = t_17; let __v = t_20; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_22 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_16, t_21);
r_23 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_22)) };
}
return r_23;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_l_3(mut cp_6: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_4 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_5 = a0.f_2.clone();
return k_std_set_has_f7dc0dff_u(t_4, t_5, cp_6);
}

pub fn k_strata_kernel_settings_shareable_88912117(mut a0: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8> = (Arc::new(|_p0: Tstrata_kernel_settings_CopyDependency| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>);
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_settings_CopyDependency| -> u8 { k_strata_kernel_settings_shareable_88912117_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>) };
return k_std_array_all_9f9adb6c_u(t_5, a0);
}

pub fn k_strata_kernel_settings_shareable_88912117_l_0(mut a0: Tstrata_kernel_settings_CopyDependency) -> u8 {
let mut t_1: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_2: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_4: u8 = 0u8;
t_1 = a0.f_3.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_settings_Refinement::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C1(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C2(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_settings_views_for_044f5176_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_69: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_settings_all_definitions_5b01acd2(t_0);
t_68 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_69 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_70 = 0u64;
t_71 = (t_1.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
{ let __v = (&*(t_68.clone()))(t_1[__nm_ix(t_70)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_69, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
return t_69;
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_6: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_39: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_42: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_43: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_44: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_49: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_53: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_54: u64 = 0u64;
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_56: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_57: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_59: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_61: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut r_64: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_65: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_66: u64 = 0u64;
let mut r_67: u64 = 0u64;
t_6 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_3.clone(), a0.clone(), cp_4.clone(), cp_5);
t_7 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_38 = { let __c0 = cp_4.clone(); let __c1 = cp_3.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_u_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_39 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_40 = k_std_set_elements_f70c683a(t_39);
t_41 = k_std_array_filter_6476f870_u(t_38, t_40);
t_42 = k_std_set_of_array_98c26e36_u(t_7, t_41);
t_43 = cp_3.f_8.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_52 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = v_44.f_0.clone();
t_47 = a0.f_0.clone();
t_48 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_49 = cp_3.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_47, t_48, t_50);
r_52 = k_std_map_get_13336c4e_u(t_45, t_46, t_51);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_52;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_54 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_53 = __f0.clone();
r_54 = v_53.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_4;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_67 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_67 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_55 = __f0.clone();
t_56 = cp_3.f_8.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_64 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_59 = v_57.f_0.clone();
t_60 = a0.f_0.clone();
t_61 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_62 = v_55.f_0.clone();
t_63 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_60, t_61, t_62);
r_64 = k_std_map_get_13336c4e_u(t_58, t_59, t_63);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_64;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_66 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_65 = __f0.clone();
r_66 = v_65.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_6, f_2: t_42, f_3: r_54, f_4: r_67 };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_8(mut cp_9: Tstrata_types_Principal, mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_11: u8 = 0u8;
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_16: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_20: u8 = 0u8;
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_24: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_32: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_11 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_10 = __f0.clone();
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_11) != 0 {
t_12 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_15 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_13)) };
t_16 = k_std_set_singleton_448112f6(t_15);
r_17 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_16);
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_37 = r_18;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_19 = __f0.clone();
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
t_21 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_22)) };
t_24 = k_std_set_singleton_448112f6(t_23);
r_25 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_24);
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
} else {
r_26 = 0u8;
}
r_37 = r_26;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_27 = __f0.clone();
r_28 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_28) != 0 {
t_29 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_30)) };
t_32 = k_std_set_singleton_448112f6(t_31);
r_33 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_32);
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
} else {
r_34 = 0u8;
}
r_37 = r_34;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_35 = __f0.clone();
r_36 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_settings_write_capability_0a43624e(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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

pub fn k_strata_kernel_summary_answer_94a35133_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_8: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_9: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut x_18: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_19: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_24: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_25: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_28: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_38: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_39: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_40: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_41: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_42: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_43: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_44: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_45: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_46: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_46 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
x_2 = v_1.f_5.clone();
x_3 = a2.f_1.clone();
x_4 = k_strata_kernel_summary_served_key_98acb0bd_u(x_2.clone(), a1);
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_summary_declared_36903441(x_2.clone());
t_8 = k_std_map_get_fde456ee_u(t_6, t_7, v_5.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_44 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_9 = __f0.clone();
x_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_summary_in_audience_17598c2d_u(v_1.clone(), x_10, x_3);
t_12 = ((t_11) ^ (1u8));
t_13 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_2.clone(), v_9.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((t_12) | (r_16));
if (t_17) != 0 {
r_43 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
x_18 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_5.clone())) };
t_19 = a0.f_2.clone();
t_20 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_19, x_18.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
t_22 = k_strata_kernel_rules_insufficient_f1fa08ec(x_18);
t_23 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_22)) };
r_42 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_23)) };
} else {
t_24 = v_1.f_10.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_41 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_get_38819e79_u(t_26, v_25, v_5);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_40 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_1.clone();
t_30 = ((t_29) ^ (1u8));
t_31 = x_2.f_0.clone();
t_32 = t_31.f_0.clone();
t_33 = v_28.f_0.clone();
t_34 = t_33.f_0.clone();
t_35 = (((t_32) < (t_34)) as u8);
t_36 = ((t_30) | (t_35));
if (t_36) != 0 {
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
t_37 = v_1.f_2.clone();
t_38 = k_strata_kernel_summary_result_of_5ae99368_u(x_2, v_9, v_28, t_37);
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_38)) };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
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
return r_46;
}

pub fn k_strata_kernel_summary_differences_fdc31a59_u(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = a0.f_2.clone();
t_2 = k_std_map_keys_5340edd8(t_1);
t_3 = a1.f_2.clone();
t_4 = k_std_map_keys_5340edd8(t_3);
t_5 = k_std_array_concat_2da9cacc_u(t_2, t_4);
t_6 = k_std_set_of_array_7ceb5b19_u(t_0, t_5);
x_7 = k_std_set_elements_d9bfcab4(t_6);
t_17 = { let __c0 = a0.f_2.clone(); let __c1 = a1.f_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_u_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_17, x_7);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_u_l_8(mut cp_11: Tstd_Map_37b1562c, mut cp_14: Tstd_Map_37b1562c, mut a0: Arc<str>) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_16: u8 = 0u8;
t_9 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_4d6dc625_u(t_10, cp_11, a0.clone());
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_4d6dc625_u(t_13, cp_14, a0);
t_16 = k_std_Option_eq_21f47bbb_u(t_9, t_12, t_15);
return ((t_16) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDecl, mut a2: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a2);
x_1 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = k_std_set_has_4580e789_u(t_2, x_0.clone(), x_1);
t_7 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_8 = a1.f_0.clone();
t_9 = k_std_set_elements_7ed4fff1(t_8);
t_10 = k_std_array_any_223d1bcd_u(t_7, t_9);
return ((t_3) | (t_10));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u_l_4(mut cp_6: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_5, cp_6, a0);
}

pub fn k_strata_kernel_summary_may_see_f194e755_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<str>, mut a2: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_3: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_6: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_18: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_19: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = a0.f_5.clone();
t_2 = k_strata_kernel_summary_declared_36903441(t_1);
t_3 = k_std_map_get_fde456ee_u(t_0, t_2, a1.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
t_4 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a maintained summary")));
r_19 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_5 = __f0.clone();
x_6 = v_5.f_2.clone();
t_7 = k_strata_kernel_summary_in_audience_17598c2d_u(a0.clone(), x_6, a2);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = __nm_cat(&*(Arc::<str>::from("only the audience of ")), &*(a1));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" sees its state")));
r_18 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_10)) };
} else {
t_11 = a0.f_5.clone();
t_12 = k_strata_kernel_summary_eligibility_aee1c6dd_u(t_11, v_5);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_13 = __f0.clone();
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_14 = __f0.clone();
t_15 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not served: ")));
t_16 = __nm_cat(&*(t_15), &*(v_14));
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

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
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_16: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
t_0 = Big::S(0i64);
if (((__nm_blt(t_0.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_1 = ((__nm_btos(t_0)) as i128);
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = k_std_map_empty_7a2b7f79();
r_8 = Tstrata_kernel_summary_Acc { f_0: t_1, f_1: t_3, f_2: t_5, f_3: t_6 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_7 = __f0.clone();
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
t_14 = a1.f_0.clone();
t_15 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_11, t_14);
r_16 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_15)) };
} else {
r_16 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) };
}
return r_16;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstrata_types_SummaryState, mut a3: Tstrata_types_StateRevision) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_4: u8 = 0u8;
let mut x_5: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>);
let mut t_9: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>);
let mut t_24: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut x_28: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>);
let mut x_39: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_49: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
let mut r_50: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_54: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_55: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut v_59: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_61: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_62: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_63: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut v_64: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_67: Big = Big::default();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_76: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_77: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_78: Big = Big::default();
let mut t_79: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_89: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_90: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_97: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut x_98: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_99: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Big = Big::default();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Big = Big::default();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_122: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_123: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_124: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_125: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut v_126: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_127: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_128: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_129: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_130: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_131: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_132: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_133: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = t_1.f_3.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_8 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> u8 { k_strata_kernel_summary_result_of_5ae99368_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>) };
t_9 = a2.f_2.clone();
t_10 = k_std_map_values_bf56fe93(t_9);
x_11 = k_std_array_filter_453d3912_u(t_8, t_10);
t_23 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { k_strata_kernel_summary_result_of_5ae99368_u_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>) };
t_24 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_25 = 0u64;
t_26 = (x_11.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
{ let __v = (&*(t_23.clone()))(x_11[__nm_ix(t_25)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_24, __v); }
t_25 = (t_25).wrapping_add(1u64);
}
x_28 = t_24;
t_38 = { (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { k_strata_kernel_summary_result_of_5ae99368_u_l_29(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>) };
x_39 = k_std_array_sort_4a718dd9_u(t_38, x_28);
t_40 = __nm_bofu((((x_39.len() as u64)) as u128));
t_41 = Big::S(0i64);
t_42 = __nm_beq(t_40, t_41);
t_43 = ((x_5) & (t_42));
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_45 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_46 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_47 = Arc::new(Vec::<Tstrata_types_SummaryCount>::new());
t_48 = Tstrata_types_SummaryGroup { f_0: t_46, f_1: (0u64 as i64), f_2: (0u64 as i64), f_3: Arc::<str>::from("0"), f_4: t_47 };
t_49 = Tstd_Tuple2_98e48396 { f_0: t_45, f_1: t_48 };
r_50 = { let mut __t = t_44; let __v = t_49; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
} else {
r_50 = x_39;
}
x_51 = r_50;
t_52 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_53 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_52)) };
t_54 = t_53;
t_56 = 0u64;
t_57 = (x_51.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_51[__nm_ix(t_56)].clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_59 = __f0.clone();
t_60 = t_1.f_1.clone();
t_61 = t_55.f_1.clone();
t_62 = k_strata_kernel_summary_Acc_of_e3839de6(t_61);
t_63 = k_strata_kernel_summary_value_of_923bfef4_u(t_60, t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ca7b3d99::C0(__f0) => {
v_64 = __f0.clone();
t_65 = Big::S(0i64);
t_66 = t_55.f_0.clone();
t_67 = __nm_bofu((((t_66.len() as u64)) as u128));
t_68 = __nm_blt(t_65, t_67);
if (t_68) != 0 {
t_69 = t_55.f_0.clone();
t_70 = Big::S(0i64);
t_71 = __nm_bofu((((t_69.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_72 = t_69[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = t_72.f_0.clone();
t_74 = (((t_73) == (0u8)) as u8);
if (t_74) != 0 {
t_75 = t_72.f_1.clone();
r_76 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_75)) };
} else {
r_76 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_77 = r_76;
} else {
r_77 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
t_78 = Big::S(1i64);
t_79 = t_55.f_0.clone();
t_80 = __nm_bofu((((t_79.len() as u64)) as u128));
t_81 = __nm_blt(t_78, t_80);
if (t_81) != 0 {
t_82 = t_55.f_0.clone();
t_83 = Big::S(1i64);
t_84 = __nm_bofu((((t_82.len() as u64)) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_83.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_85 = t_82[__nm_ix(((__nm_btos(t_83)) as u64))].clone();
t_86 = t_85.f_0.clone();
t_87 = (((t_86) == (0u8)) as u8);
if (t_87) != 0 {
t_88 = t_85.f_1.clone();
r_89 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_88)) };
} else {
r_89 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_90 = r_89;
} else {
r_90 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
t_91 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_92 = Tstrata_types_AggregateGroup { f_0: r_77, f_1: r_90, f_2: v_64, f_3: t_91 };
t_93 = { let mut __t = v_59; let __v = t_92; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
r_95 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_93)) };
}
__nm_Tstrata_types_Result_ca7b3d99::C1(__f0) => {
v_94 = __f0.clone();
r_95 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_96 = __f0.clone();
r_97 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
t_54 = r_97;
t_56 = (t_56).wrapping_add(1u64);
}
x_98 = t_54;
{ let __nm_s = x_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_101 = __nm_bofu((((v_99.len() as u64)) as u128));
t_102 = __nm_blt(t_100, t_101);
if (t_102) != 0 {
t_103 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_104 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_105 = t_1.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" of query ")));
t_109 = t_0.f_0.clone();
t_110 = t_109.f_0.clone();
t_111 = __nm_cat(&*(t_108), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(" has ")));
t_113 = __nm_bofu((((v_99.len() as u64)) as u128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(&*(t_112), &*(t_114));
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_117 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_118 = __nm_bdec(t_117);
t_119 = __nm_cat(&*(t_116), &*(t_118));
t_120 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_103, t_104, t_119);
r_131 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_120)) };
} else {
t_121 = t_0.f_0.clone();
t_122 = t_1.f_0.clone();
t_123 = t_0.f_0.clone();
t_124 = t_1.f_0.clone();
t_125 = k_strata_kernel_aggregates_dependencies_15d4c558_u(a0.clone(), t_123, t_124);
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_0035ef32::C0 => {
r_127 = k_std_set_empty_a40026b3();
}
__nm_Tstd_Option_0035ef32::C1(__f0) => {
v_126 = __f0.clone();
r_127 = v_126;
}
_ => {
__nm_trap();
}
}
}
t_128 = a0.f_0.clone();
t_129 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_130 = Tstrata_types_AggregateResult { f_0: t_121, f_1: t_122, f_2: v_99, f_3: 0u32, f_4: r_127, f_5: a3, f_6: t_128, f_7: t_129 };
r_131 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_130)) };
}
r_133 = r_131;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_132 = __f0.clone();
r_133 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
return r_133;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_12(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396 {
let mut t_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_19: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
t_13 = a0.f_0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_summary_result_of_5ae99368_u_l_14(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_19 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_20 = 0u64;
t_21 = (t_13.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
{ let __v = (&*(t_18.clone()))(t_13[__nm_ix(t_20)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_19, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
return Tstd_Tuple2_98e48396 { f_0: t_19, f_1: a0 };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_14(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_17: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_15 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_15) != 0 {
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_17 = Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_16 };
} else {
r_17 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_17;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_29(mut a0: Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Tstd_Ordering { k_strata_kernel_summary_result_of_5ae99368_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_30(mut cp_31: Tstd_Tuple2_98e48396, mut a0: Tstd_Tuple2_98e48396) -> Tstd_Ordering {
let mut t_32: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_34: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_36: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
t_32 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_33 = k_std_Tuple2_cmp_0fb8e521(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_35 = (&*(t_33))(t_34);
t_36 = cp_31.f_0.clone();
t_37 = a0.f_0.clone();
return k_std_cmp_array_408a4842_u(t_35, t_36, t_37);
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_6(mut a0: Tstrata_types_SummaryGroup) -> u8 {
let mut t_7: i64 = 0i64;
t_7 = a0.f_1.clone();
return ((((0u64 as i64)) < (t_7)) as u8);
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_u(mut a0: Tstrata_types_SummaryState, mut a1: Tstrata_types_SummaryState) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_1: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_2: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_3: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_2 = a0.f_2.clone();
t_3 = a1.f_2.clone();
return k_std_Map_eq_9fcea270_u(t_0, t_1, t_2, t_3);
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_5: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_8: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_14: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_18: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_19: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_20: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_21: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_22: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_23: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_24: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_25: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
t_2 = a1.f_0.clone();
x_3 = k_std_map_get_44a7418e_u(t_0, t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_6.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.summary.served_key");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_13 = t_9.f_0.clone();
t_14 = a1.f_1.clone();
t_15 = k_strata_types_AggregateId_eq_ff20ac64_u(t_13, t_14);
if (t_15) != 0 {
r_16 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_9)) };
} else {
r_16 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_18 = r_16;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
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
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_9.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_22 = __f0.clone();
t_23 = a1.f_0.clone();
t_24 = a1.f_1.clone();
t_25 = a1.f_2.clone();
t_26 = k_std_map_size_233cef1c(t_25);
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
t_29 = a1.f_3.clone();
t_30 = k_std_map_size_eae46d86(t_29);
t_31 = Big::S(0i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_28) & (t_32));
if (t_33) != 0 {
t_34 = t_23.f_0.clone();
t_35 = t_24.f_0.clone();
t_36 = k_strata_kernel_summary_key_fbce29db_u(t_34, t_35);
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_36)) };
} else {
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_38 = r_37;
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
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u(mut a0: Tstrata_types_AggregateKind, mut a1: Tstrata_kernel_summary_Acc) -> Tstrata_types_Result_ca7b3d99 {
let mut t_0: i128 = 0i128;
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: i64 = 0i64;
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_15: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_16: i128 = 0i128;
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: i64 = 0i64;
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_31: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_32: i128 = 0i128;
let mut t_33: Big = Big::default();
let mut t_34: i128 = 0i128;
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_37: i128 = 0i128;
let mut t_38: i128 = 0i128;
let mut t_39: i128 = 0i128;
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_51: i64 = 0i64;
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_54: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut r_55: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_56: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_66: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_67: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_68: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_78: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_79: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_80: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_81: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_0 = a1.f_0.clone();
x_1 = __nm_bofs(((t_0) as i128));
t_2 = __nm_blit("9223372036854775808");
t_3 = __nm_bneg(t_2);
t_4 = __nm_blt(x_1.clone(), t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_blt(t_5, x_1.clone());
t_7 = ((t_4) | (t_6));
if (t_7) != 0 {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_9 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_10 = __nm_cat(&*(Arc::<str>::from("a count")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_11 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_8, t_9, t_10);
r_15 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_11)) };
} else {
if (((__nm_blt(x_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_1.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_12 = ((__nm_btos(x_1)) as i64);
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_12)) };
t_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_13)) };
r_15 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_14)) };
}
r_81 = r_15;
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_16 = a1.f_2.clone();
x_17 = __nm_bofs(((t_16) as i128));
t_18 = __nm_blit("9223372036854775808");
t_19 = __nm_bneg(t_18);
t_20 = __nm_blt(x_17.clone(), t_19);
t_21 = Big::S(9223372036854775807i64);
t_22 = __nm_blt(t_21, x_17.clone());
t_23 = ((t_20) | (t_22));
if (t_23) != 0 {
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_25 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_26 = __nm_cat(&*(Arc::<str>::from("a sum")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_27 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_24, t_25, t_26);
r_31 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_27)) };
} else {
if (((__nm_blt(x_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_28 = ((__nm_btos(x_17)) as i64);
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_28)) };
t_30 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_29)) };
r_31 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_30)) };
}
r_81 = r_31;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_32 = a1.f_1.clone();
t_33 = Big::S(0i64);
if (((__nm_blt(t_33.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_34 = ((__nm_btos(t_33)) as i128);
t_35 = (((t_32) == (t_34)) as u8);
if (t_35) != 0 {
t_36 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_55 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_36)) };
} else {
t_37 = a1.f_2.clone();
t_38 = a1.f_1.clone();
if ((((t_38) == ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_37) == ((170141183460469231731687303715884105728u128 as i128))) as u8)) & ((((t_38) == ((340282366920938463463374607431768211455u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_39 = ((t_37) / (t_38));
x_40 = __nm_bofs(((t_39) as i128));
t_41 = __nm_blit("9223372036854775808");
t_42 = __nm_bneg(t_41);
t_43 = __nm_blt(x_40.clone(), t_42);
t_44 = Big::S(9223372036854775807i64);
t_45 = __nm_blt(t_44, x_40.clone());
t_46 = ((t_43) | (t_45));
if (t_46) != 0 {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_48 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_49 = __nm_cat(&*(Arc::<str>::from("an average")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_50 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_47, t_48, t_49);
r_54 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_50)) };
} else {
if (((__nm_blt(x_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_40.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_51 = ((__nm_btos(x_40)) as i64);
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_51)) };
t_53 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_52)) };
r_54 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_53)) };
}
r_55 = r_54;
}
r_81 = r_55;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_56 = a1.f_3.clone();
x_57 = k_std_map_keys_1fd3cafd(t_56);
t_58 = __nm_bofu((((x_57.len() as u64)) as u128));
t_59 = Big::S(0i64);
t_60 = __nm_beq(t_58, t_59);
if (t_60) != 0 {
t_61 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_66 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_61)) };
} else {
t_62 = Big::S(0i64);
t_63 = __nm_bofu((((x_57.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_64 = x_57[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
t_65 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_64)) };
r_66 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_65)) };
}
r_81 = r_66;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_67 = a1.f_3.clone();
x_68 = k_std_map_keys_1fd3cafd(t_67);
t_69 = __nm_bofu((((x_68.len() as u64)) as u128));
t_70 = Big::S(0i64);
t_71 = __nm_beq(t_69, t_70);
if (t_71) != 0 {
t_72 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_79 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_72)) };
} else {
t_73 = __nm_bofu((((x_68.len() as u64)) as u128));
t_74 = Big::S(1i64);
t_75 = __nm_bsub(t_73, t_74);
t_76 = __nm_bofu((((x_68.len() as u64)) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_ble(t_76, t_75.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_77 = x_68[__nm_ix(((__nm_btos(t_75)) as u64))].clone();
t_78 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_77)) };
r_79 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_78)) };
}
r_81 = r_79;
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_80 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_81 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_80)) };
}
_ => {
__nm_trap();
}
}
}
return r_81;
}

pub fn k_strata_kernel_templates_is_template_chan_9a9c6a4f(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_25: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_28: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_29: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_31: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_37: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_40: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_44: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_61: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_62: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_67: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
v_83 = __f4.clone();
v_84 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_5: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_6: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_40: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_41: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_53: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_54: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_55: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_56: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_61: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_63: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_64: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_65: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_66: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_68: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_69: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_70: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_71: u64 = 0u64;
let mut v_72: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_73: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_76: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_77: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_78: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_79: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_85: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_86: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_87: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_88: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_89: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_90: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_91: u64 = 0u64;
let mut v_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_94: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_95: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_96: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_97: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_98: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_100: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_101: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a1: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.refine_needs");
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_101 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_28 = __f0.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_29 = __f0.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
t_36 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_1.clone(), v_32.clone(), v_33);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_58 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_std_map_entries_53c3aff2(v_34);
t_39 = v_37.f_6.clone();
t_40 = t_39;
t_42 = 0u64;
t_43 = (t_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_38[__nm_ix(t_42)].clone();
t_45 = t_41.f_1.clone();
t_46 = k_strata_kernel_types_Value_is_null_1f043704(t_45);
t_47 = ((t_46) ^ (1u8));
if (t_47) != 0 {
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_49 = t_41.f_0.clone();
t_50 = t_41.f_1.clone();
r_53 = k_std_map_insert_a112722b_u(t_48, t_40, t_49, t_50);
} else {
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = t_41.f_0.clone();
r_53 = k_std_map_remove_2e3a8cee_u(t_51, t_40, t_52);
}
t_40 = r_53;
t_42 = (t_42).wrapping_add(1u64);
}
x_54 = t_40;
x_55 = k_std_set_empty_e303dcfe();
t_56 = v_1.f_5.clone();
t_57 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(t_56, x_55, v_32, x_54);
r_58 = k_std_set_elements_51b64cf8(t_57);
}
_ => {
__nm_trap();
}
}
}
r_100 = r_58;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
v_65 = __f3.clone();
v_66 = __f4.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
v_70 = __f3.clone();
v_71 = __f4.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_100 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_1, v_72, v_73);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_75 = __f0.clone();
t_76 = v_1.f_0.clone();
r_100 = k_strata_kernel_ledger_intent_needs_b95cc166_u(t_76, v_75);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_77 = __f0.clone();
t_78 = v_1.f_0.clone();
r_100 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(t_78, v_77);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_100 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_79, v_80);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
t_88 = k_strata_kernel_holds_intent_of_c57e0e9d(v_85);
tcp_a0 = a0;
tcp_a1 = t_88;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
v_91 = __f2.clone();
v_92 = __f3.clone();
t_93 = v_1.f_5.clone();
t_94 = k_strata_kernel_holds_needs_of_f44f386c_u(t_93, v_89);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_96 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_95 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = v_95;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_100 = r_96;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
return r_101;
}
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = k_strata_kernel_world_World_state_187bb2af_u(a0, t_0);
return k_strata_kernel_aggregates_run_aae142fb_u(t_1, a1, a2);
}

pub fn k_strata_kernel_world_World_state_187bb2af_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Tstrata_types_State {
let mut t_0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.clone();
t_2 = k_std_map_get_ed2bccf9_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = k_strata_kernel_state_State_absent_aac29a6d(a1);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_state_State_complete_22d8e89c(v_3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

