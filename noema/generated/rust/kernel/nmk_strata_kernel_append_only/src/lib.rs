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

pub fn k_strata_kernel_append_only_declared_38ed2018(mut a0: Tstrata_types_TenantSchema) -> Tstd_Set_ea0251ef {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Tstd_Set_ea0251ef;
let mut t_2: Tstd_Set_ea0251ef;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_std_set_empty_a40026b3();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.append_only.declared");
let mut t_3: Tstrata_types_ObjectTypeDef;
let mut r_10: Tstd_Set_ea0251ef;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_10 = t_2;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_7: u8;
let mut r_9: Tstd_Set_ea0251ef;
v_7 = __f0;
if (v_7) != 0 {
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_9 = k_std_set_insert_05310601_u(t_8, t_2, t_3.f_0);
} else {
r_9 = t_2;
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_TransitionResult) -> Tstrata_types_Result_bf6b37d9 {
let mut r_153: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_153 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
let mut x_1: Tstd_Set_ea0251ef;
let mut t_2: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_3: Tstd_Set_ea0251ef;
let mut t_5: u64;
let mut t_6: u64;
let mut x_26: Tstd_Set_ea0251ef;
let mut t_27: Big;
let mut t_28: Big;
let mut x_29: u8;
let mut r_98: u8;
let mut x_99: u8;
let mut t_100: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_101: Tstd_Option_6699705b;
let mut t_102: Tstd_Option_6699705b;
let mut t_104: u64;
let mut t_105: u64;
let mut x_149: Tstd_Option_6699705b;
let mut r_152: Tstrata_types_Result_bf6b37d9;
v_0 = __f0;
x_1 = k_strata_kernel_append_only_declared_38ed2018(v_0.f_5);
t_2 = a2.f_0.f_5.clone();
t_3 = x_1;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.append_only.guard");
let mut t_4: Tstrata_types_DeltaOp;
let mut r_25: Tstd_Set_ea0251ef;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_9: Tstrata_types_TenantSchema;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Set_ea0251ef;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_append_only_declared_38ed2018(v_9);
r_25 = k_std_set_union_60885a0e_u(t_10, t_3, t_11);
}
_ => {
r_25 = t_3;
}
}
}
t_3 = r_25;
t_5 = (t_5).wrapping_add(1u64);
}
x_26 = t_3;
t_27 = k_std_set_size_6b6855a1(x_26.clone());
t_28 = Big::S(0i64);
x_29 = __nm_beq(t_27, t_28);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
r_98 = 1u8;
}
_ => {
r_98 = 0u8;
}
}
}
x_99 = r_98;
t_100 = a2.f_0.f_5;
t_101 = __nm_cf1311f71696000e6();
t_102 = t_101;
t_104 = 0u64;
t_105 = (t_100.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.append_only.guard");
let mut t_103: Tstrata_types_DeltaOp;
let mut r_148: Tstd_Option_6699705b;
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_100[__nm_ix(t_104)].clone();
{ let __nm_s = t_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
let mut r_146: Tstd_Option_6699705b;
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
let mut v_111: Tstrata_types_Record;
let mut t_112: u8;
let mut t_113: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_114: u8;
let mut t_115: u8;
let mut t_116: u8;
let mut t_117: u8;
let mut r_126: Tstd_Option_6699705b;
v_111 = __f0;
t_112 = (((1u64) < (v_111.f_2)) as u8);
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_114 = k_std_set_has_8a7a6b7d_u(t_113, x_26.clone(), v_111.f_1.clone());
t_115 = ((t_112) & (t_114));
t_116 = ((x_99) ^ (1u8));
t_117 = ((t_115) & (t_116));
if (t_117) != 0 {
let mut t_118: Arc<String>;
let mut t_119: u64;
let mut t_120: Big;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Tstrata_types_DomainError;
t_118 = v_111.f_1.f_0;
t_119 = v_111.f_0.f_0;
t_120 = __nm_bofu(((t_119) as u128));
t_121 = __nm_bdec(t_120);
t_122 = __nm_cat(t_121, &*{" cannot be updated"});
t_123 = __nm_cat(__nm_t6ea8b79db4ec278d(), &*{t_122});
t_124 = __nm_cat(t_118, &*{t_123});
t_125 = k_strata_kernel_append_only_refusal_72671436_u(__nm_t14d84d30aa82cbca(), t_124);
r_126 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_125)) };
} else {
r_126 = __nm_cf1311f71696000e6();
}
r_146 = r_126;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
let mut v_127: Tstrata_types_ObjectTypeId;
let mut v_128: Tstrata_types_RecordId;
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_130: u8;
let mut r_137: Tstd_Option_6699705b;
v_127 = __f0;
v_128 = __f1;
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_130 = k_std_set_has_8a7a6b7d_u(t_129, x_26.clone(), v_127.clone());
if (t_130) != 0 {
let mut t_131: Big;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Tstrata_types_DomainError;
t_131 = __nm_bofu(((v_128.f_0) as u128));
t_132 = __nm_bdec(t_131);
t_133 = __nm_cat(t_132, &*{" cannot be deleted"});
t_134 = __nm_cat(__nm_t6ea8b79db4ec278d(), &*{t_133});
t_135 = __nm_cat(v_127.f_0, &*{t_134});
t_136 = k_strata_kernel_append_only_refusal_72671436_u(__nm_t18bbe00a374091b3(), t_135);
r_137 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_136)) };
} else {
r_137 = __nm_cf1311f71696000e6();
}
r_146 = r_137;
}
_ => {
r_146 = __nm_cf1311f71696000e6();
}
}
}
r_148 = r_146;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_148 = t_102;
}
_ => {
__nm_trap();
}
}
}
t_102 = r_148;
t_104 = (t_104).wrapping_add(1u64);
}
x_149 = t_102;
if (x_29) != 0 {
r_152 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
} else {
let mut r_151: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_151 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_150: Tstrata_types_DomainError;
v_150 = __f0;
r_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_150)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

