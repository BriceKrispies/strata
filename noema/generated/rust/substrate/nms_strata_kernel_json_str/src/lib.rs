#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_json::*;
use nms_strata_types_1::*;

fn k_strata_kernel_json_str_array_24b5415f_u_k252b1fed__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_24b5415f_u_k252b1fed() -> Arc<String> { __nm_konst(13674457428643263698u64, "k_strata_kernel_json_str_array_24b5415f_u_k252b1fed", k_strata_kernel_json_str_array_24b5415f_u_k252b1fed__nm_init) }

fn k_strata_kernel_json_str_array_24b5415f_u_k8945dc55__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_24b5415f_u_k8945dc55() -> Arc<String> { __nm_konst(17770551716989033328u64, "k_strata_kernel_json_str_array_24b5415f_u_k8945dc55", k_strata_kernel_json_str_array_24b5415f_u_k8945dc55__nm_init) }

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
t_4 = k_strata_kernel_json_str_array_aed2592a_u_k72f24aea();
t_5 = k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e();
return k_strata_kernel_json_str_join_b483ab00_u(t_0, t_4, t_5);
}

fn k_strata_kernel_json_str_array_aed2592a_u_k72f24aea__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_aed2592a_u_k72f24aea() -> Arc<String> { __nm_konst(16375098635493295937u64, "k_strata_kernel_json_str_array_aed2592a_u_k72f24aea", k_strata_kernel_json_str_array_aed2592a_u_k72f24aea__nm_init) }

fn k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e() -> Arc<String> { __nm_konst(7783111878405848444u64, "k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e", k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e__nm_init) }

pub fn k_strata_kernel_json_str_array_b756dcfb_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
t_4 = k_strata_kernel_json_str_array_b756dcfb_u_ke808e881();
t_5 = k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb();
return k_strata_kernel_json_str_join_b483ab00_u(t_0, t_4, t_5);
}

fn k_strata_kernel_json_str_array_b756dcfb_u_ke808e881__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_b756dcfb_u_ke808e881() -> Arc<String> { __nm_konst(721896411235117907u64, "k_strata_kernel_json_str_array_b756dcfb_u_ke808e881", k_strata_kernel_json_str_array_b756dcfb_u_ke808e881__nm_init) }

fn k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb() -> Arc<String> { __nm_konst(10802097080457303668u64, "k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb", k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb__nm_init) }

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_3: u64;
let mut t_4: u64;
let mut x_11: Arc<String>;
let mut t_12: Arc<String>;
t_0 = k_strata_kernel_json_str_join_b483ab00_u_k772b894f();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.str.join");
let mut t_2: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_10: Arc<String>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_json_str_join_b483ab00_u_k772b894f();
t_7 = __nm_seq(&*{t_1.clone()}, &*{t_6});
if (t_7) != 0 {
r_10 = t_2;
} else {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_8 = k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54();
t_9 = __nm_cat(t_1, &*{t_8});
r_10 = __nm_cat(t_9, &*{t_2});
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
x_11 = t_1;
t_12 = __nm_cat(a1, &*{x_11});
return __nm_cat(t_12, &*{a2});
}

fn k_strata_kernel_json_str_join_b483ab00_u_k772b894f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_json_str_join_b483ab00_u_k772b894f() -> Arc<String> { __nm_konst(2716558913604169248u64, "k_strata_kernel_json_str_join_b483ab00_u_k772b894f", k_strata_kernel_json_str_join_b483ab00_u_k772b894f__nm_init) }

