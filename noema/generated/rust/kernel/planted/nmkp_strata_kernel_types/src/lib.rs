#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_strata_types_1::*;

pub fn k_strata_kernel_types_FieldType_admits_1f78a871(mut a0: Tstrata_types_FieldType) -> Arc<dyn Fn(Tstrata_types_Value) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_types_FieldType_admits_1f78a871_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
}

pub fn k_strata_kernel_types_FieldType_admits_1f78a871_l_0(mut cp_1: Tstrata_types_FieldType, mut a0: Tstrata_types_Value) -> u8 {
let mut r_65: u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
let mut r_15: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
r_15 = 1u8;
}
_ => {
r_15 = 0u8;
}
}
}
r_65 = r_15;
}
__nm_Tstrata_types_FieldType::C2 => {
let mut r_22: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C1(__f0) => {
r_22 = 1u8;
}
_ => {
r_22 = 0u8;
}
}
}
r_65 = r_22;
}
__nm_Tstrata_types_FieldType::C3 => {
let mut r_29: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
r_29 = 1u8;
}
_ => {
r_29 = 0u8;
}
}
}
r_65 = r_29;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut r_38: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
r_38 = 1u8;
}
_ => {
r_38 = 0u8;
}
}
}
r_65 = r_38;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_39: Tstrata_types_FieldType;
let mut r_47: u8;
v_39 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_Value>>;
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
v_45 = __f0;
t_46 = k_strata_kernel_types_FieldType_admits_1f78a871(v_39);
r_47 = k_std_array_all_5c74c297_u(t_46, v_45);
}
_ => {
r_47 = 0u8;
}
}
}
r_65 = r_47;
}
_ => {
let mut r_8: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
r_8 = 1u8;
}
_ => {
r_8 = 0u8;
}
}
}
r_65 = r_8;
}
}
}
return r_65;
}

pub fn k_strata_kernel_types_FieldType_admits_1f78a871_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_Value) -> u8 {
let mut r_63: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
let mut r_13: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
r_63 = r_13;
}
__nm_Tstrata_types_FieldType::C2 => {
let mut r_20: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C1(__f0) => {
r_20 = 1u8;
}
_ => {
r_20 = 0u8;
}
}
}
r_63 = r_20;
}
__nm_Tstrata_types_FieldType::C3 => {
let mut r_27: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
r_27 = 1u8;
}
_ => {
r_27 = 0u8;
}
}
}
r_63 = r_27;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut r_36: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
r_36 = 1u8;
}
_ => {
r_36 = 0u8;
}
}
}
r_63 = r_36;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_37: Tstrata_types_FieldType;
let mut r_45: u8;
v_37 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_43: Arc<Vec<Tstrata_types_Value>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
v_43 = __f0;
t_44 = k_strata_kernel_types_FieldType_admits_1f78a871(v_37);
r_45 = k_std_array_all_5c74c297_u(t_44, v_43);
}
_ => {
r_45 = 0u8;
}
}
}
r_63 = r_45;
}
_ => {
let mut r_6: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
r_63 = r_6;
}
}
}
return r_63;
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f(mut a0: Tstrata_types_FieldType) -> Arc<String> {
let mut r_9: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = __nm_ta59d23c59408040f();
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = __nm_t74fc3d2cefeeff3c();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_2: Arc<String>;
v_0 = __f0;
t_2 = __nm_cat(__nm_t3a82a9c122df1fcd(), &*{v_0.f_0});
r_9 = __nm_cat(t_2, &*{">"});
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_3: Tstrata_types_FieldType;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_types_FieldType_name_f8696b0f(v_3);
t_5 = __nm_cat(__nm_t43cdb33d3c416173(), &*{t_4});
r_9 = __nm_cat(t_5, &*{">"});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_9 = __nm_t001af81b3a657f43();
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = __nm_tcc2515fc048ddba2();
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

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

pub fn k_strata_kernel_types_refs_in_8ba8161a(mut a0: Tstrata_types_Value) -> Arc<Vec<Tstrata_types_RecordId>> {
let mut r_14: Arc<Vec<Tstrata_types_RecordId>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_4: Tstrata_types_RecordId;
let mut t_5: Arc<Vec<Tstrata_types_RecordId>>;
v_4 = __f0;
t_5 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
r_14 = { let mut __t = t_5; let __v = v_4; __nm_push("strata.kernel.types.refs_in", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_7: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_8: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_10: u64;
let mut t_11: u64;
v_6 = __f0;
t_7 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.types.refs_in");
let mut t_9: Tstrata_types_Value;
let mut t_13: Arc<Vec<Tstrata_types_RecordId>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_6[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_types_refs_in_8ba8161a(t_9);
t_8 = k_std_array_concat_e58aa8c5_u(t_8, t_13);
t_10 = (t_10).wrapping_add(1u64);
}
r_14 = t_8;
}
_ => {
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
}
}
return r_14;
}

fn k_strata_kernel_types_refs_in_8ba8161a_k86566858__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_types_refs_in_8ba8161a_k86566858() -> Arc<Vec<Tstrata_types_RecordId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_types_refs_in_8ba8161a_k86566858, k_strata_kernel_types_refs_in_8ba8161a_k86566858__nm_init)) }

struct __nm_Ks {
__nm_c3be3d1401b04b4c7: std::cell::RefCell<Option<Tstd_Option_7c596d00>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t001af81b3a657f43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a82a9c122df1fcd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t43cdb33d3c416173: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74fc3d2cefeeff3c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81aab85281e0c45f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc2515fc048ddba2: std::cell::RefCell<Option<Arc<String>>>,
__nm_td0d85b739f0d7558: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_kernel_types_refs_in_8ba8161a_k86566858: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_RecordId>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c3be3d1401b04b4c7: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t001af81b3a657f43: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3a82a9c122df1fcd: std::cell::RefCell::new(None), __nm_t43cdb33d3c416173: std::cell::RefCell::new(None), __nm_t74fc3d2cefeeff3c: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t81aab85281e0c45f: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_tcc2515fc048ddba2: std::cell::RefCell::new(None), __nm_td0d85b739f0d7558: std::cell::RefCell::new(None), k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell::new(None), k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell::new(None), k_strata_kernel_types_refs_in_8ba8161a_k86566858: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c3be3d1401b04b4c7() -> Tstd_Option_7c596d00 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3be3d1401b04b4c7, || Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t001af81b3a657f43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t001af81b3a657f43, || Arc::new(String::from("file")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3a82a9c122df1fcd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a82a9c122df1fcd, || Arc::new(String::from("reference<")))) }
#[inline]
fn __nm_t43cdb33d3c416173() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t43cdb33d3c416173, || Arc::new(String::from("list<")))) }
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
fn __nm_tcc2515fc048ddba2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc2515fc048ddba2, || Arc::new(String::from("language")))) }
#[inline]
fn __nm_td0d85b739f0d7558() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td0d85b739f0d7558, || Arc::new(String::from("list")))) }

