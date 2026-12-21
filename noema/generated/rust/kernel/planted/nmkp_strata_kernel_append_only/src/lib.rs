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
use nmkp_strata_types_2::*;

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
let mut r_159: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_159 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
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
let mut x_155: Tstd_Option_6699705b;
let mut r_158: Tstrata_types_Result_bf6b37d9;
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
t_101 = k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f();
t_102 = t_101;
t_104 = 0u64;
t_105 = (t_100.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.append_only.guard");
let mut t_103: Tstrata_types_DeltaOp;
let mut r_154: Tstd_Option_6699705b;
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_100[__nm_ix(t_104)].clone();
{ let __nm_s = t_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
let mut r_152: Tstd_Option_6699705b;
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
let mut r_129: Tstd_Option_6699705b;
v_111 = __f0;
t_112 = (((1u64) < (v_111.f_2)) as u8);
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_114 = k_std_set_has_8a7a6b7d_u(t_113, x_26.clone(), v_111.f_1.clone());
t_115 = ((t_112) & (t_114));
t_116 = ((x_99) ^ (1u8));
t_117 = ((t_115) & (t_116));
if (t_117) != 0 {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: u64;
let mut t_122: Big;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_DomainError;
t_118 = k_strata_kernel_append_only_guard_35a2ce08_u_k9598089d();
t_119 = v_111.f_1.f_0;
t_120 = k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4();
t_121 = v_111.f_0.f_0;
t_122 = __nm_bofu(((t_121) as u128));
t_123 = __nm_bdec(t_122);
t_124 = k_strata_kernel_append_only_guard_35a2ce08_u_k85547bd4();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = __nm_cat(t_120, &*{t_125});
t_127 = __nm_cat(t_119, &*{t_126});
t_128 = k_strata_kernel_append_only_refusal_72671436_u(t_118, t_127);
r_129 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_128)) };
} else {
r_129 = k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f();
}
r_152 = r_129;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
let mut v_130: Tstrata_types_ObjectTypeId;
let mut v_131: Tstrata_types_RecordId;
let mut t_132: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_133: u8;
let mut r_143: Tstd_Option_6699705b;
v_130 = __f0;
v_131 = __f1;
t_132 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_133 = k_std_set_has_8a7a6b7d_u(t_132, x_26.clone(), v_130.clone());
if (t_133) != 0 {
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Big;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Tstrata_types_DomainError;
t_134 = k_strata_kernel_append_only_guard_35a2ce08_u_kf1d497ce();
t_135 = k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4();
t_136 = __nm_bofu(((v_131.f_0) as u128));
t_137 = __nm_bdec(t_136);
t_138 = k_strata_kernel_append_only_guard_35a2ce08_u_ke4884097();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = __nm_cat(t_135, &*{t_139});
t_141 = __nm_cat(v_130.f_0, &*{t_140});
t_142 = k_strata_kernel_append_only_refusal_72671436_u(t_134, t_141);
r_143 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_142)) };
} else {
r_143 = k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f();
}
r_152 = r_143;
}
_ => {
r_152 = k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f();
}
}
}
r_154 = r_152;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_154 = t_102;
}
_ => {
__nm_trap();
}
}
}
t_102 = r_154;
t_104 = (t_104).wrapping_add(1u64);
}
x_155 = t_102;
if (x_29) != 0 {
r_158 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
} else {
let mut r_157: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_157 = k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9();
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_156: Tstrata_types_DomainError;
v_156 = __f0;
r_157 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_156)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_157;
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is append-only: record "));
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4() -> Arc<String> { __nm_konst(6021807021410592755u64, "k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4", k_strata_kernel_append_only_guard_35a2ce08_u_k443022a4__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(9387802348872386984u64, "k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9", k_strata_kernel_append_only_guard_35a2ce08_u_k5d5794f9__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f() -> Tstd_Option_6699705b { __nm_konst(7888850387317501789u64, "k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f", k_strata_kernel_append_only_guard_35a2ce08_u_k7b46708f__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_k85547bd4__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be updated"));
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k85547bd4() -> Arc<String> { __nm_konst(1716830600880552726u64, "k_strata_kernel_append_only_guard_35a2ce08_u_k85547bd4", k_strata_kernel_append_only_guard_35a2ce08_u_k85547bd4__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_k9598089d__nm_init() -> Arc<String> {
return Arc::new(String::from("append_only:no_update"));
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_k9598089d() -> Arc<String> { __nm_konst(13143236769019912455u64, "k_strata_kernel_append_only_guard_35a2ce08_u_k9598089d", k_strata_kernel_append_only_guard_35a2ce08_u_k9598089d__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_ke4884097__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be deleted"));
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_ke4884097() -> Arc<String> { __nm_konst(11603570831863237724u64, "k_strata_kernel_append_only_guard_35a2ce08_u_ke4884097", k_strata_kernel_append_only_guard_35a2ce08_u_ke4884097__nm_init) }

fn k_strata_kernel_append_only_guard_35a2ce08_u_kf1d497ce__nm_init() -> Arc<String> {
return Arc::new(String::from("append_only:no_delete"));
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u_kf1d497ce() -> Arc<String> { __nm_konst(18424404201961042487u64, "k_strata_kernel_append_only_guard_35a2ce08_u_kf1d497ce", k_strata_kernel_append_only_guard_35a2ce08_u_kf1d497ce__nm_init) }

pub fn k_strata_kernel_append_only_refusal_72671436_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_append_only_refusal_72671436_u_kd04f8d90();
t_1 = k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4();
t_2 = Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1.clone() };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.append_only.refusal", &mut __t, __v); __t };
t_4 = k_strata_kernel_append_only_refusal_72671436_u_kc36ebf3a();
return Tstrata_types_DomainError { f_0: t_0, f_1: a1, f_2: t_3, f_3: t_4 };
}

fn k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(479493599530780926u64, "k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4", k_strata_kernel_append_only_refusal_72671436_u_k89a98bc4__nm_init) }

fn k_strata_kernel_append_only_refusal_72671436_u_kc36ebf3a__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_append_only_refusal_72671436_u_kc36ebf3a() -> Tstd_Option_d7d56b19 { __nm_konst(2158865864389358547u64, "k_strata_kernel_append_only_refusal_72671436_u_kc36ebf3a", k_strata_kernel_append_only_refusal_72671436_u_kc36ebf3a__nm_init) }

fn k_strata_kernel_append_only_refusal_72671436_u_kd04f8d90__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C37) };
}

pub fn k_strata_kernel_append_only_refusal_72671436_u_kd04f8d90() -> Tstrata_types_ErrorKind { __nm_konst(11066782792162189787u64, "k_strata_kernel_append_only_refusal_72671436_u_kd04f8d90", k_strata_kernel_append_only_refusal_72671436_u_kd04f8d90__nm_init) }

