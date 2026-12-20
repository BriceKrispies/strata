#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_operations_children_211c9cc2(mut a0: Tstrata_types_Expr) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_12: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
t_9 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_9; let __v = v_8; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0.clone();
r_73 = v_10;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0.clone();
r_73 = v_11;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
t_15 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_16 = { let mut __t = t_15; let __v = v_13; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_16; let __v = v_14; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_20 = { let mut __t = t_19; let __v = v_17; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_20; let __v = v_18; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0.clone();
t_22 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_22; let __v = v_21; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0.clone();
t_24 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_24; let __v = v_23; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0.clone();
t_26 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_26; let __v = v_25; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_30 = { let mut __t = t_29; let __v = v_27; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_30; let __v = v_28; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
t_33 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_34 = { let mut __t = t_33; let __v = v_31; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_34; let __v = v_32; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0.clone();
t_36 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_36; let __v = v_35; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_37 = __f0.clone();
t_38 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_38; let __v = v_37; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0.clone();
t_40 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_40; let __v = v_39; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
t_45 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_46 = { let mut __t = t_45; let __v = v_41; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = v_42; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = v_43; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_48; let __v = v_44; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
t_52 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_53 = { let mut __t = t_52; let __v = v_49; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = v_50; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_54; let __v = v_51; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
t_58 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_59 = { let mut __t = t_58; let __v = v_56; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_59; let __v = v_57; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
t_62 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_63 = { let mut __t = t_62; let __v = v_60; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_63; let __v = v_61; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
t_66 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_66; let __v = v_65; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_70 = { let mut __t = t_69; let __v = v_67; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_70; let __v = v_68; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_71 = __f0.clone();
t_72 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_72; let __v = v_71; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_73;
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> u8 { k_strata_kernel_operations_reads_individua_64ec0137_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>) };
t_3 = a0.f_5.clone();
return k_std_array_any_fb13375b_u(t_2, t_3);
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137_l_0(mut a0: Tstrata_types_TenantOperationCondition) -> u8 {
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_kernel_operations_reads_individua_68140283(t_1);
}

pub fn k_strata_kernel_operations_reads_individua_68140283(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_27: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_42: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_50: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_64: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_68: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_76: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_83: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_89: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_90: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_95: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_100: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_101: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_105: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_110: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_114: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_115: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_2, t_3);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_8 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_7, t_8);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_14 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_13, t_14);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_15 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_18 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_17, t_18);
}
__nm_Tstrata_types_Expr::C4 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_19 = __f0.clone();
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_20 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_21(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_23 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_22, t_23);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_24 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_27 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_26, t_27);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_28 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_31 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_30, t_31);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_35(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_37 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_36, t_37);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_40(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_42 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_41, t_42);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_43 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_46 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_45, t_46);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_47 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_50 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_49, t_50);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_51 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_52(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_54 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_53, t_54);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_57(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_59 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_58, t_59);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_62(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_64 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_63, t_64);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_65 = __f0.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_66(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_68 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_67, t_68);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_69 = __f0.clone();
t_71 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_70(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_72 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_71, t_72);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_73 = __f0.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_74(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_76 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_75, t_76);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
t_82 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_81(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_83 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_82, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_88 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_87(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_89 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_88, t_89);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
t_94 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_93(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_95 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_94, t_95);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_98(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_100 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_99, t_100);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_103(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_105 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_104, t_105);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_108(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_110 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_109, t_110);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_111 = __f0.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_112(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_114 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_113, t_114);
}
_ => {
__nm_trap();
}
}
}
return r_115;
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_1(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_103(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_108(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_112(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_12(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_16(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_21(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_25(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_29(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_35(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_40(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_44(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_48(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_52(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_57(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_6(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_62(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_66(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_70(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_74(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_81(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_87(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_93(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_98(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_result_of_f030807f(mut a0: Tstrata_types_Output) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> { k_strata_kernel_operations_result_of_f030807f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>>) };
}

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
let mut v_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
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
let mut v_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_34: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_36: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_37: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_3 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
v_13 = __f4.clone();
v_14 = __f5.clone();
v_15 = __f6.clone();
v_16 = __f7.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
v_26 = __f4.clone();
t_28 = Tstrata_types_TenantOperationResult { f_0: v_22, f_1: a0, f_2: v_23, f_3: v_24, f_4: v_25, f_5: v_26, f_6: cp_27 };
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_28)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_29 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_operations_result_of_f030807f_u(mut a0: Tstrata_types_Output, mut a1: Tstrata_types_StateRevision, mut a2: u8) -> Tstd_Option_e1203502 {
let mut v_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: u64 = 0u64;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_7: u8 = 0u8;
let mut v_8: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_9: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u8 = 0u8;
let mut v_12: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_13: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_14: u64 = 0u64;
let mut v_15: u8 = 0u8;
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: u64 = 0u64;
let mut v_19: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_23: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_30: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_32: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_33: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_34: u64 = 0u64;
let mut r_35: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_0 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
v_12 = __f6.clone();
v_13 = __f7.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
t_24 = Tstrata_types_TenantOperationResult { f_0: v_19, f_1: a2, f_2: v_20, f_3: v_21, f_4: v_22, f_5: v_23, f_6: a1 };
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_24)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_25 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