fn k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54() -> Arc<String> { __nm_konst(428183611112487685u64, "k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54", k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54__nm_init) }

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46(mut a0: Tstrata_types_ArithOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Mul\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de() -> Arc<String> { __nm_konst(18005105844944355118u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de", k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de__nm_init) }

fn k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Add\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f() -> Arc<String> { __nm_konst(12235436851670998276u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f", k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f__nm_init) }

fn k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Sub\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b() -> Arc<String> { __nm_konst(18001772768366675570u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b", k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b__nm_init) }

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76(mut a0: Tstrata_types_CmpOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Lt\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79() -> Arc<String> { __nm_konst(1192612564410519195u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Gt\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b() -> Arc<String> { __nm_konst(5646799455576112196u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Ge\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44() -> Arc<String> { __nm_konst(4849426535874406409u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Ne\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f() -> Arc<String> { __nm_konst(2687782867960996786u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Le\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651() -> Arc<String> { __nm_konst(5522956751979835734u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Eq\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b() -> Arc<String> { __nm_konst(2684853937392741010u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b", k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b__nm_init) }

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f(mut a0: Tstrata_types_DurationUnit) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Minutes\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439() -> Arc<String> { __nm_konst(10888116198492897697u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439__nm_init) }

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Days\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276() -> Arc<String> { __nm_konst(9693204565511150733u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276__nm_init) }

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Hours\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd() -> Arc<String> { __nm_konst(9432997769324844508u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd__nm_init) }

pub fn k_strata_kernel_json_str_types_Expr_b38783a3(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_245: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8();
t_2 = k_strata_kernel_json_str_types_Value_7f808bc4(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
v_5 = __f0;
v_6 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o0(v_5, v_6);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_19: Tstrata_types_Scope;
let mut v_20: Arc<String>;
let mut v_21: Arc<String>;
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o1(v_19, v_20, v_21);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
v_37 = __f0;
t_38 = k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e();
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_40 = k_strata_kernel_json_str_via_633b9aef_u(t_39, v_37);
t_41 = __nm_cat(t_38, &*{t_40});
t_42 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_41, &*{t_42});
}
__nm_Tstrata_types_Expr::C4 => {
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62();
}
__nm_Tstrata_types_Expr::C5 => {
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_43: Tstrata_types_RoleId;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
v_43 = __f0;
t_44 = k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199();
t_45 = k_strata_kernel_json_str_types_RoleId_23b87417(v_43);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_46, &*{t_47});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_48: Tstrata_types_Expr;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
v_48 = __f0;
t_49 = k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82();
t_50 = k_strata_kernel_json_str_types_Expr_b38783a3(v_48);
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_51, &*{t_52});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_53: Arc<Vec<Tstrata_types_Expr>>;
let mut t_54: Arc<String>;
let mut t_55: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
v_53 = __f0;
t_54 = k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437();
t_55 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_56 = k_strata_kernel_json_str_array_b756dcfb_u(t_55, v_53);
t_57 = __nm_cat(t_54, &*{t_56});
t_58 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_59: Arc<Vec<Tstrata_types_Expr>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
v_59 = __f0;
t_60 = k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08();
t_61 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_62 = k_strata_kernel_json_str_array_b756dcfb_u(t_61, v_59);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_63, &*{t_64});
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_65: Tstrata_types_CmpOp;
let mut v_66: Tstrata_types_Expr;
let mut v_67: Tstrata_types_Expr;
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o2(v_65, v_66, v_67);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_81: Tstrata_types_Expr;
let mut v_82: Tstrata_types_Expr;
v_81 = __f0;
v_82 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o3(v_81, v_82);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_94: Tstrata_types_Expr;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
v_94 = __f0;
t_95 = k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9();
t_96 = k_strata_kernel_json_str_types_Expr_b38783a3(v_94);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_97, &*{t_98});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_99: Tstrata_types_Expr;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
v_99 = __f0;
t_100 = k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf();
t_101 = k_strata_kernel_json_str_types_Expr_b38783a3(v_99);
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_102, &*{t_103});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_104: Tstrata_types_Expr;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
v_104 = __f0;
t_105 = k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c();
t_106 = k_strata_kernel_json_str_types_Expr_b38783a3(v_104);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_107, &*{t_108});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_109: Tstrata_types_Expr;
let mut v_110: Tstrata_types_Expr;
v_109 = __f0;
v_110 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o4(v_109, v_110);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_122: Tstrata_types_Expr;
let mut v_123: Tstrata_types_Expr;
v_122 = __f0;
v_123 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o5(v_122, v_123);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_135: Tstrata_types_Expr;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
v_135 = __f0;
t_136 = k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82();
t_137 = k_strata_kernel_json_str_types_Expr_b38783a3(v_135);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_138, &*{t_139});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_140: Tstrata_types_Expr;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
v_140 = __f0;
t_141 = k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2();
t_142 = k_strata_kernel_json_str_types_Expr_b38783a3(v_140);
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_143, &*{t_144});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_145: Tstrata_types_Expr;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
v_145 = __f0;
t_146 = k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964();
t_147 = k_strata_kernel_json_str_types_Expr_b38783a3(v_145);
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_148, &*{t_149});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_150: Tstrata_types_Expr;
let mut v_151: Tstrata_types_Expr;
let mut v_152: Tstrata_types_Expr;
let mut v_153: Tstrata_types_Expr;
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
v_153 = __f3;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o6(v_150, v_151, v_152, v_153);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_169: Tstrata_types_Expr;
let mut v_170: Tstrata_types_Expr;
let mut v_171: Tstrata_types_Expr;
v_169 = __f0;
v_170 = __f1;
v_171 = __f2;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o7(v_169, v_170, v_171);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_185: Tstrata_types_ArithOp;
let mut v_186: Tstrata_types_Expr;
let mut v_187: Tstrata_types_Expr;
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o8(v_185, v_186, v_187);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_201: Tstrata_types_Expr;
let mut v_202: Tstrata_types_Expr;
v_201 = __f0;
v_202 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o9(v_201, v_202);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_214: Tstrata_types_DurationUnit;
let mut v_215: Tstrata_types_Expr;
v_214 = __f0;
v_215 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o10(v_214, v_215);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_227: Tstrata_types_Expr;
let mut v_228: Tstrata_types_Expr;
v_227 = __f0;
v_228 = __f1;
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_o11(v_227, v_228);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_240: Tstrata_types_Expr;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
v_240 = __f0;
t_241 = k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32();
t_242 = k_strata_kernel_json_str_types_Expr_b38783a3(v_240);
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_243, &*{t_244});
}
_ => {
__nm_trap();
}
}
}
return r_245;
}

fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c() -> Arc<Vec<Arc<String>>> { __nm_konst(4620725948087169758u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c", k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"If\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2() -> Arc<String> { __nm_konst(17625757758401483651u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2", k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"StartsWith\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e() -> Arc<String> { __nm_konst(2419209979778693760u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e", k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Not\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82() -> Arc<String> { __nm_konst(15580855969563679572u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82", k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Param\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e() -> Arc<String> { __nm_konst(3782655917471604250u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e", k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Arith\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec() -> Arc<String> { __nm_konst(4083013399761198250u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec", k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Concat\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4() -> Arc<String> { __nm_konst(4808789871343795849u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4", k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Now\""));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62() -> Arc<String> { __nm_konst(9469635906662568744u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62", k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsNull\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9() -> Arc<String> { __nm_konst(9678364488019651913u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9", k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Through\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17() -> Arc<String> { __nm_konst(3029992494511275084u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17", k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"HasRole\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199() -> Arc<String> { __nm_konst(7917285980887141320u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199", k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Lit\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8() -> Arc<String> { __nm_konst(1344344098500060456u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8", k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1() -> Arc<String> { __nm_konst(14717038799041285720u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1", k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Text\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32() -> Arc<String> { __nm_konst(12065071361606019062u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32", k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Cmp\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f() -> Arc<String> { __nm_konst(2938792859510468277u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f", k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"AncestorOf\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d() -> Arc<String> { __nm_konst(11184701607513675251u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d", k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsEmoji\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964() -> Arc<String> { __nm_konst(15295871437556318387u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964", k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Len\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf() -> Arc<String> { __nm_konst(15562471201783924484u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf", k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Contains\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b() -> Arc<String> { __nm_konst(5387960548961483241u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b", k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"MsBetween\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192() -> Arc<String> { __nm_konst(11798756952132330283u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192", k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Lower\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c() -> Arc<String> { __nm_konst(15547563599393463034u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c", k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsSlug\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82() -> Arc<String> { __nm_konst(4178630464390093117u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82", k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58() -> Arc<String> { __nm_konst(14217471729944923224u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58", k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Graphemes\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2() -> Arc<String> { __nm_konst(3934143100781974769u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2", k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Principal\""));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f() -> Arc<String> { __nm_konst(1310716546797432033u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f", k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Or\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08() -> Arc<String> { __nm_konst(3937670910522909867u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08", k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Duration\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0() -> Arc<String> { __nm_konst(1456218913348237010u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0", k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Var\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b() -> Arc<String> { __nm_konst(1883646053616442944u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b", k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294() -> Arc<String> { __nm_konst(17801879797717495061u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294", k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"In\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48() -> Arc<String> { __nm_konst(12405074475893256990u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48", k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"And\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437() -> Arc<String> { __nm_konst(13665678982408591457u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437", k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437__nm_init) }

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o0(mut v_5: Tstrata_types_Scope, mut v_6: Arc<String>) -> Arc<String> {
let mut t_7: Arc<String>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_12: Arc<String>;
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut r_245: Arc<String>;
t_7 = k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b();
t_8 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_9 = k_strata_kernel_json_str_types_Scope_ed26290c(v_5);
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_str_via_633b9aef_u(t_11, v_6);
t_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_15 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_16 = k_strata_kernel_json_str_join_b483ab00_u(t_13, t_14, t_15);
t_17 = __nm_cat(t_7, &*{t_16});
t_18 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_17, &*{t_18});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o1(mut v_19: Tstrata_types_Scope, mut v_20: Arc<String>, mut v_21: Arc<String>) -> Arc<String> {
let mut t_22: Arc<String>;
let mut t_23: Arc<Vec<Arc<String>>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<Vec<Arc<String>>>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_27: Arc<String>;
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_30: Arc<String>;
let mut t_31: Arc<Vec<Arc<String>>>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut r_245: Arc<String>;
t_22 = k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17();
t_23 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_24 = k_strata_kernel_json_str_types_Scope_ed26290c(v_19);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_27 = k_strata_kernel_json_str_via_633b9aef_u(t_26, v_20);
t_28 = { let mut __t = t_25; let __v = t_27; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_30 = k_strata_kernel_json_str_via_633b9aef_u(t_29, v_21);
t_31 = { let mut __t = t_28; let __v = t_30; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_32 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_33 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_34 = k_strata_kernel_json_str_join_b483ab00_u(t_31, t_32, t_33);
t_35 = __nm_cat(t_22, &*{t_34});
t_36 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_35, &*{t_36});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o10(mut v_214: Tstrata_types_DurationUnit, mut v_215: Tstrata_types_Expr) -> Arc<String> {
let mut t_216: Arc<String>;
let mut t_217: Arc<Vec<Arc<String>>>;
let mut t_218: Arc<String>;
let mut t_219: Arc<Vec<Arc<String>>>;
let mut t_220: Arc<String>;
let mut t_221: Arc<Vec<Arc<String>>>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut r_245: Arc<String>;
t_216 = k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0();
t_217 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_218 = k_strata_kernel_json_str_types_DurationUni_94ecd93f(v_214);
t_219 = { let mut __t = t_217; let __v = t_218; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_220 = k_strata_kernel_json_str_types_Expr_b38783a3(v_215);
t_221 = { let mut __t = t_219; let __v = t_220; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_222 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_223 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_224 = k_strata_kernel_json_str_join_b483ab00_u(t_221, t_222, t_223);
t_225 = __nm_cat(t_216, &*{t_224});
t_226 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_225, &*{t_226});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o11(mut v_227: Tstrata_types_Expr, mut v_228: Tstrata_types_Expr) -> Arc<String> {
let mut t_229: Arc<String>;
let mut t_230: Arc<Vec<Arc<String>>>;
let mut t_231: Arc<String>;
let mut t_232: Arc<Vec<Arc<String>>>;
let mut t_233: Arc<String>;
let mut t_234: Arc<Vec<Arc<String>>>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut r_245: Arc<String>;
t_229 = k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4();
t_230 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_231 = k_strata_kernel_json_str_types_Expr_b38783a3(v_227);
t_232 = { let mut __t = t_230; let __v = t_231; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_233 = k_strata_kernel_json_str_types_Expr_b38783a3(v_228);
t_234 = { let mut __t = t_232; let __v = t_233; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_235 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_236 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_237 = k_strata_kernel_json_str_join_b483ab00_u(t_234, t_235, t_236);
t_238 = __nm_cat(t_229, &*{t_237});
t_239 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_238, &*{t_239});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o2(mut v_65: Tstrata_types_CmpOp, mut v_66: Tstrata_types_Expr, mut v_67: Tstrata_types_Expr) -> Arc<String> {
let mut t_68: Arc<String>;
let mut t_69: Arc<Vec<Arc<String>>>;
let mut t_70: Arc<String>;
let mut t_71: Arc<Vec<Arc<String>>>;
let mut t_72: Arc<String>;
let mut t_73: Arc<Vec<Arc<String>>>;
let mut t_74: Arc<String>;
let mut t_75: Arc<Vec<Arc<String>>>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut r_245: Arc<String>;
t_68 = k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f();
t_69 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_70 = k_strata_kernel_json_str_types_CmpOp_87f9ff76(v_65);
t_71 = { let mut __t = t_69; let __v = t_70; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_72 = k_strata_kernel_json_str_types_Expr_b38783a3(v_66);
t_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_74 = k_strata_kernel_json_str_types_Expr_b38783a3(v_67);
t_75 = { let mut __t = t_73; let __v = t_74; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_76 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_77 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_78 = k_strata_kernel_json_str_join_b483ab00_u(t_75, t_76, t_77);
t_79 = __nm_cat(t_68, &*{t_78});
t_80 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_79, &*{t_80});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o3(mut v_81: Tstrata_types_Expr, mut v_82: Tstrata_types_Expr) -> Arc<String> {
let mut t_83: Arc<String>;
let mut t_84: Arc<Vec<Arc<String>>>;
let mut t_85: Arc<String>;
let mut t_86: Arc<Vec<Arc<String>>>;
let mut t_87: Arc<String>;
let mut t_88: Arc<Vec<Arc<String>>>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut r_245: Arc<String>;
t_83 = k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48();
t_84 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_85 = k_strata_kernel_json_str_types_Expr_b38783a3(v_81);
t_86 = { let mut __t = t_84; let __v = t_85; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_87 = k_strata_kernel_json_str_types_Expr_b38783a3(v_82);
t_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_89 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_90 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_91 = k_strata_kernel_json_str_join_b483ab00_u(t_88, t_89, t_90);
t_92 = __nm_cat(t_83, &*{t_91});
t_93 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_92, &*{t_93});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o4(mut v_109: Tstrata_types_Expr, mut v_110: Tstrata_types_Expr) -> Arc<String> {
let mut t_111: Arc<String>;
let mut t_112: Arc<Vec<Arc<String>>>;
let mut t_113: Arc<String>;
let mut t_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<Vec<Arc<String>>>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut r_245: Arc<String>;
t_111 = k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b();
t_112 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_113 = k_strata_kernel_json_str_types_Expr_b38783a3(v_109);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_str_types_Expr_b38783a3(v_110);
t_116 = { let mut __t = t_114; let __v = t_115; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_117 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_118 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_119 = k_strata_kernel_json_str_join_b483ab00_u(t_116, t_117, t_118);
t_120 = __nm_cat(t_111, &*{t_119});
t_121 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_120, &*{t_121});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o5(mut v_122: Tstrata_types_Expr, mut v_123: Tstrata_types_Expr) -> Arc<String> {
let mut t_124: Arc<String>;
let mut t_125: Arc<Vec<Arc<String>>>;
let mut t_126: Arc<String>;
let mut t_127: Arc<Vec<Arc<String>>>;
let mut t_128: Arc<String>;
let mut t_129: Arc<Vec<Arc<String>>>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut r_245: Arc<String>;
t_124 = k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e();
t_125 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_126 = k_strata_kernel_json_str_types_Expr_b38783a3(v_122);
t_127 = { let mut __t = t_125; let __v = t_126; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_128 = k_strata_kernel_json_str_types_Expr_b38783a3(v_123);
t_129 = { let mut __t = t_127; let __v = t_128; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_130 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_131 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_132 = k_strata_kernel_json_str_join_b483ab00_u(t_129, t_130, t_131);
t_133 = __nm_cat(t_124, &*{t_132});
t_134 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_133, &*{t_134});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o6(mut v_150: Tstrata_types_Expr, mut v_151: Tstrata_types_Expr, mut v_152: Tstrata_types_Expr, mut v_153: Tstrata_types_Expr) -> Arc<String> {
let mut t_154: Arc<String>;
let mut t_155: Arc<Vec<Arc<String>>>;
let mut t_156: Arc<String>;
let mut t_157: Arc<Vec<Arc<String>>>;
let mut t_158: Arc<String>;
let mut t_159: Arc<Vec<Arc<String>>>;
let mut t_160: Arc<String>;
let mut t_161: Arc<Vec<Arc<String>>>;
let mut t_162: Arc<String>;
let mut t_163: Arc<Vec<Arc<String>>>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut r_245: Arc<String>;
t_154 = k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d();
t_155 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_156 = k_strata_kernel_json_str_types_Expr_b38783a3(v_150);
t_157 = { let mut __t = t_155; let __v = t_156; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_158 = k_strata_kernel_json_str_types_Expr_b38783a3(v_151);
t_159 = { let mut __t = t_157; let __v = t_158; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_160 = k_strata_kernel_json_str_types_Expr_b38783a3(v_152);
t_161 = { let mut __t = t_159; let __v = t_160; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_162 = k_strata_kernel_json_str_types_Expr_b38783a3(v_153);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_165 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_166 = k_strata_kernel_json_str_join_b483ab00_u(t_163, t_164, t_165);
t_167 = __nm_cat(t_154, &*{t_166});
t_168 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_167, &*{t_168});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o7(mut v_169: Tstrata_types_Expr, mut v_170: Tstrata_types_Expr, mut v_171: Tstrata_types_Expr) -> Arc<String> {
let mut t_172: Arc<String>;
let mut t_173: Arc<Vec<Arc<String>>>;
let mut t_174: Arc<String>;
let mut t_175: Arc<Vec<Arc<String>>>;
let mut t_176: Arc<String>;
let mut t_177: Arc<Vec<Arc<String>>>;
let mut t_178: Arc<String>;
let mut t_179: Arc<Vec<Arc<String>>>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut r_245: Arc<String>;
t_172 = k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2();
t_173 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_174 = k_strata_kernel_json_str_types_Expr_b38783a3(v_169);
t_175 = { let mut __t = t_173; let __v = t_174; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_176 = k_strata_kernel_json_str_types_Expr_b38783a3(v_170);
t_177 = { let mut __t = t_175; let __v = t_176; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_178 = k_strata_kernel_json_str_types_Expr_b38783a3(v_171);
t_179 = { let mut __t = t_177; let __v = t_178; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_180 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_181 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_182 = k_strata_kernel_json_str_join_b483ab00_u(t_179, t_180, t_181);
t_183 = __nm_cat(t_172, &*{t_182});
t_184 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_183, &*{t_184});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o8(mut v_185: Tstrata_types_ArithOp, mut v_186: Tstrata_types_Expr, mut v_187: Tstrata_types_Expr) -> Arc<String> {
let mut t_188: Arc<String>;
let mut t_189: Arc<Vec<Arc<String>>>;
let mut t_190: Arc<String>;
let mut t_191: Arc<Vec<Arc<String>>>;
let mut t_192: Arc<String>;
let mut t_193: Arc<Vec<Arc<String>>>;
let mut t_194: Arc<String>;
let mut t_195: Arc<Vec<Arc<String>>>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut r_245: Arc<String>;
t_188 = k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec();
t_189 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_190 = k_strata_kernel_json_str_types_ArithOp_d390be46(v_185);
t_191 = { let mut __t = t_189; let __v = t_190; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_192 = k_strata_kernel_json_str_types_Expr_b38783a3(v_186);
t_193 = { let mut __t = t_191; let __v = t_192; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_194 = k_strata_kernel_json_str_types_Expr_b38783a3(v_187);
t_195 = { let mut __t = t_193; let __v = t_194; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_196 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_197 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_198 = k_strata_kernel_json_str_join_b483ab00_u(t_195, t_196, t_197);
t_199 = __nm_cat(t_188, &*{t_198});
t_200 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_199, &*{t_200});
return r_245;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_o9(mut v_201: Tstrata_types_Expr, mut v_202: Tstrata_types_Expr) -> Arc<String> {
let mut t_203: Arc<String>;
let mut t_204: Arc<Vec<Arc<String>>>;
let mut t_205: Arc<String>;
let mut t_206: Arc<Vec<Arc<String>>>;
let mut t_207: Arc<String>;
let mut t_208: Arc<Vec<Arc<String>>>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut r_245: Arc<String>;
t_203 = k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192();
t_204 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_205 = k_strata_kernel_json_str_types_Expr_b38783a3(v_201);
t_206 = { let mut __t = t_204; let __v = t_205; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_207 = k_strata_kernel_json_str_types_Expr_b38783a3(v_202);
t_208 = { let mut __t = t_206; let __v = t_207; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_209 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_210 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_211 = k_strata_kernel_json_str_join_b483ab00_u(t_208, t_209, t_210);
t_212 = __nm_cat(t_203, &*{t_211});
t_213 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_212, &*{t_213});
return r_245;
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut x_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
x_0 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923();
t_1 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82();
t_2 = k_strata_kernel_json_str_types_Value_7f808bc4(a0.f_0);
t_3 = __nm_cat(t_1, &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_5 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a();
t_6 = k_strata_kernel_json_str_types_RecordId_d5579923(a0.f_1);
t_7 = __nm_cat(t_5, &*{t_6});
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576();
t_10 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1();
return k_strata_kernel_json_str_join_b483ab00_u(x_8, t_9, t_10);
}

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923() -> Arc<Vec<Arc<String>>> { __nm_konst(1111700065804287754u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576() -> Arc<String> { __nm_konst(15045250937419920571u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a__nm_init() -> Arc<String> {
return Arc::new(String::from("\"id\":"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a() -> Arc<String> { __nm_konst(16365383117495102972u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1() -> Arc<String> { __nm_konst(4511220816180988854u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82__nm_init() -> Arc<String> {
return Arc::new(String::from("\"value\":"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82() -> Arc<String> { __nm_konst(6234545448146643823u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82", k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82__nm_init) }

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_RoleId_23b87417(mut a0: Tstrata_types_RoleId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Record\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf() -> Arc<String> { __nm_konst(11085668876977081702u64, "k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf", k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf__nm_init) }

fn k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Old\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1() -> Arc<String> { __nm_konst(7608664506575819231u64, "k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1", k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1__nm_init) }

fn k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7__nm_init() -> Arc<String> {
return Arc::new(String::from("\"New\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7() -> Arc<String> { __nm_konst(15186659397304381128u64, "k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7", k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7__nm_init) }

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_35: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_35 = k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(u8) -> Tstrata_types_Json>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa();
t_2 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_str_via_eee8bc13_u(t_2, v_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_6: i64;
let mut t_7: Arc<String>;
let mut t_8: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022();
t_8 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_a1ced0dd_u(t_8, v_6);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_10, &*{t_11});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
v_12 = __f0;
t_13 = k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8();
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_str_via_633b9aef_u(t_14, v_12);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_16, &*{t_17});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_18: i64;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
v_18 = __f0;
t_19 = k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3();
t_20 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_str_via_a1ced0dd_u(t_20, v_18);
t_22 = __nm_cat(t_19, &*{t_21});
t_23 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_22, &*{t_23});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_24: Tstrata_types_RecordId;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
v_24 = __f0;
t_25 = k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50();
t_26 = k_strata_kernel_json_str_types_RecordId_d5579923(v_24);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_27, &*{t_28});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_29: Arc<Vec<Tstrata_types_Value>>;
let mut t_30: Arc<String>;
let mut t_31: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
v_29 = __f0;
t_30 = k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d();
t_31 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_32 = k_strata_kernel_json_str_array_aed2592a_u(t_31, v_29);
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_33, &*{t_34});
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Ref\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50() -> Arc<String> { __nm_konst(2378390376412681414u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50", k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Int\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022() -> Arc<String> { __nm_konst(8084480939611942712u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022", k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Bool\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa() -> Arc<String> { __nm_konst(11526070593122985082u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa", k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"List\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d() -> Arc<String> { __nm_konst(8969620908974417894u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d", k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9() -> Arc<String> { __nm_konst(3351785356904114327u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9", k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Null\""));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a() -> Arc<String> { __nm_konst(7054422578622704784u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a", k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Str\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8() -> Arc<String> { __nm_konst(16970013816375018906u64, "k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8", k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Time\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3() -> Arc<String> { __nm_konst(2625571476710534919u64, "k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3", k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3__nm_init) }

