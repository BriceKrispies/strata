#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_int::*;
use nmkp_std_set::*;
use nmkp_std_str_cyc_1::*;
use nmkp_std_str_cyc_2::*;
use nmkp_std_str_cyc_3::*;
use nmkp_std_str_cyc_4::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_debug::*;
use nmkp_strata_kernel_expr_cyc::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_model_core::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_read::*;
use nmkp_strata_kernel_schema::*;
use nmkp_strata_kernel_scoped::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_types::*;

#[derive(Clone)]
pub struct Tstd_Map_8da33cbf {
pub f_0: Arc<Vec<Tstd_Tuple2_a62a73c8>>,
}

impl Tstd_Map_8da33cbf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_8da33cbf { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_e838bb02 {
pub f_0: Arc<Vec<Tstd_Tuple2_adeac801>>,
}

impl Tstd_Map_e838bb02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_e838bb02 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_0802e22f {
C0,
C1(Tstrata_kernel_summary_Declared),
}
#[derive(Clone)]
pub struct Tstd_Option_0802e22f { pub v: Arc<__nm_Tstd_Option_0802e22f> }

impl Tstd_Option_0802e22f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) } }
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
pub struct Tstd_Tuple2_a62a73c8 {
pub f_0: Arc<Vec<Tstd_Tuple2_07de8b64>>,
pub f_1: Arc<Vec<Tstrata_kernel_aggregates_Row>>,
}

impl Tstd_Tuple2_a62a73c8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a62a73c8 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_adeac801 {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_summary_Declared,
}

impl Tstd_Tuple2_adeac801 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_adeac801 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } } }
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
pub struct Tstrata_kernel_summary_Acc {
pub f_0: i128,
pub f_1: i128,
pub f_2: i128,
pub f_3: Tstd_Map_787012b6,
}

impl Tstrata_kernel_summary_Acc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Acc { f_0: 0i128, f_1: 0i128, f_2: 0i128, f_3: Tstd_Map_787012b6 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_summary_Declared {
pub f_0: Tstrata_types_QueryDef,
pub f_1: Tstrata_types_AggregateDef,
pub f_2: Tstrata_types_SummaryDecl,
}

impl Tstrata_kernel_summary_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } }
}

pub fn k_std_array_bsearch_1d853553_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_b831b94c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4d5a2c94_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>, mut a2: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a3: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9ed2e08e_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_go_b831b94c_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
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

pub fn k_std_array_concat_224a322d_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Arc<Vec<Tstd_Tuple2_adeac801>>) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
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

pub fn k_std_array_insert_at_8541543f_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Big, mut a2: Tstd_Tuple2_adeac801) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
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
return k_std_array_concat_224a322d_u(t_3, t_7);
}

pub fn k_std_fst_0cc6cba2(mut a0: Tstd_Tuple2_adeac801) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_std_fst_16c2b486(mut a0: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
return a0.f_0.clone();
}

fn k_std_map_empty_5253eb1d__nm_init() -> Tstd_Map_e838bb02 {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_adeac801>::new());
return Tstd_Map_e838bb02 { f_0: t_0 };
}

pub fn k_std_map_empty_5253eb1d() -> Tstd_Map_e838bb02 {
thread_local! { static __NM_C: Tstd_Map_e838bb02 = k_std_map_empty_5253eb1d__nm_init(); }
__NM_C.with(|c| c.clone())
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

pub fn k_std_map_entries_0733fae9(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
return a0.f_0.clone();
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

pub fn k_std_map_get_fde456ee_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>) -> Tstd_Option_0802e22f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_6: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_7: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
x_0 = k_std_map_search_a86fbae0_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_0733fae9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C1(t_6)) };
} else {
r_7 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) };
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

pub fn k_std_map_insert_72ef31d5_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>, mut a3: Tstrata_kernel_summary_Declared) -> Tstd_Map_e838bb02 {
let mut x_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_0733fae9(a1.clone());
x_1 = k_std_map_search_a86fbae0_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_8541543f_u(x_0, t_8, t_9);
}
return Tstd_Map_e838bb02 { f_0: r_10 };
}

pub fn k_std_map_search_7aa4ee6e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_std_fst_16c2b486(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_1 = k_std_map_entries_d69e4caf(a1);
return k_std_array_bsearch_4d5a2c94_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_a86fbae0_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<str> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>) };
t_1 = k_std_map_entries_0733fae9(a1);
return k_std_array_bsearch_1d853553_u(a0, t_0, t_1, a2);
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

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut t_0: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
t_0 = a0.f_6.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut t_0: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = a0.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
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

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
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

