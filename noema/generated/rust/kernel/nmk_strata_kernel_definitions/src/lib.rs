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
use nmk_strata_types_2::*;

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("automations-define");
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.all_steps");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = { let mut __t = t_1; let __v = t_2.clone(); __nm_push("strata.kernel.definitions.all_steps", &mut __t, __v); __t };
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
v_23 = __f6.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
v_27 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
v_31 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
_ => {
__nm_trap();
}
}
}
t_1 = k_std_array_concat_3be11c0c_u(t_6, r_50);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut v_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut v_29: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut v_93: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut v_106: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut r_119: Big = Big::default();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C4 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C5 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0.clone();
t_12 = Big::S(1i64);
t_13 = Big::S(0i64);
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
t_19 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_15);
t_14 = __nm_badd(t_14, t_19);
t_16 = (t_16).wrapping_add(1u64);
}
r_119 = __nm_badd(t_12, t_14);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_20 = __f0.clone();
t_21 = Big::S(1i64);
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_20[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_24);
t_23 = __nm_badd(t_23, t_28);
t_25 = (t_25).wrapping_add(1u64);
}
r_119 = __nm_badd(t_21, t_23);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_42 = __f0.clone();
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_45 = __f0.clone();
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0.clone();
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_63 = __f0.clone();
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_66 = __f0.clone();
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_69 = __f0.clone();
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
t_76 = Big::S(1i64);
t_77 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_72);
t_78 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_73);
t_79 = __nm_badd(t_77, t_78);
t_80 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74);
t_81 = __nm_badd(t_79, t_80);
t_82 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_75);
t_83 = __nm_badd(t_81, t_82);
r_119 = __nm_badd(t_76, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
v_95 = __f2.clone();
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_116 = __f0.clone();
t_117 = Big::S(1i64);
t_118 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_116);
r_119 = __nm_badd(t_117, t_118);
}
_ => {
__nm_trap();
}
}
}
return r_119;
}

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut t_0: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_1: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_1c697a39(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

