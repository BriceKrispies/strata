#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_json::*;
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
let mut t_2: Arc<String>;
t_0 = k_strata_kernel_debug_types_ErrorKind_76831db8(a0.f_0);
t_1 = k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812();
t_2 = __nm_cat(t_0, &*{t_1});
return __nm_cat(t_2, &*{a0.f_1});
}

fn k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812() -> Arc<String> { __nm_konst(17722500729279173139u64, "k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812", k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812__nm_init) }

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0();
t_1 = k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11();
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

fn k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11() -> Tstd_Option_d7d56b19 { __nm_konst(2844043452430258186u64, "k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11", k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11__nm_init) }

fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(3814608232335062615u64, "k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0", k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init) }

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
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33();
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

fn k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542__nm_init() -> Arc<String> {
return Arc::new(String::from("create_tenant"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542() -> Arc<String> { __nm_konst(9119639364918652577u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542", k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678__nm_init() -> Arc<String> {
return Arc::new(String::from("file_hold"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678() -> Arc<String> { __nm_konst(6088618067639437504u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678", k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d__nm_init() -> Arc<String> {
return Arc::new(String::from("redeem_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d() -> Arc<String> { __nm_konst(17280523783879344098u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d", k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c__nm_init() -> Arc<String> {
return Arc::new(String::from("expire_records"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c() -> Arc<String> { __nm_konst(9852511495469832101u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c", k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_scoped_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33() -> Arc<String> { __nm_konst(9631061586231470467u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33", k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237__nm_init() -> Arc<String> {
return Arc::new(String::from("expire_ledger"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237() -> Arc<String> { __nm_konst(6356824378957141622u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237", k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3__nm_init() -> Arc<String> {
return Arc::new(String::from("delete_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3() -> Arc<String> { __nm_konst(7613014026441707338u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3", k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557__nm_init() -> Arc<String> {
return Arc::new(String::from("decide_hold"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557() -> Arc<String> { __nm_konst(763452131441580920u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557", k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b() -> Arc<String> { __nm_konst(13593969341382075061u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b", k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_team_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576() -> Arc<String> { __nm_konst(1495914405272080605u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576", k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616__nm_init() -> Arc<String> {
return Arc::new(String::from("post_ledger_transaction"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616() -> Arc<String> { __nm_konst(852292209487580753u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616", k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747__nm_init() -> Arc<String> {
return Arc::new(String::from("write_setting"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747() -> Arc<String> { __nm_konst(3191826461014164802u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747", k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8__nm_init() -> Arc<String> {
return Arc::new(String::from("refresh_computed"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8() -> Arc<String> { __nm_konst(4500129988272295064u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8", k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1__nm_init() -> Arc<String> {
return Arc::new(String::from("update_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1() -> Arc<String> { __nm_konst(15899206172128783096u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1", k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc__nm_init() -> Arc<String> {
return Arc::new(String::from("define_team"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc() -> Arc<String> { __nm_konst(500394307941402695u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc", k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d__nm_init() -> Arc<String> {
return Arc::new(String::from("change_schema"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d() -> Arc<String> { __nm_konst(17589440789978467123u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d", k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_scoped_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f() -> Arc<String> { __nm_konst(7092766530815822439u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f", k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f__nm_init() -> Arc<String> {
return Arc::new(String::from("create_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f() -> Arc<String> { __nm_konst(9917151655967424496u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f", k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552() -> Arc<String> { __nm_konst(11448179438379450510u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552", k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1__nm_init() -> Arc<String> {
return Arc::new(String::from("create_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1() -> Arc<String> { __nm_konst(11589613101884890171u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1", k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561__nm_init() -> Arc<String> {
return Arc::new(String::from("post_ledger"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561() -> Arc<String> { __nm_konst(7665791059805661678u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561", k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e__nm_init() -> Arc<String> {
return Arc::new(String::from("add_team_member"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e() -> Arc<String> { __nm_konst(9311703679236585848u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e", k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499() -> Arc<String> { __nm_konst(14500972686664323679u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499", k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4__nm_init() -> Arc<String> {
return Arc::new(String::from("erase_subject"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4() -> Arc<String> { __nm_konst(14149131188231782287u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4", k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_team_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342() -> Arc<String> { __nm_konst(14874726271246035810u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342", k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f__nm_init() -> Arc<String> {
return Arc::new(String::from("invoke_operation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f() -> Arc<String> { __nm_konst(16237105464888733779u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f", k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7__nm_init() -> Arc<String> {
return Arc::new(String::from("remove_team_member"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7() -> Arc<String> { __nm_konst(9321327906853081446u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7", k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7__nm_init) }

