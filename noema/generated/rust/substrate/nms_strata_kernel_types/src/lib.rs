#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
}
}
r_15 = r_11;
}
_ => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
}
}
return r_15;
}

fn k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc__nm_init() -> Tstd_Option_7c596d00 {
return Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}

pub fn k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc() -> Tstd_Option_7c596d00 { __nm_konst(6188449479410163416u64, "k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc", k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc__nm_init) }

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
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
}
}
return r_6;
}

fn k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4() -> Tstd_Option_ac72a09a { __nm_konst(7415651297008379612u64, "k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4", k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4__nm_init) }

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
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_keec49daf();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k4938b627();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k7487580d();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f() -> Arc<String> { __nm_konst(9056736033346919102u64, "k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f", k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k4938b627__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k4938b627() -> Arc<String> { __nm_konst(15372935904513394628u64, "k_strata_kernel_types_Value_kind_9a8444fc_k4938b627", k_strata_kernel_types_Value_kind_9a8444fc_k4938b627__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k7487580d__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k7487580d() -> Arc<String> { __nm_konst(14940654123102793563u64, "k_strata_kernel_types_Value_kind_9a8444fc_k7487580d", k_strata_kernel_types_Value_kind_9a8444fc_k7487580d__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45() -> Arc<String> { __nm_konst(16514453169629394355u64, "k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45", k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0() -> Arc<String> { __nm_konst(17960929900154208082u64, "k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0", k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_keec49daf__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_keec49daf() -> Arc<String> { __nm_konst(2859775232710324690u64, "k_strata_kernel_types_Value_kind_9a8444fc_keec49daf", k_strata_kernel_types_Value_kind_9a8444fc_keec49daf__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894() -> Arc<String> { __nm_konst(4636924539079014102u64, "k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894", k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894__nm_init) }

pub fn k_strata_kernel_types_owner_role_01c29659(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_owner_role_01c29659_k5d714dac();
}

fn k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("owner")) };
}

pub fn k_strata_kernel_types_owner_role_01c29659_k5d714dac() -> Tstrata_types_RoleId { __nm_konst(8040875216784251679u64, "k_strata_kernel_types_owner_role_01c29659_k5d714dac", k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init) }

pub fn k_strata_kernel_types_public_role_c2db6245(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_public_role_c2db6245_k610d61a8();
}

fn k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("public")) };
}

pub fn k_strata_kernel_types_public_role_c2db6245_k610d61a8() -> Tstrata_types_RoleId { __nm_konst(8851235686654348084u64, "k_strata_kernel_types_public_role_c2db6245_k610d61a8", k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init) }

