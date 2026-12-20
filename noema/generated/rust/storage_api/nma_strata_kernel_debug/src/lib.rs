#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_strata_types::*;

pub fn k_strata_kernel_debug_array_0944478f_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_array_0944478f_u_k22c70a3f();
t_1 = k_strata_kernel_debug_array_0944478f_u_kd1cf0f53();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_0944478f_u_k87dc8e9e();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_0944478f_u_k9eb74fbc();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_0944478f_u_k22c70a3f__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_0944478f_u_k22c70a3f() -> Arc<String> { __nm_konst(12338455730372707732u64, "k_strata_kernel_debug_array_0944478f_u_k22c70a3f", k_strata_kernel_debug_array_0944478f_u_k22c70a3f__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_k87dc8e9e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_0944478f_u_k87dc8e9e() -> Arc<String> { __nm_konst(15109056497445003680u64, "k_strata_kernel_debug_array_0944478f_u_k87dc8e9e", k_strata_kernel_debug_array_0944478f_u_k87dc8e9e__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_k9eb74fbc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_0944478f_u_k9eb74fbc() -> Arc<String> { __nm_konst(11334739133553761083u64, "k_strata_kernel_debug_array_0944478f_u_k9eb74fbc", k_strata_kernel_debug_array_0944478f_u_k9eb74fbc__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9() -> Arc<String> { __nm_konst(18234869070571830969u64, "k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9", k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9__nm_init) }

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
if (a0) != 0 {
r_0 = k_strata_kernel_debug_bool_a84b00b3_kb9ac8469();
} else {
r_0 = k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb();
}
return r_0;
}

fn k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb() -> Arc<String> { __nm_konst(16548745542936185462u64, "k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb", k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb__nm_init) }

fn k_strata_kernel_debug_bool_a84b00b3_kb9ac8469__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_debug_bool_a84b00b3_kb9ac8469() -> Arc<String> { __nm_konst(9051779736135957709u64, "k_strata_kernel_debug_bool_a84b00b3_kb9ac8469", k_strata_kernel_debug_bool_a84b00b3_kb9ac8469__nm_init) }

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<String> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_map_44232892_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a2: Tstd_Map_53439446) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_map_44232892_u_k664255ca();
t_1 = k_std_map_entries_53c3aff2(a2);
t_2 = k_strata_kernel_debug_map_44232892_u_ka178d27a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_44232892_u_k23a976c2();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_44232892_u_k7282d1b7();
t_15 = __nm_cat(v_13, &*{t_14});
t_16 = __nm_cat(t_15, &*{x_12});
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = k_strata_kernel_debug_map_44232892_u_k87b4aee1();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_44232892_u_kd731316f();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_44232892_u_k23a976c2__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_44232892_u_k23a976c2() -> Arc<String> { __nm_konst(8982334616135652733u64, "k_strata_kernel_debug_map_44232892_u_k23a976c2", k_strata_kernel_debug_map_44232892_u_k23a976c2__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k664255ca__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_44232892_u_k664255ca() -> Arc<String> { __nm_konst(5005520836858488165u64, "k_strata_kernel_debug_map_44232892_u_k664255ca", k_strata_kernel_debug_map_44232892_u_k664255ca__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k7282d1b7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_44232892_u_k7282d1b7() -> Arc<String> { __nm_konst(17144477152677295816u64, "k_strata_kernel_debug_map_44232892_u_k7282d1b7", k_strata_kernel_debug_map_44232892_u_k7282d1b7__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k87b4aee1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_44232892_u_k87b4aee1() -> Arc<String> { __nm_konst(12919588631455862415u64, "k_strata_kernel_debug_map_44232892_u_k87b4aee1", k_strata_kernel_debug_map_44232892_u_k87b4aee1__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_kd731316f__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_44232892_u_kd731316f() -> Arc<String> { __nm_konst(9231925312530005013u64, "k_strata_kernel_debug_map_44232892_u_kd731316f", k_strata_kernel_debug_map_44232892_u_kd731316f__nm_init) }

pub fn k_strata_kernel_debug_option_0099c69c_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>, mut a1: Tstd_Option_9c2dd50d) -> Arc<String> {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_5 = k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f();
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0099c69c_u_ke248dd98();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0099c69c_u_k6a61a054();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f() -> Arc<String> { __nm_konst(3257858660827099869u64, "k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f", k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f__nm_init) }

fn k_strata_kernel_debug_option_0099c69c_u_k6a61a054__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_k6a61a054() -> Arc<String> { __nm_konst(5714443343249652279u64, "k_strata_kernel_debug_option_0099c69c_u_k6a61a054", k_strata_kernel_debug_option_0099c69c_u_k6a61a054__nm_init) }

fn k_strata_kernel_debug_option_0099c69c_u_ke248dd98__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_ke248dd98() -> Arc<String> { __nm_konst(9009295341204004446u64, "k_strata_kernel_debug_option_0099c69c_u_ke248dd98", k_strata_kernel_debug_option_0099c69c_u_ke248dd98__nm_init) }

pub fn k_strata_kernel_debug_option_1500d187_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>, mut a1: Tstd_Option_1e37c2cf) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_5 = k_strata_kernel_debug_option_1500d187_u_ka4d34adf();
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_1500d187_u_k27be31fe();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_1500d187_u_kac20aece();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_1500d187_u_k27be31fe__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_1500d187_u_k27be31fe() -> Arc<String> { __nm_konst(12203385166937655923u64, "k_strata_kernel_debug_option_1500d187_u_k27be31fe", k_strata_kernel_debug_option_1500d187_u_k27be31fe__nm_init) }

fn k_strata_kernel_debug_option_1500d187_u_ka4d34adf__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_1500d187_u_ka4d34adf() -> Arc<String> { __nm_konst(5208674709669792804u64, "k_strata_kernel_debug_option_1500d187_u_ka4d34adf", k_strata_kernel_debug_option_1500d187_u_ka4d34adf__nm_init) }

fn k_strata_kernel_debug_option_1500d187_u_kac20aece__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_1500d187_u_kac20aece() -> Arc<String> { __nm_konst(12773253957556778100u64, "k_strata_kernel_debug_option_1500d187_u_kac20aece", k_strata_kernel_debug_option_1500d187_u_kac20aece__nm_init) }

pub fn k_strata_kernel_debug_option_c8c442a3_u(mut a0: Arc<dyn Fn(u64) -> Arc<String>>, mut a1: Tstd_Option_dc91a3d8) -> Arc<String> {
let mut v_0: u64 = 0u64;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_5 = k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_c8c442a3_u_kff95691e();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb() -> Arc<String> { __nm_konst(6117507919512128371u64, "k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb", k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb__nm_init) }

fn k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2() -> Arc<String> { __nm_konst(17609581520293056153u64, "k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2", k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2__nm_init) }

fn k_strata_kernel_debug_option_c8c442a3_u_kff95691e__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_kff95691e() -> Arc<String> { __nm_konst(18170144090057722051u64, "k_strata_kernel_debug_option_c8c442a3_u_kff95691e", k_strata_kernel_debug_option_c8c442a3_u_kff95691e__nm_init) }

pub fn k_strata_kernel_debug_option_f6a40fe6_u(mut a0: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>, mut a1: Tstd_Option_7793767e) -> Arc<String> {
let mut v_0: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_5 = k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3() -> Arc<String> { __nm_konst(18124805938503120771u64, "k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3", k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3__nm_init) }

fn k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862() -> Arc<String> { __nm_konst(6844235020161557551u64, "k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862", k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862__nm_init) }

fn k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d() -> Arc<String> { __nm_konst(11444220610259315935u64, "k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d", k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d__nm_init) }

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u32 = 0u32;
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_61: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_62: Big = Big::default();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_str_366768f8_kdaedec75();
t_1 = k_std_str_chars_34ebed42(a0);
t_2 = k_strata_kernel_debug_str_366768f8_k4539c4eb();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.str");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_61 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_8(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_62 = k_std_char_code_b1b749bb(t_4);
t_63 = (&*(t_61))(t_62);
t_3 = __nm_cat(t_3, &*{t_63});
t_5 = (t_5).wrapping_add(1u64);
}
t_64 = __nm_cat(t_0, &*{t_3});
t_65 = k_strata_kernel_debug_str_366768f8_kdaedec75();
return __nm_cat(t_64, &*{t_65});
}

fn k_strata_kernel_debug_str_366768f8_k010f6794__nm_init() -> Arc<String> {
return Arc::new(String::from("\\u{"));
}

pub fn k_strata_kernel_debug_str_366768f8_k010f6794() -> Arc<String> { __nm_konst(9090564915303164300u64, "k_strata_kernel_debug_str_366768f8_k010f6794", k_strata_kernel_debug_str_366768f8_k010f6794__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k26562f61__nm_init() -> Arc<String> {
return Arc::new(String::from("\\0"));
}

pub fn k_strata_kernel_debug_str_366768f8_k26562f61() -> Arc<String> { __nm_konst(7116381297433149757u64, "k_strata_kernel_debug_str_366768f8_k26562f61", k_strata_kernel_debug_str_366768f8_k26562f61__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k27edc633__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k27edc633() -> Arc<Vec<Big>> { __nm_konst(5760170673281861703u64, "k_strata_kernel_debug_str_366768f8_k27edc633", k_strata_kernel_debug_str_366768f8_k27edc633__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k31a86d42__nm_init() -> Arc<String> {
return Arc::new(String::from("\\\\"));
}

pub fn k_strata_kernel_debug_str_366768f8_k31a86d42() -> Arc<String> { __nm_konst(16516214244157213810u64, "k_strata_kernel_debug_str_366768f8_k31a86d42", k_strata_kernel_debug_str_366768f8_k31a86d42__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k3660e27d__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_str_366768f8_k3660e27d() -> Arc<String> { __nm_konst(17762290078274626216u64, "k_strata_kernel_debug_str_366768f8_k3660e27d", k_strata_kernel_debug_str_366768f8_k3660e27d__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k4539c4eb__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k4539c4eb() -> Arc<String> { __nm_konst(11842949967361669179u64, "k_strata_kernel_debug_str_366768f8_k4539c4eb", k_strata_kernel_debug_str_366768f8_k4539c4eb__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k4ea43665__nm_init() -> Arc<String> {
return Arc::new(String::from("\\r"));
}

pub fn k_strata_kernel_debug_str_366768f8_k4ea43665() -> Arc<String> { __nm_konst(10272679016827026291u64, "k_strata_kernel_debug_str_366768f8_k4ea43665", k_strata_kernel_debug_str_366768f8_k4ea43665__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k8066939b__nm_init() -> Arc<String> {
return Arc::new(String::from("\\n"));
}

pub fn k_strata_kernel_debug_str_366768f8_k8066939b() -> Arc<String> { __nm_konst(12982484661257779421u64, "k_strata_kernel_debug_str_366768f8_k8066939b", k_strata_kernel_debug_str_366768f8_k8066939b__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k829b49b5__nm_init() -> Arc<String> {
return Arc::new(String::from("\\t"));
}

pub fn k_strata_kernel_debug_str_366768f8_k829b49b5() -> Arc<String> { __nm_konst(6923815088493784228u64, "k_strata_kernel_debug_str_366768f8_k829b49b5", k_strata_kernel_debug_str_366768f8_k829b49b5__nm_init) }

fn k_strata_kernel_debug_str_366768f8_kaddba49f__nm_init() -> Arc<String> {
return Arc::new(String::from("\\"));
}

pub fn k_strata_kernel_debug_str_366768f8_kaddba49f() -> Arc<String> { __nm_konst(13371362753086186248u64, "k_strata_kernel_debug_str_366768f8_kaddba49f", k_strata_kernel_debug_str_366768f8_kaddba49f__nm_init) }

fn k_strata_kernel_debug_str_366768f8_kdaedec75__nm_init() -> Arc<String> {
return Arc::new(String::from("\""));
}

pub fn k_strata_kernel_debug_str_366768f8_kdaedec75() -> Arc<String> { __nm_konst(12628867220970727842u64, "k_strata_kernel_debug_str_366768f8_kdaedec75", k_strata_kernel_debug_str_366768f8_kdaedec75__nm_init) }

pub fn k_strata_kernel_debug_str_366768f8_l_31(mut a0: Big) -> Arc<String> {
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut r_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<String> = Arc::new(String::new());
let mut slf: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_32 = Big::S(16i64);
t_33 = __nm_blt(a0.clone(), t_32);
if (t_33) != 0 {
t_34 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_35 = Big::S(10i64);
t_36 = __nm_blt(a0.clone(), t_35);
if (t_36) != 0 {
t_37 = Big::S(48i64);
r_39 = __nm_badd(a0, t_37);
} else {
t_38 = Big::S(87i64);
r_39 = __nm_badd(a0, t_38);
}
t_40 = { let mut __t = t_34; let __v = r_39; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_47 = k_std_unicode_encode_7dd1ca56(t_40);
} else {
t_41 = Big::S(16i64);
if (__nm_beq(t_41.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_42 = __nm_bediv(a0.clone(), t_41);
t_43 = (&*(slf.clone()))(t_42);
t_44 = Big::S(16i64);
if (__nm_beq(t_44.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_45 = __nm_bemod(a0, t_44);
t_46 = (&*(slf))(t_45);
r_47 = __nm_cat(t_43, &*{t_46});
}
return r_47;
}

pub fn k_strata_kernel_debug_str_366768f8_l_8(mut a0: Big) -> Arc<String> {
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_54: Arc<String> = Arc::new(String::new());
let mut r_55: Arc<String> = Arc::new(String::new());
let mut r_56: Arc<String> = Arc::new(String::new());
let mut r_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<String> = Arc::new(String::new());
let mut r_60: Arc<String> = Arc::new(String::new());
t_9 = Big::S(0i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_60 = k_strata_kernel_debug_str_366768f8_k26562f61();
} else {
t_11 = Big::S(9i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_59 = k_strata_kernel_debug_str_366768f8_k829b49b5();
} else {
t_13 = Big::S(10i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_58 = k_strata_kernel_debug_str_366768f8_k8066939b();
} else {
t_15 = Big::S(13i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_57 = k_strata_kernel_debug_str_366768f8_k4ea43665();
} else {
t_17 = Big::S(92i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
r_56 = k_strata_kernel_debug_str_366768f8_k31a86d42();
} else {
t_19 = Big::S(34i64);
t_20 = __nm_beq(a0.clone(), t_19);
if (t_20) != 0 {
t_21 = k_strata_kernel_debug_str_366768f8_kaddba49f();
t_22 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_23 = { let mut __t = t_22; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_24 = k_std_unicode_encode_7dd1ca56(t_23);
r_55 = __nm_cat(t_21, &*{t_24});
} else {
t_25 = Big::S(32i64);
t_26 = __nm_blt(a0.clone(), t_25);
t_27 = Big::S(127i64);
t_28 = __nm_beq(a0.clone(), t_27);
t_29 = ((t_26) | (t_28));
if (t_29) != 0 {
t_30 = k_strata_kernel_debug_str_366768f8_k010f6794();
t_48 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_49 = (&*(t_48))(a0);
t_50 = __nm_cat(t_30, &*{t_49});
t_51 = k_strata_kernel_debug_str_366768f8_k3660e27d();
r_54 = __nm_cat(t_50, &*{t_51});
} else {
t_52 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_53 = { let mut __t = t_52; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_54 = k_std_unicode_encode_7dd1ca56(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
r_58 = r_57;
}
r_59 = r_58;
}
r_60 = r_59;
}
return r_60;
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k3a748403();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288__nm_init() -> Arc<String> {
return Arc::new(String::from("Update"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288() -> Arc<String> { __nm_konst(5030753986520071835u64, "k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288", k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541__nm_init() -> Arc<String> {
return Arc::new(String::from("Create"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541() -> Arc<String> { __nm_konst(8525491114567663496u64, "k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541", k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k3a748403__nm_init() -> Arc<String> {
return Arc::new(String::from("Read"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k3a748403() -> Arc<String> { __nm_konst(9501366380522524372u64, "k_strata_kernel_debug_types_Action_c1269c7d_k3a748403", k_strata_kernel_debug_types_Action_c1269c7d_k3a748403__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb__nm_init() -> Arc<String> {
return Arc::new(String::from("Delete"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb() -> Arc<String> { __nm_konst(6903982498643815049u64, "k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb", k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f__nm_init() -> Arc<String> {
return Arc::new(String::from("Manage"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f() -> Arc<String> { __nm_konst(7140803306173711533u64, "k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f", k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f__nm_init) }

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964__nm_init() -> Arc<String> {
return Arc::new(String::from("FieldId("));
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964() -> Arc<String> { __nm_konst(3205268325403101216u64, "k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964", k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964__nm_init) }

fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30() -> Arc<String> { __nm_konst(11359558609866557295u64, "k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30", k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30__nm_init) }

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_bool_a84b00b3(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexBound { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a() -> Arc<String> { __nm_konst(3781780377596735280u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a", k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init) }

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb__nm_init() -> Arc<String> {
return Arc::new(String::from(", inclusive: "));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb() -> Arc<String> { __nm_konst(12841384880269400002u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb", k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb__nm_init) }

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33() -> Arc<String> { __nm_konst(8649229363636157016u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33", k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33__nm_init) }

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_RecordId_9f6053d9(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexPosition { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d() -> Arc<String> { __nm_konst(745281528761133983u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init) }

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b() -> Arc<String> { __nm_konst(8951869632163904700u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b__nm_init) }

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36() -> Arc<String> { __nm_konst(1839505960014402864u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerAccountId("));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b() -> Arc<String> { __nm_konst(881117078680873411u64, "k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b", k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b__nm_init) }

fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09() -> Arc<String> { __nm_konst(10272484092796611813u64, "k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09", k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_16: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_17: u32 = 0u32;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(u64) -> Arc<String>> = (Arc::new(|_p0: u64| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_32: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_33: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_34: u32 = 0u32;
let mut v_35: u32 = 0u32;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut v_61: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut v_81: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_82: i64 = 0i64;
let mut v_83: u32 = 0u32;
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut r_96: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e();
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
t_7 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef();
t_8 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_5);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_str_366768f8(v_6);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a();
t_19 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_15);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_c8c442a3_u(t_23, v_16);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_u32_b59a57a5(v_17);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_29, &*{t_30});
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
t_36 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea();
t_37 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_31);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_32);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_33);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_u32_b59a57a5(v_34);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_debug_u32_b59a57a5(v_35);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_54, &*{t_55});
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4();
t_58 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_56);
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_59, &*{t_60});
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d();
t_63 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_61);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_64, &*{t_65});
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
t_69 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b();
t_70 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_66);
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_67);
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_68);
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_79, &*{t_80});
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_96 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f();
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_81 = __f0;
v_82 = __f1;
v_83 = __f2;
t_84 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d();
t_85 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_81);
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_debug_i64_83d260ae(v_82);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = k_strata_kernel_debug_u32_b59a57a5(v_83);
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_94, &*{t_95});
}
_ => {
__nm_trap();
}
}
}
return r_96;
}

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("EntryByKey { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef() -> Arc<String> { __nm_konst(1959866212867849717u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef", k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PoolUsed { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d() -> Arc<String> { __nm_konst(10665452235755199194u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d", k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UnitUsed { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4() -> Arc<String> { __nm_konst(6064105619042775862u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4", k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395() -> Arc<String> { __nm_konst(14917598955202368105u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395", k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Entries { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a() -> Arc<String> { __nm_konst(2833437123903638997u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a", k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee__nm_init() -> Arc<String> {
return Arc::new(String::from(", key: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee() -> Arc<String> { __nm_konst(11457533567821617234u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee", k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308__nm_init() -> Arc<String> {
return Arc::new(String::from(", cutoff: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308() -> Arc<String> { __nm_konst(16222639188822802885u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308", k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Limit { ")), &*{Arc::new(String::from("owner: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b() -> Arc<String> { __nm_konst(17226364549866452694u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b", k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8__nm_init() -> Arc<String> {
return Arc::new(String::from(", order: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8() -> Arc<String> { __nm_konst(13171792824550675987u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8", k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Expiring { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d() -> Arc<String> { __nm_konst(14153094134004181376u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d", k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f__nm_init() -> Arc<String> {
return Arc::new(String::from("Limits"));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f() -> Arc<String> { __nm_konst(1963492639068228262u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f", k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20() -> Arc<String> { __nm_konst(15461144198073893548u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20", k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Account { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e() -> Arc<String> { __nm_konst(9953226326386441543u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f__nm_init() -> Arc<String> {
return Arc::new(String::from(", offset: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f() -> Arc<String> { __nm_konst(4644868476761728177u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Ranked { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea() -> Arc<String> { __nm_konst(9467456800195925540u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526__nm_init() -> Arc<String> {
return Arc::new(String::from(", after: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526() -> Arc<String> { __nm_konst(15477313277663491513u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526", k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120__nm_init() -> Arc<String> {
return Arc::new(String::from(", limit: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120() -> Arc<String> { __nm_konst(13966094505932317672u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120", k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245() -> Arc<String> { __nm_konst(1208607740571096501u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245", k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed();
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed__nm_init() -> Arc<String> {
return Arc::new(String::from("GreatestFirst"));
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed() -> Arc<String> { __nm_konst(14304511549092449631u64, "k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed", k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed__nm_init) }

fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea__nm_init() -> Arc<String> {
return Arc::new(String::from("LeastFirst"));
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea() -> Arc<String> { __nm_konst(10978740515863600204u64, "k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea", k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<String> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c();
t_7 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4();
r_10 = __nm_cat(t_8, &*{t_9});
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Principal { ")), &*{Arc::new(String::from("principal: "))});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6() -> Arc<String> { __nm_konst(10790977341012618849u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4() -> Arc<String> { __nm_konst(3613346986187424925u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4__nm_init) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Pool { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c() -> Arc<String> { __nm_konst(4291755850913845707u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b() -> Arc<String> { __nm_konst(9839610843218173195u64, "k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b", k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerPoolName("));
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b() -> Arc<String> { __nm_konst(12294387277314981262u64, "k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b", k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerScope("));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e() -> Arc<String> { __nm_konst(7413587533967851988u64, "k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e", k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e__nm_init) }

fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61() -> Arc<String> { __nm_konst(861507722565339585u64, "k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61", k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21() -> Arc<String> { __nm_konst(8797193126707577108u64, "k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21", k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerUnit("));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0() -> Arc<String> { __nm_konst(5452664822641384971u64, "k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0", k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0__nm_init) }

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd__nm_init() -> Arc<String> {
return Arc::new(String::from("ObjectTypeId("));
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd() -> Arc<String> { __nm_konst(3846715904335615739u64, "k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd", k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd__nm_init) }

fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708() -> Arc<String> { __nm_konst(4850101406687757155u64, "k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708", k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708__nm_init) }

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d() -> Arc<String> { __nm_konst(5842090585232233871u64, "k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d", k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d__nm_init) }

fn k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0__nm_init() -> Arc<String> {
return Arc::new(String::from("PrincipalId("));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0() -> Arc<String> { __nm_konst(11940098706340964202u64, "k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0", k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0__nm_init) }

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de() -> Arc<String> { __nm_konst(11057746996189123694u64, "k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de", k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de__nm_init) }

fn k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordId("));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7() -> Arc<String> { __nm_konst(421960500650746651u64, "k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7", k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7__nm_init) }

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b();
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322();
r_11 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Resource::C1 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd();
}
__nm_Tstrata_types_Resource::C2 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a();
}
__nm_Tstrata_types_Resource::C3 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc();
t_7 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_8 = k_strata_kernel_debug_option_1500d187_u(t_7, v_5);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c();
r_11 = __nm_cat(t_9, &*{t_10});
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b__nm_init() -> Arc<String> {
return Arc::new(String::from("Object("));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b() -> Arc<String> { __nm_konst(3822303689182007355u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b", k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322() -> Arc<String> { __nm_konst(2317748769894627031u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322", k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Ledger { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc() -> Arc<String> { __nm_konst(14833766960414044202u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc", k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a__nm_init() -> Arc<String> {
return Arc::new(String::from("Schema"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a() -> Arc<String> { __nm_konst(7641875557184494038u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a", k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c() -> Arc<String> { __nm_konst(16898550115493780942u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c", k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd__nm_init() -> Arc<String> {
return Arc::new(String::from("AnyObject"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd() -> Arc<String> { __nm_konst(2845220606004065659u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd", k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3__nm_init() -> Arc<String> {
return Arc::new(String::from("Members"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3() -> Arc<String> { __nm_konst(11407450461183167479u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3", k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3__nm_init) }

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_32: u32 = 0u32;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut v_58: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_65: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_66: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_67: u8 = 0u8;
let mut v_68: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_69: u32 = 0u32;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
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
let mut t_91: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>);
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_102: Arc<String> = Arc::new(String::new());
let mut v_103: u8 = 0u8;
let mut v_104: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_105: u32 = 0u32;
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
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
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>);
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut v_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut r_140: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
t_13 = k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b();
t_14 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_11);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_types_Value_e585e563(v_12);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_28, &*{t_29});
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
t_33 = k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7();
t_34 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_30);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<String> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>) };
t_39 = k_strata_kernel_debug_option_0099c69c_u(t_38, v_31);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_32);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_44, &*{t_45});
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
t_48 = k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039();
t_49 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_46);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_55 = k_strata_kernel_debug_map_44232892_u(t_53, t_54, v_47);
t_56 = __nm_cat(t_52, &*{t_55});
t_57 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_56, &*{t_57});
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_58 = __f0;
t_59 = k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2();
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_58);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_61, &*{t_62});
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_63 = __f0;
v_64 = __f1;
v_65 = __f2;
v_66 = __f3;
v_67 = __f4;
v_68 = __f5;
v_69 = __f6;
t_70 = k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb();
t_71 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_63);
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_64);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_65);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_66);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_debug_bool_a84b00b3(v_67);
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_92 = k_strata_kernel_debug_option_f6a40fe6_u(t_91, v_68);
t_93 = __nm_cat(t_90, &*{t_92});
t_94 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_debug_u32_b59a57a5(v_69);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_97, &*{t_98});
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
v_102 = __f3;
v_103 = __f4;
v_104 = __f5;
v_105 = __f6;
t_106 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef();
t_107 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_99);
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_100);
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_Value_e585e563(v_101);
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b();
t_118 = __nm_cat(t_116, &*{t_117});
t_119 = k_strata_kernel_debug_str_366768f8(v_102);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = k_strata_kernel_debug_bool_a84b00b3(v_103);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_128 = k_strata_kernel_debug_option_f6a40fe6_u(t_127, v_104);
t_129 = __nm_cat(t_126, &*{t_128});
t_130 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_131 = __nm_cat(t_129, &*{t_130});
t_132 = k_strata_kernel_debug_u32_b59a57a5(v_105);
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_133, &*{t_134});
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_135 = __f0;
t_136 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d();
t_137 = k_strata_kernel_debug_str_366768f8(v_135);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_138, &*{t_139});
}
_ => {
__nm_trap();
}
}
}
return r_140;
}

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ByField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b() -> Arc<String> { __nm_konst(417058906986286097u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b", k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d__nm_init() -> Arc<String> {
return Arc::new(String::from("Summary("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d() -> Arc<String> { __nm_konst(17421674864972624123u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d", k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", lower: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7() -> Arc<String> { __nm_konst(5111091502137549604u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7", k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d__nm_init() -> Arc<String> {
return Arc::new(String::from("AllOf("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d() -> Arc<String> { __nm_konst(6429018370036417601u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d", k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Record { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b() -> Arc<String> { __nm_konst(10854678509907277177u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b", k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", value: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7() -> Arc<String> { __nm_konst(13975249898704092549u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7", k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ByFields { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039() -> Arc<String> { __nm_konst(3802811524516062030u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039", k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2__nm_init() -> Arc<String> {
return Arc::new(String::from("Ledger("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2() -> Arc<String> { __nm_konst(12326587067007667750u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2", k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0__nm_init() -> Arc<String> {
return Arc::new(String::from(", limit: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0() -> Arc<String> { __nm_konst(8899439961255388601u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0", k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8() -> Arc<String> { __nm_konst(16529053613051068705u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8", k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a() -> Arc<String> { __nm_konst(17945887448600757181u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a", k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395__nm_init() -> Arc<String> {
return Arc::new(String::from(", upper: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395() -> Arc<String> { __nm_konst(12068317581678961082u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395", k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PairPage { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef() -> Arc<String> { __nm_konst(10910783236681201858u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef", k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683() -> Arc<String> { __nm_konst(9386539567977858109u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683", k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8() -> Arc<String> { __nm_konst(6449157145933845118u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8", k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexPage { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb() -> Arc<String> { __nm_konst(2075461701886739925u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb", k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a__nm_init() -> Arc<String> {
return Arc::new(String::from(", descending: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a() -> Arc<String> { __nm_konst(15432107317972106390u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a", k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b__nm_init() -> Arc<String> {
return Arc::new(String::from(", order: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b() -> Arc<String> { __nm_konst(7099819446070362315u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b", k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PageOf { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7() -> Arc<String> { __nm_konst(15462360591092439301u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7", k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e__nm_init() -> Arc<String> {
return Arc::new(String::from(", after: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e() -> Arc<String> { __nm_konst(13258038156121736359u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e", k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581() -> Arc<String> { __nm_konst(6446999667126092432u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581", k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581__nm_init) }

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: i64 = 0i64;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_debug_types_Value_e585e563_kc2c2def6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Value_e585e563_kb5d94da3();
t_2 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_Value_e585e563_k05d55120();
t_7 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_Value_e585e563_ke9752282();
t_12 = k_strata_kernel_debug_str_366768f8(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_debug_types_Value_e585e563_k7861fda8();
t_17 = k_strata_kernel_debug_i64_83d260ae(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0();
t_22 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_20);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_Value_e585e563_k6dda0392();
t_27 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_array_0944478f_u(t_27, v_25);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_29, &*{t_30});
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_debug_types_Value_e585e563_k05d55120__nm_init() -> Arc<String> {
return Arc::new(String::from("Int("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k05d55120() -> Arc<String> { __nm_konst(18408420473460462148u64, "k_strata_kernel_debug_types_Value_e585e563_k05d55120", k_strata_kernel_debug_types_Value_e585e563_k05d55120__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k6dda0392__nm_init() -> Arc<String> {
return Arc::new(String::from("List("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k6dda0392() -> Arc<String> { __nm_konst(13675521136250700453u64, "k_strata_kernel_debug_types_Value_e585e563_k6dda0392", k_strata_kernel_debug_types_Value_e585e563_k6dda0392__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k7861fda8__nm_init() -> Arc<String> {
return Arc::new(String::from("Time("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k7861fda8() -> Arc<String> { __nm_konst(3626239566581341737u64, "k_strata_kernel_debug_types_Value_e585e563_k7861fda8", k_strata_kernel_debug_types_Value_e585e563_k7861fda8__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k8191c9e1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k8191c9e1() -> Arc<String> { __nm_konst(17841665939138509093u64, "k_strata_kernel_debug_types_Value_e585e563_k8191c9e1", k_strata_kernel_debug_types_Value_e585e563_k8191c9e1__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0() -> Arc<String> { __nm_konst(13627449567003527397u64, "k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0", k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kb5d94da3__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kb5d94da3() -> Arc<String> { __nm_konst(7171547451215124650u64, "k_strata_kernel_debug_types_Value_e585e563_kb5d94da3", k_strata_kernel_debug_types_Value_e585e563_kb5d94da3__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kc2c2def6__nm_init() -> Arc<String> {
return Arc::new(String::from("Null"));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kc2c2def6() -> Arc<String> { __nm_konst(6920526780802805552u64, "k_strata_kernel_debug_types_Value_e585e563_kc2c2def6", k_strata_kernel_debug_types_Value_e585e563_kc2c2def6__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_ke9752282__nm_init() -> Arc<String> {
return Arc::new(String::from("Str("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_ke9752282() -> Arc<String> { __nm_konst(3974116609961072768u64, "k_strata_kernel_debug_types_Value_e585e563_ke9752282", k_strata_kernel_debug_types_Value_e585e563_ke9752282__nm_init) }

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<String> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<String> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