fn k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9, k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9__nm_init)) }

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_c840c1c2;
let mut r_7: u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_72d7be2b_u(t_2, cp_1.f_1, a0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_4: Tstrata_types_ObjectTypeDef;
let mut r_6: u8;
v_4 = __f0;
{ let __nm_s = v_4.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_5: u8;
v_5 = __f0;
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_5: u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut r_4: u8;
v_2 = __f0;
{ let __nm_s = v_2.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_3: u8;
v_3 = __f0;
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_append_only_refusal_72671436_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
t_0 = __nm_c3a553385cc7b6798();
t_1 = k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4();
t_2 = Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1.clone() };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.append_only.refusal", &mut __t, __v); __t };
t_4 = __nm_c7541c5d03b436176();
return Tstrata_types_DomainError { f_0: t_0, f_1: a1, f_2: t_3, f_3: t_4 };
}

fn k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4, k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4__nm_init)) }

pub fn k_strata_kernel_append_only_restore_refusa_b154b650(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Tstrata_types_TenantState) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstd_Option_ac72a09a { k_strata_kernel_append_only_restore_refusa_b154b650_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_append_only_restore_refusa_b154b650_l_0(mut cp_1: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
t_2 = __nm_ce976b50b3a22bcf2();
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.append_only.restore_refusal");
let mut t_4: Tstrata_types_Record;
let mut r_44: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_91f6afcc;
let mut r_12: Tstd_Option_f8e46209;
let mut x_13: Tstd_Option_f8e46209;
let mut r_42: Tstd_Option_ac72a09a;
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_c0f25c9a_u(t_8, a0.f_7.clone(), t_4.f_1.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_12 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_10: Tstd_Map_b6bfd7da;
let mut t_11: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
r_12 = k_std_map_get_2f66a4fd_u(t_11, v_10, t_4.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_14: u64;
let mut t_15: Big;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_14 = t_4.f_0.f_0;
t_15 = __nm_bofu(((t_14) as u128));
t_16 = __nm_bdec(t_15);
t_17 = t_4.f_1.f_0;
t_18 = __nm_cat(t_17, &*{", which is append-only and is never removed"});
t_19 = __nm_cat(__nm_tf321105e219487fa(), &*{t_18});
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = __nm_cat(__nm_ta6e099c9c6c36234(), &*{t_20});
r_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_21)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_22: Tstrata_types_Record;
let mut t_23: u8;
let mut t_24: u8;
let mut r_41: Tstd_Option_ac72a09a;
v_22 = __f0;
t_23 = (((v_22.f_2.clone()) == (t_4.f_2.clone())) as u8);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
let mut t_25: u64;
let mut t_26: Big;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Big;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_25 = t_4.f_0.f_0;
t_26 = __nm_bofu(((t_25) as u128));
t_27 = __nm_bdec(t_26);
t_28 = t_4.f_1.f_0;
t_29 = __nm_bofu(((v_22.f_2) as u128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_bofu(((t_4.f_2) as u128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(t_32, &*{", and an append-only record is never rewritten"});
t_34 = __nm_cat(__nm_tf8b5e9d7d67a954d(), &*{t_33});
t_35 = __nm_cat(t_30, &*{t_34});
t_36 = __nm_cat(__nm_t29174d8ab457b570(), &*{t_35});
t_37 = __nm_cat(t_28, &*{t_36});
t_38 = __nm_cat(__nm_tf321105e219487fa(), &*{t_37});
t_39 = __nm_cat(t_27, &*{t_38});
t_40 = __nm_cat(__nm_tec56fc97c4f09f77(), &*{t_39});
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_40)) };
} else {
r_41 = __nm_ce976b50b3a22bcf2();
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_44 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_44;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_append_only_restore_refusa_b154b650_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_3: u64;
let mut t_4: u64;
t_0 = __nm_ce976b50b3a22bcf2();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.append_only.restore_refusal");
let mut t_2: Tstrata_types_Record;
let mut r_42: Tstd_Option_ac72a09a;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_91f6afcc;
let mut r_10: Tstd_Option_f8e46209;
let mut x_11: Tstd_Option_f8e46209;
let mut r_40: Tstd_Option_ac72a09a;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_c0f25c9a_u(t_6, a1.f_7.clone(), t_2.f_1.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_10 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_8: Tstd_Map_b6bfd7da;
let mut t_9: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
r_10 = k_std_map_get_2f66a4fd_u(t_9, v_8, t_2.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_12: u64;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_12 = t_2.f_0.f_0;
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_bdec(t_13);
t_15 = t_2.f_1.f_0;
t_16 = __nm_cat(t_15, &*{", which is append-only and is never removed"});
t_17 = __nm_cat(__nm_tf321105e219487fa(), &*{t_16});
t_18 = __nm_cat(t_14, &*{t_17});
t_19 = __nm_cat(__nm_ta6e099c9c6c36234(), &*{t_18});
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_20: Tstrata_types_Record;
let mut t_21: u8;
let mut t_22: u8;
let mut r_39: Tstd_Option_ac72a09a;
v_20 = __f0;
t_21 = (((v_20.f_2.clone()) == (t_2.f_2.clone())) as u8);
t_22 = ((t_21) ^ (1u8));
if (t_22) != 0 {
let mut t_23: u64;
let mut t_24: Big;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
t_23 = t_2.f_0.f_0;
t_24 = __nm_bofu(((t_23) as u128));
t_25 = __nm_bdec(t_24);
t_26 = t_2.f_1.f_0;
t_27 = __nm_bofu(((v_20.f_2) as u128));
t_28 = __nm_bdec(t_27);
t_29 = __nm_bofu(((t_2.f_2) as u128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_30, &*{", and an append-only record is never rewritten"});
t_32 = __nm_cat(__nm_tf8b5e9d7d67a954d(), &*{t_31});
t_33 = __nm_cat(t_28, &*{t_32});
t_34 = __nm_cat(__nm_t29174d8ab457b570(), &*{t_33});
t_35 = __nm_cat(t_26, &*{t_34});
t_36 = __nm_cat(__nm_tf321105e219487fa(), &*{t_35});
t_37 = __nm_cat(t_25, &*{t_36});
t_38 = __nm_cat(__nm_tec56fc97c4f09f77(), &*{t_37});
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_38)) };
} else {
r_39 = __nm_ce976b50b3a22bcf2();
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_42 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_42;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

struct __nm_Ks {
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c3a553385cc7b6798: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c7541c5d03b436176: std::cell::RefCell<Option<Tstd_Option_d7d56b19>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cf1311f71696000e6: std::cell::RefCell<Option<Tstd_Option_6699705b>>,
__nm_t14d84d30aa82cbca: std::cell::RefCell<Option<Arc<String>>>,
__nm_t18bbe00a374091b3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t29174d8ab457b570: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ea8b79db4ec278d: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta6e099c9c6c36234: std::cell::RefCell<Option<Arc<String>>>,
__nm_tec56fc97c4f09f77: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf321105e219487fa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8b5e9d7d67a954d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c3a553385cc7b6798: std::cell::RefCell::new(None), __nm_c7541c5d03b436176: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cf1311f71696000e6: std::cell::RefCell::new(None), __nm_t14d84d30aa82cbca: std::cell::RefCell::new(None), __nm_t18bbe00a374091b3: std::cell::RefCell::new(None), __nm_t29174d8ab457b570: std::cell::RefCell::new(None), __nm_t6ea8b79db4ec278d: std::cell::RefCell::new(None), __nm_ta6e099c9c6c36234: std::cell::RefCell::new(None), __nm_tec56fc97c4f09f77: std::cell::RefCell::new(None), __nm_tf321105e219487fa: std::cell::RefCell::new(None), __nm_tf8b5e9d7d67a954d: std::cell::RefCell::new(None), k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9: std::cell::RefCell::new(None), k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c3a553385cc7b6798() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c3a553385cc7b6798, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C37) })) }
#[inline]
fn __nm_c7541c5d03b436176() -> Tstd_Option_d7d56b19 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7541c5d03b436176, || Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cf1311f71696000e6() -> Tstd_Option_6699705b { __NM_KS.with(|k| __nm_kget(&k.__nm_cf1311f71696000e6, || Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) })) }
#[inline]
fn __nm_t14d84d30aa82cbca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14d84d30aa82cbca, || Arc::new(String::from("append_only:no_update")))) }
#[inline]
fn __nm_t18bbe00a374091b3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t18bbe00a374091b3, || Arc::new(String::from("append_only:no_delete")))) }
#[inline]
fn __nm_t29174d8ab457b570() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t29174d8ab457b570, || Arc::new(String::from(" at version ")))) }
#[inline]
fn __nm_t6ea8b79db4ec278d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ea8b79db4ec278d, || Arc::new(String::from(" is append-only: record ")))) }
#[inline]
fn __nm_ta6e099c9c6c36234() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta6e099c9c6c36234, || Arc::new(String::from("AppendOnly: the snapshot lacks record ")))) }
#[inline]
fn __nm_tec56fc97c4f09f77() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tec56fc97c4f09f77, || Arc::new(String::from("AppendOnly: the snapshot holds record ")))) }
#[inline]
fn __nm_tf321105e219487fa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf321105e219487fa, || Arc::new(String::from(" of ")))) }
#[inline]
fn __nm_tf8b5e9d7d67a954d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8b5e9d7d67a954d, || Arc::new(String::from(", not ")))) }