pub fn k_strata_kernel_summary_Acc_of_e3839de6(mut a0: Tstrata_types_SummaryGroup) -> Tstrata_kernel_summary_Acc {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_6: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut r_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut r_48: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_49: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_50: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut r_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut r_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut r_67: i128 = 0i128;
let mut x_68: i128 = 0i128;
let mut t_69: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_70: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_71: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_72: Tstrata_types_SummaryCount = Tstrata_types_SummaryCount::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_78: i64 = 0i64;
let mut t_79: i128 = 0i128;
let mut x_80: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_81: i64 = 0i64;
let mut t_82: i128 = 0i128;
let mut t_83: i64 = 0i64;
let mut t_84: i128 = 0i128;
t_0 = a0.f_3.clone();
t_1 = k_std_str_bytes_33c0a508(t_0);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = Big::S(0i64);
t_5 = Tstd_Tuple3_91cd3e37 { f_0: t_2, f_1: t_3, f_2: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_1[__nm_ix(t_8)].clone();
x_11 = __nm_bofu(((t_7) as u128));
t_12 = Big::S(48i64);
x_13 = __nm_bsub(x_11.clone(), t_12);
t_14 = t_6.f_2.clone();
t_15 = Big::S(3i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
t_17 = t_6.f_0.clone();
t_18 = t_6.f_1.clone();
t_19 = Big::S(3i64);
r_50 = Tstd_Tuple3_91cd3e37 { f_0: t_17, f_1: t_18, f_2: t_19 };
} else {
t_20 = Big::S(48i64);
t_21 = __nm_ble(t_20, x_11.clone());
t_22 = Big::S(57i64);
t_23 = __nm_ble(x_11.clone(), t_22);
t_24 = ((t_21) & (t_23));
if (t_24) != 0 {
t_25 = t_6.f_0.clone();
t_26 = Big::S(10i64);
t_27 = __nm_bmul(t_25, t_26);
t_28 = __nm_badd(t_27, x_13);
t_29 = t_6.f_1.clone();
t_30 = Big::S(2i64);
r_49 = Tstd_Tuple3_91cd3e37 { f_0: t_28, f_1: t_29, f_2: t_30 };
} else {
t_31 = t_6.f_2.clone();
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
t_34 = Big::S(43i64);
t_35 = __nm_beq(x_11.clone(), t_34);
t_36 = Big::S(45i64);
t_37 = __nm_beq(x_11.clone(), t_36);
t_38 = ((t_35) | (t_37));
t_39 = ((t_33) & (t_38));
if (t_39) != 0 {
t_40 = t_6.f_0.clone();
t_41 = Big::S(45i64);
t_42 = __nm_beq(x_11, t_41);
if (t_42) != 0 {
r_43 = Big::S(1i64);
} else {
r_43 = t_6.f_1.clone();
}
t_44 = Big::S(1i64);
r_48 = Tstd_Tuple3_91cd3e37 { f_0: t_40, f_1: r_43, f_2: t_44 };
} else {
t_45 = t_6.f_0.clone();
t_46 = t_6.f_1.clone();
t_47 = Big::S(3i64);
r_48 = Tstd_Tuple3_91cd3e37 { f_0: t_45, f_1: t_46, f_2: t_47 };
}
r_49 = r_48;
}
r_50 = r_49;
}
t_6 = r_50;
t_8 = (t_8).wrapping_add(1u64);
}
t_51 = t_6.f_2.clone();
t_52 = Big::S(2i64);
t_53 = __nm_beq(t_51, t_52);
t_54 = t_6.f_0.clone();
t_55 = t_6.f_1.clone();
t_56 = Big::S(1i64);
t_57 = __nm_beq(t_55, t_56);
if (t_57) != 0 {
r_58 = __nm_blit("170141183460469231731687303715884105728");
} else {
r_58 = __nm_blit("170141183460469231731687303715884105727");
}
t_59 = __nm_ble(t_54, r_58);
t_60 = ((t_53) & (t_59));
if (t_60) != 0 {
t_61 = t_6.f_1.clone();
t_62 = Big::S(1i64);
t_63 = __nm_beq(t_61, t_62);
if (t_63) != 0 {
t_64 = t_6.f_0.clone();
r_65 = __nm_bneg(t_64);
} else {
r_65 = t_6.f_0.clone();
}
if (((__nm_blt(r_65.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), r_65.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_67 = ((__nm_btos(r_65)) as i128);
} else {
t_66 = Big::S(0i64);
if (((__nm_blt(t_66.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_66.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_67 = ((__nm_btos(t_66)) as i128);
}
x_68 = r_67;
t_69 = a0.f_4.clone();
t_70 = k_std_map_empty_7a2b7f79();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
t_76 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_77 = t_72.f_0.clone();
t_78 = t_72.f_1.clone();
t_79 = ((t_78) as i128);
t_71 = k_std_map_insert_a1f5ebd0_u(t_76, t_71, t_77, t_79);
t_73 = (t_73).wrapping_add(1u64);
}
x_80 = t_71;
t_81 = a0.f_1.clone();
t_82 = ((t_81) as i128);
t_83 = a0.f_2.clone();
t_84 = ((t_83) as i128);
return Tstrata_kernel_summary_Acc { f_0: t_82, f_1: t_84, f_2: x_68, f_3: x_80 };
}

pub fn k_strata_kernel_summary_DAY_MS_f8ff4cff(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_summary_admitted_626bdf3f_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut x_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_265ff280 = Tstd_Option_265ff280::__nm_zero();
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
x_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1.clone());
t_1 = k_strata_kernel_types_Value_is_null_1f043704(x_0.clone());
if (t_1) != 0 {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
} else {
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_3a4410c1_u(t_2, a2, a1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_265ff280::C0 => {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_4, x_0.clone());
if (t_5) != 0 {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_0)) };
} else {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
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
return r_8;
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

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u(mut a0: Tstrata_types_TimeBucket, mut a1: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_4: i64 = 0i64;
let mut r_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut x_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut x_21: Big = Big::default();
let mut t_22: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_23: u32 = 0u32;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut r_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut x_34: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut r_37: i64 = 0i64;
let mut x_38: i64 = 0i64;
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut x_52: Big = Big::default();
t_0 = Big::S(1440i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1440i64);
t_3 = a0.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_5 = Big::S(0i64);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_4 = __f0.clone();
r_5 = __nm_bofs(((v_4) as i128));
}
_ => {
__nm_trap();
}
}
}
t_6 = k_std_int_min_dc475d91_u(t_2, r_5);
x_7 = k_std_int_max_e3d80f03_u(t_1, t_6);
t_8 = Big::S(60000i64);
x_9 = __nm_bmul(x_7, t_8);
t_10 = __nm_blit("9223372036854775808");
t_11 = __nm_bneg(t_10);
t_12 = Big::S(9223372036854775807i64);
t_13 = __nm_bofs(((a1) as i128));
t_14 = __nm_badd(t_13, x_9.clone());
t_15 = k_std_int_min_dc475d91_u(t_12, t_14);
x_16 = k_std_int_max_e3d80f03_u(t_11, t_15);
if (((__nm_blt(x_16.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_16.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_17 = ((__nm_btos(x_16)) as i64);
t_18 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
x_19 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_17, t_18);
t_20 = a0.f_0.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_37 = x_19;
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
x_21 = __nm_bofs(((x_19) as i128));
t_22 = a0.f_2.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_26 = Big::S(0i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_23 = __f0.clone();
t_24 = __nm_bofu(((v_23) as u128));
t_25 = Big::S(6i64);
r_26 = k_std_int_min_dc475d91_u(t_24, t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = Big::S(3i64);
t_29 = __nm_badd(x_21.clone(), t_28);
t_30 = __nm_bsub(t_29, x_27);
t_31 = Big::S(7i64);
t_32 = k_std_int_rem_euclid_cb15806e_u(t_30, t_31);
t_33 = __nm_bsub(x_21, t_32);
if (((__nm_blt(t_33.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_37 = ((__nm_btos(t_33)) as i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
x_34 = k_strata_kernel_summary_civil_from_days_7537ac48(x_19);
t_35 = x_34.f_0.clone();
t_36 = x_34.f_1.clone();
r_37 = k_strata_kernel_summary_days_from_civil_f9583f43_u(t_35, t_36, (1u64 as i64));
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
x_39 = __nm_bofs(((x_38) as i128));
t_40 = __nm_blit("9223372036854775808");
t_41 = __nm_bneg(t_40);
t_42 = Big::S(9223372036854775807i64);
t_43 = Big::S(86400000i64);
t_44 = __nm_bmul(x_39, t_43);
t_45 = k_std_int_min_dc475d91_u(t_42, t_44);
x_46 = k_std_int_max_e3d80f03_u(t_41, t_45);
t_47 = __nm_blit("9223372036854775808");
t_48 = __nm_bneg(t_47);
t_49 = Big::S(9223372036854775807i64);
t_50 = __nm_bsub(x_46, x_9);
t_51 = k_std_int_min_dc475d91_u(t_49, t_50);
x_52 = k_std_int_max_e3d80f03_u(t_48, t_51);
if (((__nm_blt(x_52.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_52.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(x_52)) as i64);
}

pub fn k_strata_kernel_summary_civil_from_days_7537ac48(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut t_0: i64 = 0i64;
let mut x_1: i64 = 0i64;
let mut x_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut x_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut x_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: u8 = 0u8;
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
let mut r_26: i64 = 0i64;
let mut x_27: i64 = 0i64;
let mut t_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: u8 = 0u8;
let mut r_31: i64 = 0i64;
let mut t_32: i64 = 0i64;
let mut x_33: i64 = 0i64;
t_0 = (a0).wrapping_add((719468u64 as i64));
if ((((((((a0) ^ (t_0))) & ((((719468u64 as i64)) ^ (t_0))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_1 = t_0;
x_2 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_1, (146097u64 as i64));
t_3 = (x_2).wrapping_mul((146097u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_3) / (x_2))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_4 = (x_1).wrapping_sub(t_3);
if ((((((((x_1) ^ (t_3))) & (((x_1) ^ (t_4))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_5 = t_4;
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_6 = ((x_5) / ((1460u64 as i64)));
t_7 = (x_5).wrapping_sub(t_6);
if ((((((((x_5) ^ (t_6))) & (((x_5) ^ (t_7))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_8 = ((x_5) / ((36524u64 as i64)));
t_9 = (t_7).wrapping_add(t_8);
if ((((((((t_7) ^ (t_9))) & (((t_8) ^ (t_9))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_10 = ((x_5) / ((146096u64 as i64)));
t_11 = (t_9).wrapping_sub(t_10);
if ((((((((t_9) ^ (t_10))) & (((t_9) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_12 = ((t_11) / ((365u64 as i64)));
t_13 = ((365u64 as i64)).wrapping_mul(x_12);
if (((((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_12) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((365u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_13) / ((365u64 as i64)))) != (x_12)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_14 = ((x_12) / ((4u64 as i64)));
t_15 = (t_13).wrapping_add(t_14);
if ((((((((t_13) ^ (t_15))) & (((t_14) ^ (t_15))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_16 = ((x_12) / ((100u64 as i64)));
t_17 = (t_15).wrapping_sub(t_16);
if ((((((((t_15) ^ (t_16))) & (((t_15) ^ (t_17))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_18 = (x_5).wrapping_sub(t_17);
if ((((((((x_5) ^ (t_17))) & (((x_5) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_19 = t_18;
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
if (((((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_19) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((5u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_20) / ((5u64 as i64)))) != (x_19)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_21 = (t_20).wrapping_add((2u64 as i64));
if ((((((((t_20) ^ (t_21))) & ((((2u64 as i64)) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
t_24 = (x_22).wrapping_add((3u64 as i64));
if ((((((((x_22) ^ (t_24))) & ((((3u64 as i64)) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_26 = t_24;
} else {
t_25 = (x_22).wrapping_sub((9u64 as i64));
if ((((((((x_22) ^ ((9u64 as i64)))) & (((x_22) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_26 = t_25;
}
x_27 = r_26;
t_28 = (x_2).wrapping_mul((400u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_28) / (x_2))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_29 = (x_12).wrapping_add(t_28);
if ((((((((x_12) ^ (t_29))) & (((t_28) ^ (t_29))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_30 = (((x_27) <= ((2u64 as i64))) as u8);
if (t_30) != 0 {
r_31 = (1u64 as i64);
} else {
r_31 = (0u64 as i64);
}
t_32 = (t_29).wrapping_add(r_31);
if ((((((((t_29) ^ (t_32))) & (((r_31) ^ (t_32))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_33 = t_32;
return Tstd_Tuple2_ebe226a8 { f_0: x_33, f_1: x_27 };
}

pub fn k_strata_kernel_summary_days_from_civil_f9583f43_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut t_1: i64 = 0i64;
let mut r_2: i64 = 0i64;
let mut x_3: i64 = 0i64;
let mut x_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut x_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut x_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut t_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
t_1 = (a0).wrapping_sub((1u64 as i64));
if ((((((((a0) ^ ((1u64 as i64)))) & (((a0) ^ (t_1))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_2 = t_1;
} else {
r_2 = a0;
}
x_3 = r_2;
x_4 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_3, (400u64 as i64));
t_5 = (x_4).wrapping_mul((400u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_5) / (x_4))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_6 = (x_3).wrapping_sub(t_5);
if ((((((((x_3) ^ (t_5))) & (((x_3) ^ (t_6))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_7 = t_6;
t_8 = (a1).wrapping_add((9u64 as i64));
if ((((((((a1) ^ (t_8))) & ((((9u64 as i64)) ^ (t_8))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_9 = ((t_8) % ((12u64 as i64)));
t_10 = ((153u64 as i64)).wrapping_mul(x_9);
if (((((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_9) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((153u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_10) / ((153u64 as i64)))) != (x_9)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_11 = (t_10).wrapping_add((2u64 as i64));
if ((((((((t_10) ^ (t_11))) & ((((2u64 as i64)) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_12 = ((t_11) / ((5u64 as i64)));
t_13 = (t_12).wrapping_add(a2);
if ((((((((t_12) ^ (t_13))) & (((a2) ^ (t_13))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_14 = (t_13).wrapping_sub((1u64 as i64));
if ((((((((t_13) ^ ((1u64 as i64)))) & (((t_13) ^ (t_14))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_15 = t_14;
t_16 = (x_7).wrapping_mul((365u64 as i64));
if ((((((x_7) == ((18446744073709551615u64 as i64))) as u8)) & (((((365u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_7) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_16) / (x_7))) != ((365u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_7) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if ((((((((t_16) ^ (t_18))) & (((t_17) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_19 = ((x_7) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
if ((((((((t_18) ^ (t_19))) & (((t_18) ^ (t_20))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_21 = (t_20).wrapping_add(x_15);
if ((((((((t_20) ^ (t_21))) & (((x_15) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_22 = t_21;
t_23 = (x_4).wrapping_mul((146097u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_23) / (x_4))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_24 = (t_23).wrapping_add(x_22);
if ((((((((t_23) ^ (t_24))) & (((x_22) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_25 = (t_24).wrapping_sub((719468u64 as i64));
if ((((((((t_24) ^ ((719468u64 as i64)))) & (((t_24) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
return t_25;
}

pub fn k_strata_kernel_summary_declared_36903441(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_e838bb02 {
let mut t_0: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_3: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_4: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_9: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_11: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_17: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_18: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_19: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_25: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_26: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut r_27: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
t_0 = a0.f_8.clone();
t_1 = k_std_map_entries_0d6dd72b(t_0);
t_2 = k_std_map_empty_5253eb1d();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.summary.declared");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.clone();
t_9 = t_8.f_6.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_27 = t_3;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_10 = __f0.clone();
t_11 = t_3;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.summary.declared");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_16 = t_12.f_9.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_26 = t_11;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_4.f_0.clone();
t_19 = t_12.f_0.clone();
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = t_18.f_0.clone();
t_22 = t_19.f_0.clone();
t_23 = k_strata_kernel_summary_key_fbce29db_u(t_21, t_22);
t_24 = t_4.f_1.clone();
t_25 = Tstrata_kernel_summary_Declared { f_0: t_24, f_1: t_12, f_2: v_17 };
r_26 = k_std_map_insert_72ef31d5_u(t_20, t_11, t_23, t_25);
}
_ => {
__nm_trap();
}
}
}
t_11 = r_26;
t_13 = (t_13).wrapping_add(1u64);
}
r_27 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_27;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_11: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_12: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_13: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_57: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut r_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_68: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut r_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_77: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut r_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_85: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut r_93: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut v_94: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_97: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut v_102: u8 = 0u8;
let mut t_103: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_107: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_108: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_110: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_117: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_118: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_119: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_120: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_123: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_124: u8 = 0u8;
let mut t_125: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_128: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_129: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_134: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_135: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_136: u8 = 0u8;
let mut t_137: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_138: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_143: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_144: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_145: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_146: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_148: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: u64 = 0u64;
let mut t_151: u64 = 0u64;
let mut v_153: u8 = 0u8;
let mut t_154: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_155: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_156: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_157: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_158: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut r_162: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_163: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut r_165: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_166: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_167: u8 = 0u8;
let mut t_168: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: u8 = 0u8;
let mut t_172: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_174: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_175: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_176: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_177: u64 = 0u64;
let mut t_178: u64 = 0u64;
let mut v_180: u8 = 0u8;
let mut t_181: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_182: u8 = 0u8;
let mut t_183: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_184: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_186: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_187: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_188: u8 = 0u8;
let mut x_189: u8 = 0u8;
let mut t_190: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_191: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_193: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_194: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut v_198: u8 = 0u8;
let mut t_199: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_203: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_206: u8 = 0u8;
let mut t_207: u8 = 0u8;
let mut t_208: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_209: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_210: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: u8 = 0u8;
let mut t_215: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut r_224: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut r_225: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_226: Arc<str> = Arc::<str>::from("");
let mut r_227: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_228: u8 = 0u8;
let mut t_229: u8 = 0u8;
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut r_236: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_239: Arc<str> = Arc::<str>::from("");
let mut r_240: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_241: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut r_243: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_244: Arc<str> = Arc::<str>::from("");
let mut r_245: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_248: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_249: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_250: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = a1.f_2.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = a0.f_1.clone();
t_5 = t_0.f_1.clone();
t_6 = k_std_map_get_72d7be2b_u(t_3, t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_7 = t_0.f_1.clone();
t_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_8));
r_250 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0.clone();
x_11 = v_10.f_2.clone();
t_12 = t_1.f_1.clone();
t_13 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
t_14 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_12, t_13);
if (t_14) != 0 {
r_249 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::<str>::from("a top list is not maintained"))) };
} else {
t_15 = t_0.f_3.clone();
t_16 = k_std_set_size_09cafd70(t_15);
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
t_20 = t_0.f_0.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" takes parameters")));
r_248 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_23)) };
} else {
t_24 = t_0.f_2.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = t_1.f_2.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_30 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_27 = __f0.clone();
t_28 = Arc::new(Vec::<Arc<str>>::new());
t_29 = v_27.f_0.clone();
r_30 = { let mut __t = t_28; let __v = t_29; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = t_1.f_3.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_35 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_32 = __f0.clone();
t_33 = Arc::new(Vec::<Arc<str>>::new());
t_34 = v_32.f_0.clone();
r_35 = { let mut __t = t_33; let __v = t_34; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = k_std_array_concat_2da9cacc_u(r_30, r_35);
t_37 = t_1.f_4.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_41 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Arc::new(Vec::<Arc<str>>::new());
t_40 = v_38.f_0.clone();
r_41 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_42 = k_std_array_concat_2da9cacc_u(t_36, r_41);
t_43 = t_0.f_7.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_51 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_44 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_45(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_47 = Arc::new(Vec::<Arc<str>>::new());
t_48 = 0u64;
t_49 = (v_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
{ let __v = (&*(t_46.clone()))(v_44[__nm_ix(t_48)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_47, __v); }
t_48 = (t_48).wrapping_add(1u64);
}
r_51 = t_47;
}
_ => {
__nm_trap();
}
}
}
t_52 = k_std_array_concat_2da9cacc_u(t_42, r_51);
t_53 = k_std_set_of_array_7ceb5b19_u(t_25, t_52);
r_93 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_53)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_kernel_summary_non_local_28e81b01(v_54.clone());
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_56 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_57 = t_1.f_2.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_61 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_58 = __f0.clone();
t_59 = Arc::new(Vec::<Arc<str>>::new());
t_60 = v_58.f_0.clone();
r_61 = { let mut __t = t_59; let __v = t_60; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_62 = t_1.f_3.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_66 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_63 = __f0.clone();
t_64 = Arc::new(Vec::<Arc<str>>::new());
t_65 = v_63.f_0.clone();
r_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_67 = k_std_array_concat_2da9cacc_u(r_61, r_66);
t_68 = t_1.f_4.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_72 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Arc::new(Vec::<Arc<str>>::new());
t_71 = v_69.f_0.clone();
r_72 = { let mut __t = t_70; let __v = t_71; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_73 = k_std_array_concat_2da9cacc_u(t_67, r_72);
t_74 = t_0.f_7.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_82 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_75 = __f0.clone();
t_77 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_76(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = 0u64;
t_80 = (v_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
{ let __v = (&*(t_77.clone()))(v_75[__nm_ix(t_79)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_78, __v); }
t_79 = (t_79).wrapping_add(1u64);
}
r_82 = t_78;
}
_ => {
__nm_trap();
}
}
}
t_83 = k_std_array_concat_2da9cacc_u(t_73, r_82);
t_84 = k_std_set_of_array_7ceb5b19_u(t_56, t_83);
t_85 = k_strata_kernel_summary_fields_read_70f95827_u(v_54, t_84);
r_92 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_85)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_86 = __f0.clone();
t_87 = t_0.f_0.clone();
t_88 = t_87.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from("the filter of query ")), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" ")));
t_91 = __nm_cat(&*(t_90), &*(v_86));
r_92 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_91)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_93;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
v_94 = __f0.clone();
t_95 = k_std_set_elements_d9bfcab4(v_94);
t_96 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
{ let __nm_s = t_97.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_102 = __f0.clone();
t_103 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_98.clone());
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_104 = __f0.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_106 = k_std_map_get_57f6cd71_u(t_105, x_11.clone(), v_104);
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_107 = __f0.clone();
t_108 = v_107.f_6.clone();
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_117 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_109 = __f0.clone();
t_110 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_111 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_110)) };
t_112 = k_strata_types_Expr_eq_d8adcf0d_u(v_109, t_111);
t_113 = ((t_112) ^ (1u8));
if (t_113) != 0 {
t_114 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_98));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" has a read rule, so readers of the class may see different records")));
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_115)) };
} else {
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_117 = r_116;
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
r_120 = r_118;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_121 = __f0.clone();
r_122 = t_97;
}
_ => {
__nm_trap();
}
}
}
t_97 = r_122;
t_99 = (t_99).wrapping_add(1u64);
}
x_123 = t_97;
{ let __nm_s = x_123.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_124 = __f0.clone();
t_125 = t_1.f_3.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_128 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_126 = __f0.clone();
t_127 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_128 = { let mut __t = t_127; let __v = v_126; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_129 = t_1.f_4.clone();
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_132 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_130 = __f0.clone();
t_131 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_132 = { let mut __t = t_131; let __v = v_130; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_133 = k_std_array_concat_02eb6597_u(r_128, r_132);
t_134 = t_1.f_1.clone();
t_135 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
t_136 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_134, t_135);
t_137 = t_1.f_1.clone();
t_138 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
t_139 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_137, t_138);
t_140 = ((t_136) | (t_139));
if (t_140) != 0 {
t_141 = t_1.f_2.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_144 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_142 = __f0.clone();
t_143 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_144 = { let mut __t = t_143; let __v = v_142; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
} else {
r_145 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
t_146 = k_std_array_concat_02eb6597_u(t_133, r_145);
t_147 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_148 = t_147;
t_150 = 0u64;
t_151 = (t_146.len() as u64);
'l_L_152: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_150) >= (t_151)) as u8)) != 0 {
break 'l_L_152;
} else {
}
t_149 = t_146[__nm_ix(t_150)].clone();
{ let __nm_s = t_148.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_153 = __f0.clone();
t_154 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_155 = k_std_map_get_57f6cd71_u(t_154, x_11.clone(), t_149.clone());
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_163 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_156 = __f0.clone();
t_157 = v_156.f_7.clone();
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_162 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_158 = __f0.clone();
t_159 = t_149.f_0.clone();
t_160 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is personal, and a summary keeps its group keys and its minimum or maximum as plain values that cannot be sealed to one subject")));
r_162 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_161)) };
}
_ => {
__nm_trap();
}
}
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
r_165 = r_163;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_164 = __f0.clone();
r_165 = t_148;
}
_ => {
__nm_trap();
}
}
}
t_148 = r_165;
t_150 = (t_150).wrapping_add(1u64);
}
x_166 = t_148;
{ let __nm_s = x_166.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_167 = __f0.clone();
t_168 = t_2.f_0.clone();
t_169 = k_std_set_size_906a4d9b(t_168);
t_170 = Big::S(0i64);
t_171 = __nm_beq(t_169, t_170);
if (t_171) != 0 {
r_241 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::<str>::from("the audience names no role"))) };
} else {
t_172 = t_2.f_0.clone();
t_173 = k_std_set_elements_7ed4fff1(t_172);
t_174 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_175 = t_174;
t_177 = 0u64;
t_178 = (t_173.len() as u64);
'l_L_179: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_177) >= (t_178)) as u8)) != 0 {
break 'l_L_179;
} else {
}
t_176 = t_173[__nm_ix(t_177)].clone();
{ let __nm_s = t_175.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_180 = __f0.clone();
t_181 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_182 = k_strata_types_RoleId_eq_72a603d0_u(t_176.clone(), t_181);
t_183 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_184 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.clone(), t_176.clone());
t_185 = t_0.f_1.clone();
t_186 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
t_187 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_185, t_186)) };
t_188 = k_std_set_has_81408bc7_u(t_183, t_184, t_187);
x_189 = ((t_182) | (t_188));
t_190 = a0.f_6.clone();
t_191 = k_std_map_values_8f64977d(t_190);
t_192 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(x_189)) };
t_193 = t_192;
t_195 = 0u64;
t_196 = (t_191.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = t_191[__nm_ix(t_195)].clone();
{ let __nm_s = t_193.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_198 = __f0.clone();
t_199 = t_194.f_1.clone();
t_200 = k_strata_types_RoleId_eq_72a603d0_u(t_199, t_176.clone());
t_201 = ((t_200) ^ (1u8));
t_202 = t_194.f_2.clone();
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_203 = __f0.clone();
t_204 = t_0.f_1.clone();
r_206 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_203, t_204);
}
__nm_Tstrata_types_Resource::C1 => {
r_206 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_206 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_206 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_205 = __f0.clone();
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_207 = ((r_206) ^ (1u8));
t_208 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_209 = t_194.f_3.clone();
t_210 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_211 = k_std_set_has_996aac9e_u(t_208, t_209, t_210);
t_212 = ((t_211) ^ (1u8));
t_213 = ((t_207) | (t_212));
t_214 = ((t_201) | (t_213));
if (t_214) != 0 {
r_225 = t_193;
} else {
t_215 = t_194.f_4.clone();
{ let __nm_s = t_215;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_224 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(1u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_216 = __f0.clone();
t_217 = t_194.f_0.clone();
t_218 = t_217.f_0.clone();
t_219 = __nm_cat(&*(Arc::<str>::from("read policy ")), &*(t_218));
t_220 = __nm_cat(&*(t_219), &*(Arc::<str>::from(" of role ")));
t_221 = t_176.f_0.clone();
t_222 = __nm_cat(&*(t_220), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(" has a condition")));
r_224 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_223)) };
}
_ => {
__nm_trap();
}
}
}
r_225 = r_224;
}
r_227 = r_225;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_226 = __f0.clone();
r_227 = t_193;
}
_ => {
__nm_trap();
}
}
}
t_193 = r_227;
t_195 = (t_195).wrapping_add(1u64);
}
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_228 = __f0.clone();
t_229 = ((v_228) ^ (1u8));
if (t_229) != 0 {
t_230 = t_176.f_0.clone();
t_231 = __nm_cat(&*(Arc::<str>::from("role ")), &*(t_230));
t_232 = __nm_cat(&*(t_231), &*(Arc::<str>::from(" may not read every record of ")));
t_233 = t_0.f_1.clone();
t_234 = t_233.f_0.clone();
t_235 = __nm_cat(&*(t_232), &*(t_234));
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_235)) };
} else {
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_238 = r_236;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_237 = __f0.clone();
r_238 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_237)) };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_238;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_239 = __f0.clone();
r_240 = t_175;
}
_ => {
__nm_trap();
}
}
}
t_175 = r_240;
t_177 = (t_177).wrapping_add(1u64);
}
r_241 = t_175;
}
r_243 = r_241;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_242 = __f0.clone();
r_243 = x_166;
}
_ => {
__nm_trap();
}
}
}
r_245 = r_243;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_244 = __f0.clone();
r_245 = x_123;
}
_ => {
__nm_trap();
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
v_246 = __f0.clone();
r_247 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
}
r_249 = r_248;
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
return r_250;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_45(mut a0: Tstrata_types_FieldId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_76(mut a0: Tstrata_types_FieldId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_49: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
t_49 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_summary_fields_read_70f95827_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
return k_strata_kernel_aggregates_walk_312ba010_u(a0, t_49, a1);
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_0(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_summary_fields_read_70f95827_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_1(mut cp_3: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_2 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_6, cp_3, v_5);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_10, cp_3, v_8);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_11 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_12 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_13 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_14 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_15 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_22 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_23 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_28 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_29 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_30 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_47 = __f0.clone();
r_48 = cp_3;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_floor_div_dc1e7331_u(mut a0: i64, mut a1: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut r_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: i64 = 0i64;
let mut r_8: i64 = 0i64;
let mut r_9: i64 = 0i64;
t_0 = (((a1) == ((0u64 as i64))) as u8);
if (t_0) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("attempt to divide by zero")));
r_9 = r_1;
} else {
t_2 = __nm_bofs(((a0) as i128));
t_3 = __nm_bofs(((a1) as i128));
x_4 = k_std_int_div_euclid_e279a2e8_u(t_2, t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_ble(x_4.clone(), t_5);
if (t_6) != 0 {
if (((__nm_blt(x_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_8 = ((__nm_btos(x_4)) as i64);
} else {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("attempt to divide with overflow")));
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29) -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
let mut t_0: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_4: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut x_9: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_10: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_11: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_16: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_21: u8 = 0u8;
let mut t_22: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_23: i64 = 0i64;
let mut t_24: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_27: i64 = 0i64;
let mut t_28: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_48: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_49: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut x_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_56: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut r_77: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Option_e67dac91>::new());
t_1 = a1.f_3.clone();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
t_3 = a1.f_4.clone();
x_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_7 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_9 = Tstd_Tuple2_4c82d59a { f_0: t_5, f_1: t_8 };
t_10 = x_9;
t_12 = 0u64;
t_13 = (x_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = x_4[__nm_ix(t_12)].clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_77 = t_10;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_15 = __f0.clone();
x_16 = k_strata_kernel_summary_admitted_626bdf3f_u(a0.clone(), v_15, a2.clone());
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_17 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_58 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_20 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_20; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_22; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_23 = __f0.clone();
t_24 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_24; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
t_26 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_26; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_27 = __f0.clone();
t_28 = a1.f_8.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
t_29 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_40 = { let mut __t = t_29; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_30 = __f0.clone();
t_31 = t_10.f_0.clone();
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
if (t_33) != 0 {
t_34 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_35 = k_strata_kernel_summary_keyed_time_500fbdd5(v_27);
t_36 = k_strata_kernel_summary_bucket_start_55f19d9c_u(v_30, t_35);
t_37 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_36)) };
r_39 = { let mut __t = t_34; let __v = t_37; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
t_38 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_39 = { let mut __t = t_38; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_40;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_41 = __f0.clone();
t_42 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_42; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_43 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_summary_group_keys_9c9ebc17_u_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_47 = k_std_array_filter_f017a75d_u(t_46, v_43);
t_48 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_49 = k_std_set_of_array_d383da05_u(t_48, x_47);
x_50 = k_std_set_elements_3363022d(x_49);
t_51 = __nm_bofu((((x_50.len() as u64)) as u128));
t_52 = Big::S(0i64);
t_53 = __nm_beq(t_51, t_52);
if (t_53) != 0 {
t_54 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_55 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_56 = { let mut __t = t_54; let __v = t_55; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
r_56 = x_50;
}
r_57 = r_56;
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
x_59 = r_58;
t_60 = t_10.f_1.clone();
t_61 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_60[__nm_ix(t_64)].clone();
t_67 = t_62;
t_69 = 0u64;
t_70 = (x_59.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = x_59[__nm_ix(t_69)].clone();
t_72 = { let mut __t = t_63.clone(); let __v = t_68; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
{ let __v = t_72; __nm_push("strata.kernel.summary.group_keys", &mut t_67, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
t_62 = t_67;
t_64 = (t_64).wrapping_add(1u64);
}
x_73 = t_62;
t_74 = t_10.f_0.clone();
t_75 = Big::S(1i64);
t_76 = __nm_badd(t_74, t_75);
r_77 = Tstd_Tuple2_4c82d59a { f_0: t_76, f_1: x_73 };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_77;
t_12 = (t_12).wrapping_add(1u64);
}
return t_10.f_1.clone();
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_l_44(mut a0: Tstrata_types_Value) -> u8 {
let mut t_45: u8 = 0u8;
t_45 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_45) ^ (1u8));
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

pub fn k_strata_kernel_summary_key_fbce29db_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(a0), &*(Arc::<str>::from(".")));
return __nm_cat(&*(t_0), &*(a1));
}

pub fn k_strata_kernel_summary_keyed_time_500fbdd5(mut a0: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
t_0 = Big::S(9223372036854775807i64);
t_1 = __nm_bofs(((a0) as i128));
t_2 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
t_3 = __nm_bofs(((t_2) as i128));
t_4 = __nm_badd(t_1, t_3);
t_5 = k_std_int_min_dc475d91_u(t_0, t_4);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.summary.keyed_time", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(t_5)) as i64);
}

pub fn k_strata_kernel_summary_non_local_28e81b01(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut t_49: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>);
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_49 = { (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { k_strata_kernel_summary_non_local_28e81b01_l_0(_a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>) };
t_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return k_strata_kernel_aggregates_walk_712a9519_u(a0, t_49, t_50);
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_0(mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_non_local_28e81b01_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_1(mut cp_2: Tstd_Option_ac72a09a, mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_14: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = cp_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it follows a reference"))) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names a parameter"))) };
}
__nm_Tstrata_types_Expr::C4 => {
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names the clock"))) };
}
__nm_Tstrata_types_Expr::C5 => {
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names the principal"))) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it tests a role of the reader"))) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_11 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_12 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_19 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_20 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_21 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_26 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_27 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_28 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it follows a reference"))) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_45 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_47 = __f0.clone();
r_48 = cp_2;
}
_ => {
__nm_trap();
}
}
}
return r_48;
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

