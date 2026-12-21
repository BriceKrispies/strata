#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;

pub fn k_strata_kernel_debug_array_0976565c_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationLeg>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_0976565c_u_k2125db04();
t_1 = k_strata_kernel_debug_array_0976565c_u_k5a9939d8();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_TenantOperationLeg;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_0976565c_u_k8c774845();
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
r_14 = k_strata_kernel_debug_array_0976565c_u_k6d89778f();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_0976565c_u_k255ec9d4();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_0976565c_u_k2125db04__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k2125db04() -> Arc<String> { __nm_konst(15180671365007632960u64, "k_strata_kernel_debug_array_0976565c_u_k2125db04", k_strata_kernel_debug_array_0976565c_u_k2125db04__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k255ec9d4__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k255ec9d4() -> Arc<String> { __nm_konst(8763532936586258008u64, "k_strata_kernel_debug_array_0976565c_u_k255ec9d4", k_strata_kernel_debug_array_0976565c_u_k255ec9d4__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k6d89778f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_0976565c_u_k6d89778f() -> Arc<String> { __nm_konst(4909453033431795224u64, "k_strata_kernel_debug_array_0976565c_u_k6d89778f", k_strata_kernel_debug_array_0976565c_u_k6d89778f__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k8c774845__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k8c774845() -> Arc<String> { __nm_konst(3279350974352518601u64, "k_strata_kernel_debug_array_0976565c_u_k8c774845", k_strata_kernel_debug_array_0976565c_u_k8c774845__nm_init) }

pub fn k_strata_kernel_debug_array_18f53501_u(mut a0: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_UiField>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_18f53501_u_kc4ef9b47();
t_1 = k_strata_kernel_debug_array_18f53501_u_k8d936342();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_UiField;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_18f53501_u_k9069840b();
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
r_14 = k_strata_kernel_debug_array_18f53501_u_k23e32a99();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_18f53501_u_ka821afe2();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_18f53501_u_k23e32a99__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_18f53501_u_k23e32a99() -> Arc<String> { __nm_konst(2045388116528514234u64, "k_strata_kernel_debug_array_18f53501_u_k23e32a99", k_strata_kernel_debug_array_18f53501_u_k23e32a99__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_k9069840b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_18f53501_u_k9069840b() -> Arc<String> { __nm_konst(17386315937106159144u64, "k_strata_kernel_debug_array_18f53501_u_k9069840b", k_strata_kernel_debug_array_18f53501_u_k9069840b__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_ka821afe2__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_18f53501_u_ka821afe2() -> Arc<String> { __nm_konst(16937279003046170461u64, "k_strata_kernel_debug_array_18f53501_u_ka821afe2", k_strata_kernel_debug_array_18f53501_u_ka821afe2__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_kc4ef9b47__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_18f53501_u_kc4ef9b47() -> Arc<String> { __nm_konst(16265032390833213076u64, "k_strata_kernel_debug_array_18f53501_u_kc4ef9b47", k_strata_kernel_debug_array_18f53501_u_kc4ef9b47__nm_init) }

pub fn k_strata_kernel_debug_array_2293952b(mut a0: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_UiOption>>| -> Arc<String> { k_strata_kernel_debug_array_2293952b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>) };
}

fn k_strata_kernel_debug_array_2293952b_k1544122e__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_2293952b_k1544122e() -> Arc<String> { __nm_konst(15537188247887695302u64, "k_strata_kernel_debug_array_2293952b_k1544122e", k_strata_kernel_debug_array_2293952b_k1544122e__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k5ea5f581__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_2293952b_k5ea5f581() -> Arc<String> { __nm_konst(13206948655402971468u64, "k_strata_kernel_debug_array_2293952b_k5ea5f581", k_strata_kernel_debug_array_2293952b_k5ea5f581__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k76e728d3__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_2293952b_k76e728d3() -> Arc<String> { __nm_konst(17618913545154351336u64, "k_strata_kernel_debug_array_2293952b_k76e728d3", k_strata_kernel_debug_array_2293952b_k76e728d3__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k8f5d5fb5__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_2293952b_k8f5d5fb5() -> Arc<String> { __nm_konst(501860394958909492u64, "k_strata_kernel_debug_array_2293952b_k8f5d5fb5", k_strata_kernel_debug_array_2293952b_k8f5d5fb5__nm_init) }

pub fn k_strata_kernel_debug_array_2293952b_l_0(mut cp_8: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>, mut a0: Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_1 = k_strata_kernel_debug_array_2293952b_k1544122e();
t_2 = k_strata_kernel_debug_array_2293952b_k166c36bf();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_4: Tstrata_types_UiOption;
let mut x_9: Arc<String>;
let mut r_14: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
x_9 = (&*(cp_8.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_9)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_array_2293952b_k8f5d5fb5();
t_12 = __nm_cat(v_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{x_9});
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = k_strata_kernel_debug_array_2293952b_k5ea5f581();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = v_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = __nm_cat(t_1, &*{r_16});
t_18 = k_strata_kernel_debug_array_2293952b_k76e728d3();
return __nm_cat(t_17, &*{t_18});
}

pub fn k_strata_kernel_debug_array_6462ce2f_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_6462ce2f_u_k11b9938e();
t_1 = k_strata_kernel_debug_array_6462ce2f_u_k114e1d02();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_TenantOperationInput;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9();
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
r_14 = k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_6462ce2f_u_k17ac9210();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9() -> Arc<String> { __nm_konst(1235665934018881412u64, "k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9", k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k11b9938e__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k11b9938e() -> Arc<String> { __nm_konst(13892346728103869095u64, "k_strata_kernel_debug_array_6462ce2f_u_k11b9938e", k_strata_kernel_debug_array_6462ce2f_u_k11b9938e__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k17ac9210__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k17ac9210() -> Arc<String> { __nm_konst(690296562195663871u64, "k_strata_kernel_debug_array_6462ce2f_u_k17ac9210", k_strata_kernel_debug_array_6462ce2f_u_k17ac9210__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2() -> Arc<String> { __nm_konst(6035195273895835405u64, "k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2", k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2__nm_init) }

pub fn k_strata_kernel_debug_array_7d70232b_u(mut a0: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_EntityRef>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_7d70232b_u_ka74d7b59();
t_1 = k_strata_kernel_debug_array_7d70232b_u_k9a2145c9();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_EntityRef;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_7d70232b_u_k5353074c();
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
r_14 = k_strata_kernel_debug_array_7d70232b_u_kb65fd474();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_7d70232b_u_keb2feb3e();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_7d70232b_u_k5353074c__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_k5353074c() -> Arc<String> { __nm_konst(7735849568891256337u64, "k_strata_kernel_debug_array_7d70232b_u_k5353074c", k_strata_kernel_debug_array_7d70232b_u_k5353074c__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_ka74d7b59__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_ka74d7b59() -> Arc<String> { __nm_konst(6786799642811878195u64, "k_strata_kernel_debug_array_7d70232b_u_ka74d7b59", k_strata_kernel_debug_array_7d70232b_u_ka74d7b59__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_kb65fd474__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_7d70232b_u_kb65fd474() -> Arc<String> { __nm_konst(2008747263705081762u64, "k_strata_kernel_debug_array_7d70232b_u_kb65fd474", k_strata_kernel_debug_array_7d70232b_u_kb65fd474__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_keb2feb3e__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_keb2feb3e() -> Arc<String> { __nm_konst(10557092560770802716u64, "k_strata_kernel_debug_array_7d70232b_u_keb2feb3e", k_strata_kernel_debug_array_7d70232b_u_keb2feb3e__nm_init) }

pub fn k_strata_kernel_debug_array_83cba083_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_83cba083_u_k86c62504();
t_1 = k_strata_kernel_debug_array_83cba083_u_ke267f1a1();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_TenantOperationStep;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_83cba083_u_kddb477ab();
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
r_14 = k_strata_kernel_debug_array_83cba083_u_k8de1f12c();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_83cba083_u_k1cbafa90();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_83cba083_u_k1cbafa90__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_83cba083_u_k1cbafa90() -> Arc<String> { __nm_konst(12279079251282555440u64, "k_strata_kernel_debug_array_83cba083_u_k1cbafa90", k_strata_kernel_debug_array_83cba083_u_k1cbafa90__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_k86c62504__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_83cba083_u_k86c62504() -> Arc<String> { __nm_konst(18037008494629498468u64, "k_strata_kernel_debug_array_83cba083_u_k86c62504", k_strata_kernel_debug_array_83cba083_u_k86c62504__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_k8de1f12c__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_83cba083_u_k8de1f12c() -> Arc<String> { __nm_konst(15333491372207063161u64, "k_strata_kernel_debug_array_83cba083_u_k8de1f12c", k_strata_kernel_debug_array_83cba083_u_k8de1f12c__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_kddb477ab__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_83cba083_u_kddb477ab() -> Arc<String> { __nm_konst(10030118087237159907u64, "k_strata_kernel_debug_array_83cba083_u_kddb477ab", k_strata_kernel_debug_array_83cba083_u_kddb477ab__nm_init) }

pub fn k_strata_kernel_debug_array_8d4bb1d4_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c();
t_1 = k_strata_kernel_debug_array_8d4bb1d4_u_k08a7dbc6();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_TenantOperationCondition;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285();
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
r_14 = k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c() -> Arc<String> { __nm_konst(10823182969192382515u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c", k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7() -> Arc<String> { __nm_konst(4213059147096717089u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7", k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c() -> Arc<String> { __nm_konst(8805576927321102941u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c", k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285() -> Arc<String> { __nm_konst(11115899012584053403u64, "k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285", k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285__nm_init) }

pub fn k_strata_kernel_debug_array_fa74faa7_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_fa74faa7_u_k8bda7174();
t_1 = k_strata_kernel_debug_array_fa74faa7_u_k048ef35b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_FieldId;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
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
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_fa74faa7_u_kc80e1cf9();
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
r_14 = k_strata_kernel_debug_array_fa74faa7_u_k6210bafa();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_fa74faa7_u_k02436ac7();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_fa74faa7_u_k02436ac7__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_fa74faa7_u_k02436ac7() -> Arc<String> { __nm_konst(9186853273855977877u64, "k_strata_kernel_debug_array_fa74faa7_u_k02436ac7", k_strata_kernel_debug_array_fa74faa7_u_k02436ac7__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_u_k6210bafa__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_fa74faa7_u_k6210bafa() -> Arc<String> { __nm_konst(269711608014737546u64, "k_strata_kernel_debug_array_fa74faa7_u_k6210bafa", k_strata_kernel_debug_array_fa74faa7_u_k6210bafa__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_u_k8bda7174__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_fa74faa7_u_k8bda7174() -> Arc<String> { __nm_konst(16775973811855816281u64, "k_strata_kernel_debug_array_fa74faa7_u_k8bda7174", k_strata_kernel_debug_array_fa74faa7_u_k8bda7174__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_u_kc80e1cf9__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_fa74faa7_u_kc80e1cf9() -> Arc<String> { __nm_konst(11906614057405674454u64, "k_strata_kernel_debug_array_fa74faa7_u_kc80e1cf9", k_strata_kernel_debug_array_fa74faa7_u_kc80e1cf9__nm_init) }

pub fn k_strata_kernel_debug_map_09d13429(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>> { k_strata_kernel_debug_map_09d13429_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>>) };
}

fn k_strata_kernel_debug_map_09d13429_k16af5fe7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_09d13429_k16af5fe7() -> Arc<String> { __nm_konst(5094802757478671231u64, "k_strata_kernel_debug_map_09d13429_k16af5fe7", k_strata_kernel_debug_map_09d13429_k16af5fe7__nm_init) }

fn k_strata_kernel_debug_map_09d13429_k4bad8e87__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_09d13429_k4bad8e87() -> Arc<String> { __nm_konst(16481922061071065411u64, "k_strata_kernel_debug_map_09d13429_k4bad8e87", k_strata_kernel_debug_map_09d13429_k4bad8e87__nm_init) }

fn k_strata_kernel_debug_map_09d13429_kd11648bb__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_09d13429_kd11648bb() -> Arc<String> { __nm_konst(9340122922188998544u64, "k_strata_kernel_debug_map_09d13429_kd11648bb", k_strata_kernel_debug_map_09d13429_kd11648bb__nm_init) }

fn k_strata_kernel_debug_map_09d13429_ke1eedcbd__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_09d13429_ke1eedcbd() -> Arc<String> { __nm_konst(17168967489848379440u64, "k_strata_kernel_debug_map_09d13429_ke1eedcbd", k_strata_kernel_debug_map_09d13429_ke1eedcbd__nm_init) }

fn k_strata_kernel_debug_map_09d13429_ked98c659__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_09d13429_ked98c659() -> Arc<String> { __nm_konst(10458866415804251123u64, "k_strata_kernel_debug_map_09d13429_ked98c659", k_strata_kernel_debug_map_09d13429_ked98c659__nm_init) }

pub fn k_strata_kernel_debug_map_09d13429_l_0(mut cp_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> Arc<String> { k_strata_kernel_debug_map_09d13429_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>) };
}

pub fn k_strata_kernel_debug_map_09d13429_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut cp_14: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>, mut a0: Tstd_Map_be31dcb4) -> Arc<String> {
let mut t_2: Arc<String>;
let mut t_3: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_7: u64;
let mut t_8: u64;
let mut r_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_2 = k_strata_kernel_debug_map_09d13429_ked98c659();
t_3 = k_std_map_entries_1d1ceaac(a0);
t_4 = k_strata_kernel_debug_map_09d13429_k4002bbe2();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_6: Tstd_Tuple2_ee79482c;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_15: Arc<String>;
let mut x_16: Arc<String>;
let mut r_21: Tstd_Option_ac72a09a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_11 = (&*(cp_10.clone()))(t_6.f_0);
t_12 = k_strata_kernel_debug_map_09d13429_ke1eedcbd();
t_13 = __nm_cat(t_11, &*{t_12});
t_15 = (&*(cp_14.clone()))(t_6.f_1);
x_16 = __nm_cat(t_13, &*{t_15});
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_17 = __f0;
t_18 = k_strata_kernel_debug_map_09d13429_k16af5fe7();
t_19 = __nm_cat(v_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_16});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = k_strata_kernel_debug_map_09d13429_kd11648bb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = __nm_cat(t_2, &*{r_23});
t_25 = k_strata_kernel_debug_map_09d13429_k4bad8e87();
return __nm_cat(t_24, &*{t_25});
}

pub fn k_strata_kernel_debug_map_09d13429_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>, mut a2: Tstd_Map_be31dcb4) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_09d13429_u_k478f1f1e();
t_1 = k_std_map_entries_1d1ceaac(a2);
t_2 = k_strata_kernel_debug_map_09d13429_u_kc3a18606();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_ee79482c;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_09d13429_u_kfe653222();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_09d13429_u_kc27dfe40();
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
r_19 = k_strata_kernel_debug_map_09d13429_u_ke564f8f7();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_09d13429_u_k6d2fecbc();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_09d13429_u_k478f1f1e__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_09d13429_u_k478f1f1e() -> Arc<String> { __nm_konst(5152522204666605305u64, "k_strata_kernel_debug_map_09d13429_u_k478f1f1e", k_strata_kernel_debug_map_09d13429_u_k478f1f1e__nm_init) }

fn k_strata_kernel_debug_map_09d13429_u_k6d2fecbc__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_09d13429_u_k6d2fecbc() -> Arc<String> { __nm_konst(16250983096297299863u64, "k_strata_kernel_debug_map_09d13429_u_k6d2fecbc", k_strata_kernel_debug_map_09d13429_u_k6d2fecbc__nm_init) }

fn k_strata_kernel_debug_map_09d13429_u_kc27dfe40__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_09d13429_u_kc27dfe40() -> Arc<String> { __nm_konst(6193536521689635850u64, "k_strata_kernel_debug_map_09d13429_u_kc27dfe40", k_strata_kernel_debug_map_09d13429_u_kc27dfe40__nm_init) }

fn k_strata_kernel_debug_map_09d13429_u_ke564f8f7__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_09d13429_u_ke564f8f7() -> Arc<String> { __nm_konst(14265151072994229002u64, "k_strata_kernel_debug_map_09d13429_u_ke564f8f7", k_strata_kernel_debug_map_09d13429_u_ke564f8f7__nm_init) }

fn k_strata_kernel_debug_map_09d13429_u_kfe653222__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_09d13429_u_kfe653222() -> Arc<String> { __nm_konst(10416577683316703633u64, "k_strata_kernel_debug_map_09d13429_u_kfe653222", k_strata_kernel_debug_map_09d13429_u_kfe653222__nm_init) }

pub fn k_strata_kernel_debug_map_2c32c180_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<String>>, mut a2: Tstd_Map_24ea284f) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_2c32c180_u_ka0cce782();
t_1 = k_std_map_entries_34121954(a2);
t_2 = k_strata_kernel_debug_map_2c32c180_u_kf09ab691();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_f4f1e80d;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_2c32c180_u_k43cfdf46();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_2c32c180_u_kf40bb54b();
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
r_19 = k_strata_kernel_debug_map_2c32c180_u_k09c79653();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_2c32c180_u_k99093c0d();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_2c32c180_u_k09c79653__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_2c32c180_u_k09c79653() -> Arc<String> { __nm_konst(9335098582092262148u64, "k_strata_kernel_debug_map_2c32c180_u_k09c79653", k_strata_kernel_debug_map_2c32c180_u_k09c79653__nm_init) }

fn k_strata_kernel_debug_map_2c32c180_u_k43cfdf46__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_2c32c180_u_k43cfdf46() -> Arc<String> { __nm_konst(7484645148848968392u64, "k_strata_kernel_debug_map_2c32c180_u_k43cfdf46", k_strata_kernel_debug_map_2c32c180_u_k43cfdf46__nm_init) }

fn k_strata_kernel_debug_map_2c32c180_u_k99093c0d__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_2c32c180_u_k99093c0d() -> Arc<String> { __nm_konst(15838605793941784848u64, "k_strata_kernel_debug_map_2c32c180_u_k99093c0d", k_strata_kernel_debug_map_2c32c180_u_k99093c0d__nm_init) }

fn k_strata_kernel_debug_map_2c32c180_u_ka0cce782__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_2c32c180_u_ka0cce782() -> Arc<String> { __nm_konst(5944847450186895733u64, "k_strata_kernel_debug_map_2c32c180_u_ka0cce782", k_strata_kernel_debug_map_2c32c180_u_ka0cce782__nm_init) }

fn k_strata_kernel_debug_map_2c32c180_u_kf40bb54b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_2c32c180_u_kf40bb54b() -> Arc<String> { __nm_konst(5019394645248305334u64, "k_strata_kernel_debug_map_2c32c180_u_kf40bb54b", k_strata_kernel_debug_map_2c32c180_u_kf40bb54b__nm_init) }

pub fn k_strata_kernel_debug_map_2eb61954(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>> { k_strata_kernel_debug_map_2eb61954_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>>) };
}

fn k_strata_kernel_debug_map_2eb61954_k102680eb__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_2eb61954_k102680eb() -> Arc<String> { __nm_konst(9075335505813186486u64, "k_strata_kernel_debug_map_2eb61954_k102680eb", k_strata_kernel_debug_map_2eb61954_k102680eb__nm_init) }

fn k_strata_kernel_debug_map_2eb61954_k4779b82f__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_2eb61954_k4779b82f() -> Arc<String> { __nm_konst(13028673577614931855u64, "k_strata_kernel_debug_map_2eb61954_k4779b82f", k_strata_kernel_debug_map_2eb61954_k4779b82f__nm_init) }

fn k_strata_kernel_debug_map_2eb61954_k5880f857__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_2eb61954_k5880f857() -> Arc<String> { __nm_konst(4637847123895634236u64, "k_strata_kernel_debug_map_2eb61954_k5880f857", k_strata_kernel_debug_map_2eb61954_k5880f857__nm_init) }

fn k_strata_kernel_debug_map_2eb61954_k93950bdc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_2eb61954_k93950bdc() -> Arc<String> { __nm_konst(10050633757894009465u64, "k_strata_kernel_debug_map_2eb61954_k93950bdc", k_strata_kernel_debug_map_2eb61954_k93950bdc__nm_init) }

fn k_strata_kernel_debug_map_2eb61954_ka41f7997__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_2eb61954_ka41f7997() -> Arc<String> { __nm_konst(8299783440483463217u64, "k_strata_kernel_debug_map_2eb61954_ka41f7997", k_strata_kernel_debug_map_2eb61954_ka41f7997__nm_init) }

pub fn k_strata_kernel_debug_map_2eb61954_l_0(mut cp_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> Arc<String> { k_strata_kernel_debug_map_2eb61954_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>) };
}

pub fn k_strata_kernel_debug_map_2eb61954_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut cp_14: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>, mut a0: Tstd_Map_55f0dfeb) -> Arc<String> {
let mut t_2: Arc<String>;
let mut t_3: Arc<Vec<Tstd_Tuple2_00fe6f7c>>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_7: u64;
let mut t_8: u64;
let mut r_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_2 = k_strata_kernel_debug_map_2eb61954_ka41f7997();
t_3 = k_std_map_entries_45c2102e(a0);
t_4 = k_strata_kernel_debug_map_2eb61954_kd19420cc();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_6: Tstd_Tuple2_00fe6f7c;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_15: Arc<String>;
let mut x_16: Arc<String>;
let mut r_21: Tstd_Option_ac72a09a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_11 = (&*(cp_10.clone()))(t_6.f_0);
t_12 = k_strata_kernel_debug_map_2eb61954_k102680eb();
t_13 = __nm_cat(t_11, &*{t_12});
t_15 = (&*(cp_14.clone()))(t_6.f_1);
x_16 = __nm_cat(t_13, &*{t_15});
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_17 = __f0;
t_18 = k_strata_kernel_debug_map_2eb61954_k4779b82f();
t_19 = __nm_cat(v_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_16});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = k_strata_kernel_debug_map_2eb61954_k93950bdc();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = __nm_cat(t_2, &*{r_23});
t_25 = k_strata_kernel_debug_map_2eb61954_k5880f857();
return __nm_cat(t_24, &*{t_25});
}

pub fn k_strata_kernel_debug_map_5a23b334(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> { k_strata_kernel_debug_map_5a23b334_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>) };
}

fn k_strata_kernel_debug_map_5a23b334_k09a428c9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_5a23b334_k09a428c9() -> Arc<String> { __nm_konst(16090624954883608953u64, "k_strata_kernel_debug_map_5a23b334_k09a428c9", k_strata_kernel_debug_map_5a23b334_k09a428c9__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_k6534543b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_5a23b334_k6534543b() -> Arc<String> { __nm_konst(2507798054516409684u64, "k_strata_kernel_debug_map_5a23b334_k6534543b", k_strata_kernel_debug_map_5a23b334_k6534543b__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_kb158c4bf__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_5a23b334_kb158c4bf() -> Arc<String> { __nm_konst(3335363241269652223u64, "k_strata_kernel_debug_map_5a23b334_kb158c4bf", k_strata_kernel_debug_map_5a23b334_kb158c4bf__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_kd62200ce__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_5a23b334_kd62200ce() -> Arc<String> { __nm_konst(3050987719009075526u64, "k_strata_kernel_debug_map_5a23b334_kd62200ce", k_strata_kernel_debug_map_5a23b334_kd62200ce__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_ke7e17e1a__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_5a23b334_ke7e17e1a() -> Arc<String> { __nm_konst(3044927671628653397u64, "k_strata_kernel_debug_map_5a23b334_ke7e17e1a", k_strata_kernel_debug_map_5a23b334_ke7e17e1a__nm_init) }

pub fn k_strata_kernel_debug_map_5a23b334_l_0(mut cp_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<String> { k_strata_kernel_debug_map_5a23b334_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>) };
}

pub fn k_strata_kernel_debug_map_5a23b334_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut cp_14: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Tstd_Map_f7883c28) -> Arc<String> {
let mut t_2: Arc<String>;
let mut t_3: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_7: u64;
let mut t_8: u64;
let mut r_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_2 = k_strata_kernel_debug_map_5a23b334_ke7e17e1a();
t_3 = k_std_map_entries_6e086e87(a0);
t_4 = k_strata_kernel_debug_map_5a23b334_k3eb827ef();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_6: Tstd_Tuple2_c93ae201;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_15: Arc<String>;
let mut x_16: Arc<String>;
let mut r_21: Tstd_Option_ac72a09a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_11 = (&*(cp_10.clone()))(t_6.f_0);
t_12 = k_strata_kernel_debug_map_5a23b334_k09a428c9();
t_13 = __nm_cat(t_11, &*{t_12});
t_15 = (&*(cp_14.clone()))(t_6.f_1);
x_16 = __nm_cat(t_13, &*{t_15});
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_17 = __f0;
t_18 = k_strata_kernel_debug_map_5a23b334_k6534543b();
t_19 = __nm_cat(v_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_16});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = k_strata_kernel_debug_map_5a23b334_kd62200ce();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = __nm_cat(t_2, &*{r_23});
t_25 = k_strata_kernel_debug_map_5a23b334_kb158c4bf();
return __nm_cat(t_24, &*{t_25});
}

pub fn k_strata_kernel_debug_map_5a23b334_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Tstd_Map_f7883c28) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_5a23b334_u_k6da992dc();
t_1 = k_std_map_entries_6e086e87(a2);
t_2 = k_strata_kernel_debug_map_5a23b334_u_k3b61a6d9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_c93ae201;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_5a23b334_u_k6c8879f4();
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
r_19 = k_strata_kernel_debug_map_5a23b334_u_k8878c4e5();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_5a23b334_u_k120cbc6b();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_5a23b334_u_k120cbc6b__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k120cbc6b() -> Arc<String> { __nm_konst(12205639934852275478u64, "k_strata_kernel_debug_map_5a23b334_u_k120cbc6b", k_strata_kernel_debug_map_5a23b334_u_k120cbc6b__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k6c8879f4__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k6c8879f4() -> Arc<String> { __nm_konst(9906796273636212908u64, "k_strata_kernel_debug_map_5a23b334_u_k6c8879f4", k_strata_kernel_debug_map_5a23b334_u_k6c8879f4__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k6da992dc__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k6da992dc() -> Arc<String> { __nm_konst(2873305654392617924u64, "k_strata_kernel_debug_map_5a23b334_u_k6da992dc", k_strata_kernel_debug_map_5a23b334_u_k6da992dc__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k8878c4e5__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k8878c4e5() -> Arc<String> { __nm_konst(409297878495467968u64, "k_strata_kernel_debug_map_5a23b334_u_k8878c4e5", k_strata_kernel_debug_map_5a23b334_u_k8878c4e5__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9() -> Arc<String> { __nm_konst(14805639274958547092u64, "k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9", k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9__nm_init) }

pub fn k_strata_kernel_debug_map_67010ebf_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a2: Tstd_Map_ce0fae1e) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_f8850f8a>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_67010ebf_u_k942e3670();
t_1 = k_std_map_entries_4149ab7c(a2);
t_2 = k_strata_kernel_debug_map_67010ebf_u_k383dc578();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_f8850f8a;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_67010ebf_u_k23c50b72();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_67010ebf_u_kf9b1acb2();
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
r_19 = k_strata_kernel_debug_map_67010ebf_u_ke81dce10();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_67010ebf_u_k658ba097();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_67010ebf_u_k23c50b72__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_67010ebf_u_k23c50b72() -> Arc<String> { __nm_konst(8026255633064893557u64, "k_strata_kernel_debug_map_67010ebf_u_k23c50b72", k_strata_kernel_debug_map_67010ebf_u_k23c50b72__nm_init) }

fn k_strata_kernel_debug_map_67010ebf_u_k658ba097__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_67010ebf_u_k658ba097() -> Arc<String> { __nm_konst(16269316771314250838u64, "k_strata_kernel_debug_map_67010ebf_u_k658ba097", k_strata_kernel_debug_map_67010ebf_u_k658ba097__nm_init) }

fn k_strata_kernel_debug_map_67010ebf_u_k942e3670__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_67010ebf_u_k942e3670() -> Arc<String> { __nm_konst(6669415902017670505u64, "k_strata_kernel_debug_map_67010ebf_u_k942e3670", k_strata_kernel_debug_map_67010ebf_u_k942e3670__nm_init) }

fn k_strata_kernel_debug_map_67010ebf_u_ke81dce10__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_67010ebf_u_ke81dce10() -> Arc<String> { __nm_konst(8257314186031478778u64, "k_strata_kernel_debug_map_67010ebf_u_ke81dce10", k_strata_kernel_debug_map_67010ebf_u_ke81dce10__nm_init) }

fn k_strata_kernel_debug_map_67010ebf_u_kf9b1acb2__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_67010ebf_u_kf9b1acb2() -> Arc<String> { __nm_konst(17943759566139794363u64, "k_strata_kernel_debug_map_67010ebf_u_kf9b1acb2", k_strata_kernel_debug_map_67010ebf_u_kf9b1acb2__nm_init) }

pub fn k_strata_kernel_debug_map_674aecb4(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>> { k_strata_kernel_debug_map_674aecb4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>>) };
}

fn k_strata_kernel_debug_map_674aecb4_k36b90b3c__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_674aecb4_k36b90b3c() -> Arc<String> { __nm_konst(13258588408725283080u64, "k_strata_kernel_debug_map_674aecb4_k36b90b3c", k_strata_kernel_debug_map_674aecb4_k36b90b3c__nm_init) }

fn k_strata_kernel_debug_map_674aecb4_k5b3f143b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_674aecb4_k5b3f143b() -> Arc<String> { __nm_konst(975118087021078965u64, "k_strata_kernel_debug_map_674aecb4_k5b3f143b", k_strata_kernel_debug_map_674aecb4_k5b3f143b__nm_init) }

fn k_strata_kernel_debug_map_674aecb4_k717e99fe__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_674aecb4_k717e99fe() -> Arc<String> { __nm_konst(15395574118641016567u64, "k_strata_kernel_debug_map_674aecb4_k717e99fe", k_strata_kernel_debug_map_674aecb4_k717e99fe__nm_init) }

fn k_strata_kernel_debug_map_674aecb4_keb35f25f__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_674aecb4_keb35f25f() -> Arc<String> { __nm_konst(11568048087491416091u64, "k_strata_kernel_debug_map_674aecb4_keb35f25f", k_strata_kernel_debug_map_674aecb4_keb35f25f__nm_init) }

fn k_strata_kernel_debug_map_674aecb4_kf737d826__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_674aecb4_kf737d826() -> Arc<String> { __nm_konst(6360609812702655950u64, "k_strata_kernel_debug_map_674aecb4_kf737d826", k_strata_kernel_debug_map_674aecb4_kf737d826__nm_init) }

pub fn k_strata_kernel_debug_map_674aecb4_l_0(mut cp_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> Arc<String> { k_strata_kernel_debug_map_674aecb4_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>) };
}

pub fn k_strata_kernel_debug_map_674aecb4_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut cp_14: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>, mut a0: Tstd_Map_cca7c101) -> Arc<String> {
let mut t_2: Arc<String>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5e3756a3>>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_7: u64;
let mut t_8: u64;
let mut r_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_2 = k_strata_kernel_debug_map_674aecb4_kf737d826();
t_3 = k_std_map_entries_9d6fd27b(a0);
t_4 = k_strata_kernel_debug_map_674aecb4_kfc70fa1d();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_6: Tstd_Tuple2_5e3756a3;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_15: Arc<String>;
let mut x_16: Arc<String>;
let mut r_21: Tstd_Option_ac72a09a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_11 = (&*(cp_10.clone()))(t_6.f_0);
t_12 = k_strata_kernel_debug_map_674aecb4_keb35f25f();
t_13 = __nm_cat(t_11, &*{t_12});
t_15 = (&*(cp_14.clone()))(t_6.f_1);
x_16 = __nm_cat(t_13, &*{t_15});
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_17 = __f0;
t_18 = k_strata_kernel_debug_map_674aecb4_k36b90b3c();
t_19 = __nm_cat(v_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_16});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = k_strata_kernel_debug_map_674aecb4_k5b3f143b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = __nm_cat(t_2, &*{r_23});
t_25 = k_strata_kernel_debug_map_674aecb4_k717e99fe();
return __nm_cat(t_24, &*{t_25});
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>, mut a2: Tstd_Map_b6eb4a85) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_36398dd8>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0();
t_1 = k_std_map_entries_00560616(a2);
t_2 = k_strata_kernel_debug_map_82f7c0fc_u_kba4aa7ad();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_36398dd8;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f();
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
r_19 = k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0() -> Arc<String> { __nm_konst(2484292127195807346u64, "k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0", k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875() -> Arc<String> { __nm_konst(4849413640890078325u64, "k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875", k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f() -> Arc<String> { __nm_konst(1529824730606244592u64, "k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f", k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8() -> Arc<String> { __nm_konst(17744057366020412823u64, "k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8", k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47() -> Arc<String> { __nm_konst(196163414795759528u64, "k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47", k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47__nm_init) }

pub fn k_strata_kernel_debug_map_f3ec8519_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<String>>, mut a2: Tstd_Map_fbadeb07) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_f3ec8519_u_k3a9ed19a();
t_1 = k_std_map_entries_c42aab45(a2);
t_2 = k_strata_kernel_debug_map_f3ec8519_u_k975af038();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_12d38a66;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_f3ec8519_u_ke5e1a823();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_f3ec8519_u_k233112f8();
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
r_19 = k_strata_kernel_debug_map_f3ec8519_u_k1e82c32d();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_f3ec8519_u_k5ef9b526();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_f3ec8519_u_k1e82c32d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_f3ec8519_u_k1e82c32d() -> Arc<String> { __nm_konst(17664753885752407428u64, "k_strata_kernel_debug_map_f3ec8519_u_k1e82c32d", k_strata_kernel_debug_map_f3ec8519_u_k1e82c32d__nm_init) }

fn k_strata_kernel_debug_map_f3ec8519_u_k233112f8__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_f3ec8519_u_k233112f8() -> Arc<String> { __nm_konst(6490903025303344690u64, "k_strata_kernel_debug_map_f3ec8519_u_k233112f8", k_strata_kernel_debug_map_f3ec8519_u_k233112f8__nm_init) }

fn k_strata_kernel_debug_map_f3ec8519_u_k3a9ed19a__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_f3ec8519_u_k3a9ed19a() -> Arc<String> { __nm_konst(158412591413968319u64, "k_strata_kernel_debug_map_f3ec8519_u_k3a9ed19a", k_strata_kernel_debug_map_f3ec8519_u_k3a9ed19a__nm_init) }

fn k_strata_kernel_debug_map_f3ec8519_u_k5ef9b526__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_f3ec8519_u_k5ef9b526() -> Arc<String> { __nm_konst(8970828620809277067u64, "k_strata_kernel_debug_map_f3ec8519_u_k5ef9b526", k_strata_kernel_debug_map_f3ec8519_u_k5ef9b526__nm_init) }

fn k_strata_kernel_debug_map_f3ec8519_u_ke5e1a823__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_f3ec8519_u_ke5e1a823() -> Arc<String> { __nm_konst(989036681866049433u64, "k_strata_kernel_debug_map_f3ec8519_u_ke5e1a823", k_strata_kernel_debug_map_f3ec8519_u_ke5e1a823__nm_init) }

pub fn k_strata_kernel_debug_option_0264567f_u(mut a0: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>, mut a1: Tstd_Option_d20b2e08) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d20b2e08::C0 => {
r_5 = k_strata_kernel_debug_option_0264567f_u_k5d82ee86();
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
let mut v_0: Tstrata_types_UiErrorField;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0264567f_u_k23d6dc04();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0264567f_u_kae9b5945();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0264567f_u_k23d6dc04__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0264567f_u_k23d6dc04() -> Arc<String> { __nm_konst(17551190527910257639u64, "k_strata_kernel_debug_option_0264567f_u_k23d6dc04", k_strata_kernel_debug_option_0264567f_u_k23d6dc04__nm_init) }

fn k_strata_kernel_debug_option_0264567f_u_k5d82ee86__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0264567f_u_k5d82ee86() -> Arc<String> { __nm_konst(549475132468576872u64, "k_strata_kernel_debug_option_0264567f_u_k5d82ee86", k_strata_kernel_debug_option_0264567f_u_k5d82ee86__nm_init) }

fn k_strata_kernel_debug_option_0264567f_u_kae9b5945__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0264567f_u_kae9b5945() -> Arc<String> { __nm_konst(10599479693745525745u64, "k_strata_kernel_debug_option_0264567f_u_kae9b5945", k_strata_kernel_debug_option_0264567f_u_kae9b5945__nm_init) }

pub fn k_strata_kernel_debug_option_0a0063dc_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>, mut a1: Tstd_Option_1e1b3699) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_5 = k_strata_kernel_debug_option_0a0063dc_u_kf1b2586f();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0a0063dc_u_keb64484d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0a0063dc_u_k873f0846();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0a0063dc_u_k873f0846__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0a0063dc_u_k873f0846() -> Arc<String> { __nm_konst(9537356199135766076u64, "k_strata_kernel_debug_option_0a0063dc_u_k873f0846", k_strata_kernel_debug_option_0a0063dc_u_k873f0846__nm_init) }

fn k_strata_kernel_debug_option_0a0063dc_u_keb64484d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0a0063dc_u_keb64484d() -> Arc<String> { __nm_konst(5023827287260341547u64, "k_strata_kernel_debug_option_0a0063dc_u_keb64484d", k_strata_kernel_debug_option_0a0063dc_u_keb64484d__nm_init) }

fn k_strata_kernel_debug_option_0a0063dc_u_kf1b2586f__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0a0063dc_u_kf1b2586f() -> Arc<String> { __nm_konst(13897552381794117181u64, "k_strata_kernel_debug_option_0a0063dc_u_kf1b2586f", k_strata_kernel_debug_option_0a0063dc_u_kf1b2586f__nm_init) }

pub fn k_strata_kernel_debug_option_0f63f1bc_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<String>>, mut a1: Tstd_Option_34f1e213) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_5 = k_strata_kernel_debug_option_0f63f1bc_u_k91c1d214();
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
let mut v_0: Tstrata_types_SegmentId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0f63f1bc_u_k4143dfb3();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0f63f1bc_u_k2b78db00();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0f63f1bc_u_k2b78db00__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0f63f1bc_u_k2b78db00() -> Arc<String> { __nm_konst(4061292992069504979u64, "k_strata_kernel_debug_option_0f63f1bc_u_k2b78db00", k_strata_kernel_debug_option_0f63f1bc_u_k2b78db00__nm_init) }

fn k_strata_kernel_debug_option_0f63f1bc_u_k4143dfb3__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0f63f1bc_u_k4143dfb3() -> Arc<String> { __nm_konst(9867561666371771533u64, "k_strata_kernel_debug_option_0f63f1bc_u_k4143dfb3", k_strata_kernel_debug_option_0f63f1bc_u_k4143dfb3__nm_init) }

fn k_strata_kernel_debug_option_0f63f1bc_u_k91c1d214__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0f63f1bc_u_k91c1d214() -> Arc<String> { __nm_konst(6576605742637833074u64, "k_strata_kernel_debug_option_0f63f1bc_u_k91c1d214", k_strata_kernel_debug_option_0f63f1bc_u_k91c1d214__nm_init) }

pub fn k_strata_kernel_debug_option_150f0175_u(mut a0: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>, mut a1: Tstd_Option_3624ff86) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3624ff86::C0 => {
r_5 = k_strata_kernel_debug_option_150f0175_u_kac232605();
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
let mut v_0: Tstrata_types_UiWhenRefused;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_150f0175_u_k3ffb06a2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_150f0175_u_k1b26eaa1();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_150f0175_u_k1b26eaa1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_150f0175_u_k1b26eaa1() -> Arc<String> { __nm_konst(807584685879853635u64, "k_strata_kernel_debug_option_150f0175_u_k1b26eaa1", k_strata_kernel_debug_option_150f0175_u_k1b26eaa1__nm_init) }

fn k_strata_kernel_debug_option_150f0175_u_k3ffb06a2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_150f0175_u_k3ffb06a2() -> Arc<String> { __nm_konst(1943327779268789826u64, "k_strata_kernel_debug_option_150f0175_u_k3ffb06a2", k_strata_kernel_debug_option_150f0175_u_k3ffb06a2__nm_init) }

fn k_strata_kernel_debug_option_150f0175_u_kac232605__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_150f0175_u_kac232605() -> Arc<String> { __nm_konst(5757469794983786498u64, "k_strata_kernel_debug_option_150f0175_u_kac232605", k_strata_kernel_debug_option_150f0175_u_kac232605__nm_init) }

pub fn k_strata_kernel_debug_option_1c5cd39e_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<String>>, mut a1: Tstd_Option_e247e6e2) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_5 = k_strata_kernel_debug_option_1c5cd39e_u_k50682746();
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_1c5cd39e_u_kacb592d2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_1c5cd39e_u_k3bb4b51a();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_1c5cd39e_u_k3bb4b51a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_1c5cd39e_u_k3bb4b51a() -> Arc<String> { __nm_konst(5477013501374391255u64, "k_strata_kernel_debug_option_1c5cd39e_u_k3bb4b51a", k_strata_kernel_debug_option_1c5cd39e_u_k3bb4b51a__nm_init) }

fn k_strata_kernel_debug_option_1c5cd39e_u_k50682746__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_1c5cd39e_u_k50682746() -> Arc<String> { __nm_konst(11079536463102940418u64, "k_strata_kernel_debug_option_1c5cd39e_u_k50682746", k_strata_kernel_debug_option_1c5cd39e_u_k50682746__nm_init) }

fn k_strata_kernel_debug_option_1c5cd39e_u_kacb592d2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_1c5cd39e_u_kacb592d2() -> Arc<String> { __nm_konst(13751038430149971800u64, "k_strata_kernel_debug_option_1c5cd39e_u_kacb592d2", k_strata_kernel_debug_option_1c5cd39e_u_kacb592d2__nm_init) }

pub fn k_strata_kernel_debug_option_2bef3ed3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>, mut a1: Tstd_Option_95a49c0d) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_5 = k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467();
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
let mut v_0: Tstrata_types_WorkflowId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08() -> Arc<String> { __nm_konst(15146126862700580537u64, "k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08", k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08__nm_init) }

fn k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467() -> Arc<String> { __nm_konst(12103705211241049195u64, "k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467", k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467__nm_init) }

fn k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a() -> Arc<String> { __nm_konst(1465305140293137829u64, "k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a", k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a__nm_init) }

pub fn k_strata_kernel_debug_option_2cf76081_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>, mut a1: Tstd_Option_28ed1865) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
r_5 = k_strata_kernel_debug_option_2cf76081_u_kf6eccd19();
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerExpiry;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2cf76081_u_ke2bb7948();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0() -> Arc<String> { __nm_konst(8021534497866151296u64, "k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0", k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0__nm_init) }

fn k_strata_kernel_debug_option_2cf76081_u_ke2bb7948__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_ke2bb7948() -> Arc<String> { __nm_konst(16188750526761604544u64, "k_strata_kernel_debug_option_2cf76081_u_ke2bb7948", k_strata_kernel_debug_option_2cf76081_u_ke2bb7948__nm_init) }

fn k_strata_kernel_debug_option_2cf76081_u_kf6eccd19__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_kf6eccd19() -> Arc<String> { __nm_konst(10003283438195454212u64, "k_strata_kernel_debug_option_2cf76081_u_kf6eccd19", k_strata_kernel_debug_option_2cf76081_u_kf6eccd19__nm_init) }

pub fn k_strata_kernel_debug_option_2ff81389_u(mut a0: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>, mut a1: Tstd_Option_41bef1c5) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_41bef1c5::C0 => {
r_5 = k_strata_kernel_debug_option_2ff81389_u_k9f060e84();
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
let mut v_0: Tstrata_types_StateRevision;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2ff81389_u_ka37b07a4();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2ff81389_u_kbe6f0359();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84() -> Arc<String> { __nm_konst(16358397128007317889u64, "k_strata_kernel_debug_option_2ff81389_u_k9f060e84", k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4() -> Arc<String> { __nm_konst(16343201467711660594u64, "k_strata_kernel_debug_option_2ff81389_u_ka37b07a4", k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359() -> Arc<String> { __nm_konst(8616006902196711000u64, "k_strata_kernel_debug_option_2ff81389_u_kbe6f0359", k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init) }

pub fn k_strata_kernel_debug_option_31a740ac_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>, mut a1: Tstd_Option_9106fc70) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_5 = k_strata_kernel_debug_option_31a740ac_u_k33d96d02();
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_0: Tstrata_types_RoleId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_31a740ac_u_k475343bc();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_31a740ac_u_k02989b40();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_31a740ac_u_k02989b40__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_31a740ac_u_k02989b40() -> Arc<String> { __nm_konst(9849637199036406912u64, "k_strata_kernel_debug_option_31a740ac_u_k02989b40", k_strata_kernel_debug_option_31a740ac_u_k02989b40__nm_init) }

fn k_strata_kernel_debug_option_31a740ac_u_k33d96d02__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_31a740ac_u_k33d96d02() -> Arc<String> { __nm_konst(5585040299761116466u64, "k_strata_kernel_debug_option_31a740ac_u_k33d96d02", k_strata_kernel_debug_option_31a740ac_u_k33d96d02__nm_init) }

fn k_strata_kernel_debug_option_31a740ac_u_k475343bc__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_31a740ac_u_k475343bc() -> Arc<String> { __nm_konst(1756277750145812702u64, "k_strata_kernel_debug_option_31a740ac_u_k475343bc", k_strata_kernel_debug_option_31a740ac_u_k475343bc__nm_init) }

pub fn k_strata_kernel_debug_option_36f795ea_u(mut a0: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<String>>, mut a1: Tstd_Option_ba93b7cf) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_5 = k_strata_kernel_debug_option_36f795ea_u_k88b97c26();
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
let mut v_0: Tstrata_types_SendRecipient;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_36f795ea_u_ke618d0c9();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_36f795ea_u_kc0222735();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_36f795ea_u_k88b97c26__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_36f795ea_u_k88b97c26() -> Arc<String> { __nm_konst(1521042410867413309u64, "k_strata_kernel_debug_option_36f795ea_u_k88b97c26", k_strata_kernel_debug_option_36f795ea_u_k88b97c26__nm_init) }

fn k_strata_kernel_debug_option_36f795ea_u_kc0222735__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_36f795ea_u_kc0222735() -> Arc<String> { __nm_konst(15174775012043233137u64, "k_strata_kernel_debug_option_36f795ea_u_kc0222735", k_strata_kernel_debug_option_36f795ea_u_kc0222735__nm_init) }

fn k_strata_kernel_debug_option_36f795ea_u_ke618d0c9__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_36f795ea_u_ke618d0c9() -> Arc<String> { __nm_konst(845334468310445913u64, "k_strata_kernel_debug_option_36f795ea_u_ke618d0c9", k_strata_kernel_debug_option_36f795ea_u_ke618d0c9__nm_init) }

pub fn k_strata_kernel_debug_option_38635440_u(mut a0: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>, mut a1: Tstd_Option_5fb31810) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5fb31810::C0 => {
r_5 = k_strata_kernel_debug_option_38635440_u_k6e28130a();
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
let mut v_0: Tstrata_types_SchemaVersion;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_38635440_u_k286e8cf2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_38635440_u_k87fda7d6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_38635440_u_k286e8cf2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_38635440_u_k286e8cf2() -> Arc<String> { __nm_konst(8034041247788345234u64, "k_strata_kernel_debug_option_38635440_u_k286e8cf2", k_strata_kernel_debug_option_38635440_u_k286e8cf2__nm_init) }

fn k_strata_kernel_debug_option_38635440_u_k6e28130a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_38635440_u_k6e28130a() -> Arc<String> { __nm_konst(6180004237607859008u64, "k_strata_kernel_debug_option_38635440_u_k6e28130a", k_strata_kernel_debug_option_38635440_u_k6e28130a__nm_init) }

fn k_strata_kernel_debug_option_38635440_u_k87fda7d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_38635440_u_k87fda7d6() -> Arc<String> { __nm_konst(258985798862073847u64, "k_strata_kernel_debug_option_38635440_u_k87fda7d6", k_strata_kernel_debug_option_38635440_u_k87fda7d6__nm_init) }

pub fn k_strata_kernel_debug_option_46f475b2_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>, mut a1: Tstd_Option_19a690c6) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_5 = k_strata_kernel_debug_option_46f475b2_u_k6846562e();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerScope;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_46f475b2_u_k86bafb5a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_46f475b2_u_k2c474f10();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_46f475b2_u_k2c474f10__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k2c474f10() -> Arc<String> { __nm_konst(3669458308465985134u64, "k_strata_kernel_debug_option_46f475b2_u_k2c474f10", k_strata_kernel_debug_option_46f475b2_u_k2c474f10__nm_init) }

fn k_strata_kernel_debug_option_46f475b2_u_k6846562e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k6846562e() -> Arc<String> { __nm_konst(2975240030050434652u64, "k_strata_kernel_debug_option_46f475b2_u_k6846562e", k_strata_kernel_debug_option_46f475b2_u_k6846562e__nm_init) }

fn k_strata_kernel_debug_option_46f475b2_u_k86bafb5a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k86bafb5a() -> Arc<String> { __nm_konst(10874829132911185504u64, "k_strata_kernel_debug_option_46f475b2_u_k86bafb5a", k_strata_kernel_debug_option_46f475b2_u_k86bafb5a__nm_init) }

pub fn k_strata_kernel_debug_option_4d8398e4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>, mut a1: Tstd_Option_fa0a2375) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerOwner;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_4d8398e4_u_k3743268c();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_4d8398e4_u_k3743268c__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_k3743268c() -> Arc<String> { __nm_konst(6237861164649126981u64, "k_strata_kernel_debug_option_4d8398e4_u_k3743268c", k_strata_kernel_debug_option_4d8398e4_u_k3743268c__nm_init) }

fn k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76() -> Arc<String> { __nm_konst(3990889803847498561u64, "k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76", k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76__nm_init) }

fn k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8() -> Arc<String> { __nm_konst(2079830391653003194u64, "k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8", k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8__nm_init) }

pub fn k_strata_kernel_debug_option_4ee7440e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>, mut a1: Tstd_Option_36a743c9) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_5 = k_strata_kernel_debug_option_4ee7440e_u_k006f36f2();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantOperationSubject;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_4ee7440e_u_k99c88f16();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_4ee7440e_u_k006f36f2__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_k006f36f2() -> Arc<String> { __nm_konst(2582592256251788934u64, "k_strata_kernel_debug_option_4ee7440e_u_k006f36f2", k_strata_kernel_debug_option_4ee7440e_u_k006f36f2__nm_init) }

fn k_strata_kernel_debug_option_4ee7440e_u_k99c88f16__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_k99c88f16() -> Arc<String> { __nm_konst(3354638208794053499u64, "k_strata_kernel_debug_option_4ee7440e_u_k99c88f16", k_strata_kernel_debug_option_4ee7440e_u_k99c88f16__nm_init) }

fn k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3() -> Arc<String> { __nm_konst(278954629240911480u64, "k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3", k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3__nm_init) }

pub fn k_strata_kernel_debug_option_5ce268f0_u(mut a0: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>, mut a1: Tstd_Option_cc8dbedf) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_5 = k_strata_kernel_debug_option_5ce268f0_u_k1d49dc96();
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
let mut v_0: Tstd_Map_cca7c101;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_5ce268f0_u_ke0b56cd1();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_5ce268f0_u_k49f7c1f1();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_5ce268f0_u_k1d49dc96__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_5ce268f0_u_k1d49dc96() -> Arc<String> { __nm_konst(12711202307841186896u64, "k_strata_kernel_debug_option_5ce268f0_u_k1d49dc96", k_strata_kernel_debug_option_5ce268f0_u_k1d49dc96__nm_init) }

fn k_strata_kernel_debug_option_5ce268f0_u_k49f7c1f1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_5ce268f0_u_k49f7c1f1() -> Arc<String> { __nm_konst(18058732594316193641u64, "k_strata_kernel_debug_option_5ce268f0_u_k49f7c1f1", k_strata_kernel_debug_option_5ce268f0_u_k49f7c1f1__nm_init) }

fn k_strata_kernel_debug_option_5ce268f0_u_ke0b56cd1__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_5ce268f0_u_ke0b56cd1() -> Arc<String> { __nm_konst(1934369316091342667u64, "k_strata_kernel_debug_option_5ce268f0_u_ke0b56cd1", k_strata_kernel_debug_option_5ce268f0_u_ke0b56cd1__nm_init) }

pub fn k_strata_kernel_debug_option_61f0970e_u(mut a0: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<String>>, mut a1: Tstd_Option_8bec8ae4) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_5 = k_strata_kernel_debug_option_61f0970e_u_k2803f39d();
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
let mut v_0: Tstrata_types_StepRetry;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_61f0970e_u_kbc46bfd3();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_61f0970e_u_kffe68683();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_61f0970e_u_k2803f39d__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_61f0970e_u_k2803f39d() -> Arc<String> { __nm_konst(5405698118021782275u64, "k_strata_kernel_debug_option_61f0970e_u_k2803f39d", k_strata_kernel_debug_option_61f0970e_u_k2803f39d__nm_init) }

fn k_strata_kernel_debug_option_61f0970e_u_kbc46bfd3__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_61f0970e_u_kbc46bfd3() -> Arc<String> { __nm_konst(6253842840869421087u64, "k_strata_kernel_debug_option_61f0970e_u_kbc46bfd3", k_strata_kernel_debug_option_61f0970e_u_kbc46bfd3__nm_init) }

fn k_strata_kernel_debug_option_61f0970e_u_kffe68683__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_61f0970e_u_kffe68683() -> Arc<String> { __nm_konst(6481623925016649298u64, "k_strata_kernel_debug_option_61f0970e_u_kffe68683", k_strata_kernel_debug_option_61f0970e_u_kffe68683__nm_init) }

pub fn k_strata_kernel_debug_option_68c0d443_u(mut a0: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>, mut a1: Tstd_Option_8bca4f8a) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_5 = k_strata_kernel_debug_option_68c0d443_u_k5b8a650a();
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
let mut v_0: Tstd_Map_f7883c28;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_68c0d443_u_kaddfe18a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_68c0d443_u_k5b8a650a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_k5b8a650a() -> Arc<String> { __nm_konst(18281089513234693545u64, "k_strata_kernel_debug_option_68c0d443_u_k5b8a650a", k_strata_kernel_debug_option_68c0d443_u_k5b8a650a__nm_init) }

fn k_strata_kernel_debug_option_68c0d443_u_kaddfe18a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_kaddfe18a() -> Arc<String> { __nm_konst(305475755558764416u64, "k_strata_kernel_debug_option_68c0d443_u_kaddfe18a", k_strata_kernel_debug_option_68c0d443_u_kaddfe18a__nm_init) }

fn k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6() -> Arc<String> { __nm_konst(7266166119802038601u64, "k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6", k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6__nm_init) }

pub fn k_strata_kernel_debug_option_74b7c7ea_u(mut a0: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>, mut a1: Tstd_Option_eecd993a) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eecd993a::C0 => {
r_5 = k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386();
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
let mut v_0: Tstrata_types_PlatformCompat;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_74b7c7ea_u_k13121be6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_74b7c7ea_u_k13121be6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k13121be6() -> Arc<String> { __nm_konst(11442645466523374371u64, "k_strata_kernel_debug_option_74b7c7ea_u_k13121be6", k_strata_kernel_debug_option_74b7c7ea_u_k13121be6__nm_init) }

fn k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058() -> Arc<String> { __nm_konst(6763109584428440618u64, "k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058", k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058__nm_init) }

fn k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386() -> Arc<String> { __nm_konst(12345418774716035174u64, "k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386", k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386__nm_init) }

pub fn k_strata_kernel_debug_option_81f40686_u(mut a0: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>, mut a1: Tstd_Option_6e9b9f74) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_5 = k_strata_kernel_debug_option_81f40686_u_kd393e30e();
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
let mut v_0: Tstd_Map_55f0dfeb;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_81f40686_u_k6455aea3();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_81f40686_u_k816ef9a6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_81f40686_u_k6455aea3__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_81f40686_u_k6455aea3() -> Arc<String> { __nm_konst(3745681806100545760u64, "k_strata_kernel_debug_option_81f40686_u_k6455aea3", k_strata_kernel_debug_option_81f40686_u_k6455aea3__nm_init) }

fn k_strata_kernel_debug_option_81f40686_u_k816ef9a6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_81f40686_u_k816ef9a6() -> Arc<String> { __nm_konst(3229551484609150382u64, "k_strata_kernel_debug_option_81f40686_u_k816ef9a6", k_strata_kernel_debug_option_81f40686_u_k816ef9a6__nm_init) }

fn k_strata_kernel_debug_option_81f40686_u_kd393e30e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_81f40686_u_kd393e30e() -> Arc<String> { __nm_konst(12994317343716692971u64, "k_strata_kernel_debug_option_81f40686_u_kd393e30e", k_strata_kernel_debug_option_81f40686_u_kd393e30e__nm_init) }

pub fn k_strata_kernel_debug_option_83604a6b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>, mut a1: Tstd_Option_eb0c804e) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb0c804e::C0 => {
r_5 = k_strata_kernel_debug_option_83604a6b_u_k9c9653ff();
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerTransferLimits;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_83604a6b_u_kf12a7445();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_83604a6b_u_kb3005e85();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_83604a6b_u_k9c9653ff__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_k9c9653ff() -> Arc<String> { __nm_konst(17209277879967382521u64, "k_strata_kernel_debug_option_83604a6b_u_k9c9653ff", k_strata_kernel_debug_option_83604a6b_u_k9c9653ff__nm_init) }

fn k_strata_kernel_debug_option_83604a6b_u_kb3005e85__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_kb3005e85() -> Arc<String> { __nm_konst(3989819334568947593u64, "k_strata_kernel_debug_option_83604a6b_u_kb3005e85", k_strata_kernel_debug_option_83604a6b_u_kb3005e85__nm_init) }

fn k_strata_kernel_debug_option_83604a6b_u_kf12a7445__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_kf12a7445() -> Arc<String> { __nm_konst(6093165060075167883u64, "k_strata_kernel_debug_option_83604a6b_u_kf12a7445", k_strata_kernel_debug_option_83604a6b_u_kf12a7445__nm_init) }

pub fn k_strata_kernel_debug_option_9177956c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>, mut a1: Tstd_Option_0a901e80) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = k_strata_kernel_debug_option_9177956c_u_ke618191e();
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
let mut v_0: Tstrata_types_SettingLevel;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_9177956c_u_kefd55fd5();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_9177956c_u_k55fc5ca6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_9177956c_u_k55fc5ca6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_9177956c_u_k55fc5ca6() -> Arc<String> { __nm_konst(12387787309546046883u64, "k_strata_kernel_debug_option_9177956c_u_k55fc5ca6", k_strata_kernel_debug_option_9177956c_u_k55fc5ca6__nm_init) }

fn k_strata_kernel_debug_option_9177956c_u_ke618191e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_9177956c_u_ke618191e() -> Arc<String> { __nm_konst(2267039378580552486u64, "k_strata_kernel_debug_option_9177956c_u_ke618191e", k_strata_kernel_debug_option_9177956c_u_ke618191e__nm_init) }

fn k_strata_kernel_debug_option_9177956c_u_kefd55fd5__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_9177956c_u_kefd55fd5() -> Arc<String> { __nm_konst(7111871350980526186u64, "k_strata_kernel_debug_option_9177956c_u_kefd55fd5", k_strata_kernel_debug_option_9177956c_u_kefd55fd5__nm_init) }

pub fn k_strata_kernel_debug_option_92a326a6_u(mut a0: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>, mut a1: Tstd_Option_a74aeb0f) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_5 = k_strata_kernel_debug_option_92a326a6_u_k6c7d0677();
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_0: Tstrata_types_DurationMs;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_92a326a6_u_kff83983a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_92a326a6_u_k533d44cd();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_92a326a6_u_k533d44cd__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_92a326a6_u_k533d44cd() -> Arc<String> { __nm_konst(8220692930866637331u64, "k_strata_kernel_debug_option_92a326a6_u_k533d44cd", k_strata_kernel_debug_option_92a326a6_u_k533d44cd__nm_init) }

fn k_strata_kernel_debug_option_92a326a6_u_k6c7d0677__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_92a326a6_u_k6c7d0677() -> Arc<String> { __nm_konst(6695094159832443052u64, "k_strata_kernel_debug_option_92a326a6_u_k6c7d0677", k_strata_kernel_debug_option_92a326a6_u_k6c7d0677__nm_init) }

fn k_strata_kernel_debug_option_92a326a6_u_kff83983a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_92a326a6_u_kff83983a() -> Arc<String> { __nm_konst(12092555355148458674u64, "k_strata_kernel_debug_option_92a326a6_u_kff83983a", k_strata_kernel_debug_option_92a326a6_u_kff83983a__nm_init) }

pub fn k_strata_kernel_debug_option_9649b3b6_u(mut a0: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<String>>, mut a1: Tstd_Option_b8b0810d) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_5 = k_strata_kernel_debug_option_9649b3b6_u_kc556181a();
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
let mut v_0: Tstrata_types_AggregateId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_9649b3b6_u_k877826f5();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_9649b3b6_u_k8a706c32();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_9649b3b6_u_k877826f5__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_9649b3b6_u_k877826f5() -> Arc<String> { __nm_konst(3995119497074104916u64, "k_strata_kernel_debug_option_9649b3b6_u_k877826f5", k_strata_kernel_debug_option_9649b3b6_u_k877826f5__nm_init) }

fn k_strata_kernel_debug_option_9649b3b6_u_k8a706c32__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_9649b3b6_u_k8a706c32() -> Arc<String> { __nm_konst(3741579256747854691u64, "k_strata_kernel_debug_option_9649b3b6_u_k8a706c32", k_strata_kernel_debug_option_9649b3b6_u_k8a706c32__nm_init) }

fn k_strata_kernel_debug_option_9649b3b6_u_kc556181a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_9649b3b6_u_kc556181a() -> Arc<String> { __nm_konst(6897758555388322013u64, "k_strata_kernel_debug_option_9649b3b6_u_kc556181a", k_strata_kernel_debug_option_9649b3b6_u_kc556181a__nm_init) }

pub fn k_strata_kernel_debug_option_9fb543c1_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>, mut a1: Tstd_Option_94b86190) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
r_5 = k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37();
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
let mut v_0: Tstrata_types_SettingAllowed;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_9fb543c1_u_k98d406d8();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1() -> Arc<String> { __nm_konst(329597599099309283u64, "k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1", k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1__nm_init) }

fn k_strata_kernel_debug_option_9fb543c1_u_k98d406d8__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_k98d406d8() -> Arc<String> { __nm_konst(15014469050990001175u64, "k_strata_kernel_debug_option_9fb543c1_u_k98d406d8", k_strata_kernel_debug_option_9fb543c1_u_k98d406d8__nm_init) }

fn k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37() -> Arc<String> { __nm_konst(1568780572163375619u64, "k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37", k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37__nm_init) }

pub fn k_strata_kernel_debug_option_a184bfe8_u(mut a0: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<String>>, mut a1: Tstd_Option_7689685b) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7689685b::C0 => {
r_5 = k_strata_kernel_debug_option_a184bfe8_u_k71754606();
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
let mut v_0: Tstrata_types_AutomationState;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a184bfe8_u_k94171266();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a184bfe8_u_k28bc1d87();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a184bfe8_u_k28bc1d87__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a184bfe8_u_k28bc1d87() -> Arc<String> { __nm_konst(4114045729815343u64, "k_strata_kernel_debug_option_a184bfe8_u_k28bc1d87", k_strata_kernel_debug_option_a184bfe8_u_k28bc1d87__nm_init) }

fn k_strata_kernel_debug_option_a184bfe8_u_k71754606__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a184bfe8_u_k71754606() -> Arc<String> { __nm_konst(9533465748113489102u64, "k_strata_kernel_debug_option_a184bfe8_u_k71754606", k_strata_kernel_debug_option_a184bfe8_u_k71754606__nm_init) }

fn k_strata_kernel_debug_option_a184bfe8_u_k94171266__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a184bfe8_u_k94171266() -> Arc<String> { __nm_konst(4475351434487058972u64, "k_strata_kernel_debug_option_a184bfe8_u_k94171266", k_strata_kernel_debug_option_a184bfe8_u_k94171266__nm_init) }

pub fn k_strata_kernel_debug_option_a7394fce_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>, mut a1: Tstd_Option_3c059af0) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
r_5 = k_strata_kernel_debug_option_a7394fce_u_k55d12abd();
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
let mut v_0: Tstrata_types_ProductId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea() -> Arc<String> { __nm_konst(1646877533742668481u64, "k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea", k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea__nm_init) }

fn k_strata_kernel_debug_option_a7394fce_u_k55d12abd__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_k55d12abd() -> Arc<String> { __nm_konst(4110388605781296728u64, "k_strata_kernel_debug_option_a7394fce_u_k55d12abd", k_strata_kernel_debug_option_a7394fce_u_k55d12abd__nm_init) }

fn k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6() -> Arc<String> { __nm_konst(633072939336466490u64, "k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6", k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6__nm_init) }

pub fn k_strata_kernel_debug_option_a85a9e3a_u(mut a0: Arc<dyn Fn(u8) -> Arc<String>>, mut a1: Tstd_Option_eb5e3c8e) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_5 = k_strata_kernel_debug_option_a85a9e3a_u_k60271838();
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a85a9e3a_u_k5cefc4f4();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a85a9e3a_u_kce262725();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a85a9e3a_u_k5cefc4f4__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a85a9e3a_u_k5cefc4f4() -> Arc<String> { __nm_konst(1748510257873715277u64, "k_strata_kernel_debug_option_a85a9e3a_u_k5cefc4f4", k_strata_kernel_debug_option_a85a9e3a_u_k5cefc4f4__nm_init) }

fn k_strata_kernel_debug_option_a85a9e3a_u_k60271838__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a85a9e3a_u_k60271838() -> Arc<String> { __nm_konst(3216827281028398977u64, "k_strata_kernel_debug_option_a85a9e3a_u_k60271838", k_strata_kernel_debug_option_a85a9e3a_u_k60271838__nm_init) }

fn k_strata_kernel_debug_option_a85a9e3a_u_kce262725__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a85a9e3a_u_kce262725() -> Arc<String> { __nm_konst(8533685656327998585u64, "k_strata_kernel_debug_option_a85a9e3a_u_kce262725", k_strata_kernel_debug_option_a85a9e3a_u_kce262725__nm_init) }

pub fn k_strata_kernel_debug_option_a993a11c_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>, mut a1: Tstd_Option_3e83249f) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_5 = k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPeriod;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a993a11c_u_k13f60139();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a993a11c_u_k28c83abc();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a993a11c_u_k13f60139__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_k13f60139() -> Arc<String> { __nm_konst(17444141919810299574u64, "k_strata_kernel_debug_option_a993a11c_u_k13f60139", k_strata_kernel_debug_option_a993a11c_u_k13f60139__nm_init) }

fn k_strata_kernel_debug_option_a993a11c_u_k28c83abc__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_k28c83abc() -> Arc<String> { __nm_konst(18125402859767891759u64, "k_strata_kernel_debug_option_a993a11c_u_k28c83abc", k_strata_kernel_debug_option_a993a11c_u_k28c83abc__nm_init) }

fn k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8() -> Arc<String> { __nm_konst(11269007757873636468u64, "k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8", k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8__nm_init) }

pub fn k_strata_kernel_debug_option_afd5c027_u(mut a0: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<String>>, mut a1: Tstd_Option_d7e13fc9) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_5 = k_strata_kernel_debug_option_afd5c027_u_k31e130e5();
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
let mut v_0: Tstrata_types_SendReference;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_afd5c027_u_k8f344e2a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_afd5c027_u_ke128d4b8();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_afd5c027_u_k31e130e5__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_afd5c027_u_k31e130e5() -> Arc<String> { __nm_konst(5746241573066969712u64, "k_strata_kernel_debug_option_afd5c027_u_k31e130e5", k_strata_kernel_debug_option_afd5c027_u_k31e130e5__nm_init) }

fn k_strata_kernel_debug_option_afd5c027_u_k8f344e2a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_afd5c027_u_k8f344e2a() -> Arc<String> { __nm_konst(13389333273329489375u64, "k_strata_kernel_debug_option_afd5c027_u_k8f344e2a", k_strata_kernel_debug_option_afd5c027_u_k8f344e2a__nm_init) }

fn k_strata_kernel_debug_option_afd5c027_u_ke128d4b8__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_afd5c027_u_ke128d4b8() -> Arc<String> { __nm_konst(7398907861850128827u64, "k_strata_kernel_debug_option_afd5c027_u_ke128d4b8", k_strata_kernel_debug_option_afd5c027_u_ke128d4b8__nm_init) }

pub fn k_strata_kernel_debug_option_c21e8bb1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>, mut a1: Tstd_Option_7b468963) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7b468963::C0 => {
r_5 = k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662();
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_UiOption>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_c21e8bb1_u_k3a159744();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_c21e8bb1_u_k3a159744__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_k3a159744() -> Arc<String> { __nm_konst(14023065942047617578u64, "k_strata_kernel_debug_option_c21e8bb1_u_k3a159744", k_strata_kernel_debug_option_c21e8bb1_u_k3a159744__nm_init) }

fn k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2() -> Arc<String> { __nm_konst(14940506781532009336u64, "k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2", k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2__nm_init) }

fn k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662() -> Arc<String> { __nm_konst(9249304292466398550u64, "k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662", k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662__nm_init) }

pub fn k_strata_kernel_debug_option_cbf2c7e4_u(mut a0: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>, mut a1: Tstd_Option_f2a84d40) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_5 = k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
let mut v_0: Tstrata_types_AgentPolicy;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d() -> Arc<String> { __nm_konst(15942988752427570423u64, "k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d", k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d__nm_init) }

fn k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e() -> Arc<String> { __nm_konst(3603418421354587021u64, "k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e", k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e__nm_init) }

fn k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af() -> Arc<String> { __nm_konst(15795956513700970973u64, "k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af", k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af__nm_init) }

pub fn k_strata_kernel_debug_option_d29c8328_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>, mut a1: Tstd_Option_aee9d329) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_5 = k_strata_kernel_debug_option_d29c8328_u_k59c59094();
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
let mut v_0: Tstrata_types_StepName;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_d29c8328_u_k450f061e();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_d29c8328_u_kd49f2ae4();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_d29c8328_u_k450f061e__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_d29c8328_u_k450f061e() -> Arc<String> { __nm_konst(529877404955098061u64, "k_strata_kernel_debug_option_d29c8328_u_k450f061e", k_strata_kernel_debug_option_d29c8328_u_k450f061e__nm_init) }

fn k_strata_kernel_debug_option_d29c8328_u_k59c59094__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_d29c8328_u_k59c59094() -> Arc<String> { __nm_konst(4438002384749896232u64, "k_strata_kernel_debug_option_d29c8328_u_k59c59094", k_strata_kernel_debug_option_d29c8328_u_k59c59094__nm_init) }

fn k_strata_kernel_debug_option_d29c8328_u_kd49f2ae4__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_d29c8328_u_kd49f2ae4() -> Arc<String> { __nm_konst(10012222126785778737u64, "k_strata_kernel_debug_option_d29c8328_u_kd49f2ae4", k_strata_kernel_debug_option_d29c8328_u_kd49f2ae4__nm_init) }

pub fn k_strata_kernel_debug_option_de8a8c2f_u(mut a0: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>, mut a1: Tstd_Option_4754939d) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4754939d::C0 => {
r_5 = k_strata_kernel_debug_option_de8a8c2f_u_k20e1a8dd();
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
let mut v_0: Tstd_Map_be31dcb4;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_de8a8c2f_u_kd21b681c();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_de8a8c2f_u_kcb87a9bc();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_de8a8c2f_u_k20e1a8dd__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_de8a8c2f_u_k20e1a8dd() -> Arc<String> { __nm_konst(11013370902350367540u64, "k_strata_kernel_debug_option_de8a8c2f_u_k20e1a8dd", k_strata_kernel_debug_option_de8a8c2f_u_k20e1a8dd__nm_init) }

fn k_strata_kernel_debug_option_de8a8c2f_u_kcb87a9bc__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_de8a8c2f_u_kcb87a9bc() -> Arc<String> { __nm_konst(7467940421910685519u64, "k_strata_kernel_debug_option_de8a8c2f_u_kcb87a9bc", k_strata_kernel_debug_option_de8a8c2f_u_kcb87a9bc__nm_init) }

fn k_strata_kernel_debug_option_de8a8c2f_u_kd21b681c__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_de8a8c2f_u_kd21b681c() -> Arc<String> { __nm_konst(14356642983458225622u64, "k_strata_kernel_debug_option_de8a8c2f_u_kd21b681c", k_strata_kernel_debug_option_de8a8c2f_u_kd21b681c__nm_init) }

pub fn k_strata_kernel_debug_option_dfee56b9_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>, mut a1: Tstd_Option_04403683) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_5 = k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerAmount;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_dfee56b9_u_kfd534454();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_dfee56b9_u_k433dae96();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_dfee56b9_u_k433dae96__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_k433dae96() -> Arc<String> { __nm_konst(448151801216504099u64, "k_strata_kernel_debug_option_dfee56b9_u_k433dae96", k_strata_kernel_debug_option_dfee56b9_u_k433dae96__nm_init) }

fn k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7() -> Arc<String> { __nm_konst(14734823600837692642u64, "k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7", k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7__nm_init) }

fn k_strata_kernel_debug_option_dfee56b9_u_kfd534454__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_kfd534454() -> Arc<String> { __nm_konst(16085474202146282470u64, "k_strata_kernel_debug_option_dfee56b9_u_kfd534454", k_strata_kernel_debug_option_dfee56b9_u_kfd534454__nm_init) }

pub fn k_strata_kernel_debug_option_e3a20f73_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>, mut a1: Tstd_Option_be921c6a) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_5 = k_strata_kernel_debug_option_e3a20f73_u_ka1069248();
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPoolName;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_e3a20f73_u_ka8256d15();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d() -> Arc<String> { __nm_konst(10802543096394220877u64, "k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d", k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d__nm_init) }

fn k_strata_kernel_debug_option_e3a20f73_u_ka1069248__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_ka1069248() -> Arc<String> { __nm_konst(15884163010204788951u64, "k_strata_kernel_debug_option_e3a20f73_u_ka1069248", k_strata_kernel_debug_option_e3a20f73_u_ka1069248__nm_init) }

fn k_strata_kernel_debug_option_e3a20f73_u_ka8256d15__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_ka8256d15() -> Arc<String> { __nm_konst(6695531512153748721u64, "k_strata_kernel_debug_option_e3a20f73_u_ka8256d15", k_strata_kernel_debug_option_e3a20f73_u_ka8256d15__nm_init) }

pub fn k_strata_kernel_debug_option_efd61121_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Tstd_Option_ac72a09a) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = k_strata_kernel_debug_option_efd61121_u_k21c2336a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_efd61121_u_kbeba50f7();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_efd61121_u_kf93e0f61();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_efd61121_u_k21c2336a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_efd61121_u_k21c2336a() -> Arc<String> { __nm_konst(5134226558574382755u64, "k_strata_kernel_debug_option_efd61121_u_k21c2336a", k_strata_kernel_debug_option_efd61121_u_k21c2336a__nm_init) }

fn k_strata_kernel_debug_option_efd61121_u_kbeba50f7__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_efd61121_u_kbeba50f7() -> Arc<String> { __nm_konst(2111031675938277518u64, "k_strata_kernel_debug_option_efd61121_u_kbeba50f7", k_strata_kernel_debug_option_efd61121_u_kbeba50f7__nm_init) }

fn k_strata_kernel_debug_option_efd61121_u_kf93e0f61__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_efd61121_u_kf93e0f61() -> Arc<String> { __nm_konst(12809893190508178669u64, "k_strata_kernel_debug_option_efd61121_u_kf93e0f61", k_strata_kernel_debug_option_efd61121_u_kf93e0f61__nm_init) }

pub fn k_strata_kernel_debug_set_6944618d_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>, mut a1: Tstd_Set_be3942e6) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_set_6944618d_u_k6da942c7();
t_1 = k_std_set_elements_f70c683a(a1);
t_2 = k_strata_kernel_debug_set_6944618d_u_k8aa213c3();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
let mut t_4: Tstrata_types_SettingLevel;
let mut x_8: Arc<String>;
let mut r_13: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
x_8 = (&*(a0.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_6944618d_u_kbbb789a7();
t_11 = __nm_cat(v_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_8});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_kernel_debug_set_6944618d_u_ka4c376e9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_6944618d_u_k6da942c7__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_6944618d_u_k6da942c7() -> Arc<String> { __nm_konst(342520582443457082u64, "k_strata_kernel_debug_set_6944618d_u_k6da942c7", k_strata_kernel_debug_set_6944618d_u_k6da942c7__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_ka4c376e9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_6944618d_u_ka4c376e9() -> Arc<String> { __nm_konst(6457710590371317819u64, "k_strata_kernel_debug_set_6944618d_u_ka4c376e9", k_strata_kernel_debug_set_6944618d_u_ka4c376e9__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_kbbb789a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_6944618d_u_kbbb789a7() -> Arc<String> { __nm_konst(14322108290431517451u64, "k_strata_kernel_debug_set_6944618d_u_kbbb789a7", k_strata_kernel_debug_set_6944618d_u_kbbb789a7__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7() -> Arc<String> { __nm_konst(14040598001564303926u64, "k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7", k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7__nm_init) }

pub fn k_strata_kernel_debug_types_ArgSource_1a221156(mut a0: Tstrata_types_ArgSource) -> Arc<String> {
let mut r_30: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_ArgSource_1a221156_k1ff113f7();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017();
r_30 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_ArgSource_1a221156_kd91f5aa3();
t_7 = k_strata_kernel_debug_str_366768f8(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017();
r_30 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
let mut v_10: Tstrata_types_Value;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_ArgSource_1a221156_kca7bd025();
t_12 = k_strata_kernel_debug_types_Value_e585e563(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017();
r_30 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut v_15: Arc<String>;
let mut v_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
v_15 = __f0;
v_16 = __f1;
t_17 = k_strata_kernel_debug_types_ArgSource_1a221156_k39d05261();
t_18 = k_strata_kernel_debug_str_366768f8(v_15);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_ArgSource_1a221156_kea072c99();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_str_366768f8(v_16);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_ArgSource_1a221156_k38038548();
r_30 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
let mut v_25: Tstrata_types_SettingId;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_ArgSource_1a221156_kde649a74();
t_27 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017();
r_30 = __nm_cat(t_28, &*{t_29});
}
__nm_Tstrata_types_ArgSource::C5 => {
r_30 = k_strata_kernel_debug_types_ArgSource_1a221156_kac7b181c();
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_debug_types_ArgSource_1a221156_k1ff113f7__nm_init() -> Arc<String> {
return Arc::new(String::from("Route("));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_k1ff113f7() -> Arc<String> { __nm_konst(13520490609694196634u64, "k_strata_kernel_debug_types_ArgSource_1a221156_k1ff113f7", k_strata_kernel_debug_types_ArgSource_1a221156_k1ff113f7__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_k38038548__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_k38038548() -> Arc<String> { __nm_konst(336831196436609683u64, "k_strata_kernel_debug_types_ArgSource_1a221156_k38038548", k_strata_kernel_debug_types_ArgSource_1a221156_k38038548__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_k39d05261__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Section { ")), &*{Arc::new(String::from("section: "))});
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_k39d05261() -> Arc<String> { __nm_konst(11851087756825850736u64, "k_strata_kernel_debug_types_ArgSource_1a221156_k39d05261", k_strata_kernel_debug_types_ArgSource_1a221156_k39d05261__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kac7b181c__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kac7b181c() -> Arc<String> { __nm_konst(8438767776309743778u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kac7b181c", k_strata_kernel_debug_types_ArgSource_1a221156_kac7b181c__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017() -> Arc<String> { __nm_konst(13353273113381921619u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017", k_strata_kernel_debug_types_ArgSource_1a221156_kb3628017__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kca7bd025__nm_init() -> Arc<String> {
return Arc::new(String::from("Const("));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kca7bd025() -> Arc<String> { __nm_konst(10681710777263774542u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kca7bd025", k_strata_kernel_debug_types_ArgSource_1a221156_kca7bd025__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kd91f5aa3__nm_init() -> Arc<String> {
return Arc::new(String::from("Request("));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kd91f5aa3() -> Arc<String> { __nm_konst(5601211383107437925u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kd91f5aa3", k_strata_kernel_debug_types_ArgSource_1a221156_kd91f5aa3__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kde649a74__nm_init() -> Arc<String> {
return Arc::new(String::from("Setting("));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kde649a74() -> Arc<String> { __nm_konst(5684404842240336043u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kde649a74", k_strata_kernel_debug_types_ArgSource_1a221156_kde649a74__nm_init) }

fn k_strata_kernel_debug_types_ArgSource_1a221156_kea072c99__nm_init() -> Arc<String> {
return Arc::new(String::from(", attribute: "));
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156_kea072c99() -> Arc<String> { __nm_konst(591848404285793753u64, "k_strata_kernel_debug_types_ArgSource_1a221156_kea072c99", k_strata_kernel_debug_types_ArgSource_1a221156_kea072c99__nm_init) }

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e(mut a0: Tstrata_types_AutomationDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>;
let mut t_23: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<String>>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
t_0 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_kfd5a4fb2();
t_1 = k_strata_kernel_debug_types_WorkflowId_c309540a(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_kb3e278af();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_k116d9aed();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_RunAs_eba3ea09(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke9fadc63();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_k28343f87();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_StepName_73f1fc0d(a0.f_4);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_kf74b1e59();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<String> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Arc<String> { k_strata_kernel_debug_types_AutomationStep_0105f041(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_map_2c32c180_u(t_22, t_23, a0.f_5);
t_25 = __nm_cat(t_21, &*{t_24});
t_26 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_k17f2da6f();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<String> { k_strata_kernel_debug_types_PrincipalId_14653677(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>) };
t_29 = k_strata_kernel_debug_option_0a0063dc_u(t_28, a0.f_6);
t_30 = __nm_cat(t_27, &*{t_29});
t_31 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_k46941fb5();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<String> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>) };
t_34 = k_strata_kernel_debug_option_44252ed0_u(t_33, a0.f_7);
t_35 = __nm_cat(t_32, &*{t_34});
t_36 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke2c428b8();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<String> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>) };
t_39 = k_strata_kernel_debug_option_31a740ac_u(t_38, a0.f_8);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_k662e2aa3();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = { (Arc::new(move |_a0: Tstrata_types_AutomationState| -> Arc<String> { k_strata_kernel_debug_types_AutomationStat_986550a0(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<String>>) };
t_44 = k_strata_kernel_debug_option_a184bfe8_u(t_43, a0.f_9);
t_45 = __nm_cat(t_42, &*{t_44});
t_46 = k_strata_kernel_debug_types_AutomationDef_9b1b539e_ka5b0e192();
return __nm_cat(t_45, &*{t_46});
}

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k116d9aed__nm_init() -> Arc<String> {
return Arc::new(String::from(", run_as: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k116d9aed() -> Arc<String> { __nm_konst(18034638583778805289u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_k116d9aed", k_strata_kernel_debug_types_AutomationDef_9b1b539e_k116d9aed__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k17f2da6f__nm_init() -> Arc<String> {
return Arc::new(String::from(", defined_by: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k17f2da6f() -> Arc<String> { __nm_konst(2616366865756803982u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_k17f2da6f", k_strata_kernel_debug_types_AutomationDef_9b1b539e_k17f2da6f__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k28343f87__nm_init() -> Arc<String> {
return Arc::new(String::from(", start: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k28343f87() -> Arc<String> { __nm_konst(18138179032057769655u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_k28343f87", k_strata_kernel_debug_types_AutomationDef_9b1b539e_k28343f87__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k46941fb5__nm_init() -> Arc<String> {
return Arc::new(String::from(", defined_at: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k46941fb5() -> Arc<String> { __nm_konst(440698461696306541u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_k46941fb5", k_strata_kernel_debug_types_AutomationDef_9b1b539e_k46941fb5__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k662e2aa3__nm_init() -> Arc<String> {
return Arc::new(String::from(", state: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_k662e2aa3() -> Arc<String> { __nm_konst(13765256304217954993u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_k662e2aa3", k_strata_kernel_debug_types_AutomationDef_9b1b539e_k662e2aa3__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ka5b0e192__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ka5b0e192() -> Arc<String> { __nm_konst(11201316452636821401u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_ka5b0e192", k_strata_kernel_debug_types_AutomationDef_9b1b539e_ka5b0e192__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kb3e278af__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kb3e278af() -> Arc<String> { __nm_konst(1858941579316222511u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_kb3e278af", k_strata_kernel_debug_types_AutomationDef_9b1b539e_kb3e278af__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke2c428b8__nm_init() -> Arc<String> {
return Arc::new(String::from(", suspended_for: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke2c428b8() -> Arc<String> { __nm_konst(8212656493458284865u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke2c428b8", k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke2c428b8__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke9fadc63__nm_init() -> Arc<String> {
return Arc::new(String::from(", run_key: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke9fadc63() -> Arc<String> { __nm_konst(7493802252512176568u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke9fadc63", k_strata_kernel_debug_types_AutomationDef_9b1b539e_ke9fadc63__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kf74b1e59__nm_init() -> Arc<String> {
return Arc::new(String::from(", steps: "));
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kf74b1e59() -> Arc<String> { __nm_konst(8108618474325149504u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_kf74b1e59", k_strata_kernel_debug_types_AutomationDef_9b1b539e_kf74b1e59__nm_init) }

fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kfd5a4fb2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("AutomationDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e_kfd5a4fb2() -> Arc<String> { __nm_konst(15154763619658060982u64, "k_strata_kernel_debug_types_AutomationDef_9b1b539e_kfd5a4fb2", k_strata_kernel_debug_types_AutomationDef_9b1b539e_kfd5a4fb2__nm_init) }

pub fn k_strata_kernel_debug_types_AutomationStat_986550a0(mut a0: Tstrata_types_AutomationState) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationState::C0 => {
r_0 = k_strata_kernel_debug_types_AutomationStat_986550a0_kcd0f42df();
}
__nm_Tstrata_types_AutomationState::C1 => {
r_0 = k_strata_kernel_debug_types_AutomationStat_986550a0_k7290ab82();
}
__nm_Tstrata_types_AutomationState::C2 => {
r_0 = k_strata_kernel_debug_types_AutomationStat_986550a0_k72eca3be();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_AutomationStat_986550a0_k7290ab82__nm_init() -> Arc<String> {
return Arc::new(String::from("Active"));
}

pub fn k_strata_kernel_debug_types_AutomationStat_986550a0_k7290ab82() -> Arc<String> { __nm_konst(13131864488445390041u64, "k_strata_kernel_debug_types_AutomationStat_986550a0_k7290ab82", k_strata_kernel_debug_types_AutomationStat_986550a0_k7290ab82__nm_init) }

fn k_strata_kernel_debug_types_AutomationStat_986550a0_k72eca3be__nm_init() -> Arc<String> {
return Arc::new(String::from("Suspended"));
}

pub fn k_strata_kernel_debug_types_AutomationStat_986550a0_k72eca3be() -> Arc<String> { __nm_konst(519329600107265400u64, "k_strata_kernel_debug_types_AutomationStat_986550a0_k72eca3be", k_strata_kernel_debug_types_AutomationStat_986550a0_k72eca3be__nm_init) }

fn k_strata_kernel_debug_types_AutomationStat_986550a0_kcd0f42df__nm_init() -> Arc<String> {
return Arc::new(String::from("Draft"));
}

pub fn k_strata_kernel_debug_types_AutomationStat_986550a0_kcd0f42df() -> Arc<String> { __nm_konst(10244260305136807568u64, "k_strata_kernel_debug_types_AutomationStat_986550a0_kcd0f42df", k_strata_kernel_debug_types_AutomationStat_986550a0_kcd0f42df__nm_init) }

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041(mut a0: Tstrata_types_AutomationStepDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<String>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_0 = k_strata_kernel_debug_types_AutomationStep_0105f041_k067c0925();
t_1 = k_strata_kernel_debug_types_AutomationStep_928e3bac(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_AutomationStep_0105f041_k1f01c7a5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<String> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_d29c8328_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_AutomationStep_0105f041_k0cea2a83();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_StepRetry| -> Arc<String> { k_strata_kernel_debug_types_StepRetry_10d9ee44(_a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<String>>) };
t_11 = k_strata_kernel_debug_option_61f0970e_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_debug_types_AutomationStep_0105f041_k89a6d902();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<String> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>) };
t_16 = k_strata_kernel_debug_option_92a326a6_u(t_15, a0.f_3);
t_17 = __nm_cat(t_14, &*{t_16});
t_18 = k_strata_kernel_debug_types_AutomationStep_0105f041_k75e39cff();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<String> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<String>>) };
t_21 = k_strata_kernel_debug_option_d29c8328_u(t_20, a0.f_4);
t_22 = __nm_cat(t_19, &*{t_21});
t_23 = k_strata_kernel_debug_types_AutomationStep_0105f041_kac8be246();
return __nm_cat(t_22, &*{t_23});
}

fn k_strata_kernel_debug_types_AutomationStep_0105f041_k067c0925__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("AutomationStepDef { ")), &*{Arc::new(String::from("action: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_k067c0925() -> Arc<String> { __nm_konst(12220035367552554603u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_k067c0925", k_strata_kernel_debug_types_AutomationStep_0105f041_k067c0925__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_0105f041_k0cea2a83__nm_init() -> Arc<String> {
return Arc::new(String::from(", retry: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_k0cea2a83() -> Arc<String> { __nm_konst(14246518427994900958u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_k0cea2a83", k_strata_kernel_debug_types_AutomationStep_0105f041_k0cea2a83__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_0105f041_k1f01c7a5__nm_init() -> Arc<String> {
return Arc::new(String::from(", next: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_k1f01c7a5() -> Arc<String> { __nm_konst(7416021472440658575u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_k1f01c7a5", k_strata_kernel_debug_types_AutomationStep_0105f041_k1f01c7a5__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_0105f041_k75e39cff__nm_init() -> Arc<String> {
return Arc::new(String::from(", compensate: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_k75e39cff() -> Arc<String> { __nm_konst(6904012704414668173u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_k75e39cff", k_strata_kernel_debug_types_AutomationStep_0105f041_k75e39cff__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_0105f041_k89a6d902__nm_init() -> Arc<String> {
return Arc::new(String::from(", timeout: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_k89a6d902() -> Arc<String> { __nm_konst(6659922487162866004u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_k89a6d902", k_strata_kernel_debug_types_AutomationStep_0105f041_k89a6d902__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_0105f041_kac8be246__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041_kac8be246() -> Arc<String> { __nm_konst(10155455397527940827u64, "k_strata_kernel_debug_types_AutomationStep_0105f041_kac8be246", k_strata_kernel_debug_types_AutomationStep_0105f041_kac8be246__nm_init) }

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac(mut a0: Tstrata_types_AutomationStep) -> Arc<String> {
let mut r_245: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstd_Map_43abfc77;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k6292a04a();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_9 = k_strata_kernel_debug_map_dd8188b6_u(t_7, t_8, v_1);
t_10 = __nm_cat(t_6, &*{t_9});
t_11 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_10, &*{t_11});
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
let mut v_12: Tstrata_types_ObjectTypeId;
let mut v_13: Tstrata_types_Expr;
let mut v_14: Tstd_Map_43abfc77;
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o0(v_12, v_13, v_14);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
let mut v_29: Tstrata_types_ObjectTypeId;
let mut v_30: Tstrata_types_Expr;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
v_29 = __f0;
v_30 = __f1;
t_31 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k6705dead();
t_32 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_29);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_30);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_37, &*{t_38});
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
let mut v_39: Tstrata_types_Expr;
let mut v_40: Tstrata_types_LedgerUnit;
let mut v_41: Tstrata_types_Expr;
let mut v_42: Arc<String>;
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o1(v_39, v_40, v_41, v_42);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
let mut v_59: Tstrata_types_TemplateId;
let mut v_60: Tstd_Option_28e54c83;
let mut v_61: Tstd_Option_28e54c83;
let mut v_62: Tstd_Option_34f1e213;
let mut v_63: Tstd_Option_ac72a09a;
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
v_62 = __f3;
v_63 = __f4;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o2(v_59, v_60, v_61, v_62, v_63);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_88: Tstrata_types_TemplateId;
let mut v_89: Tstd_Option_28e54c83;
let mut v_90: Tstd_Option_34f1e213;
let mut v_91: Tstd_Option_28e54c83;
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o3(v_88, v_89, v_90, v_91);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_111: Tstrata_types_MessageCategoryId;
let mut v_112: Tstrata_types_TemplateId;
let mut v_113: Tstrata_types_Timestamp;
let mut v_114: Tstrata_types_Timestamp;
let mut v_115: Tstd_Option_ba93b7cf;
let mut v_116: Tstd_Option_d7e13fc9;
let mut v_117: Tstd_Option_ac72a09a;
v_111 = __f0;
v_112 = __f1;
v_113 = __f2;
v_114 = __f3;
v_115 = __f4;
v_116 = __f5;
v_117 = __f6;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o4(v_111, v_112, v_113, v_114, v_115, v_116, v_117);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
let mut v_149: Tstrata_types_Identifier;
let mut v_150: Tstd_Map_ce0fae1e;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_157: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
v_149 = __f0;
v_150 = __f1;
t_151 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ka3ee0340();
t_152 = k_strata_kernel_debug_types_Identifier_a52a04a1(v_149);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k56bd5cfe();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_157 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_158 = k_strata_kernel_debug_map_67010ebf_u(t_156, t_157, v_150);
t_159 = __nm_cat(t_155, &*{t_158});
t_160 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_159, &*{t_160});
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
let mut v_161: Tstrata_types_DurationMs;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
v_161 = __f0;
t_162 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b06c4f7();
t_163 = k_strata_kernel_debug_types_DurationMs_56ca2c2d(v_161);
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_164, &*{t_165});
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
let mut v_166: Tstrata_types_Expr;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
v_166 = __f0;
t_167 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k9c5ca40f();
t_168 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_166);
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_169, &*{t_170});
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
let mut v_171: Tstrata_types_Expr;
let mut v_172: Tstd_Option_e247e6e2;
let mut v_173: Tstd_Option_28e54c83;
let mut v_174: Tstrata_types_StepName;
let mut v_175: Tstrata_types_StepName;
v_171 = __f0;
v_172 = __f1;
v_173 = __f2;
v_174 = __f3;
v_175 = __f4;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o5(v_171, v_172, v_173, v_174, v_175);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
let mut v_198: Tstrata_types_SegmentId;
let mut v_199: u32;
let mut v_200: Tstrata_types_StepName;
v_198 = __f0;
v_199 = __f1;
v_200 = __f2;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o6(v_198, v_199, v_200);
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
let mut v_213: Tstrata_types_PolicyId;
let mut v_214: Tstrata_types_DurationMs;
let mut v_215: Tstrata_types_StepName;
let mut v_216: Tstrata_types_StepName;
v_213 = __f0;
v_214 = __f1;
v_215 = __f2;
v_216 = __f3;
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_o7(v_213, v_214, v_215, v_216);
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_245 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kf586b093();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
let mut v_233: Tstrata_types_TenantOperationId;
let mut v_234: Tstd_Map_ce0fae1e;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_241: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
v_233 = __f0;
v_234 = __f1;
t_235 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k007458c9();
t_236 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_233);
t_237 = __nm_cat(t_235, &*{t_236});
t_238 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ke11ca6e6();
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_241 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_242 = k_strata_kernel_debug_map_67010ebf_u(t_240, t_241, v_234);
t_243 = __nm_cat(t_239, &*{t_242});
t_244 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_243, &*{t_244});
}
_ => {
__nm_trap();
}
}
}
return r_245;
}

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k007458c9__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("InvokeOperation { ")), &*{Arc::new(String::from("operation: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k007458c9() -> Arc<String> { __nm_konst(15211592553978729906u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k007458c9", k_strata_kernel_debug_types_AutomationStep_928e3bac_k007458c9__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6__nm_init() -> Arc<String> {
return Arc::new(String::from(", to: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6() -> Arc<String> { __nm_konst(16786950664133769347u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6", k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k0c69c655__nm_init() -> Arc<String> {
return Arc::new(String::from(", r#else: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k0c69c655() -> Arc<String> { __nm_konst(8784951118120061532u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k0c69c655", k_strata_kernel_debug_types_AutomationStep_928e3bac_k0c69c655__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k10648094__nm_init() -> Arc<String> {
return Arc::new(String::from(", reference: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k10648094() -> Arc<String> { __nm_konst(16467679829705910028u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k10648094", k_strata_kernel_debug_types_AutomationStep_928e3bac_k10648094__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k260ff05c__nm_init() -> Arc<String> {
return Arc::new(String::from(", then: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k260ff05c() -> Arc<String> { __nm_konst(10363661918297432530u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k260ff05c", k_strata_kernel_debug_types_AutomationStep_928e3bac_k260ff05c__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k2e5f566c__nm_init() -> Arc<String> {
return Arc::new(String::from(", reason: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k2e5f566c() -> Arc<String> { __nm_konst(4462565830657827770u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k2e5f566c", k_strata_kernel_debug_types_AutomationStep_928e3bac_k2e5f566c__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k2ef9cd39__nm_init() -> Arc<String> {
return Arc::new(String::from(", recipient: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k2ef9cd39() -> Arc<String> { __nm_konst(276088898344955978u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k2ef9cd39", k_strata_kernel_debug_types_AutomationStep_928e3bac_k2ef9cd39__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4() -> Arc<String> { __nm_konst(8707123701997317154u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4", k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092() -> Arc<String> { __nm_konst(17770700269998160161u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092", k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k56bd5cfe__nm_init() -> Arc<String> {
return Arc::new(String::from(", body: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k56bd5cfe() -> Arc<String> { __nm_konst(14942042238040291664u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k56bd5cfe", k_strata_kernel_debug_types_AutomationStep_928e3bac_k56bd5cfe__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k5a11f6d5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UpdateRecord { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k5a11f6d5() -> Arc<String> { __nm_konst(294149786990858426u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k5a11f6d5", k_strata_kernel_debug_types_AutomationStep_928e3bac_k5a11f6d5__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k5e919657__nm_init() -> Arc<String> {
return Arc::new(String::from(", category: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k5e919657() -> Arc<String> { __nm_konst(1759920362800387862u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k5e919657", k_strata_kernel_debug_types_AutomationStep_928e3bac_k5e919657__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k60fb91f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", each: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k60fb91f5() -> Arc<String> { __nm_konst(6941343803986384831u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k60fb91f5", k_strata_kernel_debug_types_AutomationStep_928e3bac_k60fb91f5__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6292a04a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CreateRecord { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6292a04a() -> Arc<String> { __nm_konst(17401096034191638967u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k6292a04a", k_strata_kernel_debug_types_AutomationStep_928e3bac_k6292a04a__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k641c8db4__nm_init() -> Arc<String> {
return Arc::new(String::from(", refused: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k641c8db4() -> Arc<String> { __nm_konst(13180941581565433759u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k641c8db4", k_strata_kernel_debug_types_AutomationStep_928e3bac_k641c8db4__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6705dead__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DeleteRecord { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6705dead() -> Arc<String> { __nm_konst(2071076333109104023u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k6705dead", k_strata_kernel_debug_types_AutomationStep_928e3bac_k6705dead__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k682f8c59__nm_init() -> Arc<String> {
return Arc::new(String::from(", batch: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k682f8c59() -> Arc<String> { __nm_konst(15342319694126409865u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k682f8c59", k_strata_kernel_debug_types_AutomationStep_928e3bac_k682f8c59__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b06c4f7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("WaitFor { ")), &*{Arc::new(String::from("duration: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b06c4f7() -> Arc<String> { __nm_konst(3730502437657557185u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b06c4f7", k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b06c4f7__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b560b98__nm_init() -> Arc<String> {
return Arc::new(String::from(", address: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b560b98() -> Arc<String> { __nm_konst(2454974171526035844u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b560b98", k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b560b98__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k7eca6a8c__nm_init() -> Arc<String> {
return Arc::new(String::from(", idempotency_key: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k7eca6a8c() -> Arc<String> { __nm_konst(9844005455037642696u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k7eca6a8c", k_strata_kernel_debug_types_AutomationStep_928e3bac_k7eca6a8c__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k864885c6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PostLedger { ")), &*{Arc::new(String::from("owner: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k864885c6() -> Arc<String> { __nm_konst(5499089778756022628u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k864885c6", k_strata_kernel_debug_types_AutomationStep_928e3bac_k864885c6__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d061f61__nm_init() -> Arc<String> {
return Arc::new(String::from(", until: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d061f61() -> Arc<String> { __nm_konst(764696145495211129u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d061f61", k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d061f61__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d9059e5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("FanOut { ")), &*{Arc::new(String::from("segment: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d9059e5() -> Arc<String> { __nm_konst(2637121126035598891u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d9059e5", k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d9059e5__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8e8d6ea9__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Branch { ")), &*{Arc::new(String::from("condition: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k8e8d6ea9() -> Arc<String> { __nm_konst(822704865183942806u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k8e8d6ea9", k_strata_kernel_debug_types_AutomationStep_928e3bac_k8e8d6ea9__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k9c5ca40f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("WaitUntil { ")), &*{Arc::new(String::from("at: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k9c5ca40f() -> Arc<String> { __nm_konst(1340132792912564953u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k9c5ca40f", k_strata_kernel_debug_types_AutomationStep_928e3bac_k9c5ca40f__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k9fca39be__nm_init() -> Arc<String> {
return Arc::new(String::from(", since: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_k9fca39be() -> Arc<String> { __nm_konst(9612815279192572158u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_k9fca39be", k_strata_kernel_debug_types_AutomationStep_928e3bac_k9fca39be__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ka2b8cc2e__nm_init() -> Arc<String> {
return Arc::new(String::from(", approved: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ka2b8cc2e() -> Arc<String> { __nm_konst(1397128806680994104u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ka2b8cc2e", k_strata_kernel_debug_types_AutomationStep_928e3bac_ka2b8cc2e__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ka3ee0340__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CallWebhook { ")), &*{Arc::new(String::from("subscription: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ka3ee0340() -> Arc<String> { __nm_konst(1208047490586046352u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ka3ee0340", k_strata_kernel_debug_types_AutomationStep_928e3bac_ka3ee0340__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kba521668__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SendMail { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kba521668() -> Arc<String> { __nm_konst(12031517112476595787u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kba521668", k_strata_kernel_debug_types_AutomationStep_928e3bac_kba521668__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kbe4e5730__nm_init() -> Arc<String> {
return Arc::new(String::from(", object: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kbe4e5730() -> Arc<String> { __nm_konst(6648718617801862273u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kbe4e5730", k_strata_kernel_debug_types_AutomationStep_928e3bac_kbe4e5730__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d__nm_init() -> Arc<String> {
return Arc::new(String::from(", segment: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d() -> Arc<String> { __nm_konst(9425635294553847433u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d", k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kd4525a42__nm_init() -> Arc<String> {
return Arc::new(String::from(", amount: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kd4525a42() -> Arc<String> { __nm_konst(9918267407671772528u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kd4525a42", k_strata_kernel_debug_types_AutomationStep_928e3bac_kd4525a42__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kd6fdb2bf__nm_init() -> Arc<String> {
return Arc::new(String::from(", template: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kd6fdb2bf() -> Arc<String> { __nm_konst(18379379359849952121u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kd6fdb2bf", k_strata_kernel_debug_types_AutomationStep_928e3bac_kd6fdb2bf__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kdcfa42e9__nm_init() -> Arc<String> {
return Arc::new(String::from(", timeout: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kdcfa42e9() -> Arc<String> { __nm_konst(13249699583239499517u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kdcfa42e9", k_strata_kernel_debug_types_AutomationStep_928e3bac_kdcfa42e9__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kdf14b084__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SendDigest { ")), &*{Arc::new(String::from("category: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kdf14b084() -> Arc<String> { __nm_konst(16283277524536314729u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kdf14b084", k_strata_kernel_debug_types_AutomationStep_928e3bac_kdf14b084__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke032191e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RequestApproval { ")), &*{Arc::new(String::from("policy: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke032191e() -> Arc<String> { __nm_konst(1711245338392022253u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ke032191e", k_strata_kernel_debug_types_AutomationStep_928e3bac_ke032191e__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke11ca6e6__nm_init() -> Arc<String> {
return Arc::new(String::from(", inputs: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke11ca6e6() -> Arc<String> { __nm_konst(14432494891442452617u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ke11ca6e6", k_strata_kernel_debug_types_AutomationStep_928e3bac_ke11ca6e6__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke9e7f5f1__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ke9e7f5f1() -> Arc<String> { __nm_konst(6991582089482013678u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ke9e7f5f1", k_strata_kernel_debug_types_AutomationStep_928e3bac_ke9e7f5f1__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7__nm_init() -> Arc<String> {
return Arc::new(String::from(", record: "));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7() -> Arc<String> { __nm_konst(4396895256835134927u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7", k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kf586b093__nm_init() -> Arc<String> {
return Arc::new(String::from("End"));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kf586b093() -> Arc<String> { __nm_konst(13741999592762285028u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kf586b093", k_strata_kernel_debug_types_AutomationStep_928e3bac_kf586b093__nm_init) }

fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kfe5ad52a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CreateNotice { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_kfe5ad52a() -> Arc<String> { __nm_konst(13688765823274315316u64, "k_strata_kernel_debug_types_AutomationStep_928e3bac_kfe5ad52a", k_strata_kernel_debug_types_AutomationStep_928e3bac_kfe5ad52a__nm_init) }

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o0(mut v_12: Tstrata_types_ObjectTypeId, mut v_13: Tstrata_types_Expr, mut v_14: Tstd_Map_43abfc77) -> Arc<String> {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut r_245: Arc<String>;
t_15 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k5a11f6d5();
t_16 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_12);
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_13);
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k4423d092();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_26 = k_strata_kernel_debug_map_dd8188b6_u(t_24, t_25, v_14);
t_27 = __nm_cat(t_23, &*{t_26});
t_28 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_27, &*{t_28});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o1(mut v_39: Tstrata_types_Expr, mut v_40: Tstrata_types_LedgerUnit, mut v_41: Tstrata_types_Expr, mut v_42: Arc<String>) -> Arc<String> {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut r_245: Arc<String>;
t_43 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k864885c6();
t_44 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_39);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ke9e7f5f1();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_40);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kd4525a42();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_41);
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k2e5f566c();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = k_strata_kernel_debug_str_366768f8(v_42);
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_57, &*{t_58});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o2(mut v_59: Tstrata_types_TemplateId, mut v_60: Tstd_Option_28e54c83, mut v_61: Tstd_Option_28e54c83, mut v_62: Tstd_Option_34f1e213, mut v_63: Tstd_Option_ac72a09a) -> Arc<String> {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<String>>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut r_245: Arc<String>;
t_64 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kba521668();
t_65 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_59);
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_70 = k_strata_kernel_debug_option_1f5f57a2_u(t_69, v_60);
t_71 = __nm_cat(t_68, &*{t_70});
t_72 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k6b560b98();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_75 = k_strata_kernel_debug_option_1f5f57a2_u(t_74, v_61);
t_76 = __nm_cat(t_73, &*{t_75});
t_77 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<String> { k_strata_kernel_debug_types_SegmentId_1f999f9a(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<String>>) };
t_80 = k_strata_kernel_debug_option_0f63f1bc_u(t_79, v_62);
t_81 = __nm_cat(t_78, &*{t_80});
t_82 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k5e919657();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_85 = k_strata_kernel_debug_option_efd61121_u(t_84, v_63);
t_86 = __nm_cat(t_83, &*{t_85});
t_87 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_86, &*{t_87});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o3(mut v_88: Tstrata_types_TemplateId, mut v_89: Tstd_Option_28e54c83, mut v_90: Tstd_Option_34f1e213, mut v_91: Tstd_Option_28e54c83) -> Arc<String> {
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<String>>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut r_245: Arc<String>;
t_92 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kfe5ad52a();
t_93 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_88);
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k04a89cf6();
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_98 = k_strata_kernel_debug_option_1f5f57a2_u(t_97, v_89);
t_99 = __nm_cat(t_96, &*{t_98});
t_100 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kcccab10d();
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<String> { k_strata_kernel_debug_types_SegmentId_1f999f9a(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<String>>) };
t_103 = k_strata_kernel_debug_option_0f63f1bc_u(t_102, v_90);
t_104 = __nm_cat(t_101, &*{t_103});
t_105 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_108 = k_strata_kernel_debug_option_1f5f57a2_u(t_107, v_91);
t_109 = __nm_cat(t_106, &*{t_108});
t_110 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_109, &*{t_110});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o4(mut v_111: Tstrata_types_MessageCategoryId, mut v_112: Tstrata_types_TemplateId, mut v_113: Tstrata_types_Timestamp, mut v_114: Tstrata_types_Timestamp, mut v_115: Tstd_Option_ba93b7cf, mut v_116: Tstd_Option_d7e13fc9, mut v_117: Tstd_Option_ac72a09a) -> Arc<String> {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<String>>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<String>>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut r_245: Arc<String>;
t_118 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kdf14b084();
t_119 = k_strata_kernel_debug_types_MessageCategor_2013e328(v_111);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kd6fdb2bf();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_112);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k9fca39be();
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = k_strata_kernel_debug_types_Timestamp_b0cd8496(v_113);
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d061f61();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_debug_types_Timestamp_b0cd8496(v_114);
t_132 = __nm_cat(t_130, &*{t_131});
t_133 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k2ef9cd39();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = { (Arc::new(move |_a0: Tstrata_types_SendRecipient| -> Arc<String> { k_strata_kernel_debug_types_SendRecipient_334b777a(_a0) }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<String>>) };
t_136 = k_strata_kernel_debug_option_36f795ea_u(t_135, v_115);
t_137 = __nm_cat(t_134, &*{t_136});
t_138 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k10648094();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = { (Arc::new(move |_a0: Tstrata_types_SendReference| -> Arc<String> { k_strata_kernel_debug_types_SendReference_b39c75a5(_a0) }) as Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<String>>) };
t_141 = k_strata_kernel_debug_option_afd5c027_u(t_140, v_116);
t_142 = __nm_cat(t_139, &*{t_141});
t_143 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k7eca6a8c();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_146 = k_strata_kernel_debug_option_efd61121_u(t_145, v_117);
t_147 = __nm_cat(t_144, &*{t_146});
t_148 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_147, &*{t_148});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o5(mut v_171: Tstrata_types_Expr, mut v_172: Tstd_Option_e247e6e2, mut v_173: Tstd_Option_28e54c83, mut v_174: Tstrata_types_StepName, mut v_175: Tstrata_types_StepName) -> Arc<String> {
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<String>>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut r_245: Arc<String>;
t_176 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k8e8d6ea9();
t_177 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_171);
t_178 = __nm_cat(t_176, &*{t_177});
t_179 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kbe4e5730();
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<String> { k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<String>>) };
t_182 = k_strata_kernel_debug_option_1c5cd39e_u(t_181, v_172);
t_183 = __nm_cat(t_180, &*{t_182});
t_184 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ked3488f7();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_187 = k_strata_kernel_debug_option_1f5f57a2_u(t_186, v_173);
t_188 = __nm_cat(t_185, &*{t_187});
t_189 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k260ff05c();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_174);
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k0c69c655();
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_175);
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_196, &*{t_197});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o6(mut v_198: Tstrata_types_SegmentId, mut v_199: u32, mut v_200: Tstrata_types_StepName) -> Arc<String> {
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut r_245: Arc<String>;
t_201 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k8d9059e5();
t_202 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_198);
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k682f8c59();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = k_strata_kernel_debug_u32_b59a57a5(v_199);
t_207 = __nm_cat(t_205, &*{t_206});
t_208 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k60fb91f5();
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_200);
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_211, &*{t_212});
return r_245;
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac_o7(mut v_213: Tstrata_types_PolicyId, mut v_214: Tstrata_types_DurationMs, mut v_215: Tstrata_types_StepName, mut v_216: Tstrata_types_StepName) -> Arc<String> {
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut r_245: Arc<String>;
t_217 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ke032191e();
t_218 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_213);
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_debug_types_AutomationStep_928e3bac_kdcfa42e9();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_debug_types_DurationMs_56ca2c2d(v_214);
t_223 = __nm_cat(t_221, &*{t_222});
t_224 = k_strata_kernel_debug_types_AutomationStep_928e3bac_ka2b8cc2e();
t_225 = __nm_cat(t_223, &*{t_224});
t_226 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_215);
t_227 = __nm_cat(t_225, &*{t_226});
t_228 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k641c8db4();
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_216);
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = k_strata_kernel_debug_types_AutomationStep_928e3bac_k408f55e4();
r_245 = __nm_cat(t_231, &*{t_232});
return r_245;
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891(mut a0: Tstrata_types_BranchTest) -> Arc<String> {
let mut r_10: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
let mut v_5: Tstrata_types_Expr;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe();
t_7 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef();
r_10 = __nm_cat(t_8, &*{t_9});
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Condition { ")), &*{Arc::new(String::from("expr: "))});
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe() -> Arc<String> { __nm_konst(6895324495325957244u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe", k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe__nm_init) }

fn k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef() -> Arc<String> { __nm_konst(5580298886692602048u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef", k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef__nm_init) }

fn k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Found { ")), &*{Arc::new(String::from("binding: "))});
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b() -> Arc<String> { __nm_konst(17985594696717379128u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b", k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b__nm_init) }

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6(mut a0: Tstrata_types_CapabilityDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070();
t_1 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348() -> Arc<String> { __nm_konst(16194749697966373958u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CapabilityDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070() -> Arc<String> { __nm_konst(3508356077894017967u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a__nm_init() -> Arc<String> {
return Arc::new(String::from(", name: "));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a() -> Arc<String> { __nm_konst(10715889158403811377u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b() -> Arc<String> { __nm_konst(52460730605725828u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b__nm_init) }

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e(mut a0: Tstrata_types_CapabilityName) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36() -> Arc<String> { __nm_konst(13444398961056849109u64, "k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36", k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36__nm_init) }

fn k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c__nm_init() -> Arc<String> {
return Arc::new(String::from("CapabilityName("));
}

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c() -> Arc<String> { __nm_konst(18391174719473878471u64, "k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c", k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c__nm_init) }

pub fn k_strata_kernel_debug_types_DurationMs_56ca2c2d(mut a0: Tstrata_types_DurationMs) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_DurationMs_56ca2c2d_k71807f2a();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_DurationMs_56ca2c2d_kc5861f44();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_DurationMs_56ca2c2d_k71807f2a__nm_init() -> Arc<String> {
return Arc::new(String::from("DurationMs("));
}

pub fn k_strata_kernel_debug_types_DurationMs_56ca2c2d_k71807f2a() -> Arc<String> { __nm_konst(13337393800126450044u64, "k_strata_kernel_debug_types_DurationMs_56ca2c2d_k71807f2a", k_strata_kernel_debug_types_DurationMs_56ca2c2d_k71807f2a__nm_init) }

fn k_strata_kernel_debug_types_DurationMs_56ca2c2d_kc5861f44__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_DurationMs_56ca2c2d_kc5861f44() -> Arc<String> { __nm_konst(4990533432978237508u64, "k_strata_kernel_debug_types_DurationMs_56ca2c2d_kc5861f44", k_strata_kernel_debug_types_DurationMs_56ca2c2d_kc5861f44__nm_init) }

pub fn k_strata_kernel_debug_types_EmailAddress_6feb5f07(mut a0: Tstrata_types_EmailAddress) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_EmailAddress_6feb5f07_k89f808f8();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_EmailAddress_6feb5f07_kf02e55cd();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_EmailAddress_6feb5f07_k89f808f8__nm_init() -> Arc<String> {
return Arc::new(String::from("EmailAddress("));
}

pub fn k_strata_kernel_debug_types_EmailAddress_6feb5f07_k89f808f8() -> Arc<String> { __nm_konst(1326144824589227493u64, "k_strata_kernel_debug_types_EmailAddress_6feb5f07_k89f808f8", k_strata_kernel_debug_types_EmailAddress_6feb5f07_k89f808f8__nm_init) }

fn k_strata_kernel_debug_types_EmailAddress_6feb5f07_kf02e55cd__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_EmailAddress_6feb5f07_kf02e55cd() -> Arc<String> { __nm_konst(970366150325384983u64, "k_strata_kernel_debug_types_EmailAddress_6feb5f07_kf02e55cd", k_strata_kernel_debug_types_EmailAddress_6feb5f07_kf02e55cd__nm_init) }

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c(mut a0: Tstrata_types_EntityRef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131();
t_1 = k_strata_kernel_debug_types_EntityKind_f389e27d(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35() -> Arc<String> { __nm_konst(6594114580649335631u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35", k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35__nm_init) }

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90() -> Arc<String> { __nm_konst(6733842617197632326u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90", k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90__nm_init) }

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("EntityRef { ")), &*{Arc::new(String::from("kind: "))});
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131() -> Arc<String> { __nm_konst(16995414676490665598u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131", k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131__nm_init) }

pub fn k_strata_kernel_debug_types_EventKind_ddddf822(mut a0: Tstrata_types_EventKind) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_EventKind_ddddf822_k56a00a5c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_EventKind_ddddf822_k4d8d2532();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_EventKind_ddddf822_k4d8d2532__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_EventKind_ddddf822_k4d8d2532() -> Arc<String> { __nm_konst(3190570558821187076u64, "k_strata_kernel_debug_types_EventKind_ddddf822_k4d8d2532", k_strata_kernel_debug_types_EventKind_ddddf822_k4d8d2532__nm_init) }

fn k_strata_kernel_debug_types_EventKind_ddddf822_k56a00a5c__nm_init() -> Arc<String> {
return Arc::new(String::from("EventKind("));
}

pub fn k_strata_kernel_debug_types_EventKind_ddddf822_k56a00a5c() -> Arc<String> { __nm_konst(2623535795000910012u64, "k_strata_kernel_debug_types_EventKind_ddddf822_k56a00a5c", k_strata_kernel_debug_types_EventKind_ddddf822_k56a00a5c__nm_init) }

pub fn k_strata_kernel_debug_types_Expression_c139f414(mut a0: Tstrata_types_Expression) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_Expression_c139f414_ke97df99c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_Expression_c139f414_k26c7966a();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_Expression_c139f414_k26c7966a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Expression_c139f414_k26c7966a() -> Arc<String> { __nm_konst(15459363846920141999u64, "k_strata_kernel_debug_types_Expression_c139f414_k26c7966a", k_strata_kernel_debug_types_Expression_c139f414_k26c7966a__nm_init) }

fn k_strata_kernel_debug_types_Expression_c139f414_ke97df99c__nm_init() -> Arc<String> {
return Arc::new(String::from("Expression("));
}

pub fn k_strata_kernel_debug_types_Expression_c139f414_ke97df99c() -> Arc<String> { __nm_konst(13582378278297066531u64, "k_strata_kernel_debug_types_Expression_c139f414_ke97df99c", k_strata_kernel_debug_types_Expression_c139f414_ke97df99c__nm_init) }

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(mut a0: Tstrata_types_HoldRuleId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6() -> Arc<String> { __nm_konst(10331624934202908222u64, "k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6", k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6__nm_init) }

fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349__nm_init() -> Arc<String> {
return Arc::new(String::from("HoldRuleId("));
}

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349() -> Arc<String> { __nm_konst(10956983066519348978u64, "k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349", k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349__nm_init) }

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503(mut a0: Tstrata_types_HoldRule) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_0 = k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8();
t_1 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_HoldTarget_02a345d1(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_4);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597();
return __nm_cat(t_19, &*{t_20});
}

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e() -> Arc<String> { __nm_konst(6641970161254018867u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e", k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597() -> Arc<String> { __nm_konst(8054998397781877059u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597", k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692__nm_init() -> Arc<String> {
return Arc::new(String::from(", when: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692() -> Arc<String> { __nm_konst(7462651417402345389u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692", k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("HoldRule { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8() -> Arc<String> { __nm_konst(2629212596239535286u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8", k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac__nm_init() -> Arc<String> {
return Arc::new(String::from(", target: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac() -> Arc<String> { __nm_konst(1147217018530350505u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac", k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b__nm_init() -> Arc<String> {
return Arc::new(String::from(", approver: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b() -> Arc<String> { __nm_konst(5787196332190161366u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b", k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b__nm_init) }

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5(mut a0: Tstrata_types_HoldState) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb();
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305();
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init() -> Arc<String> {
return Arc::new(String::from("Applied"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305() -> Arc<String> { __nm_konst(11806045490057818325u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305", k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init() -> Arc<String> {
return Arc::new(String::from("Pending"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb() -> Arc<String> { __nm_konst(14557923545625308753u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb", k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init() -> Arc<String> {
return Arc::new(String::from("Rejected"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc() -> Arc<String> { __nm_konst(6338581534768546881u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc", k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init) }

pub fn k_strata_kernel_debug_types_Identifier_a52a04a1(mut a0: Tstrata_types_Identifier) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_Identifier_a52a04a1_k43d537d8();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_Identifier_a52a04a1_k982b2453();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_Identifier_a52a04a1_k43d537d8__nm_init() -> Arc<String> {
return Arc::new(String::from("Identifier("));
}

pub fn k_strata_kernel_debug_types_Identifier_a52a04a1_k43d537d8() -> Arc<String> { __nm_konst(10931996143762811780u64, "k_strata_kernel_debug_types_Identifier_a52a04a1_k43d537d8", k_strata_kernel_debug_types_Identifier_a52a04a1_k43d537d8__nm_init) }

fn k_strata_kernel_debug_types_Identifier_a52a04a1_k982b2453__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Identifier_a52a04a1_k982b2453() -> Arc<String> { __nm_konst(13636667736242646471u64, "k_strata_kernel_debug_types_Identifier_a52a04a1_k982b2453", k_strata_kernel_debug_types_Identifier_a52a04a1_k982b2453__nm_init) }

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794(mut a0: Tstrata_types_InstalledProduct) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_0 = k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d();
t_1 = k_strata_kernel_debug_types_ProductId_71c8f0df(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_PlatformCompat| -> Arc<String> { k_strata_kernel_debug_types_PlatformCompat_836bdac1(_a0) }) as Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_74b7c7ea_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Arc<String> { k_strata_kernel_debug_types_EntityRef_3b43f67c(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_array_7d70232b_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_SchemaVersion| -> Arc<String> { k_strata_kernel_debug_types_SchemaVersion_0d8946a0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_38635440_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8();
return __nm_cat(t_21, &*{t_22});
}

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760__nm_init() -> Arc<String> {
return Arc::new(String::from(", version: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760() -> Arc<String> { __nm_konst(6392451502294348011u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760", k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("InstalledProduct { ")), &*{Arc::new(String::from("product: "))});
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d() -> Arc<String> { __nm_konst(7416552397273540755u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d", k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add__nm_init() -> Arc<String> {
return Arc::new(String::from(", owns: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add() -> Arc<String> { __nm_konst(6608565589335660174u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add", k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2__nm_init() -> Arc<String> {
return Arc::new(String::from(", schema_version: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2() -> Arc<String> { __nm_konst(3654882444535012104u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2", k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40__nm_init() -> Arc<String> {
return Arc::new(String::from(", platform: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40() -> Arc<String> { __nm_konst(6618724624904462929u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40", k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8() -> Arc<String> { __nm_konst(3986843106958313414u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8", k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454(mut a0: Tstrata_types_LedgerAmount) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19();
t_1 = k_strata_kernel_debug_i64_83d260ae(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerAmount("));
}

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19() -> Arc<String> { __nm_konst(4987461107779395444u64, "k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19", k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19__nm_init) }

fn k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58() -> Arc<String> { __nm_konst(7756511979525212758u64, "k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58", k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360(mut a0: Tstrata_types_LedgerDefinitionRef) -> Arc<String> {
let mut r_27: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
let mut v_0: Tstrata_types_LedgerUnit;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db();
t_2 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
let mut v_5: Tstrata_types_LedgerPoolName;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6();
t_7 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
let mut v_10: Tstrata_types_LedgerUnit;
let mut v_11: Tstd_Option_fa0a2375;
let mut v_12: Tstd_Option_19a690c6;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
t_13 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2();
t_14 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_10);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<String> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_4d8398e4_u(t_18, v_11);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<String> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_46f475b2_u(t_23, v_12);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_25, &*{t_26});
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a__nm_init() -> Arc<String> {
return Arc::new(String::from(", owner: "));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a() -> Arc<String> { __nm_konst(5679464981456440491u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5() -> Arc<String> { __nm_konst(14775095350193462093u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Limit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2() -> Arc<String> { __nm_konst(10734344374958319304u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Pool { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6() -> Arc<String> { __nm_konst(2643329819128016415u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185() -> Arc<String> { __nm_konst(16081012893644105464u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Unit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db() -> Arc<String> { __nm_konst(7812822759409418808u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746(mut a0: Tstrata_types_LedgerExpiry) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037();
t_1 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_u32_b59a57a5(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef__nm_init() -> Arc<String> {
return Arc::new(String::from(", periods: "));
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef() -> Arc<String> { __nm_konst(17776008835504162787u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef__nm_init) }

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424() -> Arc<String> { __nm_konst(1912736489474017724u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424__nm_init) }

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerExpiry { ")), &*{Arc::new(String::from("period: "))});
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037() -> Arc<String> { __nm_konst(5868835547826113588u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(mut a0: Tstrata_types_LedgerLimit) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<dyn Fn(u8) -> Arc<String>>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77();
t_1 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<String> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_4d8398e4_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_11 = k_strata_kernel_debug_option_dfee56b9_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_16 = k_strata_kernel_debug_option_dfee56b9_u(t_15, a0.f_3);
t_17 = __nm_cat(t_14, &*{t_16});
t_18 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_21 = k_strata_kernel_debug_option_c8c442a3_u(t_20, a0.f_4);
t_22 = __nm_cat(t_19, &*{t_21});
t_23 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Arc<String> { k_strata_kernel_debug_types_LedgerPeriod_15fdd566(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>) };
t_26 = k_strata_kernel_debug_option_a993a11c_u(t_25, a0.f_5);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<String> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>) };
t_31 = k_strata_kernel_debug_option_46f475b2_u(t_30, a0.f_6);
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = { (Arc::new(move |_a0: u8| -> Arc<String> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<String>>) };
t_36 = k_strata_kernel_debug_option_a85a9e3a_u(t_35, a0.f_7);
t_37 = __nm_cat(t_34, &*{t_36});
t_38 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846();
return __nm_cat(t_37, &*{t_38});
}

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerLimit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77() -> Arc<String> { __nm_konst(2652163426800109745u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3__nm_init() -> Arc<String> {
return Arc::new(String::from(", floor: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3() -> Arc<String> { __nm_konst(7997165570176478057u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106__nm_init() -> Arc<String> {
return Arc::new(String::from(", owner: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106() -> Arc<String> { __nm_konst(2058659446459816395u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4__nm_init() -> Arc<String> {
return Arc::new(String::from(", period: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4() -> Arc<String> { __nm_konst(13822471237182554472u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be__nm_init() -> Arc<String> {
return Arc::new(String::from(", additions_only: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be() -> Arc<String> { __nm_konst(2677571447878329349u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3() -> Arc<String> { __nm_konst(12003986089658945000u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e__nm_init() -> Arc<String> {
return Arc::new(String::from(", period_cap: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e() -> Arc<String> { __nm_konst(3225765121672940850u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846() -> Arc<String> { __nm_konst(12906394286499261224u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068__nm_init() -> Arc<String> {
return Arc::new(String::from(", cap: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068() -> Arc<String> { __nm_konst(9204479778616542573u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566(mut a0: Tstrata_types_LedgerPeriod) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c();
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde();
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943();
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c__nm_init() -> Arc<String> {
return Arc::new(String::from("Hour"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c() -> Arc<String> { __nm_konst(8340540300588507960u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf__nm_init() -> Arc<String> {
return Arc::new(String::from("Month"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf() -> Arc<String> { __nm_konst(17231517685484467411u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943__nm_init() -> Arc<String> {
return Arc::new(String::from("Week"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943() -> Arc<String> { __nm_konst(12238213057572651726u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde__nm_init() -> Arc<String> {
return Arc::new(String::from("Day"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde() -> Arc<String> { __nm_konst(11748449254867489565u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(mut a0: Tstrata_types_LedgerPoolDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc();
t_1 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<String> { k_strata_kernel_debug_types_LedgerPoolName_ec402583(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_e3a20f73_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2();
return __nm_cat(t_11, &*{t_12});
}

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2() -> Arc<String> { __nm_konst(5937334745233552936u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4() -> Arc<String> { __nm_konst(83844089033595897u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerPoolDecl { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc() -> Arc<String> { __nm_konst(2969176997075484687u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102__nm_init() -> Arc<String> {
return Arc::new(String::from(", parent: "));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102() -> Arc<String> { __nm_konst(17068700820853860382u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5(mut a0: Tstrata_types_LedgerTransferLimits) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146();
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_dfee56b9_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_option_dfee56b9_u(t_6, a0.f_1);
t_8 = __nm_cat(t_5, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53();
return __nm_cat(t_8, &*{t_9});
}

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53() -> Arc<String> { __nm_konst(2385141629486161602u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53__nm_init) }

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1__nm_init() -> Arc<String> {
return Arc::new(String::from(", max: "));
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1() -> Arc<String> { __nm_konst(4592178963745734637u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1__nm_init) }

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerTransferLimits { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146() -> Arc<String> { __nm_konst(7050036578665511071u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(mut a0: Tstrata_types_LedgerUnitDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a();
t_1 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerExpiry| -> Arc<String> { k_strata_kernel_debug_types_LedgerExpiry_81e6a746(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_2cf76081_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Tstrata_types_LedgerTransferLimits| -> Arc<String> { k_strata_kernel_debug_types_LedgerTransfer_b62743d5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_option_83604a6b_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf__nm_init() -> Arc<String> {
return Arc::new(String::from(", expiry: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf() -> Arc<String> { __nm_konst(3297460670196723726u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerUnitDecl { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a() -> Arc<String> { __nm_konst(8606374336024900472u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc__nm_init() -> Arc<String> {
return Arc::new(String::from(", transfer: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc() -> Arc<String> { __nm_konst(16925646714943922424u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3() -> Arc<String> { __nm_konst(10307941824820227729u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c() -> Arc<String> { __nm_konst(14260837687320840687u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c__nm_init) }

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(mut a0: Tstrata_types_MailTemplateDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512();
t_1 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StructuredBloc_54014057(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0() -> Arc<String> { __nm_konst(16289187244514786587u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("MailTemplateDecl { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512() -> Arc<String> { __nm_konst(11319359134148106441u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9__nm_init() -> Arc<String> {
return Arc::new(String::from(", body: "));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9() -> Arc<String> { __nm_konst(4776978431570087824u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885__nm_init() -> Arc<String> {
return Arc::new(String::from(", subject: "));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885() -> Arc<String> { __nm_konst(1585000158548820630u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885__nm_init) }

pub fn k_strata_kernel_debug_types_MessageCategor_2013e328(mut a0: Tstrata_types_MessageCategoryId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_MessageCategor_2013e328_k3e2aa330();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_MessageCategor_2013e328_k9ce1007b();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_MessageCategor_2013e328_k3e2aa330__nm_init() -> Arc<String> {
return Arc::new(String::from("MessageCategoryId("));
}

pub fn k_strata_kernel_debug_types_MessageCategor_2013e328_k3e2aa330() -> Arc<String> { __nm_konst(10082557197164220336u64, "k_strata_kernel_debug_types_MessageCategor_2013e328_k3e2aa330", k_strata_kernel_debug_types_MessageCategor_2013e328_k3e2aa330__nm_init) }

fn k_strata_kernel_debug_types_MessageCategor_2013e328_k9ce1007b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_MessageCategor_2013e328_k9ce1007b() -> Arc<String> { __nm_konst(3153653085768543536u64, "k_strata_kernel_debug_types_MessageCategor_2013e328_k9ce1007b", k_strata_kernel_debug_types_MessageCategor_2013e328_k9ce1007b__nm_init) }

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d(mut a0: Tstrata_types_NoticeTemplateDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50();
t_1 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StructuredBloc_54014057(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe__nm_init() -> Arc<String> {
return Arc::new(String::from(", body: "));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe() -> Arc<String> { __nm_konst(14461828059880200268u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("NoticeTemplateDecl { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50() -> Arc<String> { __nm_konst(17922135448247863003u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d() -> Arc<String> { __nm_konst(11135856522949652313u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb() -> Arc<String> { __nm_konst(9546728412688533480u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb__nm_init) }

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5(mut a0: Tstrata_types_OperationSettingLevel) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00__nm_init() -> Arc<String> {
return Arc::new(String::from("Person"));
}

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00() -> Arc<String> { __nm_konst(13345690864084688275u64, "k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00", k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00__nm_init) }

fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213__nm_init() -> Arc<String> {
return Arc::new(String::from("Tenant"));
}

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213() -> Arc<String> { __nm_konst(10169576392548215982u64, "k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213", k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213__nm_init) }

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1(mut a0: Tstrata_types_PlatformCompat) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_0 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_efd61121_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a();
return __nm_cat(t_7, &*{t_8});
}

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a() -> Arc<String> { __nm_konst(4176438040890633101u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a", k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a__nm_init) }

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PlatformCompat { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7() -> Arc<String> { __nm_konst(4424201098815022058u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7", k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7__nm_init) }

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484__nm_init() -> Arc<String> {
return Arc::new(String::from(", below: "));
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484() -> Arc<String> { __nm_konst(8017574206022007540u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484", k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484__nm_init) }

pub fn k_strata_kernel_debug_types_Principal_e782b42d(mut a0: Tstrata_types_Principal) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_5 = k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457();
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Principal_e782b42d_k38cef786();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_types_Principal_e782b42d_k38cef786__nm_init() -> Arc<String> {
return Arc::new(String::from("User("));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k38cef786() -> Arc<String> { __nm_konst(8390415973555974599u64, "k_strata_kernel_debug_types_Principal_e782b42d_k38cef786", k_strata_kernel_debug_types_Principal_e782b42d_k38cef786__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05__nm_init() -> Arc<String> {
return Arc::new(String::from("Anonymous"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05() -> Arc<String> { __nm_konst(774286892171040846u64, "k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05", k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457__nm_init() -> Arc<String> {
return Arc::new(String::from("System"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457() -> Arc<String> { __nm_konst(1903151586399718105u64, "k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457", k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4() -> Arc<String> { __nm_konst(11379263198835099263u64, "k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4", k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4__nm_init) }

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df(mut a0: Tstrata_types_ProductId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74__nm_init() -> Arc<String> {
return Arc::new(String::from("ProductId("));
}

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74() -> Arc<String> { __nm_konst(11453936970080346462u64, "k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74", k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74__nm_init) }

fn k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105() -> Arc<String> { __nm_konst(12853785604787743205u64, "k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105", k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105__nm_init) }

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620(mut a0: Tstrata_types_PublicationDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_0 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14();
t_1 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_option_efd61121_u(t_17, a0.f_4);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_23 = k_strata_kernel_debug_option_efd61121_u(t_22, a0.f_5);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_option_38f43224_u(t_27, a0.f_6);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<String> { k_strata_kernel_debug_types_WorkflowId_c309540a(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>) };
t_33 = k_strata_kernel_debug_option_2bef3ed3_u(t_32, a0.f_7);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_38 = k_strata_kernel_debug_option_38f43224_u(t_37, a0.f_8);
t_39 = __nm_cat(t_36, &*{t_38});
t_40 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f();
return __nm_cat(t_39, &*{t_40});
}

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f() -> Arc<String> { __nm_konst(4499355947485724192u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f", k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf__nm_init() -> Arc<String> {
return Arc::new(String::from(", review_run_field: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf() -> Arc<String> { __nm_konst(7973398202408718851u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf", k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3__nm_init() -> Arc<String> {
return Arc::new(String::from(", in_review: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3() -> Arc<String> { __nm_konst(12930040529539050383u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3", k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PublicationDef { ")), &*{Arc::new(String::from("state_field: "))});
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14() -> Arc<String> { __nm_konst(18346767264017241741u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14", k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983__nm_init() -> Arc<String> {
return Arc::new(String::from(", review_workflow: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983() -> Arc<String> { __nm_konst(12339693193279194004u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983", k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb__nm_init() -> Arc<String> {
return Arc::new(String::from(", draft: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb() -> Arc<String> { __nm_konst(2269953743456859521u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb", k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d__nm_init() -> Arc<String> {
return Arc::new(String::from(", withdrawn: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d() -> Arc<String> { __nm_konst(3882527819515122606u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d", k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", published: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5() -> Arc<String> { __nm_konst(5675810069599396459u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5", k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6__nm_init() -> Arc<String> {
return Arc::new(String::from(", time_field: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6() -> Arc<String> { __nm_konst(12053336880840955687u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6", k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", approved: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa() -> Arc<String> { __nm_konst(2712019488907849020u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa", k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa__nm_init) }

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f(mut a0: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<String>>;
let mut t_30: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<String>>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_36: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String>>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<String>>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_0 = k_strata_kernel_debug_types_QueryDef_1658bd8f_k2956e613();
t_1 = k_strata_kernel_debug_types_QueryId_67d9cf75(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_QueryDef_1658bd8f_ke0c7e280();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_QueryDef_1658bd8f_k8159138c();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_QueryDef_1658bd8f_k9a71324f();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_set_21f093e8_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_QueryDef_1658bd8f_kf6d930ea();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_OrderKey| -> Arc<String> { k_strata_kernel_debug_types_OrderKey_76686142(_a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_array_1a8ce570_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_QueryDef_1658bd8f_k671a850d();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_option_20a64c27_u(t_24, a0.f_5);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = k_strata_kernel_debug_types_QueryDef_1658bd8f_k68497480();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Arc<String> { k_strata_kernel_debug_types_AggregateDef_353fba13(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<String>>) };
t_30 = k_strata_kernel_debug_array_0eeff4a1(t_29);
t_31 = k_strata_kernel_debug_option_0d732686_u(t_30, a0.f_6);
t_32 = __nm_cat(t_28, &*{t_31});
t_33 = k_strata_kernel_debug_types_QueryDef_1658bd8f_ke84452d7();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_36 = k_strata_kernel_debug_array_fa74faa7(t_35);
t_37 = k_strata_kernel_debug_option_6945fc0d_u(t_36, a0.f_7);
t_38 = __nm_cat(t_34, &*{t_37});
t_39 = k_strata_kernel_debug_types_QueryDef_1658bd8f_kd74c78c8();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = { (Arc::new(move |_a0: Tstrata_types_TreeDef| -> Arc<String> { k_strata_kernel_debug_types_TreeDef_e356ef60(_a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<String>>) };
t_42 = k_strata_kernel_debug_option_1def8fc2_u(t_41, a0.f_8);
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = k_strata_kernel_debug_types_QueryDef_1658bd8f_kd1a95a0f();
return __nm_cat(t_43, &*{t_44});
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33(mut a0: Tstrata_types_RetentionRule) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653();
t_1 = k_strata_kernel_debug_u32_b59a57a5(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_RetentionStart_872b2867(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74__nm_init() -> Arc<String> {
return Arc::new(String::from(", from: "));
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74() -> Arc<String> { __nm_konst(1374610522163195017u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74__nm_init) }

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d() -> Arc<String> { __nm_konst(16905060184319750284u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d__nm_init) }

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RetentionRule { ")), &*{Arc::new(String::from("days: "))});
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653() -> Arc<String> { __nm_konst(1417791722960606319u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653__nm_init) }

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867(mut a0: Tstrata_types_RetentionStart) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_5 = k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c();
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_5 = k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321();
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
let mut v_0: Tstrata_types_FieldId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46();
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a() -> Arc<String> { __nm_konst(8851507296929647048u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a", k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c__nm_init() -> Arc<String> {
return Arc::new(String::from("Created"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c() -> Arc<String> { __nm_konst(2758236671866989889u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c", k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321__nm_init() -> Arc<String> {
return Arc::new(String::from("LastChanged"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321() -> Arc<String> { __nm_konst(14452832732113335002u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321", k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Field { ")), &*{Arc::new(String::from("field: "))});
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46() -> Arc<String> { __nm_konst(3586050605230531763u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46", k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46__nm_init) }

pub fn k_strata_kernel_debug_types_RowJoin_41de7619(mut a0: Tstrata_types_RowJoin) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>;
let mut t_16: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_0 = k_strata_kernel_debug_types_RowJoin_41de7619_k3b5a2971();
t_1 = k_strata_kernel_debug_types_QueryId_67d9cf75(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RowJoin_41de7619_kc3d12410();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_AggregateId_6be6374b(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RowJoin_41de7619_kbc2a4d11();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_RowJoin_41de7619_k9a57ff44();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_map_09d13429(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<String> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) };
t_16 = (&*(t_14))(t_15);
t_17 = k_strata_kernel_debug_option_de8a8c2f_u(t_16, a0.f_3);
t_18 = __nm_cat(t_12, &*{t_17});
t_19 = k_strata_kernel_debug_types_RowJoin_41de7619_kb3517181();
return __nm_cat(t_18, &*{t_19});
}

fn k_strata_kernel_debug_types_RowJoin_41de7619_k3b5a2971__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RowJoin { ")), &*{Arc::new(String::from("query: "))});
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619_k3b5a2971() -> Arc<String> { __nm_konst(8140125312406078651u64, "k_strata_kernel_debug_types_RowJoin_41de7619_k3b5a2971", k_strata_kernel_debug_types_RowJoin_41de7619_k3b5a2971__nm_init) }

fn k_strata_kernel_debug_types_RowJoin_41de7619_k9a57ff44__nm_init() -> Arc<String> {
return Arc::new(String::from(", args: "));
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619_k9a57ff44() -> Arc<String> { __nm_konst(2574659657151513262u64, "k_strata_kernel_debug_types_RowJoin_41de7619_k9a57ff44", k_strata_kernel_debug_types_RowJoin_41de7619_k9a57ff44__nm_init) }

fn k_strata_kernel_debug_types_RowJoin_41de7619_kb3517181__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619_kb3517181() -> Arc<String> { __nm_konst(15641766082310633205u64, "k_strata_kernel_debug_types_RowJoin_41de7619_kb3517181", k_strata_kernel_debug_types_RowJoin_41de7619_kb3517181__nm_init) }

fn k_strata_kernel_debug_types_RowJoin_41de7619_kbc2a4d11__nm_init() -> Arc<String> {
return Arc::new(String::from(", key: "));
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619_kbc2a4d11() -> Arc<String> { __nm_konst(18288370933877563487u64, "k_strata_kernel_debug_types_RowJoin_41de7619_kbc2a4d11", k_strata_kernel_debug_types_RowJoin_41de7619_kbc2a4d11__nm_init) }

fn k_strata_kernel_debug_types_RowJoin_41de7619_kc3d12410__nm_init() -> Arc<String> {
return Arc::new(String::from(", aggregate: "));
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619_kc3d12410() -> Arc<String> { __nm_konst(11208199560499159026u64, "k_strata_kernel_debug_types_RowJoin_41de7619_kc3d12410", k_strata_kernel_debug_types_RowJoin_41de7619_kc3d12410__nm_init) }

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506(mut a0: Tstrata_types_RowMark) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>;
let mut t_16: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_0 = k_strata_kernel_debug_types_RowMark_cc4d9506_k5497b693();
t_1 = k_strata_kernel_debug_types_QueryId_67d9cf75(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RowMark_cc4d9506_kf192988c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_AggregateId_6be6374b(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RowMark_cc4d9506_k3392749c();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_RowMark_cc4d9506_k6b0d18c4();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_map_09d13429(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<String> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) };
t_16 = (&*(t_14))(t_15);
t_17 = k_strata_kernel_debug_option_de8a8c2f_u(t_16, a0.f_3);
t_18 = __nm_cat(t_12, &*{t_17});
t_19 = k_strata_kernel_debug_types_RowMark_cc4d9506_k1d9c45bc();
return __nm_cat(t_18, &*{t_19});
}

fn k_strata_kernel_debug_types_RowMark_cc4d9506_k1d9c45bc__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506_k1d9c45bc() -> Arc<String> { __nm_konst(7316573211515231788u64, "k_strata_kernel_debug_types_RowMark_cc4d9506_k1d9c45bc", k_strata_kernel_debug_types_RowMark_cc4d9506_k1d9c45bc__nm_init) }

fn k_strata_kernel_debug_types_RowMark_cc4d9506_k3392749c__nm_init() -> Arc<String> {
return Arc::new(String::from(", key: "));
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506_k3392749c() -> Arc<String> { __nm_konst(11598404199111471924u64, "k_strata_kernel_debug_types_RowMark_cc4d9506_k3392749c", k_strata_kernel_debug_types_RowMark_cc4d9506_k3392749c__nm_init) }

fn k_strata_kernel_debug_types_RowMark_cc4d9506_k5497b693__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RowMark { ")), &*{Arc::new(String::from("query: "))});
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506_k5497b693() -> Arc<String> { __nm_konst(193745161185717868u64, "k_strata_kernel_debug_types_RowMark_cc4d9506_k5497b693", k_strata_kernel_debug_types_RowMark_cc4d9506_k5497b693__nm_init) }

fn k_strata_kernel_debug_types_RowMark_cc4d9506_k6b0d18c4__nm_init() -> Arc<String> {
return Arc::new(String::from(", args: "));
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506_k6b0d18c4() -> Arc<String> { __nm_konst(18157877620450252282u64, "k_strata_kernel_debug_types_RowMark_cc4d9506_k6b0d18c4", k_strata_kernel_debug_types_RowMark_cc4d9506_k6b0d18c4__nm_init) }

fn k_strata_kernel_debug_types_RowMark_cc4d9506_kf192988c__nm_init() -> Arc<String> {
return Arc::new(String::from(", aggregate: "));
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506_kf192988c() -> Arc<String> { __nm_konst(7922030116472580762u64, "k_strata_kernel_debug_types_RowMark_cc4d9506_kf192988c", k_strata_kernel_debug_types_RowMark_cc4d9506_kf192988c__nm_init) }

pub fn k_strata_kernel_debug_types_RunAs_eba3ea09(mut a0: Tstrata_types_RunAs) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
t_0 = k_strata_kernel_debug_types_RunAs_eba3ea09_k0da689f6();
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<String> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_set_9a013951_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_RunAs_eba3ea09_kd57567ec();
return __nm_cat(t_3, &*{t_4});
}

fn k_strata_kernel_debug_types_RunAs_eba3ea09_k0da689f6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RunAs { ")), &*{Arc::new(String::from("roles: "))});
}

pub fn k_strata_kernel_debug_types_RunAs_eba3ea09_k0da689f6() -> Arc<String> { __nm_konst(2922362399560178685u64, "k_strata_kernel_debug_types_RunAs_eba3ea09_k0da689f6", k_strata_kernel_debug_types_RunAs_eba3ea09_k0da689f6__nm_init) }

fn k_strata_kernel_debug_types_RunAs_eba3ea09_kd57567ec__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RunAs_eba3ea09_kd57567ec() -> Arc<String> { __nm_konst(14601882331439660061u64, "k_strata_kernel_debug_types_RunAs_eba3ea09_kd57567ec", k_strata_kernel_debug_types_RunAs_eba3ea09_kd57567ec__nm_init) }

pub fn k_strata_kernel_debug_types_ScheduleId_b90990ac(mut a0: Tstrata_types_ScheduleId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_ScheduleId_b90990ac_k334791af();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ScheduleId_b90990ac_kef49ca8b();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ScheduleId_b90990ac_k334791af__nm_init() -> Arc<String> {
return Arc::new(String::from("ScheduleId("));
}

pub fn k_strata_kernel_debug_types_ScheduleId_b90990ac_k334791af() -> Arc<String> { __nm_konst(6195754250221420615u64, "k_strata_kernel_debug_types_ScheduleId_b90990ac_k334791af", k_strata_kernel_debug_types_ScheduleId_b90990ac_k334791af__nm_init) }

fn k_strata_kernel_debug_types_ScheduleId_b90990ac_kef49ca8b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ScheduleId_b90990ac_kef49ca8b() -> Arc<String> { __nm_konst(16780931342607750715u64, "k_strata_kernel_debug_types_ScheduleId_b90990ac_kef49ca8b", k_strata_kernel_debug_types_ScheduleId_b90990ac_kef49ca8b__nm_init) }

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e(mut a0: Tstrata_types_SchemaChange) -> Arc<String> {
let mut r_463: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Arc<String>;
v_0 = __f0;
v_1 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o4(v_0, v_1);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut v_10: Tstrata_types_ObjectTypeId;
let mut v_11: Tstrata_types_FieldDef;
v_10 = __f0;
v_11 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o5(v_10, v_11);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_20: Tstrata_types_ObjectTypeId;
let mut v_21: Tstrata_types_FieldId;
let mut v_22: Arc<String>;
let mut v_23: Tstrata_types_ObjectTypeId;
let mut v_24: Tstrata_types_OnDelete;
let mut v_25: u8;
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o0(v_20, v_21, v_22, v_23, v_24, v_25);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut v_50: Tstrata_types_ObjectTypeId;
let mut v_51: Tstrata_types_FieldId;
v_50 = __f0;
v_51 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o6(v_50, v_51);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut v_60: Tstrata_types_ObjectTypeId;
let mut v_61: Tstrata_types_ConstraintDef;
v_60 = __f0;
v_61 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o7(v_60, v_61);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut v_70: Tstrata_types_ObjectTypeId;
let mut v_71: Tstrata_types_ConstraintId;
v_70 = __f0;
v_71 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o8(v_70, v_71);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut v_80: Tstrata_types_RoleDef;
v_80 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o9(v_80);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut v_85: Tstrata_types_RoleId;
let mut v_86: Arc<Vec<Tstrata_types_Permission>>;
v_85 = __f0;
v_86 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o10(v_85, v_86);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut v_96: Tstrata_types_PolicyDef;
v_96 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o11(v_96);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut v_101: Tstrata_types_PolicyId;
v_101 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o12(v_101);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut v_106: Tstrata_types_WorkflowDef;
v_106 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o13(v_106);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut v_111: Tstrata_types_WorkflowId;
v_111 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o14(v_111);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_116: Tstrata_types_QueryDef;
v_116 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o15(v_116);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut v_121: Tstrata_types_QueryId;
v_121 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o16(v_121);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut v_126: Tstrata_types_ViewDef;
v_126 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o17(v_126);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut v_131: Tstrata_types_ViewId;
v_131 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o18(v_131);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut v_136: Tstrata_types_TriggerDef;
v_136 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o19(v_136);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut v_141: Tstrata_types_TriggerId;
v_141 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o20(v_141);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut v_146: Tstrata_types_AutomationDef;
v_146 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o21(v_146);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut v_151: Tstrata_types_WorkflowId;
v_151 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o22(v_151);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut v_156: Tstrata_types_TenantOperationDef;
v_156 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o23(v_156);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut v_161: Tstrata_types_TenantOperationId;
v_161 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o24(v_161);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut v_166: Tstrata_types_ObjectTypeId;
let mut v_167: Tstrata_types_UniqueDef;
v_166 = __f0;
v_167 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o25(v_166, v_167);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut v_176: Tstrata_types_ObjectTypeId;
let mut v_177: Tstrata_types_ConstraintId;
v_176 = __f0;
v_177 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o26(v_176, v_177);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut v_186: Tstrata_types_SettingDef;
v_186 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o27(v_186);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut v_191: Tstrata_types_SettingId;
v_191 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o28(v_191);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut v_196: Tstrata_types_CapabilityDef;
v_196 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o29(v_196);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut v_201: Tstrata_types_CapabilityName;
v_201 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o30(v_201);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut v_206: Tstrata_types_LedgerUnitDecl;
v_206 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o31(v_206);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut v_211: Tstrata_types_LedgerPoolDecl;
v_211 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o32(v_211);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut v_216: Tstrata_types_LedgerLimit;
v_216 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o33(v_216);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut v_221: Tstrata_types_LedgerDefinitionRef;
v_221 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o34(v_221);
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut v_226: Tstrata_types_ObjectTypeId;
let mut v_227: Tstrata_types_RetentionRule;
v_226 = __f0;
v_227 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o35(v_226, v_227);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut v_236: Tstrata_types_ObjectTypeId;
v_236 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o36(v_236);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut v_241: Tstrata_types_ObjectTypeId;
let mut v_242: Tstrata_types_PublicationDef;
v_241 = __f0;
v_242 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o37(v_241, v_242);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut v_251: Tstrata_types_ObjectTypeId;
v_251 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o38(v_251);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut v_256: Tstrata_types_ObjectTypeId;
let mut v_257: Tstrata_types_FieldId;
v_256 = __f0;
v_257 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o39(v_256, v_257);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut v_266: Tstrata_types_ObjectTypeId;
v_266 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o40(v_266);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut v_271: Tstrata_types_ObjectTypeId;
let mut v_272: Tstrata_types_FieldId;
v_271 = __f0;
v_272 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o41(v_271, v_272);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut v_281: Tstrata_types_ObjectTypeId;
v_281 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o42(v_281);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut v_286: Tstrata_types_ObjectTypeId;
let mut v_287: u8;
v_286 = __f0;
v_287 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o43(v_286, v_287);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut v_296: Tstrata_types_RoleId;
v_296 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o44(v_296);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut v_301: Tstrata_types_MailTemplateDecl;
v_301 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o45(v_301);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut v_306: Tstrata_types_TemplateId;
v_306 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o46(v_306);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut v_311: Tstrata_types_NoticeTemplateDecl;
v_311 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o47(v_311);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut v_316: Tstrata_types_TemplateId;
v_316 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o48(v_316);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut v_321: Tstrata_types_TokenDecl;
v_321 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o49(v_321);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut v_326: Arc<String>;
v_326 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o50(v_326);
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut v_331: Tstrata_types_InstalledProduct;
v_331 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o51(v_331);
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut v_336: Tstrata_types_ProductId;
v_336 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o52(v_336);
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut v_341: Tstrata_types_ObjectTypeId;
let mut v_342: Arc<Vec<Tstrata_types_FieldId>>;
v_341 = __f0;
v_342 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o53(v_341, v_342);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut v_352: Tstrata_types_ObjectTypeId;
v_352 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o54(v_352);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut v_357: Tstrata_types_ObjectTypeId;
v_357 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o55(v_357);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_362: Tstrata_types_ObjectTypeId;
let mut v_363: Tstrata_types_FieldId;
let mut v_364: Tstrata_types_FieldId;
v_362 = __f0;
v_363 = __f1;
v_364 = __f2;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o1(v_362, v_363, v_364);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_377: Tstrata_types_ObjectTypeId;
let mut v_378: Tstrata_types_FieldId;
let mut v_379: Tstrata_types_FieldId;
let mut v_380: Tstrata_types_FieldId;
v_377 = __f0;
v_378 = __f1;
v_379 = __f2;
v_380 = __f3;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o2(v_377, v_378, v_379, v_380);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_397: Tstrata_types_ObjectTypeId;
let mut v_398: Tstrata_types_FieldId;
let mut v_399: Tstrata_types_FieldType;
let mut v_400: Tstrata_types_Expr;
let mut v_401: Tstrata_types_Expr;
let mut v_402: Tstd_Option_b2614e51;
v_397 = __f0;
v_398 = __f1;
v_399 = __f2;
v_400 = __f3;
v_401 = __f4;
v_402 = __f5;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o3(v_397, v_398, v_399, v_400, v_401, v_402);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut v_428: Arc<String>;
let mut v_429: Tstrata_types_UiElement;
v_428 = __f0;
v_429 = __f1;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o56(v_428, v_429);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut v_438: Arc<String>;
v_438 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o57(v_438);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut v_443: Tstrata_types_HoldRule;
v_443 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o58(v_443);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut v_448: Tstrata_types_HoldRuleId;
v_448 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o59(v_448);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut v_453: Tstrata_types_SeparationDef;
v_453 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o60(v_453);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut v_458: Tstrata_types_SeparationId;
v_458 = __f0;
r_463 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o61(v_458);
}
_ => {
__nm_trap();
}
}
}
return r_463;
}

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetPublication { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a() -> Arc<String> { __nm_konst(6236731538129743512u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1__nm_init() -> Arc<String> {
return Arc::new(String::from(", publication: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1() -> Arc<String> { __nm_konst(4693767351898778471u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ClearRetention { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687() -> Arc<String> { __nm_konst(15861440843113637420u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ClearSearchable { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161() -> Arc<String> { __nm_konst(329212775476315742u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveMailTemplate("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f() -> Arc<String> { __nm_konst(6186995830257999776u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22__nm_init() -> Arc<String> {
return Arc::new(String::from("DeclareLedgerPool("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22() -> Arc<String> { __nm_konst(4848981371644983602u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363__nm_init() -> Arc<String> {
return Arc::new(String::from("SetLedgerLimit("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363() -> Arc<String> { __nm_konst(11137941301807285854u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveRole("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592() -> Arc<String> { __nm_konst(6580233965469920003u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveHoldRule("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873() -> Arc<String> { __nm_konst(5583852315676370215u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordProduct("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514() -> Arc<String> { __nm_konst(11368429104545618665u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveSeparation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129() -> Arc<String> { __nm_konst(11575726725754052442u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveQuery("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570() -> Arc<String> { __nm_konst(6914235538544918034u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ClearPublication { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a() -> Arc<String> { __nm_konst(17729617763084315484u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetAppendOnly { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5() -> Arc<String> { __nm_konst(15069751640357285139u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440__nm_init() -> Arc<String> {
return Arc::new(String::from(", retention: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440() -> Arc<String> { __nm_konst(16532149656884939798u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c__nm_init() -> Arc<String> {
return Arc::new(String::from(", element: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c() -> Arc<String> { __nm_konst(10671563405109321387u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineNoticeTemplate("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd() -> Arc<String> { __nm_konst(4575548884428474023u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be__nm_init() -> Arc<String> {
return Arc::new(String::from(", unique: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be() -> Arc<String> { __nm_konst(9841824133957216311u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ClearLanguageField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf() -> Arc<String> { __nm_konst(11630359506915498258u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d__nm_init() -> Arc<String> {
return Arc::new(String::from(", delete_records: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d() -> Arc<String> { __nm_konst(10991187808006075052u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineMailTemplate("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f() -> Arc<String> { __nm_konst(8231453079794278412u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RemoveUnique { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6() -> Arc<String> { __nm_konst(2188517467487841799u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveCapability("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c() -> Arc<String> { __nm_konst(10508526674753401862u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineSeparation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a() -> Arc<String> { __nm_konst(15596877949594542979u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineAutomation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1() -> Arc<String> { __nm_konst(523666218166231073u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineSetting("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1() -> Arc<String> { __nm_konst(4470558811624000721u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435() -> Arc<String> { __nm_konst(4154144536282532180u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetTranslationGroup { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2() -> Arc<String> { __nm_konst(11035925325001314120u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveUiElement("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba() -> Arc<String> { __nm_konst(1445862489267962561u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetLanguageField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686() -> Arc<String> { __nm_konst(2409944690546084522u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveToken("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9() -> Arc<String> { __nm_konst(4364442385798039379u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveProduct("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277() -> Arc<String> { __nm_konst(17126939747204379191u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c__nm_init() -> Arc<String> {
return Arc::new(String::from("DeclareLedgerUnit("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c() -> Arc<String> { __nm_konst(5946179800354707312u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveNoticeTemplate("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d() -> Arc<String> { __nm_konst(7302692897122071381u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineOperation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165() -> Arc<String> { __nm_konst(14829481757419414245u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveOperation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188() -> Arc<String> { __nm_konst(12628753936705442333u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RemoveObject { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2() -> Arc<String> { __nm_konst(10991813250569183419u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveTrigger("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a() -> Arc<String> { __nm_konst(16205360934557984416u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveAutomation("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0() -> Arc<String> { __nm_konst(8904299103058612929u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ClearTranslationGroup { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4() -> Arc<String> { __nm_konst(4682055212103075306u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveLedgerDefinition("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e() -> Arc<String> { __nm_konst(13441486489914152819u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineHoldRule("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c() -> Arc<String> { __nm_konst(12685556231153747987u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineUiElement { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26() -> Arc<String> { __nm_konst(567462547987290755u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineToken("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8() -> Arc<String> { __nm_konst(12278771651831326938u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveView("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9() -> Arc<String> { __nm_konst(4507499962304641054u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineTrigger("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d() -> Arc<String> { __nm_konst(16554705283504356069u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveSetting("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780() -> Arc<String> { __nm_konst(10507056192456237414u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineCapability("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb() -> Arc<String> { __nm_konst(4051190297892076885u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetRetention { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530() -> Arc<String> { __nm_konst(17513814477237748233u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineUnique { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051() -> Arc<String> { __nm_konst(10057285490096762170u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SetSearchable { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b() -> Arc<String> { __nm_konst(10585981661318067990u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineView("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2() -> Arc<String> { __nm_konst(1246656492613940158u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2__nm_init) }

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o15(mut v_116: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut r_463: Arc<String>;
t_117 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3();
t_118 = k_strata_kernel_debug_types_QueryDef_1658bd8f(v_116);
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_119, &*{t_120});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o16(mut v_121: Tstrata_types_QueryId) -> Arc<String> {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut r_463: Arc<String>;
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570();
t_123 = k_strata_kernel_debug_types_QueryId_67d9cf75(v_121);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_124, &*{t_125});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o17(mut v_126: Tstrata_types_ViewDef) -> Arc<String> {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut r_463: Arc<String>;
t_127 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2();
t_128 = k_strata_kernel_debug_types_ViewDef_1d08191b(v_126);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_129, &*{t_130});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o18(mut v_131: Tstrata_types_ViewId) -> Arc<String> {
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut r_463: Arc<String>;
t_132 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9();
t_133 = k_strata_kernel_debug_types_ViewId_5cadff89(v_131);
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_134, &*{t_135});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o19(mut v_136: Tstrata_types_TriggerDef) -> Arc<String> {
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut r_463: Arc<String>;
t_137 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d();
t_138 = k_strata_kernel_debug_types_TriggerDef_b83d4036(v_136);
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_139, &*{t_140});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o20(mut v_141: Tstrata_types_TriggerId) -> Arc<String> {
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut r_463: Arc<String>;
t_142 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a();
t_143 = k_strata_kernel_debug_types_TriggerId_d22de928(v_141);
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_144, &*{t_145});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o21(mut v_146: Tstrata_types_AutomationDef) -> Arc<String> {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut r_463: Arc<String>;
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1();
t_148 = k_strata_kernel_debug_types_AutomationDef_9b1b539e(v_146);
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_149, &*{t_150});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o22(mut v_151: Tstrata_types_WorkflowId) -> Arc<String> {
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut r_463: Arc<String>;
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0();
t_153 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_151);
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_154, &*{t_155});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o23(mut v_156: Tstrata_types_TenantOperationDef) -> Arc<String> {
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut r_463: Arc<String>;
t_157 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165();
t_158 = k_strata_kernel_debug_types_TenantOperatio_3a465b53(v_156);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_159, &*{t_160});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o24(mut v_161: Tstrata_types_TenantOperationId) -> Arc<String> {
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut r_463: Arc<String>;
t_162 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188();
t_163 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_161);
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_164, &*{t_165});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o25(mut v_166: Tstrata_types_ObjectTypeId, mut v_167: Tstrata_types_UniqueDef) -> Arc<String> {
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut r_463: Arc<String>;
t_168 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051();
t_169 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_166);
t_170 = __nm_cat(t_168, &*{t_169});
t_171 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_172 = __nm_cat(t_170, &*{t_171});
t_173 = k_strata_kernel_debug_types_UniqueDef_281bd872(v_167);
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_174, &*{t_175});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o26(mut v_176: Tstrata_types_ObjectTypeId, mut v_177: Tstrata_types_ConstraintId) -> Arc<String> {
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut r_463: Arc<String>;
t_178 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6();
t_179 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_176);
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_182 = __nm_cat(t_180, &*{t_181});
t_183 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_177);
t_184 = __nm_cat(t_182, &*{t_183});
t_185 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_184, &*{t_185});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o27(mut v_186: Tstrata_types_SettingDef) -> Arc<String> {
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut r_463: Arc<String>;
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1();
t_188 = k_strata_kernel_debug_types_SettingDef_564e7757(v_186);
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_189, &*{t_190});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o28(mut v_191: Tstrata_types_SettingId) -> Arc<String> {
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut r_463: Arc<String>;
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780();
t_193 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_191);
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_194, &*{t_195});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o29(mut v_196: Tstrata_types_CapabilityDef) -> Arc<String> {
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut r_463: Arc<String>;
t_197 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb();
t_198 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6(v_196);
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_199, &*{t_200});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o30(mut v_201: Tstrata_types_CapabilityName) -> Arc<String> {
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut r_463: Arc<String>;
t_202 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c();
t_203 = k_strata_kernel_debug_types_CapabilityName_12bad06e(v_201);
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_204, &*{t_205});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o31(mut v_206: Tstrata_types_LedgerUnitDecl) -> Arc<String> {
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut r_463: Arc<String>;
t_207 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c();
t_208 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(v_206);
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_209, &*{t_210});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o32(mut v_211: Tstrata_types_LedgerPoolDecl) -> Arc<String> {
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut r_463: Arc<String>;
t_212 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22();
t_213 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(v_211);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_214, &*{t_215});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o33(mut v_216: Tstrata_types_LedgerLimit) -> Arc<String> {
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut r_463: Arc<String>;
t_217 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363();
t_218 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(v_216);
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_219, &*{t_220});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o34(mut v_221: Tstrata_types_LedgerDefinitionRef) -> Arc<String> {
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut r_463: Arc<String>;
t_222 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e();
t_223 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360(v_221);
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_224, &*{t_225});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o35(mut v_226: Tstrata_types_ObjectTypeId, mut v_227: Tstrata_types_RetentionRule) -> Arc<String> {
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut r_463: Arc<String>;
t_228 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530();
t_229 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_226);
t_230 = __nm_cat(t_228, &*{t_229});
t_231 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440();
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33(v_227);
t_234 = __nm_cat(t_232, &*{t_233});
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_234, &*{t_235});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o36(mut v_236: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut r_463: Arc<String>;
t_237 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687();
t_238 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_236);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_239, &*{t_240});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o37(mut v_241: Tstrata_types_ObjectTypeId, mut v_242: Tstrata_types_PublicationDef) -> Arc<String> {
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut r_463: Arc<String>;
t_243 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a();
t_244 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_241);
t_245 = __nm_cat(t_243, &*{t_244});
t_246 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1();
t_247 = __nm_cat(t_245, &*{t_246});
t_248 = k_strata_kernel_debug_types_PublicationDef_bc6af620(v_242);
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_249, &*{t_250});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o38(mut v_251: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut r_463: Arc<String>;
t_252 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a();
t_253 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_251);
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_254, &*{t_255});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o39(mut v_256: Tstrata_types_ObjectTypeId, mut v_257: Tstrata_types_FieldId) -> Arc<String> {
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut r_463: Arc<String>;
t_258 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686();
t_259 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_256);
t_260 = __nm_cat(t_258, &*{t_259});
t_261 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_262 = __nm_cat(t_260, &*{t_261});
t_263 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_257);
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_264, &*{t_265});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o40(mut v_266: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut r_463: Arc<String>;
t_267 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf();
t_268 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_266);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_269, &*{t_270});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o41(mut v_271: Tstrata_types_ObjectTypeId, mut v_272: Tstrata_types_FieldId) -> Arc<String> {
let mut t_273: Arc<String>;
let mut t_274: Arc<String>;
let mut t_275: Arc<String>;
let mut t_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
let mut r_463: Arc<String>;
t_273 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2();
t_274 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_271);
t_275 = __nm_cat(t_273, &*{t_274});
t_276 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_272);
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_279, &*{t_280});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o42(mut v_281: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut r_463: Arc<String>;
t_282 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4();
t_283 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_281);
t_284 = __nm_cat(t_282, &*{t_283});
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_284, &*{t_285});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o43(mut v_286: Tstrata_types_ObjectTypeId, mut v_287: u8) -> Arc<String> {
let mut t_288: Arc<String>;
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut r_463: Arc<String>;
t_288 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2();
t_289 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_286);
t_290 = __nm_cat(t_288, &*{t_289});
t_291 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d();
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = k_strata_kernel_debug_bool_a84b00b3(v_287);
t_294 = __nm_cat(t_292, &*{t_293});
t_295 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_294, &*{t_295});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o44(mut v_296: Tstrata_types_RoleId) -> Arc<String> {
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut r_463: Arc<String>;
t_297 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592();
t_298 = k_strata_kernel_debug_types_RoleId_b47b78db(v_296);
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_299, &*{t_300});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o45(mut v_301: Tstrata_types_MailTemplateDecl) -> Arc<String> {
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut r_463: Arc<String>;
t_302 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f();
t_303 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(v_301);
t_304 = __nm_cat(t_302, &*{t_303});
t_305 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_304, &*{t_305});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o46(mut v_306: Tstrata_types_TemplateId) -> Arc<String> {
let mut t_307: Arc<String>;
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut r_463: Arc<String>;
t_307 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f();
t_308 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_306);
t_309 = __nm_cat(t_307, &*{t_308});
t_310 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_309, &*{t_310});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o47(mut v_311: Tstrata_types_NoticeTemplateDecl) -> Arc<String> {
let mut t_312: Arc<String>;
let mut t_313: Arc<String>;
let mut t_314: Arc<String>;
let mut t_315: Arc<String>;
let mut r_463: Arc<String>;
t_312 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd();
t_313 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d(v_311);
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_314, &*{t_315});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o48(mut v_316: Tstrata_types_TemplateId) -> Arc<String> {
let mut t_317: Arc<String>;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
let mut t_320: Arc<String>;
let mut r_463: Arc<String>;
t_317 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d();
t_318 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_316);
t_319 = __nm_cat(t_317, &*{t_318});
t_320 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_319, &*{t_320});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o49(mut v_321: Tstrata_types_TokenDecl) -> Arc<String> {
let mut t_322: Arc<String>;
let mut t_323: Arc<String>;
let mut t_324: Arc<String>;
let mut t_325: Arc<String>;
let mut r_463: Arc<String>;
t_322 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8();
t_323 = k_strata_kernel_debug_types_TokenDecl_343cbc14(v_321);
t_324 = __nm_cat(t_322, &*{t_323});
t_325 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_324, &*{t_325});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o50(mut v_326: Arc<String>) -> Arc<String> {
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut r_463: Arc<String>;
t_327 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9();
t_328 = k_strata_kernel_debug_str_366768f8(v_326);
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_329, &*{t_330});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o51(mut v_331: Tstrata_types_InstalledProduct) -> Arc<String> {
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Arc<String>;
let mut r_463: Arc<String>;
t_332 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514();
t_333 = k_strata_kernel_debug_types_InstalledProdu_4f800794(v_331);
t_334 = __nm_cat(t_332, &*{t_333});
t_335 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_334, &*{t_335});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o52(mut v_336: Tstrata_types_ProductId) -> Arc<String> {
let mut t_337: Arc<String>;
let mut t_338: Arc<String>;
let mut t_339: Arc<String>;
let mut t_340: Arc<String>;
let mut r_463: Arc<String>;
t_337 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277();
t_338 = k_strata_kernel_debug_types_ProductId_71c8f0df(v_336);
t_339 = __nm_cat(t_337, &*{t_338});
t_340 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_339, &*{t_340});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o53(mut v_341: Tstrata_types_ObjectTypeId, mut v_342: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String> {
let mut t_343: Arc<String>;
let mut t_344: Arc<String>;
let mut t_345: Arc<String>;
let mut t_346: Arc<String>;
let mut t_347: Arc<String>;
let mut t_348: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_349: Arc<String>;
let mut t_350: Arc<String>;
let mut t_351: Arc<String>;
let mut r_463: Arc<String>;
t_343 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b();
t_344 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_341);
t_345 = __nm_cat(t_343, &*{t_344});
t_346 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435();
t_347 = __nm_cat(t_345, &*{t_346});
t_348 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_349 = k_strata_kernel_debug_array_fa74faa7_u(t_348, v_342);
t_350 = __nm_cat(t_347, &*{t_349});
t_351 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_350, &*{t_351});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o54(mut v_352: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut r_463: Arc<String>;
t_353 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161();
t_354 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_352);
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_355, &*{t_356});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o55(mut v_357: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut r_463: Arc<String>;
t_358 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5();
t_359 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_357);
t_360 = __nm_cat(t_358, &*{t_359});
t_361 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_360, &*{t_361});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o56(mut v_428: Arc<String>, mut v_429: Tstrata_types_UiElement) -> Arc<String> {
let mut t_430: Arc<String>;
let mut t_431: Arc<String>;
let mut t_432: Arc<String>;
let mut t_433: Arc<String>;
let mut t_434: Arc<String>;
let mut t_435: Arc<String>;
let mut t_436: Arc<String>;
let mut t_437: Arc<String>;
let mut r_463: Arc<String>;
t_430 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26();
t_431 = k_strata_kernel_debug_str_366768f8(v_428);
t_432 = __nm_cat(t_430, &*{t_431});
t_433 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c();
t_434 = __nm_cat(t_432, &*{t_433});
t_435 = k_strata_kernel_debug_types_UiElement_3d9adec9(v_429);
t_436 = __nm_cat(t_434, &*{t_435});
t_437 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_436, &*{t_437});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o57(mut v_438: Arc<String>) -> Arc<String> {
let mut t_439: Arc<String>;
let mut t_440: Arc<String>;
let mut t_441: Arc<String>;
let mut t_442: Arc<String>;
let mut r_463: Arc<String>;
t_439 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba();
t_440 = k_strata_kernel_debug_str_366768f8(v_438);
t_441 = __nm_cat(t_439, &*{t_440});
t_442 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_441, &*{t_442});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o58(mut v_443: Tstrata_types_HoldRule) -> Arc<String> {
let mut t_444: Arc<String>;
let mut t_445: Arc<String>;
let mut t_446: Arc<String>;
let mut t_447: Arc<String>;
let mut r_463: Arc<String>;
t_444 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c();
t_445 = k_strata_kernel_debug_types_HoldRule_9ea90503(v_443);
t_446 = __nm_cat(t_444, &*{t_445});
t_447 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_446, &*{t_447});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o59(mut v_448: Tstrata_types_HoldRuleId) -> Arc<String> {
let mut t_449: Arc<String>;
let mut t_450: Arc<String>;
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut r_463: Arc<String>;
t_449 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873();
t_450 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(v_448);
t_451 = __nm_cat(t_449, &*{t_450});
t_452 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_451, &*{t_452});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o60(mut v_453: Tstrata_types_SeparationDef) -> Arc<String> {
let mut t_454: Arc<String>;
let mut t_455: Arc<String>;
let mut t_456: Arc<String>;
let mut t_457: Arc<String>;
let mut r_463: Arc<String>;
t_454 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a();
t_455 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2(v_453);
t_456 = __nm_cat(t_454, &*{t_455});
t_457 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_456, &*{t_457});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o61(mut v_458: Tstrata_types_SeparationId) -> Arc<String> {
let mut t_459: Arc<String>;
let mut t_460: Arc<String>;
let mut t_461: Arc<String>;
let mut t_462: Arc<String>;
let mut r_463: Arc<String>;
t_459 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129();
t_460 = k_strata_kernel_debug_types_SeparationId_99a171d6(v_458);
t_461 = __nm_cat(t_459, &*{t_460});
t_462 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_461, &*{t_462});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0(mut a0: Tstrata_types_SchemaVersion) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39__nm_init() -> Arc<String> {
return Arc::new(String::from("SchemaVersion("));
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39() -> Arc<String> { __nm_konst(369132917461707438u64, "k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39", k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39__nm_init) }

fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf() -> Arc<String> { __nm_konst(10064464687434022156u64, "k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf", k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf__nm_init) }

pub fn k_strata_kernel_debug_types_SegmentId_1f999f9a(mut a0: Tstrata_types_SegmentId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SegmentId_1f999f9a_k33271980();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SegmentId_1f999f9a_kbfa9072f();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SegmentId_1f999f9a_k33271980__nm_init() -> Arc<String> {
return Arc::new(String::from("SegmentId("));
}

pub fn k_strata_kernel_debug_types_SegmentId_1f999f9a_k33271980() -> Arc<String> { __nm_konst(14597519634180092500u64, "k_strata_kernel_debug_types_SegmentId_1f999f9a_k33271980", k_strata_kernel_debug_types_SegmentId_1f999f9a_k33271980__nm_init) }

fn k_strata_kernel_debug_types_SegmentId_1f999f9a_kbfa9072f__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SegmentId_1f999f9a_kbfa9072f() -> Arc<String> { __nm_konst(12782177990641546819u64, "k_strata_kernel_debug_types_SegmentId_1f999f9a_kbfa9072f", k_strata_kernel_debug_types_SegmentId_1f999f9a_kbfa9072f__nm_init) }

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a(mut a0: Tstrata_types_SendRecipient) -> Arc<String> {
let mut r_15: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_SendRecipient_334b777a_kd34f33db();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635();
r_15 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
let mut v_5: Tstrata_types_EmailAddress;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_SendRecipient_334b777a_k1976aaf8();
t_7 = k_strata_kernel_debug_types_EmailAddress_6feb5f07(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635();
r_15 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
let mut v_10: Tstrata_types_SegmentId;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_SendRecipient_334b777a_kd73e1464();
t_12 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635();
r_15 = __nm_cat(t_13, &*{t_14});
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_debug_types_SendRecipient_334b777a_k1976aaf8__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Address { ")), &*{Arc::new(String::from("address: "))});
}

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a_k1976aaf8() -> Arc<String> { __nm_konst(8164282674697696906u64, "k_strata_kernel_debug_types_SendRecipient_334b777a_k1976aaf8", k_strata_kernel_debug_types_SendRecipient_334b777a_k1976aaf8__nm_init) }

fn k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635() -> Arc<String> { __nm_konst(17207468885483191678u64, "k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635", k_strata_kernel_debug_types_SendRecipient_334b777a_k1be7c635__nm_init) }

fn k_strata_kernel_debug_types_SendRecipient_334b777a_kd34f33db__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Principal { ")), &*{Arc::new(String::from("principal: "))});
}

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a_kd34f33db() -> Arc<String> { __nm_konst(13449202817533665487u64, "k_strata_kernel_debug_types_SendRecipient_334b777a_kd34f33db", k_strata_kernel_debug_types_SendRecipient_334b777a_kd34f33db__nm_init) }

fn k_strata_kernel_debug_types_SendRecipient_334b777a_kd73e1464__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Segment { ")), &*{Arc::new(String::from("segment: "))});
}

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a_kd73e1464() -> Arc<String> { __nm_konst(1522459779798224417u64, "k_strata_kernel_debug_types_SendRecipient_334b777a_kd73e1464", k_strata_kernel_debug_types_SendRecipient_334b777a_kd73e1464__nm_init) }

pub fn k_strata_kernel_debug_types_SendReference_b39c75a5(mut a0: Tstrata_types_SendReference) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SendReference_b39c75a5_k5751d35e();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SendReference_b39c75a5_k56f5b792();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SendReference_b39c75a5_k56f5b792__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SendReference_b39c75a5_k56f5b792() -> Arc<String> { __nm_konst(3535540874031338874u64, "k_strata_kernel_debug_types_SendReference_b39c75a5_k56f5b792", k_strata_kernel_debug_types_SendReference_b39c75a5_k56f5b792__nm_init) }

fn k_strata_kernel_debug_types_SendReference_b39c75a5_k5751d35e__nm_init() -> Arc<String> {
return Arc::new(String::from("SendReference("));
}

pub fn k_strata_kernel_debug_types_SendReference_b39c75a5_k5751d35e() -> Arc<String> { __nm_konst(3365324173915896515u64, "k_strata_kernel_debug_types_SendReference_b39c75a5_k5751d35e", k_strata_kernel_debug_types_SendReference_b39c75a5_k5751d35e__nm_init) }

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2(mut a0: Tstrata_types_SeparationDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_0 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008();
t_1 = k_strata_kernel_debug_types_SeparationId_99a171d6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_str_366768f8(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e();
return __nm_cat(t_18, &*{t_19});
}

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init() -> Arc<String> {
return Arc::new(String::from(", right: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357() -> Arc<String> { __nm_konst(16235022967547098475u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SeparationDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008() -> Arc<String> { __nm_konst(10691744906620848655u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e() -> Arc<String> { __nm_konst(7909333296885593195u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init() -> Arc<String> {
return Arc::new(String::from(", left_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971() -> Arc<String> { __nm_konst(16531522529303203536u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init() -> Arc<String> {
return Arc::new(String::from(", left: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d() -> Arc<String> { __nm_konst(14481889235209222375u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init() -> Arc<String> {
return Arc::new(String::from(", right_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f() -> Arc<String> { __nm_konst(1172148545429874967u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init) }

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6(mut a0: Tstrata_types_SeparationId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66() -> Arc<String> { __nm_konst(17631473073642684338u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66", k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init) }

fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init() -> Arc<String> {
return Arc::new(String::from("SeparationId("));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217() -> Arc<String> { __nm_konst(9288852649847127869u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217", k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init) }

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34(mut a0: Tstrata_types_SettingAllowed) -> Arc<String> {
let mut r_21: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b();
t_2 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_array_0944478f_u(t_2, v_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
let mut v_6: i64;
let mut v_7: i64;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77();
t_9 = k_strata_kernel_debug_i64_83d260ae(v_6);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_i64_83d260ae(v_7);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_14, &*{t_15});
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeId;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0();
t_18 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_16);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_19, &*{t_20});
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c__nm_init() -> Arc<String> {
return Arc::new(String::from(", max: "));
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c() -> Arc<String> { __nm_konst(17463069357923213297u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Range { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77() -> Arc<String> { __nm_konst(11060530020067529344u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f() -> Arc<String> { __nm_konst(11699892229674121503u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Closed { ")), &*{Arc::new(String::from("values: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b() -> Arc<String> { __nm_konst(11505063602516399710u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Reference { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0() -> Arc<String> { __nm_konst(650762590247109685u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0__nm_init) }

pub fn k_strata_kernel_debug_types_SettingDef_564e7757(mut a0: Tstrata_types_SettingDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_0 = k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa();
t_1 = k_strata_kernel_debug_types_SettingId_649eb2b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SettingType_73ec1b44(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_Value_e585e563(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<String> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_set_6944618d_u(t_17, a0.f_4);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<String> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>) };
t_23 = k_strata_kernel_debug_option_9177956c_u(t_22, a0.f_5);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<String> { k_strata_kernel_debug_types_ProductId_71c8f0df(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_option_a7394fce_u(t_27, a0.f_6);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_33 = k_strata_kernel_debug_option_efd61121_u(t_32, a0.f_7);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = k_strata_kernel_debug_types_SettingDef_564e7757_k59552913();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = { (Arc::new(move |_a0: Tstrata_types_SettingAllowed| -> Arc<String> { k_strata_kernel_debug_types_SettingAllowed_290c4c34(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>) };
t_38 = k_strata_kernel_debug_option_9fb543c1_u(t_37, a0.f_8);
t_39 = __nm_cat(t_36, &*{t_38});
t_40 = k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2();
return __nm_cat(t_39, &*{t_40});
}

fn k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19__nm_init() -> Arc<String> {
return Arc::new(String::from(", r#type: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19() -> Arc<String> { __nm_konst(8108762079257464769u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19", k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01() -> Arc<String> { __nm_konst(10186157285805536961u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01", k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2__nm_init() -> Arc<String> {
return Arc::new(String::from(", default: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2() -> Arc<String> { __nm_konst(2389677675667706710u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2", k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k59552913__nm_init() -> Arc<String> {
return Arc::new(String::from(", allowed: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k59552913() -> Arc<String> { __nm_konst(1222118854745646304u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k59552913", k_strata_kernel_debug_types_SettingDef_564e7757_k59552913__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428__nm_init() -> Arc<String> {
return Arc::new(String::from(", locked_by: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428() -> Arc<String> { __nm_konst(15069857073417173832u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428", k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b__nm_init() -> Arc<String> {
return Arc::new(String::from(", levels: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b() -> Arc<String> { __nm_konst(11836611063190089376u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b", k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SettingDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa() -> Arc<String> { __nm_konst(18374207139830100791u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa", k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69__nm_init() -> Arc<String> {
return Arc::new(String::from(", area: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69() -> Arc<String> { __nm_konst(11570795285079919441u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69", k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2() -> Arc<String> { __nm_konst(1546949441464266829u64, "k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2", k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03() -> Arc<String> { __nm_konst(10623411543016822417u64, "k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03", k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03__nm_init) }

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482(mut a0: Tstrata_types_SettingLevel) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Platform"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8() -> Arc<String> { __nm_konst(2972510395593404181u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8", k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36__nm_init() -> Arc<String> {
return Arc::new(String::from("Team"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36() -> Arc<String> { __nm_konst(4547093417949325994u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36", k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895__nm_init() -> Arc<String> {
return Arc::new(String::from("Person"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895() -> Arc<String> { __nm_konst(12341936666102360556u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895", k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255__nm_init() -> Arc<String> {
return Arc::new(String::from("Tenant"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255() -> Arc<String> { __nm_konst(12125226390679601633u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255", k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255__nm_init) }

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44(mut a0: Tstrata_types_SettingType) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6__nm_init() -> Arc<String> {
return Arc::new(String::from("SettingType("));
}

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6() -> Arc<String> { __nm_konst(13213618942553614656u64, "k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6", k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6__nm_init) }

fn k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0() -> Arc<String> { __nm_konst(4850108975681904478u64, "k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0", k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0__nm_init) }

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4(mut a0: Tstrata_types_StateRevision) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7() -> Arc<String> { __nm_konst(6812051879126834807u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7", k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init) }

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init() -> Arc<String> {
return Arc::new(String::from("StateRevision("));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f() -> Arc<String> { __nm_konst(11898151779782115178u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f", k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init) }

pub fn k_strata_kernel_debug_types_StepName_73f1fc0d(mut a0: Tstrata_types_StepName) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_StepName_73f1fc0d_k8d0f34f0();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StepName_73f1fc0d_k296f5135();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StepName_73f1fc0d_k296f5135__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StepName_73f1fc0d_k296f5135() -> Arc<String> { __nm_konst(8200935147271059695u64, "k_strata_kernel_debug_types_StepName_73f1fc0d_k296f5135", k_strata_kernel_debug_types_StepName_73f1fc0d_k296f5135__nm_init) }

fn k_strata_kernel_debug_types_StepName_73f1fc0d_k8d0f34f0__nm_init() -> Arc<String> {
return Arc::new(String::from("StepName("));
}

pub fn k_strata_kernel_debug_types_StepName_73f1fc0d_k8d0f34f0() -> Arc<String> { __nm_konst(7928956156194296471u64, "k_strata_kernel_debug_types_StepName_73f1fc0d_k8d0f34f0", k_strata_kernel_debug_types_StepName_73f1fc0d_k8d0f34f0__nm_init) }

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44(mut a0: Tstrata_types_StepRetry) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_0 = k_strata_kernel_debug_types_StepRetry_10d9ee44_kfc687e09();
t_1 = k_strata_kernel_debug_u32_b59a57a5(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StepRetry_10d9ee44_k1049d773();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<String> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_92a326a6_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_StepRetry_10d9ee44_k222b9b27();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<String> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<String>>) };
t_11 = k_strata_kernel_debug_option_92a326a6_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_debug_types_StepRetry_10d9ee44_k81d41880();
return __nm_cat(t_12, &*{t_13});
}

fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k1049d773__nm_init() -> Arc<String> {
return Arc::new(String::from(", first_delay: "));
}

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k1049d773() -> Arc<String> { __nm_konst(11396429727327802721u64, "k_strata_kernel_debug_types_StepRetry_10d9ee44_k1049d773", k_strata_kernel_debug_types_StepRetry_10d9ee44_k1049d773__nm_init) }

fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k222b9b27__nm_init() -> Arc<String> {
return Arc::new(String::from(", max_delay: "));
}

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k222b9b27() -> Arc<String> { __nm_konst(8549874054515386482u64, "k_strata_kernel_debug_types_StepRetry_10d9ee44_k222b9b27", k_strata_kernel_debug_types_StepRetry_10d9ee44_k222b9b27__nm_init) }

fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k81d41880__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44_k81d41880() -> Arc<String> { __nm_konst(7075141746810953578u64, "k_strata_kernel_debug_types_StepRetry_10d9ee44_k81d41880", k_strata_kernel_debug_types_StepRetry_10d9ee44_k81d41880__nm_init) }

fn k_strata_kernel_debug_types_StepRetry_10d9ee44_kfc687e09__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("StepRetry { ")), &*{Arc::new(String::from("attempts: "))});
}

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44_kfc687e09() -> Arc<String> { __nm_konst(17824816921168255872u64, "k_strata_kernel_debug_types_StepRetry_10d9ee44_kfc687e09", k_strata_kernel_debug_types_StepRetry_10d9ee44_kfc687e09__nm_init) }

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057(mut a0: Tstrata_types_StructuredBlocks) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9__nm_init() -> Arc<String> {
return Arc::new(String::from("StructuredBlocks("));
}

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9() -> Arc<String> { __nm_konst(2947202653663682072u64, "k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9", k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9__nm_init) }

fn k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be() -> Arc<String> { __nm_konst(13765224023573011791u64, "k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be", k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be__nm_init) }

pub fn k_strata_kernel_debug_types_TemplateId_ed03d4b6(mut a0: Tstrata_types_TemplateId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_TemplateId_ed03d4b6_k0aac31d3();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TemplateId_ed03d4b6_k66389eeb();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_TemplateId_ed03d4b6_k0aac31d3__nm_init() -> Arc<String> {
return Arc::new(String::from("TemplateId("));
}

pub fn k_strata_kernel_debug_types_TemplateId_ed03d4b6_k0aac31d3() -> Arc<String> { __nm_konst(17909817967227670867u64, "k_strata_kernel_debug_types_TemplateId_ed03d4b6_k0aac31d3", k_strata_kernel_debug_types_TemplateId_ed03d4b6_k0aac31d3__nm_init) }

fn k_strata_kernel_debug_types_TemplateId_ed03d4b6_k66389eeb__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_TemplateId_ed03d4b6_k66389eeb() -> Arc<String> { __nm_konst(10596252661400764056u64, "k_strata_kernel_debug_types_TemplateId_ed03d4b6_k66389eeb", k_strata_kernel_debug_types_TemplateId_ed03d4b6_k66389eeb__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee(mut a0: Tstrata_types_TenantOperationLeg) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578();
t_1 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Expr_8b7b0c49(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112() -> Arc<String> { __nm_konst(18346203236654997496u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationLeg { ")), &*{Arc::new(String::from("owner: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578() -> Arc<String> { __nm_konst(14401113848819017965u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9() -> Arc<String> { __nm_konst(8675522580853770814u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c__nm_init() -> Arc<String> {
return Arc::new(String::from(", amount: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c() -> Arc<String> { __nm_konst(7493641023756404783u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981() -> Arc<String> { __nm_konst(16369544717094592065u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981", k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2(mut a0: Tstrata_types_TenantOperationSubject) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_163660c2_k781f5be9();
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_163660c2_k45691b37();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_163660c2_k0fb22629();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_38f43224_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TenantOperatio_163660c2_kb3b083e4();
return __nm_cat(t_11, &*{t_12});
}

fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k0fb22629__nm_init() -> Arc<String> {
return Arc::new(String::from(", self_action: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k0fb22629() -> Arc<String> { __nm_konst(15573655346808136277u64, "k_strata_kernel_debug_types_TenantOperatio_163660c2_k0fb22629", k_strata_kernel_debug_types_TenantOperatio_163660c2_k0fb22629__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k45691b37__nm_init() -> Arc<String> {
return Arc::new(String::from(", input: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k45691b37() -> Arc<String> { __nm_konst(6979845919947309313u64, "k_strata_kernel_debug_types_TenantOperatio_163660c2_k45691b37", k_strata_kernel_debug_types_TenantOperatio_163660c2_k45691b37__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k781f5be9__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationSubject { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2_k781f5be9() -> Arc<String> { __nm_konst(4369412885413922181u64, "k_strata_kernel_debug_types_TenantOperatio_163660c2_k781f5be9", k_strata_kernel_debug_types_TenantOperatio_163660c2_k781f5be9__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_163660c2_kb3b083e4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2_kb3b083e4() -> Arc<String> { __nm_konst(1850126970812267788u64, "k_strata_kernel_debug_types_TenantOperatio_163660c2_kb3b083e4", k_strata_kernel_debug_types_TenantOperatio_163660c2_kb3b083e4__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53(mut a0: Tstrata_types_TenantOperationDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04();
t_1 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6d7a2f55(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_6462ce2f_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_TenantOperatio_641e3090(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_163660c2(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_4ee7440e_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_5e95271f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_array_8d4bb1d4_u(t_23, a0.f_5);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_29 = k_strata_kernel_debug_array_83cba083_u(t_28, a0.f_6);
t_30 = __nm_cat(t_27, &*{t_29});
t_31 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = { (Arc::new(move |_a0: Tstrata_types_AgentPolicy| -> Arc<String> { k_strata_kernel_debug_types_AgentPolicy_52f85771(_a0) }) as Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>) };
t_34 = k_strata_kernel_debug_option_cbf2c7e4_u(t_33, a0.f_7);
t_35 = __nm_cat(t_32, &*{t_34});
t_36 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66();
return __nm_cat(t_35, &*{t_36});
}

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd__nm_init() -> Arc<String> {
return Arc::new(String::from(", agent_policy: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd() -> Arc<String> { __nm_konst(7493643445345503104u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd", k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca__nm_init() -> Arc<String> {
return Arc::new(String::from(", subject: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca() -> Arc<String> { __nm_konst(7877574907998477495u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca", k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379__nm_init() -> Arc<String> {
return Arc::new(String::from(", steps: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379() -> Arc<String> { __nm_konst(17582209073506900497u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379", k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838__nm_init() -> Arc<String> {
return Arc::new(String::from(", invokers: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838() -> Arc<String> { __nm_konst(3474429838598530266u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04() -> Arc<String> { __nm_konst(2535441196753186482u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58__nm_init() -> Arc<String> {
return Arc::new(String::from(", inputs: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58() -> Arc<String> { __nm_konst(10764271078875681811u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8() -> Arc<String> { __nm_konst(1700214424738267089u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66() -> Arc<String> { __nm_konst(9853871573547509136u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe__nm_init() -> Arc<String> {
return Arc::new(String::from(", conditions: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe() -> Arc<String> { __nm_konst(1807489631039606481u64, "k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe", k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Arc<String> {
let mut r_10: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_10 = k_strata_kernel_debug_types_TenantOperatio_580c04e8_kb05b8c12();
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPoolName;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_TenantOperatio_580c04e8_k849e6d43();
t_2 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_5: Tstrata_types_Expr;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_TenantOperatio_580c04e8_k9ffd72aa();
t_7 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0();
r_10 = __nm_cat(t_8, &*{t_9});
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_k849e6d43__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Pool { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_k849e6d43() -> Arc<String> { __nm_konst(16116593685038667378u64, "k_strata_kernel_debug_types_TenantOperatio_580c04e8_k849e6d43", k_strata_kernel_debug_types_TenantOperatio_580c04e8_k849e6d43__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_k9ffd72aa__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Principal { ")), &*{Arc::new(String::from("principal: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_k9ffd72aa() -> Arc<String> { __nm_konst(13132665534351419561u64, "k_strata_kernel_debug_types_TenantOperatio_580c04e8_k9ffd72aa", k_strata_kernel_debug_types_TenantOperatio_580c04e8_k9ffd72aa__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_kb05b8c12__nm_init() -> Arc<String> {
return Arc::new(String::from("Invoker"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_kb05b8c12() -> Arc<String> { __nm_konst(15803425973525131666u64, "k_strata_kernel_debug_types_TenantOperatio_580c04e8_kb05b8c12", k_strata_kernel_debug_types_TenantOperatio_580c04e8_kb05b8c12__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0() -> Arc<String> { __nm_konst(5996002301062533544u64, "k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0", k_strata_kernel_debug_types_TenantOperatio_580c04e8_ke16fb8a0__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_5e95271f_k50475b97();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_5e95271f_k4868e888();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_Expr_8b7b0c49(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_5e95271f_k8f89d9cb();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_TenantOperatio_5e95271f_k382e558b();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_TenantOperatio_5e95271f_kcbda79da();
return __nm_cat(t_14, &*{t_15});
}

fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k382e558b__nm_init() -> Arc<String> {
return Arc::new(String::from(", message: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k382e558b() -> Arc<String> { __nm_konst(5971520345951851753u64, "k_strata_kernel_debug_types_TenantOperatio_5e95271f_k382e558b", k_strata_kernel_debug_types_TenantOperatio_5e95271f_k382e558b__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k4868e888__nm_init() -> Arc<String> {
return Arc::new(String::from(", expr: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k4868e888() -> Arc<String> { __nm_konst(18162678818695392691u64, "k_strata_kernel_debug_types_TenantOperatio_5e95271f_k4868e888", k_strata_kernel_debug_types_TenantOperatio_5e95271f_k4868e888__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k50475b97__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationCondition { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k50475b97() -> Arc<String> { __nm_konst(16599121205398301158u64, "k_strata_kernel_debug_types_TenantOperatio_5e95271f_k50475b97", k_strata_kernel_debug_types_TenantOperatio_5e95271f_k50475b97__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k8f89d9cb__nm_init() -> Arc<String> {
return Arc::new(String::from(", error: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_k8f89d9cb() -> Arc<String> { __nm_konst(4265811335227790940u64, "k_strata_kernel_debug_types_TenantOperatio_5e95271f_k8f89d9cb", k_strata_kernel_debug_types_TenantOperatio_5e95271f_k8f89d9cb__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_kcbda79da__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f_kcbda79da() -> Arc<String> { __nm_konst(15799226514166529939u64, "k_strata_kernel_debug_types_TenantOperatio_5e95271f_kcbda79da", k_strata_kernel_debug_types_TenantOperatio_5e95271f_kcbda79da__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_641e3090(mut a0: Tstrata_types_TenantOperationInvokers) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_641e3090_k2c3e9f4f();
t_1 = k_strata_kernel_debug_bool_a84b00b3(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_641e3090_kc68b5ec7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<String> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_set_9a013951_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_TenantOperatio_641e3090_k354e4104();
return __nm_cat(t_7, &*{t_8});
}

fn k_strata_kernel_debug_types_TenantOperatio_641e3090_k2c3e9f4f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationInvokers { ")), &*{Arc::new(String::from("signed_in: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_641e3090_k2c3e9f4f() -> Arc<String> { __nm_konst(5310596914515279530u64, "k_strata_kernel_debug_types_TenantOperatio_641e3090_k2c3e9f4f", k_strata_kernel_debug_types_TenantOperatio_641e3090_k2c3e9f4f__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_641e3090_k354e4104__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_641e3090_k354e4104() -> Arc<String> { __nm_konst(8999878069948032377u64, "k_strata_kernel_debug_types_TenantOperatio_641e3090_k354e4104", k_strata_kernel_debug_types_TenantOperatio_641e3090_k354e4104__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_641e3090_kc68b5ec7__nm_init() -> Arc<String> {
return Arc::new(String::from(", roles: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_641e3090_kc68b5ec7() -> Arc<String> { __nm_konst(1675636503208749538u64, "k_strata_kernel_debug_types_TenantOperatio_641e3090_kc68b5ec7", k_strata_kernel_debug_types_TenantOperatio_641e3090_kc68b5ec7__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
let mut r_215: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o0(v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_17: Arc<String>;
let mut v_18: Tstrata_types_ObjectTypeId;
let mut v_19: Tstrata_types_Expr;
let mut v_20: Tstd_Map_43abfc77;
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o1(v_17, v_18, v_19, v_20);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_39: Arc<String>;
let mut v_40: Tstrata_types_ObjectTypeId;
let mut v_41: Tstrata_types_Expr;
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o2(v_39, v_40, v_41);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_54: Arc<String>;
let mut v_55: Tstrata_types_TenantOperationPostingOwner;
let mut v_56: Tstrata_types_LedgerUnit;
let mut v_57: Tstd_Option_28e54c83;
let mut v_58: Tstrata_types_Expr;
let mut v_59: Arc<String>;
let mut v_60: Tstd_Option_28e54c83;
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
v_57 = __f3;
v_58 = __f4;
v_59 = __f5;
v_60 = __f6;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o3(v_54, v_55, v_56, v_57, v_58, v_59, v_60);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_91: Arc<String>;
let mut v_92: Arc<String>;
let mut v_93: Tstrata_types_Expr;
let mut v_94: Arc<String>;
v_91 = __f0;
v_92 = __f1;
v_93 = __f2;
v_94 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o4(v_91, v_92, v_93, v_94);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_111: Arc<String>;
let mut v_112: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_113: Arc<String>;
let mut v_114: Tstd_Option_28e54c83;
v_111 = __f0;
v_112 = __f1;
v_113 = __f2;
v_114 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o5(v_111, v_112, v_113, v_114);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_133: Arc<String>;
let mut v_134: Arc<String>;
let mut v_135: Tstrata_types_Expr;
let mut v_136: Arc<String>;
v_133 = __f0;
v_134 = __f1;
v_135 = __f2;
v_136 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o6(v_133, v_134, v_135, v_136);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_153: Arc<String>;
let mut v_154: Tstrata_types_ObjectTypeId;
let mut v_155: Tstrata_types_Expr;
let mut v_156: Arc<String>;
v_153 = __f0;
v_154 = __f1;
v_155 = __f2;
v_156 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o7(v_153, v_154, v_155, v_156);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_173: Arc<String>;
let mut v_174: Tstrata_types_BranchTest;
let mut v_175: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_176: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_173 = __f0;
v_174 = __f1;
v_175 = __f2;
v_176 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o8(v_173, v_174, v_175, v_176);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_195: Arc<String>;
let mut v_196: Tstrata_types_SettingId;
let mut v_197: Tstrata_types_OperationSettingLevel;
let mut v_198: Tstrata_types_Expr;
v_195 = __f0;
v_196 = __f1;
v_197 = __f2;
v_198 = __f3;
r_215 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o9(v_195, v_196, v_197, v_198);
}
_ => {
__nm_trap();
}
}
}
return r_215;
}

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b__nm_init() -> Arc<String> {
return Arc::new(String::from(", matched: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b() -> Arc<String> { __nm_konst(17425613258761177896u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", test: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5() -> Arc<String> { __nm_konst(18300780214053646208u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177__nm_init() -> Arc<String> {
return Arc::new(String::from(", legs: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177() -> Arc<String> { __nm_konst(13094424397767962531u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PostLedgerTransaction { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34() -> Arc<String> { __nm_konst(5755384522911555605u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ReverseLedger { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c() -> Arc<String> { __nm_konst(10489201184526482867u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9__nm_init() -> Arc<String> {
return Arc::new(String::from(", value: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9() -> Arc<String> { __nm_konst(2700126206014234589u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7__nm_init() -> Arc<String> {
return Arc::new(String::from(", posting: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7() -> Arc<String> { __nm_konst(13774391793861177764u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04__nm_init() -> Arc<String> {
return Arc::new(String::from(", unmatched: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04() -> Arc<String> { __nm_konst(2965610688222024526u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ReverseLedgerTransaction { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643() -> Arc<String> { __nm_konst(2529869391752397804u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b__nm_init() -> Arc<String> {
return Arc::new(String::from(", reference: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b() -> Arc<String> { __nm_konst(15013190265395213125u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb__nm_init() -> Arc<String> {
return Arc::new(String::from(", error: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb() -> Arc<String> { __nm_konst(1889069738433981119u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UpdateRecord { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5() -> Arc<String> { __nm_konst(4868340395004902111u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PostLedger { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275() -> Arc<String> { __nm_konst(15542012396446508404u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99() -> Arc<String> { __nm_konst(378279335846702130u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c__nm_init() -> Arc<String> {
return Arc::new(String::from(", record: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c() -> Arc<String> { __nm_konst(7608480049356548252u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031__nm_init() -> Arc<String> {
return Arc::new(String::from(", predicate: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031() -> Arc<String> { __nm_konst(8727741076238762665u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce__nm_init() -> Arc<String> {
return Arc::new(String::from(", object: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce() -> Arc<String> { __nm_konst(12907822143630349827u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CreateRecord { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196() -> Arc<String> { __nm_konst(13469192653614513525u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee__nm_init() -> Arc<String> {
return Arc::new(String::from(", setting: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee() -> Arc<String> { __nm_konst(8503435760822204766u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Branch { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00() -> Arc<String> { __nm_konst(17056923785906947068u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("FindRecord { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20() -> Arc<String> { __nm_konst(10852267348051890979u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b() -> Arc<String> { __nm_konst(5656438634829166820u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f__nm_init() -> Arc<String> {
return Arc::new(String::from(", transaction: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f() -> Arc<String> { __nm_konst(9154012697435744576u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6__nm_init() -> Arc<String> {
return Arc::new(String::from(", level: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6() -> Arc<String> { __nm_konst(7362687297719575228u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f() -> Arc<String> { __nm_konst(15526966968611667621u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44__nm_init() -> Arc<String> {
return Arc::new(String::from(", reason: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44() -> Arc<String> { __nm_konst(8510469393546834796u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("WriteSetting { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18() -> Arc<String> { __nm_konst(14012862602671243589u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd__nm_init() -> Arc<String> {
return Arc::new(String::from(", amount: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd() -> Arc<String> { __nm_konst(2618014479194773544u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DeleteRecord { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5() -> Arc<String> { __nm_konst(18390122682665516971u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd() -> Arc<String> { __nm_konst(10322652637206802511u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d__nm_init() -> Arc<String> {
return Arc::new(String::from(", owner: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d() -> Arc<String> { __nm_konst(17982821477853859471u64, "k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d", k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o0(mut v_0: Arc<String>, mut v_1: Tstrata_types_ObjectTypeId, mut v_2: Tstd_Map_43abfc77) -> Arc<String> {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut r_215: Arc<String>;
t_3 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196();
t_4 = k_strata_kernel_debug_str_366768f8(v_0);
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_1);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_map_dd8188b6_u(t_12, t_13, v_2);
t_15 = __nm_cat(t_11, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_15, &*{t_16});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o1(mut v_17: Arc<String>, mut v_18: Tstrata_types_ObjectTypeId, mut v_19: Tstrata_types_Expr, mut v_20: Tstd_Map_43abfc77) -> Arc<String> {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut r_215: Arc<String>;
t_21 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5();
t_22 = k_strata_kernel_debug_str_366768f8(v_17);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_18);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_19);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_36 = k_strata_kernel_debug_map_dd8188b6_u(t_34, t_35, v_20);
t_37 = __nm_cat(t_33, &*{t_36});
t_38 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_37, &*{t_38});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o2(mut v_39: Arc<String>, mut v_40: Tstrata_types_ObjectTypeId, mut v_41: Tstrata_types_Expr) -> Arc<String> {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut r_215: Arc<String>;
t_42 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5();
t_43 = k_strata_kernel_debug_str_366768f8(v_39);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_40);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_41);
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_52, &*{t_53});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o3(mut v_54: Arc<String>, mut v_55: Tstrata_types_TenantOperationPostingOwner, mut v_56: Tstrata_types_LedgerUnit, mut v_57: Tstd_Option_28e54c83, mut v_58: Tstrata_types_Expr, mut v_59: Arc<String>, mut v_60: Tstd_Option_28e54c83) -> Arc<String> {
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut r_215: Arc<String>;
t_61 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275();
t_62 = k_strata_kernel_debug_str_366768f8(v_54);
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(v_55);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_56);
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_75 = k_strata_kernel_debug_option_1f5f57a2_u(t_74, v_57);
t_76 = __nm_cat(t_73, &*{t_75});
t_77 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_58);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_debug_str_366768f8(v_59);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_88 = k_strata_kernel_debug_option_1f5f57a2_u(t_87, v_60);
t_89 = __nm_cat(t_86, &*{t_88});
t_90 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_89, &*{t_90});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o4(mut v_91: Arc<String>, mut v_92: Arc<String>, mut v_93: Tstrata_types_Expr, mut v_94: Arc<String>) -> Arc<String> {
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut r_215: Arc<String>;
t_95 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c();
t_96 = k_strata_kernel_debug_str_366768f8(v_91);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_debug_str_366768f8(v_92);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_93);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_debug_str_366768f8(v_94);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_109, &*{t_110});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o5(mut v_111: Arc<String>, mut v_112: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut v_113: Arc<String>, mut v_114: Tstd_Option_28e54c83) -> Arc<String> {
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut r_215: Arc<String>;
t_115 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34();
t_116 = k_strata_kernel_debug_str_366768f8(v_111);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_11a47cee(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>) };
t_121 = k_strata_kernel_debug_array_0976565c_u(t_120, v_112);
t_122 = __nm_cat(t_119, &*{t_121});
t_123 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_str_366768f8(v_113);
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_130 = k_strata_kernel_debug_option_1f5f57a2_u(t_129, v_114);
t_131 = __nm_cat(t_128, &*{t_130});
t_132 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_131, &*{t_132});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o6(mut v_133: Arc<String>, mut v_134: Arc<String>, mut v_135: Tstrata_types_Expr, mut v_136: Arc<String>) -> Arc<String> {
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut r_215: Arc<String>;
t_137 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643();
t_138 = k_strata_kernel_debug_str_366768f8(v_133);
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = k_strata_kernel_debug_str_366768f8(v_134);
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_135);
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_debug_str_366768f8(v_136);
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_151, &*{t_152});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o7(mut v_153: Arc<String>, mut v_154: Tstrata_types_ObjectTypeId, mut v_155: Tstrata_types_Expr, mut v_156: Arc<String>) -> Arc<String> {
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut r_215: Arc<String>;
t_157 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20();
t_158 = k_strata_kernel_debug_str_366768f8(v_153);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_154);
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031();
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_155);
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb();
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_kernel_debug_str_366768f8(v_156);
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_171, &*{t_172});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o8(mut v_173: Arc<String>, mut v_174: Tstrata_types_BranchTest, mut v_175: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut v_176: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<String> {
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut r_215: Arc<String>;
t_177 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00();
t_178 = k_strata_kernel_debug_str_366768f8(v_173);
t_179 = __nm_cat(t_177, &*{t_178});
t_180 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_debug_types_BranchTest_e9c46891(v_174);
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_187 = k_strata_kernel_debug_array_83cba083_u(t_186, v_175);
t_188 = __nm_cat(t_185, &*{t_187});
t_189 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_192 = k_strata_kernel_debug_array_83cba083_u(t_191, v_176);
t_193 = __nm_cat(t_190, &*{t_192});
t_194 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_193, &*{t_194});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_o9(mut v_195: Arc<String>, mut v_196: Tstrata_types_SettingId, mut v_197: Tstrata_types_OperationSettingLevel, mut v_198: Tstrata_types_Expr) -> Arc<String> {
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut r_215: Arc<String>;
t_199 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18();
t_200 = k_strata_kernel_debug_str_366768f8(v_195);
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_196);
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6();
t_207 = __nm_cat(t_205, &*{t_206});
t_208 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5(v_197);
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9();
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_198);
t_213 = __nm_cat(t_211, &*{t_212});
t_214 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_213, &*{t_214});
return r_215;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k01dd07ea();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k354b4ed1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_FieldType_1c54dfc2(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k15d3a892();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_bool_a84b00b3(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k32755580();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_efd61121_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k65798594();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k01dd07ea__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TenantOperationInput { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k01dd07ea() -> Arc<String> { __nm_konst(7671772876546115268u64, "k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k01dd07ea", k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k01dd07ea__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k15d3a892__nm_init() -> Arc<String> {
return Arc::new(String::from(", required: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k15d3a892() -> Arc<String> { __nm_konst(1724638004290018296u64, "k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k15d3a892", k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k15d3a892__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k32755580__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k32755580() -> Arc<String> { __nm_konst(11269195861498874150u64, "k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k32755580", k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k32755580__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k354b4ed1__nm_init() -> Arc<String> {
return Arc::new(String::from(", ty: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k354b4ed1() -> Arc<String> { __nm_konst(2768498246064252246u64, "k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k354b4ed1", k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k354b4ed1__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k65798594__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k65798594() -> Arc<String> { __nm_konst(18271023500026930806u64, "k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k65798594", k_strata_kernel_debug_types_TenantOperatio_6d7a2f55_k65798594__nm_init) }

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14(mut a0: Tstrata_types_TokenDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_Expression_c139f414(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TokenDecl { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c() -> Arc<String> { __nm_konst(6079518616009344765u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c", k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989__nm_init() -> Arc<String> {
return Arc::new(String::from(", fallback: "));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989() -> Arc<String> { __nm_konst(6615411081345734983u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989", k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477() -> Arc<String> { __nm_konst(16806005383183487766u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477", k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expression: "));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e() -> Arc<String> { __nm_konst(17896101244483615634u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e", k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e__nm_init) }

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036(mut a0: Tstrata_types_TriggerDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(u8) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_0 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k4bde56ff();
t_1 = k_strata_kernel_debug_types_TriggerId_d22de928(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TriggerDef_b83d4036_kb2a48c97();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_TriggerEvent_7e65f315(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k49645d25();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k91fdfbaf();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_WorkflowId_c309540a(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k8cfb6f67();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: u8| -> Arc<String> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_a85a9e3a_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k424a31c2();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<String> { k_strata_kernel_debug_types_PrincipalId_14653677(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_0a0063dc_u(t_23, a0.f_5);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k9bec98e2();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<String> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>) };
t_29 = k_strata_kernel_debug_option_44252ed0_u(t_28, a0.f_6);
t_30 = __nm_cat(t_27, &*{t_29});
t_31 = k_strata_kernel_debug_types_TriggerDef_b83d4036_k2f008801();
return __nm_cat(t_30, &*{t_31});
}

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k2f008801__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k2f008801() -> Arc<String> { __nm_konst(12075866965041607457u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k2f008801", k_strata_kernel_debug_types_TriggerDef_b83d4036_k2f008801__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k424a31c2__nm_init() -> Arc<String> {
return Arc::new(String::from(", defined_by: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k424a31c2() -> Arc<String> { __nm_konst(2895757799845232711u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k424a31c2", k_strata_kernel_debug_types_TriggerDef_b83d4036_k424a31c2__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k49645d25__nm_init() -> Arc<String> {
return Arc::new(String::from(", condition: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k49645d25() -> Arc<String> { __nm_konst(14361204965689137902u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k49645d25", k_strata_kernel_debug_types_TriggerDef_b83d4036_k49645d25__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k4bde56ff__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TriggerDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k4bde56ff() -> Arc<String> { __nm_konst(4146815477082178633u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k4bde56ff", k_strata_kernel_debug_types_TriggerDef_b83d4036_k4bde56ff__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k8cfb6f67__nm_init() -> Arc<String> {
return Arc::new(String::from(", paused: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k8cfb6f67() -> Arc<String> { __nm_konst(14779974040529664852u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k8cfb6f67", k_strata_kernel_debug_types_TriggerDef_b83d4036_k8cfb6f67__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k91fdfbaf__nm_init() -> Arc<String> {
return Arc::new(String::from(", automation: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k91fdfbaf() -> Arc<String> { __nm_konst(2544739135772128772u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k91fdfbaf", k_strata_kernel_debug_types_TriggerDef_b83d4036_k91fdfbaf__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k9bec98e2__nm_init() -> Arc<String> {
return Arc::new(String::from(", defined_at: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_k9bec98e2() -> Arc<String> { __nm_konst(335642799938828302u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_k9bec98e2", k_strata_kernel_debug_types_TriggerDef_b83d4036_k9bec98e2__nm_init) }

fn k_strata_kernel_debug_types_TriggerDef_b83d4036_kb2a48c97__nm_init() -> Arc<String> {
return Arc::new(String::from(", on: "));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036_kb2a48c97() -> Arc<String> { __nm_konst(16324669839621791628u64, "k_strata_kernel_debug_types_TriggerDef_b83d4036_kb2a48c97", k_strata_kernel_debug_types_TriggerDef_b83d4036_kb2a48c97__nm_init) }

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315(mut a0: Tstrata_types_TriggerEvent) -> Arc<String> {
let mut r_56: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k9fc62621();
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut v_6: Tstd_Option_ac72a09a;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_5 = __f0;
v_6 = __f1;
t_7 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k6a238f54();
t_8 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_5);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k3688c332();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_13 = k_strata_kernel_debug_option_efd61121_u(t_12, v_6);
t_14 = __nm_cat(t_11, &*{t_13});
t_15 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_14, &*{t_15});
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeId;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k646519be();
t_18 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_16);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_19, &*{t_20});
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
let mut v_21: Tstrata_types_SegmentId;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
v_21 = __f0;
t_22 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_kd29389d0();
t_23 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_21);
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_24, &*{t_25});
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
let mut v_26: Tstrata_types_SegmentId;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
v_26 = __f0;
t_27 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k8ecdef0c();
t_28 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_26);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_29, &*{t_30});
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
let mut v_31: Tstrata_types_LedgerUnit;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
v_31 = __f0;
t_32 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k7260a1f5();
t_33 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_31);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_34, &*{t_35});
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
let mut v_36: Tstrata_types_SettingId;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
v_36 = __f0;
t_37 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_kac0d0661();
t_38 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_36);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_39, &*{t_40});
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
let mut v_41: Tstrata_types_ScheduleId;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_41 = __f0;
t_42 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k784c495e();
t_43 = k_strata_kernel_debug_types_ScheduleId_b90990ac(v_41);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_44, &*{t_45});
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
let mut v_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
v_46 = __f0;
t_47 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k96933542();
t_48 = k_strata_kernel_debug_str_366768f8(v_46);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_49, &*{t_50});
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
let mut v_51: Tstrata_types_EventKind;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
v_51 = __f0;
t_52 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_ke03883ee();
t_53 = k_strata_kernel_debug_types_EventKind_ddddf822(v_51);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58();
r_56 = __nm_cat(t_54, &*{t_55});
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k3688c332__nm_init() -> Arc<String> {
return Arc::new(String::from(", transition: "));
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k3688c332() -> Arc<String> { __nm_konst(15566073737248355087u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k3688c332", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k3688c332__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58() -> Arc<String> { __nm_konst(15164425262271841628u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k44c10b58__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k646519be__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RecordDeleted { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k646519be() -> Arc<String> { __nm_konst(5718411679379901478u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k646519be", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k646519be__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k6a238f54__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RecordUpdated { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k6a238f54() -> Arc<String> { __nm_konst(4064240246908842494u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k6a238f54", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k6a238f54__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k7260a1f5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerPosted { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k7260a1f5() -> Arc<String> { __nm_konst(7448812222137881299u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k7260a1f5", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k7260a1f5__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k784c495e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ScheduleDue { ")), &*{Arc::new(String::from("schedule: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k784c495e() -> Arc<String> { __nm_konst(8883538817163410087u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k784c495e", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k784c495e__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k8ecdef0c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SegmentExited { ")), &*{Arc::new(String::from("segment: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k8ecdef0c() -> Arc<String> { __nm_konst(7992323333476134235u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k8ecdef0c", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k8ecdef0c__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k96933542__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("InboundWebhook { ")), &*{Arc::new(String::from("endpoint: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k96933542() -> Arc<String> { __nm_konst(368813619485562047u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k96933542", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k96933542__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k9fc62621__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RecordCreated { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_k9fc62621() -> Arc<String> { __nm_konst(13086098007409512929u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_k9fc62621", k_strata_kernel_debug_types_TriggerEvent_7e65f315_k9fc62621__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_kac0d0661__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SettingChanged { ")), &*{Arc::new(String::from("setting: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_kac0d0661() -> Arc<String> { __nm_konst(14283768992174726614u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_kac0d0661", k_strata_kernel_debug_types_TriggerEvent_7e65f315_kac0d0661__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_kd29389d0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SegmentEntered { ")), &*{Arc::new(String::from("segment: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_kd29389d0() -> Arc<String> { __nm_konst(16745571976914282670u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_kd29389d0", k_strata_kernel_debug_types_TriggerEvent_7e65f315_kd29389d0__nm_init) }

fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_ke03883ee__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DeclaredEvent { ")), &*{Arc::new(String::from("kind: "))});
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315_ke03883ee() -> Arc<String> { __nm_konst(1151662073029450884u64, "k_strata_kernel_debug_types_TriggerEvent_7e65f315_ke03883ee", k_strata_kernel_debug_types_TriggerEvent_7e65f315_ke03883ee__nm_init) }

pub fn k_strata_kernel_debug_types_TriggerId_d22de928(mut a0: Tstrata_types_TriggerId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_TriggerId_d22de928_k2ea8e393();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TriggerId_d22de928_k3df175ac();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_TriggerId_d22de928_k2ea8e393__nm_init() -> Arc<String> {
return Arc::new(String::from("TriggerId("));
}

pub fn k_strata_kernel_debug_types_TriggerId_d22de928_k2ea8e393() -> Arc<String> { __nm_konst(5188351858547281084u64, "k_strata_kernel_debug_types_TriggerId_d22de928_k2ea8e393", k_strata_kernel_debug_types_TriggerId_d22de928_k2ea8e393__nm_init) }

fn k_strata_kernel_debug_types_TriggerId_d22de928_k3df175ac__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_TriggerId_d22de928_k3df175ac() -> Arc<String> { __nm_konst(12317960477272374024u64, "k_strata_kernel_debug_types_TriggerId_d22de928_k3df175ac", k_strata_kernel_debug_types_TriggerId_d22de928_k3df175ac__nm_init) }

pub fn k_strata_kernel_debug_types_UiAction_503ccc76(mut a0: Tstrata_types_UiAction) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_efd61121_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_efd61121_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_map_5a23b334_u(t_23, t_24, a0.f_5);
t_26 = __nm_cat(t_22, &*{t_25});
t_27 = k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_30 = k_strata_kernel_debug_option_efd61121_u(t_29, a0.f_6);
t_31 = __nm_cat(t_28, &*{t_30});
t_32 = k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_UiOutcome_22e4217a(a0.f_7);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(a0.f_8);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = { (Arc::new(move |_a0: Tstrata_types_UiWhenRefused| -> Arc<String> { k_strata_kernel_debug_types_UiWhenRefused_046b46d0(_a0) }) as Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>) };
t_43 = k_strata_kernel_debug_option_150f0175_u(t_42, a0.f_9);
t_44 = __nm_cat(t_41, &*{t_43});
t_45 = k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864();
return __nm_cat(t_44, &*{t_45});
}

fn k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978() -> Arc<String> { __nm_konst(7564980318542631822u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978", k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_error: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c() -> Arc<String> { __nm_konst(7925083350462650728u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c", k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_success: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea() -> Arc<String> { __nm_konst(17024553727345724219u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea", k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e__nm_init() -> Arc<String> {
return Arc::new(String::from(", arguments: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e() -> Arc<String> { __nm_konst(15923252305008320172u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e", k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20__nm_init() -> Arc<String> {
return Arc::new(String::from(", form: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20() -> Arc<String> { __nm_konst(7443349241698102389u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20", k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864() -> Arc<String> { __nm_konst(3324899553241414720u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864", k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8__nm_init() -> Arc<String> {
return Arc::new(String::from(", when_refused: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8() -> Arc<String> { __nm_konst(7640912009097416396u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8", k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb__nm_init() -> Arc<String> {
return Arc::new(String::from(", row: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb() -> Arc<String> { __nm_konst(5101454574903080689u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb", k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d__nm_init() -> Arc<String> {
return Arc::new(String::from(", operation: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d() -> Arc<String> { __nm_konst(1478698011617721356u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d", k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiAction { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3() -> Arc<String> { __nm_konst(3498829468234711872u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3", k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f__nm_init() -> Arc<String> {
return Arc::new(String::from(", confirm: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f() -> Arc<String> { __nm_konst(10572384592363608846u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f", k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f__nm_init) }

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b(mut a0: Tstrata_types_UiAuth) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9();
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f__nm_init() -> Arc<String> {
return Arc::new(String::from("Session"));
}

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f() -> Arc<String> { __nm_konst(7956292505846148849u64, "k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f", k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f__nm_init) }

fn k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9__nm_init() -> Arc<String> {
return Arc::new(String::from("Anyone"));
}

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9() -> Arc<String> { __nm_konst(7700159714613465808u64, "k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9", k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9__nm_init) }

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781(mut a0: Tstrata_types_UiControl) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c();
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7();
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad();
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760();
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79();
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff();
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3();
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760__nm_init() -> Arc<String> {
return Arc::new(String::from("Checkbox"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760() -> Arc<String> { __nm_konst(16373446386235718451u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760", k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3__nm_init() -> Arc<String> {
return Arc::new(String::from("Date"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3() -> Arc<String> { __nm_konst(8077864831431065902u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3", k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7__nm_init() -> Arc<String> {
return Arc::new(String::from("Textarea"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7() -> Arc<String> { __nm_konst(11874297113293938989u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7", k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79__nm_init() -> Arc<String> {
return Arc::new(String::from("Select"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79() -> Arc<String> { __nm_konst(6404223483779437106u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79", k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c__nm_init() -> Arc<String> {
return Arc::new(String::from("Text"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c() -> Arc<String> { __nm_konst(17979899628992723399u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c", k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080__nm_init() -> Arc<String> {
return Arc::new(String::from("Number"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080() -> Arc<String> { __nm_konst(5386778665542910978u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080", k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff__nm_init() -> Arc<String> {
return Arc::new(String::from("Radio"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff() -> Arc<String> { __nm_konst(7274082490573094779u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff", k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad__nm_init() -> Arc<String> {
return Arc::new(String::from("Password"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad() -> Arc<String> { __nm_konst(14117786438563632270u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad", k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad__nm_init) }

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9(mut a0: Tstrata_types_UiElement) -> Arc<String> {
let mut r_30: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_0: Tstrata_types_UiScreen;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd();
t_2 = k_strata_kernel_debug_types_UiScreen_b28a84f4(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_5: Tstrata_types_UiForm;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c();
t_7 = k_strata_kernel_debug_types_UiForm_737d8006(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_10: Tstrata_types_UiAction;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe();
t_12 = k_strata_kernel_debug_types_UiAction_503ccc76(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
let mut v_15: Tstrata_types_UiLiveBinding;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b();
t_17 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
let mut v_20: Tstrata_types_UiErrorMessage;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac();
t_22 = k_strata_kernel_debug_types_UiErrorMessage_453c381e(v_20);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
let mut v_25: Tstrata_types_UiPresentation;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa();
t_27 = k_strata_kernel_debug_types_UiPresentation_6785b2cb(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_28, &*{t_29});
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371() -> Arc<String> { __nm_konst(14106725448082875232u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371", k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac__nm_init() -> Arc<String> {
return Arc::new(String::from("ErrorMessage("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac() -> Arc<String> { __nm_konst(14285595023391551117u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac", k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b__nm_init() -> Arc<String> {
return Arc::new(String::from("LiveBinding("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b() -> Arc<String> { __nm_konst(9689328542429917231u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b", k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa__nm_init() -> Arc<String> {
return Arc::new(String::from("Presentation("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa() -> Arc<String> { __nm_konst(16995885117027353723u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa", k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe__nm_init() -> Arc<String> {
return Arc::new(String::from("Action("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe() -> Arc<String> { __nm_konst(3695116090336276055u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe", k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd__nm_init() -> Arc<String> {
return Arc::new(String::from("Screen("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd() -> Arc<String> { __nm_konst(10748481166477697396u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd", k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c__nm_init() -> Arc<String> {
return Arc::new(String::from("Form("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c() -> Arc<String> { __nm_konst(35675534024090590u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c", k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(mut a0: Tstrata_types_UiErrorDisplay) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52();
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80__nm_init() -> Arc<String> {
return Arc::new(String::from("Toast"));
}

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80() -> Arc<String> { __nm_konst(9408185693063881614u64, "k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80", k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80__nm_init) }

fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52__nm_init() -> Arc<String> {
return Arc::new(String::from("Inline"));
}

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52() -> Arc<String> { __nm_konst(2221537575034327635u64, "k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52", k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f(mut a0: Tstrata_types_UiErrorField) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00();
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5__nm_init() -> Arc<String> {
return Arc::new(String::from("Prefix"));
}

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5() -> Arc<String> { __nm_konst(11774273420725322197u64, "k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5", k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5__nm_init) }

fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00__nm_init() -> Arc<String> {
return Arc::new(String::from("Name"));
}

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00() -> Arc<String> { __nm_konst(12153995341544594759u64, "k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00", k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e(mut a0: Tstrata_types_UiErrorMessage) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0();
t_1 = k_strata_kernel_debug_types_UiErrorOn_e8348823(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_array_daa2c553_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_option_efd61121_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_UiErrorField| -> Arc<String> { k_strata_kernel_debug_types_UiErrorField_1669fe3f(_a0) }) as Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_0264567f_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_array_daa2c553_u(t_24, a0.f_5);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d();
return __nm_cat(t_26, &*{t_27});
}

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiErrorMessage { ")), &*{Arc::new(String::from("on: "))});
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0() -> Arc<String> { __nm_konst(5258530535238668456u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8__nm_init() -> Arc<String> {
return Arc::new(String::from(", fallback: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8() -> Arc<String> { __nm_konst(245600232846183371u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d() -> Arc<String> { __nm_konst(529323588478937925u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67() -> Arc<String> { __nm_konst(17940629373884097674u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d__nm_init() -> Arc<String> {
return Arc::new(String::from(", text: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d() -> Arc<String> { __nm_konst(15851648932392991381u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030__nm_init() -> Arc<String> {
return Arc::new(String::from(", applies_to: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030() -> Arc<String> { __nm_konst(15794760732916652183u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030", k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7__nm_init() -> Arc<String> {
return Arc::new(String::from(", kinds: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7() -> Arc<String> { __nm_konst(10967240147365812091u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7", k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823(mut a0: Tstrata_types_UiErrorOn) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04();
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e__nm_init() -> Arc<String> {
return Arc::new(String::from("Error"));
}

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e() -> Arc<String> { __nm_konst(2823352892394566776u64, "k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e", k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e__nm_init) }

fn k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04__nm_init() -> Arc<String> {
return Arc::new(String::from("Check"));
}

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04() -> Arc<String> { __nm_konst(7540501751411203158u64, "k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04", k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04__nm_init) }

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(mut a0: Tstrata_types_UiFieldDisplay) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_8: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a();
t_1 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_map_5a23b334(t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_8 = (&*(t_6))(t_7);
t_9 = k_strata_kernel_debug_option_68c0d443_u(t_8, a0.f_1);
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiFieldDisplay { ")), &*{Arc::new(String::from("display: "))});
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a() -> Arc<String> { __nm_konst(14506453125828099289u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a__nm_init) }

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68__nm_init() -> Arc<String> {
return Arc::new(String::from(", props: "));
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68() -> Arc<String> { __nm_konst(10828456979141817304u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68__nm_init) }

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e() -> Arc<String> { __nm_konst(8266778642851246448u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e__nm_init) }

pub fn k_strata_kernel_debug_types_UiField_55290d65(mut a0: Tstrata_types_UiField) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>;
let mut t_18: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(u8) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiField_55290d65_k380b9330();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiField_55290d65_kb166c206();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiField_55290d65_kb455808d();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiField_55290d65_k601cd088();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_UiControl_fd9ea781(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Arc<String> { k_strata_kernel_debug_types_UiOption_ff7218c7(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_array_2293952b(t_17);
t_19 = k_strata_kernel_debug_option_c21e8bb1_u(t_18, a0.f_4);
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: u8| -> Arc<String> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_a85a9e3a_u(t_23, a0.f_5);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_UiField_55290d65_kdaa89681();
return __nm_cat(t_25, &*{t_26});
}

fn k_strata_kernel_debug_types_UiField_55290d65_k380b9330__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiField { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_k380b9330() -> Arc<String> { __nm_konst(4298570049558580121u64, "k_strata_kernel_debug_types_UiField_55290d65_k380b9330", k_strata_kernel_debug_types_UiField_55290d65_k380b9330__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_k601cd088__nm_init() -> Arc<String> {
return Arc::new(String::from(", control: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_k601cd088() -> Arc<String> { __nm_konst(11172284850095570174u64, "k_strata_kernel_debug_types_UiField_55290d65_k601cd088", k_strata_kernel_debug_types_UiField_55290d65_k601cd088__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb166c206__nm_init() -> Arc<String> {
return Arc::new(String::from(", input: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb166c206() -> Arc<String> { __nm_konst(9098289689036460522u64, "k_strata_kernel_debug_types_UiField_55290d65_kb166c206", k_strata_kernel_debug_types_UiField_55290d65_kb166c206__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb455808d__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb455808d() -> Arc<String> { __nm_konst(10465136792129114089u64, "k_strata_kernel_debug_types_UiField_55290d65_kb455808d", k_strata_kernel_debug_types_UiField_55290d65_kb455808d__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", trim: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7() -> Arc<String> { __nm_konst(7924107436280613461u64, "k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7", k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kdaa89681__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kdaa89681() -> Arc<String> { __nm_konst(6706269409796458741u64, "k_strata_kernel_debug_types_UiField_55290d65_kdaa89681", k_strata_kernel_debug_types_UiField_55290d65_kdaa89681__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9__nm_init() -> Arc<String> {
return Arc::new(String::from(", options: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9() -> Arc<String> { __nm_konst(5180364246601060887u64, "k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9", k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9__nm_init) }

pub fn k_strata_kernel_debug_types_UiForm_737d8006(mut a0: Tstrata_types_UiForm) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_29: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiForm_737d8006_kf534956e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Arc<String> { k_strata_kernel_debug_types_UiField_55290d65(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_18f53501_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_UiOutcome_22e4217a(a0.f_4);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(a0.f_5);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_27 = k_strata_kernel_debug_map_5a23b334(t_26);
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_29 = (&*(t_27))(t_28);
t_30 = k_strata_kernel_debug_option_68c0d443_u(t_29, a0.f_6);
t_31 = __nm_cat(t_25, &*{t_30});
t_32 = k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402();
return __nm_cat(t_31, &*{t_32});
}

fn k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiForm { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016() -> Arc<String> { __nm_konst(14762559625054939080u64, "k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016", k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_success: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d() -> Arc<String> { __nm_konst(14749083609535788918u64, "k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d", k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402() -> Arc<String> { __nm_konst(1528060082300544879u64, "k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402", k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_error: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21() -> Arc<String> { __nm_konst(17317428353134861920u64, "k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21", k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26__nm_init() -> Arc<String> {
return Arc::new(String::from(", prefill: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26() -> Arc<String> { __nm_konst(12209671147512569293u64, "k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26", k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3__nm_init() -> Arc<String> {
return Arc::new(String::from(", submit_label: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3() -> Arc<String> { __nm_konst(4925061717634819899u64, "k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3", k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616() -> Arc<String> { __nm_konst(1977544553370350383u64, "k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616", k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kf534956e__nm_init() -> Arc<String> {
return Arc::new(String::from(", operation: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kf534956e() -> Arc<String> { __nm_konst(7102173741504199962u64, "k_strata_kernel_debug_types_UiForm_737d8006_kf534956e", k_strata_kernel_debug_types_UiForm_737d8006_kf534956e__nm_init) }

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010(mut a0: Tstrata_types_UiLiveBinding) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_daa2c553_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_bool_a84b00b3(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84__nm_init() -> Arc<String> {
return Arc::new(String::from(", kinds: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84() -> Arc<String> { __nm_konst(13490205022706269006u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiLiveBinding { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362() -> Arc<String> { __nm_konst(3402331489255110403u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd__nm_init() -> Arc<String> {
return Arc::new(String::from(", objects: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd() -> Arc<String> { __nm_konst(2813068914473387554u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044() -> Arc<String> { __nm_konst(17024387866293161518u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50__nm_init() -> Arc<String> {
return Arc::new(String::from(", event: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50() -> Arc<String> { __nm_konst(10288727319801149990u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50__nm_init) }

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(mut a0: Tstrata_types_UiLiveEvent) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb();
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb__nm_init() -> Arc<String> {
return Arc::new(String::from("Notice"));
}

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb() -> Arc<String> { __nm_konst(17527371340215477976u64, "k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb", k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb__nm_init) }

fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38__nm_init() -> Arc<String> {
return Arc::new(String::from("SessionEnded"));
}

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38() -> Arc<String> { __nm_konst(13501275155106773527u64, "k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38", k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38__nm_init) }

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7(mut a0: Tstrata_types_UiOption) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c() -> Arc<String> { __nm_konst(3648439838827500350u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c", k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c__nm_init) }

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30() -> Arc<String> { __nm_konst(18082233534534750464u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30", k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30__nm_init) }

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiOption { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38() -> Arc<String> { __nm_konst(14624252437058727565u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38", k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38__nm_init) }

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a(mut a0: Tstrata_types_UiOutcome) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_efd61121_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_option_efd61121_u(t_6, a0.f_1);
t_8 = __nm_cat(t_5, &*{t_7});
t_9 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34();
return __nm_cat(t_8, &*{t_9});
}

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697__nm_init() -> Arc<String> {
return Arc::new(String::from(", navigate: "));
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697() -> Arc<String> { __nm_konst(835916902506261728u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697", k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697__nm_init) }

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34() -> Arc<String> { __nm_konst(11360864960059904302u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34", k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34__nm_init) }

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiOutcome { ")), &*{Arc::new(String::from("toast: "))});
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f() -> Arc<String> { __nm_konst(13551007394937170556u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f", k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f__nm_init) }

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb(mut a0: Tstrata_types_UiPresentation) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207();
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_38f43224_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_UiFieldDisplay| -> Arc<String> { k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(_a0) }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>) };
t_12 = k_strata_kernel_debug_map_82f7c0fc_u(t_10, t_11, a0.f_2);
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3();
return __nm_cat(t_13, &*{t_14});
}

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3() -> Arc<String> { __nm_konst(7767757928917356761u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3", k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901() -> Arc<String> { __nm_konst(3071104381214295860u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901", k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiPresentation { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207() -> Arc<String> { __nm_konst(16004782798902210720u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207", k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e() -> Arc<String> { __nm_konst(6668384975032689937u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e", k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e__nm_init) }

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(mut a0: Tstrata_types_UiScreenKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d();
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a();
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf();
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de__nm_init() -> Arc<String> {
return Arc::new(String::from("Settings"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de() -> Arc<String> { __nm_konst(18112943916250445189u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d() -> Arc<String> { __nm_konst(5199073949272788263u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a__nm_init() -> Arc<String> {
return Arc::new(String::from("Detail"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a() -> Arc<String> { __nm_konst(6714382840414421977u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf__nm_init() -> Arc<String> {
return Arc::new(String::from("Editor"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf() -> Arc<String> { __nm_konst(9660915455421017103u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf__nm_init) }

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4(mut a0: Tstrata_types_UiScreen) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_0 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_ViewId_5cadff89(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_types_UiAuth_a202f85b(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_22 = k_strata_kernel_debug_array_daa2c553_u(t_21, a0.f_5);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809();
return __nm_cat(t_23, &*{t_24});
}

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799__nm_init() -> Arc<String> {
return Arc::new(String::from(", auth: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799() -> Arc<String> { __nm_konst(6264288904625836517u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799", k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiScreen { ")), &*{Arc::new(String::from("route: "))});
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29() -> Arc<String> { __nm_konst(10862081652226687243u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29", k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0__nm_init() -> Arc<String> {
return Arc::new(String::from(", query: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0() -> Arc<String> { __nm_konst(10143302151982873471u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0", k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250() -> Arc<String> { __nm_konst(4197032086939030008u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250", k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393__nm_init() -> Arc<String> {
return Arc::new(String::from(", kind: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393() -> Arc<String> { __nm_konst(7630577169907400523u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393", k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658__nm_init() -> Arc<String> {
return Arc::new(String::from(", view: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658() -> Arc<String> { __nm_konst(13536402067752957828u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658", k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809() -> Arc<String> { __nm_konst(14130630688728868037u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809", k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809__nm_init) }

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0(mut a0: Tstrata_types_UiWhenRefused) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e();
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9__nm_init() -> Arc<String> {
return Arc::new(String::from("Disable"));
}

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9() -> Arc<String> { __nm_konst(7873351424757646895u64, "k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9", k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9__nm_init) }

fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e__nm_init() -> Arc<String> {
return Arc::new(String::from("Hide"));
}

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e() -> Arc<String> { __nm_konst(16153577673923131435u64, "k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e", k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e__nm_init) }

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872(mut a0: Tstrata_types_UniqueDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_0 = k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104();
t_1 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_array_fa74faa7_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e();
return __nm_cat(t_11, &*{t_12});
}

fn k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e() -> Arc<String> { __nm_konst(17894567576523303014u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e", k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UniqueDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104() -> Arc<String> { __nm_konst(18405939499094005252u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104", k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b__nm_init() -> Arc<String> {
return Arc::new(String::from(", message: "));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b() -> Arc<String> { __nm_konst(11010068843433001825u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b", k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838() -> Arc<String> { __nm_konst(2431853995342861804u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838", k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838__nm_init) }

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b(mut a0: Tstrata_types_ViewDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_types_ViewDef_1d08191b_k11b81cf3();
t_1 = k_strata_kernel_debug_types_ViewId_5cadff89(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ViewDef_1d08191b_k9ebcf5b0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_ViewDef_1d08191b_k0eeb9f5e();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_ViewDef_1d08191b_k2918e728();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> Arc<String> { k_strata_kernel_debug_types_ViewSection_6f8b2256(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_map_f3ec8519_u(t_13, t_14, a0.f_3);
t_16 = __nm_cat(t_12, &*{t_15});
t_17 = k_strata_kernel_debug_types_ViewDef_1d08191b_k01f7cd2b();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_types_ViewDef_1d08191b_k01f7cd2b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b_k01f7cd2b() -> Arc<String> { __nm_konst(4383122408184552470u64, "k_strata_kernel_debug_types_ViewDef_1d08191b_k01f7cd2b", k_strata_kernel_debug_types_ViewDef_1d08191b_k01f7cd2b__nm_init) }

fn k_strata_kernel_debug_types_ViewDef_1d08191b_k0eeb9f5e__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b_k0eeb9f5e() -> Arc<String> { __nm_konst(6475806138511231633u64, "k_strata_kernel_debug_types_ViewDef_1d08191b_k0eeb9f5e", k_strata_kernel_debug_types_ViewDef_1d08191b_k0eeb9f5e__nm_init) }

fn k_strata_kernel_debug_types_ViewDef_1d08191b_k11b81cf3__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ViewDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b_k11b81cf3() -> Arc<String> { __nm_konst(1398874357433341241u64, "k_strata_kernel_debug_types_ViewDef_1d08191b_k11b81cf3", k_strata_kernel_debug_types_ViewDef_1d08191b_k11b81cf3__nm_init) }

fn k_strata_kernel_debug_types_ViewDef_1d08191b_k2918e728__nm_init() -> Arc<String> {
return Arc::new(String::from(", sections: "));
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b_k2918e728() -> Arc<String> { __nm_konst(6729725945740341653u64, "k_strata_kernel_debug_types_ViewDef_1d08191b_k2918e728", k_strata_kernel_debug_types_ViewDef_1d08191b_k2918e728__nm_init) }

fn k_strata_kernel_debug_types_ViewDef_1d08191b_k9ebcf5b0__nm_init() -> Arc<String> {
return Arc::new(String::from(", route: "));
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b_k9ebcf5b0() -> Arc<String> { __nm_konst(11524803691830561690u64, "k_strata_kernel_debug_types_ViewDef_1d08191b_k9ebcf5b0", k_strata_kernel_debug_types_ViewDef_1d08191b_k9ebcf5b0__nm_init) }

pub fn k_strata_kernel_debug_types_ViewId_5cadff89(mut a0: Tstrata_types_ViewId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_ViewId_5cadff89_k765687b7();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ViewId_5cadff89_k0c04409d();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ViewId_5cadff89_k0c04409d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ViewId_5cadff89_k0c04409d() -> Arc<String> { __nm_konst(9922842755555612204u64, "k_strata_kernel_debug_types_ViewId_5cadff89_k0c04409d", k_strata_kernel_debug_types_ViewId_5cadff89_k0c04409d__nm_init) }

fn k_strata_kernel_debug_types_ViewId_5cadff89_k765687b7__nm_init() -> Arc<String> {
return Arc::new(String::from("ViewId("));
}

pub fn k_strata_kernel_debug_types_ViewId_5cadff89_k765687b7() -> Arc<String> { __nm_konst(12347832562816075784u64, "k_strata_kernel_debug_types_ViewId_5cadff89_k765687b7", k_strata_kernel_debug_types_ViewId_5cadff89_k765687b7__nm_init) }

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256(mut a0: Tstrata_types_ViewSection) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_6: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<String>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_31: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>>;
let mut t_32: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>;
let mut t_33: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<String>>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_39: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>;
let mut t_41: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<String>>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_0 = k_strata_kernel_debug_types_ViewSection_6f8b2256_kb303f79a();
t_1 = k_strata_kernel_debug_types_QueryId_67d9cf75(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k60b4067e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<String> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_map_09d13429_u(t_5, t_6, a0.f_1);
t_8 = __nm_cat(t_4, &*{t_7});
t_9 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k1d3a1513();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_12 = k_strata_kernel_debug_array_fa74faa7_u(t_11, a0.f_2);
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = k_strata_kernel_debug_types_ViewSection_6f8b2256_kd3d9b2ff();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_17 = k_strata_kernel_debug_array_fa74faa7_u(t_16, a0.f_3);
t_18 = __nm_cat(t_15, &*{t_17});
t_19 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k4f4c6f0c();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_debug_bool_a84b00b3(a0.f_4);
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k9be0d73a();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<String> { k_strata_kernel_debug_types_AggregateId_6be6374b(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<String>>) };
t_26 = k_strata_kernel_debug_option_9649b3b6_u(t_25, a0.f_5);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k8f9ca3b8();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_31 = k_strata_kernel_debug_map_674aecb4(t_30);
t_32 = { (Arc::new(move |_a0: Tstrata_types_RowMark| -> Arc<String> { k_strata_kernel_debug_types_RowMark_cc4d9506(_a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<String>>) };
t_33 = (&*(t_31))(t_32);
t_34 = k_strata_kernel_debug_option_5ce268f0_u(t_33, a0.f_6);
t_35 = __nm_cat(t_29, &*{t_34});
t_36 = k_strata_kernel_debug_types_ViewSection_6f8b2256_k7f655f90();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_39 = k_strata_kernel_debug_map_2eb61954(t_38);
t_40 = { (Arc::new(move |_a0: Tstrata_types_RowJoin| -> Arc<String> { k_strata_kernel_debug_types_RowJoin_41de7619(_a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<String>>) };
t_41 = (&*(t_39))(t_40);
t_42 = k_strata_kernel_debug_option_81f40686_u(t_41, a0.f_7);
t_43 = __nm_cat(t_37, &*{t_42});
t_44 = k_strata_kernel_debug_types_ViewSection_6f8b2256_kf16c45d8();
return __nm_cat(t_43, &*{t_44});
}

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k1d3a1513__nm_init() -> Arc<String> {
return Arc::new(String::from(", include: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k1d3a1513() -> Arc<String> { __nm_konst(9318956589590237467u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k1d3a1513", k_strata_kernel_debug_types_ViewSection_6f8b2256_k1d3a1513__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k4f4c6f0c__nm_init() -> Arc<String> {
return Arc::new(String::from(", single: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k4f4c6f0c() -> Arc<String> { __nm_konst(5389576237471177664u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k4f4c6f0c", k_strata_kernel_debug_types_ViewSection_6f8b2256_k4f4c6f0c__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k60b4067e__nm_init() -> Arc<String> {
return Arc::new(String::from(", args: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k60b4067e() -> Arc<String> { __nm_konst(10110166586777651959u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k60b4067e", k_strata_kernel_debug_types_ViewSection_6f8b2256_k60b4067e__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k7f655f90__nm_init() -> Arc<String> {
return Arc::new(String::from(", joins: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k7f655f90() -> Arc<String> { __nm_konst(3195174625267657758u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k7f655f90", k_strata_kernel_debug_types_ViewSection_6f8b2256_k7f655f90__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k8f9ca3b8__nm_init() -> Arc<String> {
return Arc::new(String::from(", marks: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k8f9ca3b8() -> Arc<String> { __nm_konst(15979867210481957610u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k8f9ca3b8", k_strata_kernel_debug_types_ViewSection_6f8b2256_k8f9ca3b8__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k9be0d73a__nm_init() -> Arc<String> {
return Arc::new(String::from(", aggregate: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_k9be0d73a() -> Arc<String> { __nm_konst(591442065544528463u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_k9be0d73a", k_strata_kernel_debug_types_ViewSection_6f8b2256_k9be0d73a__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kb303f79a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ViewSection { ")), &*{Arc::new(String::from("query: "))});
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kb303f79a() -> Arc<String> { __nm_konst(3368903676042199552u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_kb303f79a", k_strata_kernel_debug_types_ViewSection_6f8b2256_kb303f79a__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kd3d9b2ff__nm_init() -> Arc<String> {
return Arc::new(String::from(", markdown: "));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kd3d9b2ff() -> Arc<String> { __nm_konst(10831241627644559841u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_kd3d9b2ff", k_strata_kernel_debug_types_ViewSection_6f8b2256_kd3d9b2ff__nm_init) }

fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kf16c45d8__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256_kf16c45d8() -> Arc<String> { __nm_konst(9861347562586740701u64, "k_strata_kernel_debug_types_ViewSection_6f8b2256_kf16c45d8", k_strata_kernel_debug_types_ViewSection_6f8b2256_kf16c45d8__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f;
let mut r_5: Tstrata_types_Result_f9bc265d;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Value;
let mut t_3: u8;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957();
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_4: Tstrata_types_EvalError;
v_4 = __f0;
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957() -> Tstrata_types_Value { __nm_konst(6262551974969453265u64, "k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957", k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_b91a9241(mut a0: Tstrata_types_EvalError) -> Arc<String> {
return a0.f_0;
}

