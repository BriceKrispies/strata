#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_types_FieldType_ref_target_01044950(mut a0: Tstrata_types_FieldType) -> Tstd_Option_7c596d00 {
let mut r_15: Tstd_Option_7c596d00;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_OnDelete;
let mut t_2: Tstd_Tuple3_80823475;
v_0 = __f0;
v_1 = __f1;
t_2 = Tstd_Tuple3_80823475 { f_0: v_0, f_1: v_1, f_2: 0u8 };
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_3: Tstrata_types_FieldType;
let mut r_11: Tstd_Option_7c596d00;
v_3 = __f0;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_4: Tstrata_types_ObjectTypeId;
let mut v_5: Tstrata_types_OnDelete;
let mut t_6: Tstd_Tuple3_80823475;
v_4 = __f0;
v_5 = __f1;
t_6 = Tstd_Tuple3_80823475 { f_0: v_4, f_1: v_5, f_2: 1u8 };
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_6)) };
}
_ => {
r_11 = __nm_c3be3d1401b04b4c7();
}
}
}
r_15 = r_11;
}
_ => {
r_15 = __nm_c3be3d1401b04b4c7();
}
}
}
return r_15;
}

pub fn k_strata_kernel_types_Value_as_str_0cf6370d(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut r_6: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
_ => {
r_6 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_Value_is_null_1f043704(mut a0: Tstrata_types_Value) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_6: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = __nm_t77413b11a83af426();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = __nm_ta59d23c59408040f();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = __nm_t74fc3d2cefeeff3c();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = __nm_tc4522a444aceff5b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = __nm_td0d85b739f0d7558();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_owner_role_01c29659(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_owner_role_01c29659_k5d714dac();
}

fn k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t1040e350f8141b2e() };
}

pub fn k_strata_kernel_types_owner_role_01c29659_k5d714dac() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_types_owner_role_01c29659_k5d714dac, k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init)) }

pub fn k_strata_kernel_types_public_role_c2db6245(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_public_role_c2db6245_k610d61a8();
}

fn k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t81aab85281e0c45f() };
}

pub fn k_strata_kernel_types_public_role_c2db6245_k610d61a8() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_types_public_role_c2db6245_k610d61a8, k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init)) }

struct __nm_Ks {
__nm_c3be3d1401b04b4c7: std::cell::RefCell<Option<Tstd_Option_7c596d00>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74fc3d2cefeeff3c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81aab85281e0c45f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_td0d85b739f0d7558: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c3be3d1401b04b4c7: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t74fc3d2cefeeff3c: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t81aab85281e0c45f: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_td0d85b739f0d7558: std::cell::RefCell::new(None), k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell::new(None), k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c3be3d1401b04b4c7() -> Tstd_Option_7c596d00 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3be3d1401b04b4c7, || Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t74fc3d2cefeeff3c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t74fc3d2cefeeff3c, || Arc::new(String::from("timestamp")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t81aab85281e0c45f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81aab85281e0c45f, || Arc::new(String::from("public")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_ta59d23c59408040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta59d23c59408040f, || Arc::new(String::from("string")))) }
#[inline]
fn __nm_tc4522a444aceff5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4522a444aceff5b, || Arc::new(String::from("reference")))) }
#[inline]
fn __nm_td0d85b739f0d7558() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td0d85b739f0d7558, || Arc::new(String::from("list")))) }

