#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_intent_Check_fail_a37ca752_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_Check_pass_7f0fbc71_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 1u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_DomainError_describ_6f64c79e(mut a0: Tstrata_types_DomainError) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_types_ErrorKind_76831db8(a0.f_0);
t_1 = __nm_cat(t_0, &*{": "});
return __nm_cat(t_1, &*{a0.f_1});
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0();
t_1 = __nm_c7541c5d03b436176();
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0, k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init)) }

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b(mut a0: Tstrata_types_DomainError) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Check>>| -> Tstrata_types_DomainError { k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError>) };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(mut cp_1: Tstrata_types_DomainError, mut a0: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_0: cp_1.f_0, f_1: cp_1.f_1, f_2: a0, f_3: cp_1.f_3 };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_u(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_0: a0.f_0, f_1: a0.f_1, f_2: a1, f_3: a0.f_3 };
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd(mut a0: Tstrata_types_Intent) -> Arc<String> {
let mut r_68: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
r_68 = __nm_t873b19afde49f1ae();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
r_68 = __nm_te329458f0ee16657();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
r_68 = __nm_ta998e2351845f8bb();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
r_68 = __nm_t5964d717838569a6();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
r_68 = __nm_t7debc3b5d449cb53();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
r_68 = __nm_ta84daeea34ec2b16();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
r_68 = __nm_t91fdd537bf0f500a();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
r_68 = __nm_t76e6939076010824();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
r_68 = __nm_tee91ae0af8d6518f();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
r_68 = __nm_t6cac7785dcdbada4();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
r_68 = __nm_t3d3aedc275bf9d52();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
r_68 = __nm_tb90fe54a0ffa82a3();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
r_68 = __nm_td57c9f3c2a6a7d95();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
r_68 = __nm_t8329e33c70615d75();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
r_68 = __nm_t8f799e100cd3d3ec();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
r_68 = __nm_t3b4a6e4b18e2a8e1();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
r_68 = __nm_tdc608a5476ace06b();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
r_68 = __nm_t5730480c55591ca3();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
r_68 = __nm_tacb1a0c3e084e7c1();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
r_68 = __nm_t81563358f0e6940a();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
r_68 = __nm_t2a27ef5902abaaf3();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
r_68 = __nm_t3465664f78669996();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
r_68 = __nm_t34cdeecb333c03cb();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
r_68 = __nm_tdf85a1aee62f50ea();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
r_68 = __nm_t8f504df58d703ecc();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
r_68 = __nm_t08524c4aef5cb7d7();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
r_68 = __nm_td7984a912fd79292();
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

struct __nm_Ks {
__nm_c7541c5d03b436176: std::cell::RefCell<Option<Tstd_Option_d7d56b19>>,
__nm_t08524c4aef5cb7d7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a27ef5902abaaf3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3465664f78669996: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34cdeecb333c03cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b4a6e4b18e2a8e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3d3aedc275bf9d52: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5730480c55591ca3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5964d717838569a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6cac7785dcdbada4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76e6939076010824: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7debc3b5d449cb53: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81563358f0e6940a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8329e33c70615d75: std::cell::RefCell<Option<Arc<String>>>,
__nm_t873b19afde49f1ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8f504df58d703ecc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8f799e100cd3d3ec: std::cell::RefCell<Option<Arc<String>>>,
__nm_t91fdd537bf0f500a: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta84daeea34ec2b16: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta998e2351845f8bb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tacb1a0c3e084e7c1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb90fe54a0ffa82a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_td57c9f3c2a6a7d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7984a912fd79292: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc608a5476ace06b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf85a1aee62f50ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_te329458f0ee16657: std::cell::RefCell<Option<Arc<String>>>,
__nm_tee91ae0af8d6518f: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c7541c5d03b436176: std::cell::RefCell::new(None), __nm_t08524c4aef5cb7d7: std::cell::RefCell::new(None), __nm_t2a27ef5902abaaf3: std::cell::RefCell::new(None), __nm_t3465664f78669996: std::cell::RefCell::new(None), __nm_t34cdeecb333c03cb: std::cell::RefCell::new(None), __nm_t3b4a6e4b18e2a8e1: std::cell::RefCell::new(None), __nm_t3d3aedc275bf9d52: std::cell::RefCell::new(None), __nm_t5730480c55591ca3: std::cell::RefCell::new(None), __nm_t5964d717838569a6: std::cell::RefCell::new(None), __nm_t6cac7785dcdbada4: std::cell::RefCell::new(None), __nm_t76e6939076010824: std::cell::RefCell::new(None), __nm_t7debc3b5d449cb53: std::cell::RefCell::new(None), __nm_t81563358f0e6940a: std::cell::RefCell::new(None), __nm_t8329e33c70615d75: std::cell::RefCell::new(None), __nm_t873b19afde49f1ae: std::cell::RefCell::new(None), __nm_t8f504df58d703ecc: std::cell::RefCell::new(None), __nm_t8f799e100cd3d3ec: std::cell::RefCell::new(None), __nm_t91fdd537bf0f500a: std::cell::RefCell::new(None), __nm_ta84daeea34ec2b16: std::cell::RefCell::new(None), __nm_ta998e2351845f8bb: std::cell::RefCell::new(None), __nm_tacb1a0c3e084e7c1: std::cell::RefCell::new(None), __nm_tb90fe54a0ffa82a3: std::cell::RefCell::new(None), __nm_td57c9f3c2a6a7d95: std::cell::RefCell::new(None), __nm_td7984a912fd79292: std::cell::RefCell::new(None), __nm_tdc608a5476ace06b: std::cell::RefCell::new(None), __nm_tdf85a1aee62f50ea: std::cell::RefCell::new(None), __nm_te329458f0ee16657: std::cell::RefCell::new(None), __nm_tee91ae0af8d6518f: std::cell::RefCell::new(None), k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c7541c5d03b436176() -> Tstd_Option_d7d56b19 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7541c5d03b436176, || Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) })) }
#[inline]
fn __nm_t08524c4aef5cb7d7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08524c4aef5cb7d7, || Arc::new(String::from("decide_hold")))) }
#[inline]
fn __nm_t2a27ef5902abaaf3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a27ef5902abaaf3, || Arc::new(String::from("post_ledger_transaction")))) }
#[inline]
fn __nm_t3465664f78669996() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3465664f78669996, || Arc::new(String::from("expire_ledger")))) }
#[inline]
fn __nm_t34cdeecb333c03cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34cdeecb333c03cb, || Arc::new(String::from("expire_records")))) }
#[inline]
fn __nm_t3b4a6e4b18e2a8e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b4a6e4b18e2a8e1, || Arc::new(String::from("delete_record")))) }
#[inline]
fn __nm_t3d3aedc275bf9d52() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3d3aedc275bf9d52, || Arc::new(String::from("create_invitation")))) }
#[inline]
fn __nm_t5730480c55591ca3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5730480c55591ca3, || Arc::new(String::from("write_setting")))) }
#[inline]
fn __nm_t5964d717838569a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5964d717838569a6, || Arc::new(String::from("assign_scoped_role")))) }
#[inline]
fn __nm_t6cac7785dcdbada4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6cac7785dcdbada4, || Arc::new(String::from("remove_team_member")))) }
#[inline]
fn __nm_t76e6939076010824() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76e6939076010824, || Arc::new(String::from("revoke_team_role")))) }
#[inline]
fn __nm_t7debc3b5d449cb53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7debc3b5d449cb53, || Arc::new(String::from("revoke_role")))) }
#[inline]
fn __nm_t81563358f0e6940a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81563358f0e6940a, || Arc::new(String::from("post_ledger")))) }
#[inline]
fn __nm_t8329e33c70615d75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8329e33c70615d75, || Arc::new(String::from("create_record")))) }
#[inline]
fn __nm_t873b19afde49f1ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t873b19afde49f1ae, || Arc::new(String::from("create_tenant")))) }
#[inline]
fn __nm_t8f504df58d703ecc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8f504df58d703ecc, || Arc::new(String::from("file_hold")))) }
#[inline]
fn __nm_t8f799e100cd3d3ec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8f799e100cd3d3ec, || Arc::new(String::from("update_record")))) }
#[inline]
fn __nm_t91fdd537bf0f500a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t91fdd537bf0f500a, || Arc::new(String::from("assign_team_role")))) }
#[inline]
fn __nm_ta84daeea34ec2b16() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta84daeea34ec2b16, || Arc::new(String::from("define_team")))) }
#[inline]
fn __nm_ta998e2351845f8bb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta998e2351845f8bb, || Arc::new(String::from("assign_role")))) }
#[inline]
fn __nm_tacb1a0c3e084e7c1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tacb1a0c3e084e7c1, || Arc::new(String::from("invoke_operation")))) }
#[inline]
fn __nm_tb90fe54a0ffa82a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb90fe54a0ffa82a3, || Arc::new(String::from("redeem_invitation")))) }
#[inline]
fn __nm_td57c9f3c2a6a7d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td57c9f3c2a6a7d95, || Arc::new(String::from("revoke_invitation")))) }
#[inline]
fn __nm_td7984a912fd79292() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7984a912fd79292, || Arc::new(String::from("revoke_scoped_role")))) }
#[inline]
fn __nm_tdc608a5476ace06b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc608a5476ace06b, || Arc::new(String::from("erase_subject")))) }
#[inline]
fn __nm_tdf85a1aee62f50ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf85a1aee62f50ea, || Arc::new(String::from("refresh_computed")))) }
#[inline]
fn __nm_te329458f0ee16657() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te329458f0ee16657, || Arc::new(String::from("change_schema")))) }
#[inline]
fn __nm_tee91ae0af8d6518f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tee91ae0af8d6518f, || Arc::new(String::from("add_team_member")))) }

