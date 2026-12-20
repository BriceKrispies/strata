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

#[derive(Clone)]
pub struct Tstd_Map_59c400e5 {
pub f_0: Arc<Vec<Tstd_Tuple2_8c5ecf16>>,
}

impl Tstd_Map_59c400e5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_8ccc5199 {
pub f_0: Arc<Vec<Tstd_Tuple2_a5ce7670>>,
}

impl Tstd_Map_8ccc5199 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_8ccc5199 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_113152d7 {
C0,
C1(Tstrata_types_TenantOperationDef),
}
#[derive(Clone)]
pub struct Tstd_Option_113152d7 { pub v: Arc<__nm_Tstd_Option_113152d7> }

impl Tstd_Option_113152d7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_28706086 {
C0,
C1(Tstd_Tuple2_33a57399),
}
#[derive(Clone)]
pub struct Tstd_Option_28706086 { pub v: Arc<__nm_Tstd_Option_28706086> }

impl Tstd_Option_28706086 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_2fb2b9a5 {
C0,
C1(Tstrata_types_Intent),
}
#[derive(Clone)]
pub struct Tstd_Option_2fb2b9a5 { pub v: Arc<__nm_Tstd_Option_2fb2b9a5> }

impl Tstd_Option_2fb2b9a5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_3580dc77 {
C0,
C1(Arc<Vec<Tstrata_types_TenantOperationLeg>>),
}
#[derive(Clone)]
pub struct Tstd_Option_3580dc77 { pub v: Arc<__nm_Tstd_Option_3580dc77> }

impl Tstd_Option_3580dc77 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_39bada3f {
C0,
C1(Tstrata_types_TriggerDef),
}
#[derive(Clone)]
pub struct Tstd_Option_39bada3f { pub v: Arc<__nm_Tstd_Option_39bada3f> }

impl Tstd_Option_39bada3f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_3b4505b3 {
C0,
C1(Tstrata_types_LedgerPoolDecl),
}
#[derive(Clone)]
pub struct Tstd_Option_3b4505b3 { pub v: Arc<__nm_Tstd_Option_3b4505b3> }

impl Tstd_Option_3b4505b3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_3b4505b3 { v: Arc::new(__nm_Tstd_Option_3b4505b3::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_41bef1c5 {
C0,
C1(Tstrata_types_StateRevision),
}
#[derive(Clone)]
pub struct Tstd_Option_41bef1c5 { pub v: Arc<__nm_Tstd_Option_41bef1c5> }

impl Tstd_Option_41bef1c5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_44cd6790 {
C0,
C1(Tstd_Tuple3_16466d56),
}
#[derive(Clone)]
pub struct Tstd_Option_44cd6790 { pub v: Arc<__nm_Tstd_Option_44cd6790> }

impl Tstd_Option_44cd6790 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_52fe7aae {
C0,
C1(Tstrata_types_ViewSection),
}
#[derive(Clone)]
pub struct Tstd_Option_52fe7aae { pub v: Arc<__nm_Tstd_Option_52fe7aae> }

impl Tstd_Option_52fe7aae {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_52fe7aae { v: Arc::new(__nm_Tstd_Option_52fe7aae::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_5aae9829 {
C0,
C1(Tstd_Tuple2_5c9deaf4),
}
#[derive(Clone)]
pub struct Tstd_Option_5aae9829 { pub v: Arc<__nm_Tstd_Option_5aae9829> }

impl Tstd_Option_5aae9829 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_67697896 {
C0,
C1(Tstrata_types_ConstraintDef),
}
#[derive(Clone)]
pub struct Tstd_Option_67697896 { pub v: Arc<__nm_Tstd_Option_67697896> }

impl Tstd_Option_67697896 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_67697896 { v: Arc::new(__nm_Tstd_Option_67697896::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_6ec737ea {
C0,
C1(Tstrata_types_UniqueDef),
}
#[derive(Clone)]
pub struct Tstd_Option_6ec737ea { pub v: Arc<__nm_Tstd_Option_6ec737ea> }

impl Tstd_Option_6ec737ea {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_78041ebc {
C0,
C1(Tstrata_types_HeldChange),
}
#[derive(Clone)]
pub struct Tstd_Option_78041ebc { pub v: Arc<__nm_Tstd_Option_78041ebc> }

impl Tstd_Option_78041ebc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_7beab53f {
C0,
C1(Tstrata_types_TenantSchema),
}
#[derive(Clone)]
pub struct Tstd_Option_7beab53f { pub v: Arc<__nm_Tstd_Option_7beab53f> }

impl Tstd_Option_7beab53f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_a250239d {
C0,
C1(Tstrata_types_InstalledProduct),
}
#[derive(Clone)]
pub struct Tstd_Option_a250239d { pub v: Arc<__nm_Tstd_Option_a250239d> }

impl Tstd_Option_a250239d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_b2aeaf5b {
C0,
C1(Tstrata_types_LedgerUnitDecl),
}
#[derive(Clone)]
pub struct Tstd_Option_b2aeaf5b { pub v: Arc<__nm_Tstd_Option_b2aeaf5b> }

impl Tstd_Option_b2aeaf5b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_b2aeaf5b { v: Arc::new(__nm_Tstd_Option_b2aeaf5b::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_ccceeea5 {
C0,
C1(Tstd_Map_8ccc5199),
}
#[derive(Clone)]
pub struct Tstd_Option_ccceeea5 { pub v: Arc<__nm_Tstd_Option_ccceeea5> }

impl Tstd_Option_ccceeea5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_d7450b5e {
C0,
C1(Tstd_Map_53439446),
}
#[derive(Clone)]
pub struct Tstd_Option_d7450b5e { pub v: Arc<__nm_Tstd_Option_d7450b5e> }

impl Tstd_Option_d7450b5e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_e1c79640 {
C0,
C1(Tstrata_types_HoldRule),
}
#[derive(Clone)]
pub struct Tstd_Option_e1c79640 { pub v: Arc<__nm_Tstd_Option_e1c79640> }

impl Tstd_Option_e1c79640 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_e85340a8 {
C0,
C1(Tstrata_types_HeldOperation),
}
#[derive(Clone)]
pub struct Tstd_Option_e85340a8 { pub v: Arc<__nm_Tstd_Option_e85340a8> }

impl Tstd_Option_e85340a8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_f234e490 {
C0,
C1(Tstrata_types_TeamDef),
}
#[derive(Clone)]
pub struct Tstd_Option_f234e490 { pub v: Arc<__nm_Tstd_Option_f234e490> }

impl Tstd_Option_f234e490 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Set_b3bc1daf {
pub f_0: Arc<Vec<Tstd_Tuple2_da862ef4>>,
}

impl Tstd_Set_b3bc1daf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_b3bc1daf { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Set_bdc8c710 {
pub f_0: Arc<Vec<Tstd_Tuple2_8f02d251>>,
}

impl Tstd_Set_bdc8c710 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_09a90051 {
pub f_0: Tstrata_types_State,
pub f_1: Arc<Vec<Tstrata_types_TransitionResult>>,
}

impl Tstd_Tuple2_09a90051 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_09a90051 { f_0: Tstrata_types_State { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) }, f_2: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_168a05a7 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: u8,
}

impl Tstd_Tuple2_168a05a7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_168a05a7 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_19b4253f {
pub f_0: Tstrata_types_Result_bf59562b,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_19b4253f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_19b4253f { f_0: Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(Arc::<str>::from(""))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2095af4f {
pub f_0: Tstrata_types_Record,
pub f_1: Tstrata_types_Record,
}

impl Tstd_Tuple2_2095af4f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2095af4f { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2e382d75 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_types_TenantState,
}

impl Tstd_Tuple2_2e382d75 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2e382d75 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_33a57399 {
pub f_0: Tstrata_types_Action,
pub f_1: Tstrata_types_Resource,
}

impl Tstd_Tuple2_33a57399 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_33a57399 { f_0: Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) }, f_1: Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4e3a805f {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_4e3a805f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4e3a805f { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5c9deaf4 {
pub f_0: Arc<str>,
pub f_1: Tstrata_types_PrincipalId,
}

impl Tstd_Tuple2_5c9deaf4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c9deaf4 { f_0: Arc::<str>::from(""), f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6f51de83 {
pub f_0: Arc<Vec<Tstd_Tuple2_33a57399>>,
pub f_1: Tstd_Set_284063f7,
}

impl Tstd_Tuple2_6f51de83 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6f51de83 { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_799702c2 {
pub f_0: Big,
pub f_1: Arc<Vec<Tstrata_types_LedgerLimit>>,
}

impl Tstd_Tuple2_799702c2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_799702c2 { f_0: Big::default(), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8c5ecf16 {
pub f_0: Tstd_Tuple2_8f02d251,
pub f_1: u64,
}

impl Tstd_Tuple2_8c5ecf16 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8c5ecf16 { f_0: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } }, f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8f02d251 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
}

impl Tstd_Tuple2_8f02d251 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_98faaeaa {
pub f_0: Tstd_Set_434a496e,
pub f_1: Tstd_Option_f8e46209,
}

impl Tstd_Tuple2_98faaeaa {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_98faaeaa { f_0: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9bbf397c {
pub f_0: Arc<str>,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_9bbf397c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9bbf397c { f_0: Arc::<str>::from(""), f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a5ce7670 {
pub f_0: Tstrata_types_WorkflowId,
pub f_1: Arc<str>,
}

impl Tstd_Tuple2_a5ce7670 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a5ce7670 { f_0: Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_da862ef4 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
}

impl Tstd_Tuple2_da862ef4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_da862ef4 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e69f42ba {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_types_TransitionResult,
}

impl Tstd_Tuple2_e69f42ba {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e69f42ba { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_16466d56 {
pub f_0: Tstrata_types_TenantOperationPostingOwner,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstd_Option_28e54c83,
}

impl Tstd_Tuple3_16466d56 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_16466d56 { f_0: Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C0) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_1c1ab26c {
pub f_0: Tstrata_types_ObjectTypeDef,
pub f_1: Tstrata_types_FieldDef,
pub f_2: u8,
}

impl Tstd_Tuple3_1c1ab26c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_1c1ab26c { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstrata_types_FieldDef { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) }, f_3: 0u8, f_4: 0u8, f_5: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_6: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_7: Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) }, f_8: Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) }, f_9: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) } }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_bf0e2766 {
pub f_0: Tstd_Set_9f8c6afd,
pub f_1: Tstd_Set_9f8c6afd,
pub f_2: u8,
}

impl Tstd_Tuple3_bf0e2766 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_bf0e2766 { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_c8c9642c {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstd_Option_28e54c83,
pub f_2: Tstrata_types_AggregateDef,
pub f_3: Arc<Vec<Tstd_Tuple2_51a06575>>,
}

impl Tstd_Tuple4_c8c9642c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_c8c9642c { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_2: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_5f6c2af9 {
pub f_0: Arc<str>,
pub f_1: Tstrata_types_TenantId,
pub f_2: Tstrata_types_LedgerOwner,
pub f_3: Tstrata_types_LedgerUnit,
pub f_4: Arc<str>,
}

impl Tstd_Tuple5_5f6c2af9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_5f6c2af9 { f_0: Arc::<str>::from(""), f_1: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) }, f_3: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub struct Tstrata_types_AutomationDecline {
pub f_0: Tstrata_types_TriggerId,
pub f_1: Tstrata_types_WorkflowId,
pub f_2: u64,
pub f_3: u32,
pub f_4: Tstrata_types_AutomationExceptionReason,
pub f_5: Arc<str>,
}

impl Tstrata_types_AutomationDecline {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_AutomationDecline { f_0: Tstrata_types_TriggerId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: 0u32, f_4: Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) }, f_5: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_AutomationExceptionReason {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
C7,
C8,
C9,
}
#[derive(Clone)]
pub struct Tstrata_types_AutomationExceptionReason { pub v: Arc<__nm_Tstrata_types_AutomationExceptionReason> }

impl Tstrata_types_AutomationExceptionReason {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_types_AutomationStart {
pub f_0: Tstrata_types_TriggerId,
pub f_1: Tstrata_types_WorkflowId,
pub f_2: u64,
pub f_3: u32,
pub f_4: Tstrata_types_PrincipalId,
pub f_5: Tstd_Option_1e1b3699,
pub f_6: Tstrata_types_SchemaVersion,
pub f_7: Tstd_Option_ac72a09a,
pub f_8: Tstd_Map_7ba94ddd,
}

impl Tstrata_types_AutomationStart {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_AutomationStart { f_0: Tstrata_types_TriggerId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: 0u32, f_4: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_DeltaOp {
C0(Arc<str>),
C1(Tstrata_types_TenantSchema),
C2(Tstrata_types_PrincipalId, Tstd_Set_a4e5261e),
C3(Tstrata_types_Record),
C4(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId),
C5(Tstrata_types_SettingOverride),
C6(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Arc<str>),
C7(Tstrata_types_SettingId, u64),
C8(Tstrata_types_LedgerDelta),
C9(Tstrata_types_SummaryDelta),
}
#[derive(Clone)]
pub struct Tstrata_types_DeltaOp { pub v: Arc<__nm_Tstrata_types_DeltaOp> }

impl Tstrata_types_DeltaOp {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C0(Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub struct Tstrata_types_DomainEvent {
pub f_0: Tstrata_types_TenantId,
pub f_1: u64,
pub f_2: Tstrata_types_StateRevision,
pub f_3: Tstrata_types_Timestamp,
pub f_4: Tstrata_types_Principal,
pub f_5: Arc<str>,
pub f_6: Tstrata_types_EventBody,
}

impl Tstrata_types_DomainEvent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_DomainEvent { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: 0u64, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_5: Arc::<str>::from(""), f_6: Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(Arc::<str>::from(""))) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Effect {
C0(u64),
C1(Tstrata_types_PrincipalId),
C2(Tstrata_types_AutomationStart),
C3(Tstrata_types_AutomationDecline),
}
#[derive(Clone)]
pub struct Tstrata_types_Effect { pub v: Arc<__nm_Tstrata_types_Effect> }

impl Tstrata_types_Effect {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(0u64)) } }
}

#[derive(Clone)]
pub struct Tstrata_types_ErasedRecord {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
pub f_2: Arc<Vec<Tstrata_types_FieldId>>,
}

impl Tstrata_types_ErasedRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_ErasedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_EventBody {
C0(Arc<str>),
C1(Tstrata_types_SchemaVersion, Arc<Vec<Arc<str>>>, u64),
C2(Tstrata_types_PrincipalId, Tstd_Set_a4e5261e),
C3(Tstrata_types_Record),
C4(Tstrata_types_Record, Tstrata_types_Record, Tstd_Option_ccceeea5),
C5(Tstrata_types_Record),
C6(Tstrata_types_WorkflowId, Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C7(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Arc<str>),
C8(Tstrata_types_LedgerAccountId, Tstrata_types_LedgerOwner, Tstrata_types_LedgerUnit, Tstrata_types_LedgerScope, Tstrata_types_LedgerAmount, Tstrata_types_LedgerAmount, Tstrata_types_LedgerAmount, u64, Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_EventBody { pub v: Arc<__nm_Tstrata_types_EventBody> }

impl Tstrata_types_EventBody {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_ExistingData {
C0,
C1,
}
#[derive(Clone)]
pub struct Tstrata_types_ExistingData { pub v: Arc<__nm_Tstrata_types_ExistingData> }

impl Tstrata_types_ExistingData {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_ExistingData { v: Arc::new(__nm_Tstrata_types_ExistingData::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_HoldDecision {
C0,
C1,
}
#[derive(Clone)]
pub struct Tstrata_types_HoldDecision { pub v: Arc<__nm_Tstrata_types_HoldDecision> }

impl Tstrata_types_HoldDecision {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Intent {
C0(Arc<str>, Tstrata_types_PrincipalId),
C1(Arc<Vec<Tstrata_types_SchemaChange>>, Tstd_Option_5fb31810, Tstrata_types_ExistingData),
C2(Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C3(Tstrata_types_PrincipalId, Tstrata_types_RoleId, Tstrata_types_ObjectTypeId, Tstrata_types_Expr),
C4(Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C5(Tstrata_types_TeamId, Arc<str>),
C6(Tstrata_types_TeamId, Tstrata_types_RoleId),
C7(Tstrata_types_TeamId, Tstrata_types_RoleId),
C8(Tstrata_types_TeamId, Tstrata_types_PrincipalId),
C9(Tstrata_types_TeamId, Tstrata_types_PrincipalId),
C10(Tstrata_types_InvitationId, Arc<str>, Tstd_Set_a4e5261e),
C11(Tstrata_types_InvitationId),
C12(Tstrata_types_InvitationId),
C13(Tstrata_types_ObjectTypeId, Tstd_Map_53439446),
C14(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, Tstd_Map_53439446, Tstd_Option_dc91a3d8),
C15(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, Tstd_Option_dc91a3d8),
C16(Tstrata_types_PrincipalId, Tstd_Option_e247e6e2, Tstd_Option_9c2dd50d, Arc<Vec<Tstrata_types_ObjectTypeId>>, Arc<Vec<Tstrata_types_InvitationId>>),
C17(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Tstd_Option_55a4d743, Tstd_Option_c822ccc5, u64),
C18(Tstrata_types_TenantOperationId, Tstd_Map_7ba94ddd, Arc<str>),
C19(Arc<Vec<Tstrata_types_LedgerPostingRequest>>),
C20(Tstrata_types_LedgerTransaction),
C21(Tstrata_types_LedgerUnit, Tstrata_types_Timestamp),
C22(Tstrata_types_ObjectTypeId, Arc<Vec<Tstrata_types_RecordId>>),
C23(Tstrata_types_ObjectTypeId, Tstd_Option_9c2dd50d),
C24(Tstrata_types_HeldChange, Tstrata_types_CapabilityName, Tstd_Option_1e1b3699),
C25(Tstrata_types_HeldOperationId, Tstrata_types_HoldDecision, u64, Tstd_Option_ac72a09a),
C26(Tstrata_types_PrincipalId, Tstrata_types_RoleId, Tstrata_types_ObjectTypeId),
}
#[derive(Clone)]
pub struct Tstrata_types_Intent { pub v: Arc<__nm_Tstrata_types_Intent> }

impl Tstrata_types_Intent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(Arc::<str>::from(""), Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerBalance {
pub f_0: Tstrata_types_LedgerAccountId,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstrata_types_LedgerAmount,
pub f_3: u64,
pub f_4: Tstd_Option_19a690c6,
}

impl Tstrata_types_LedgerBalance {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_LedgerDefinitionRef {
C0(Tstrata_types_LedgerUnit),
C1(Tstrata_types_LedgerPoolName),
C2(Tstrata_types_LedgerUnit, Tstd_Option_fa0a2375, Tstd_Option_19a690c6),
}
#[derive(Clone)]
pub struct Tstrata_types_LedgerDefinitionRef { pub v: Arc<__nm_Tstrata_types_LedgerDefinitionRef> }

impl Tstrata_types_LedgerDefinitionRef {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerDefinitionRef { v: Arc::new(__nm_Tstrata_types_LedgerDefinitionRef::C0(Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_LedgerDelta {
C0(Tstrata_types_LedgerAccount),
C1(Tstrata_types_LedgerEntry),
C2(Tstrata_types_LedgerLimit),
C3(Tstrata_types_LedgerOwner, Tstrata_types_LedgerUnit, Tstrata_types_LedgerScope),
}
#[derive(Clone)]
pub struct Tstrata_types_LedgerDelta { pub v: Arc<__nm_Tstrata_types_LedgerDelta> }

impl Tstrata_types_LedgerDelta {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(Tstrata_types_LedgerAccount { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) }, f_2: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_LedgerScope { f_0: Arc::<str>::from("") }, f_4: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Arc::new(Vec::new()), f_8: Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } })) } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerLeg {
pub f_0: Tstrata_types_LedgerOwner,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstrata_types_LedgerAmount,
pub f_3: Tstd_Option_19a690c6,
}

impl Tstrata_types_LedgerLeg {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerLeg { f_0: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerPostingRequest {
pub f_0: Tstrata_types_LedgerOwner,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstrata_types_LedgerAmount,
pub f_3: Arc<str>,
pub f_4: Arc<str>,
pub f_5: Tstd_Option_dc91a3d8,
pub f_6: Tstd_Option_19a690c6,
}

impl Tstrata_types_LedgerPostingRequest {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerPostingRequest { f_0: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_6: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerPostingResult {
pub f_0: Tstrata_types_LedgerEntry,
pub f_1: Tstrata_types_LedgerBalance,
pub f_2: u8,
}

impl Tstrata_types_LedgerPostingResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerTransaction {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Tstd_Option_1e1b3699,
pub f_4: Arc<Vec<Tstrata_types_LedgerLeg>>,
}

impl Tstrata_types_LedgerTransaction {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerTransaction { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Output {
C0,
C1(Tstrata_types_SchemaVersion),
C2,
C3(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, u64),
C4(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId),
C5(Arc<Vec<Tstrata_types_ErasedRecord>>, u8, Arc<Vec<Tstrata_types_TeamId>>, Arc<Vec<Tstrata_types_InvitationId>>, Arc<Vec<Arc<str>>>, u8, Tstd_Option_e247e6e2, Tstd_Option_9c2dd50d),
C6(u64, u8, Tstd_Option_9c2dd50d),
C7(Tstrata_types_SettingId, u64),
C8(Tstrata_types_TenantOperationId, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_LedgerEntry>>),
C9(Arc<Vec<Tstrata_types_LedgerPostingResult>>),
C10(Tstrata_types_ObjectTypeId, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Arc<str>>>),
C11(Tstrata_types_HeldOperationId, Tstrata_types_CapabilityName, Tstrata_types_Timestamp),
C12(Tstrata_types_HeldOperationId, Tstrata_types_HoldState, u64),
}
#[derive(Clone)]
pub struct Tstrata_types_Output { pub v: Arc<__nm_Tstrata_types_Output> }

impl Tstrata_types_Output {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_05666df5 {
C0(Arc<Vec<Tstrata_types_Record>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_05666df5 { pub v: Arc<__nm_Tstrata_types_Result_05666df5> }

impl Tstrata_types_Result_05666df5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_0cdf51ad {
C0(Arc<Vec<Tstrata_types_Expr>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0cdf51ad { pub v: Arc<__nm_Tstrata_types_Result_0cdf51ad> }

impl Tstrata_types_Result_0cdf51ad {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_0debdeea {
C0(Arc<Vec<Tstrata_types_OrderKey>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0debdeea { pub v: Arc<__nm_Tstrata_types_Result_0debdeea> }

impl Tstrata_types_Result_0debdeea {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_10f6ef81 {
C0(Tstd_Option_dc91a3d8),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_10f6ef81 { pub v: Arc<__nm_Tstrata_types_Result_10f6ef81> }

impl Tstrata_types_Result_10f6ef81 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_11cfdfbe {
C0(Tstrata_types_AutomationStep),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_11cfdfbe { pub v: Arc<__nm_Tstrata_types_Result_11cfdfbe> }

impl Tstrata_types_Result_11cfdfbe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Tstd_Map_43abfc77 { f_0: Arc::new(Vec::new()) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_29c0e324 {
C0(Tstd_Tuple2_09a90051),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_29c0e324 { pub v: Arc<__nm_Tstrata_types_Result_29c0e324> }

impl Tstrata_types_Result_29c0e324 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(Tstd_Tuple2_09a90051 { f_0: Tstrata_types_State { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) }, f_2: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_335fe3b6 {
C0(Tstd_Map_43abfc77),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_335fe3b6 { pub v: Arc<__nm_Tstrata_types_Result_335fe3b6> }

impl Tstrata_types_Result_335fe3b6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(Tstd_Map_43abfc77 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_358e0e88 {
C0(Tstd_Option_b7a94a80),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_358e0e88 { pub v: Arc<__nm_Tstrata_types_Result_358e0e88> }

impl Tstrata_types_Result_358e0e88 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_45087c4d {
C0(Arc<Vec<Tstrata_types_FieldId>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_45087c4d { pub v: Arc<__nm_Tstrata_types_Result_45087c4d> }

impl Tstrata_types_Result_45087c4d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_51e0da99 {
C0(Tstrata_types_Expr),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_51e0da99 { pub v: Arc<__nm_Tstrata_types_Result_51e0da99> }

impl Tstrata_types_Result_51e0da99 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5a91c367 {
C0(Arc<Vec<Tstrata_types_AggregateDef>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5a91c367 { pub v: Arc<__nm_Tstrata_types_Result_5a91c367> }

impl Tstrata_types_Result_5a91c367 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_68a988c6 {
C0(Arc<Vec<Tstrata_types_WorkflowTransition>>),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_68a988c6 { pub v: Arc<__nm_Tstrata_types_Result_68a988c6> }

impl Tstrata_types_Result_68a988c6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_738e0f60 {
C0(Tstrata_types_TransitionResult),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_738e0f60 { pub v: Arc<__nm_Tstrata_types_Result_738e0f60> }

impl Tstrata_types_Result_738e0f60 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_761ff79a {
C0(Tstrata_types_Result_05666df5),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_761ff79a { pub v: Arc<__nm_Tstrata_types_Result_761ff79a> }

impl Tstrata_types_Result_761ff79a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(Arc::new(Vec::new()))) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_97c8c0c9 {
C0(Tstrata_types_Json),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_97c8c0c9 { pub v: Arc<__nm_Tstrata_types_Result_97c8c0c9> }

impl Tstrata_types_Result_97c8c0c9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_9f986ba3 {
C0(Tstd_Option_28e54c83),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_9f986ba3 { pub v: Arc<__nm_Tstrata_types_Result_9f986ba3> }

impl Tstrata_types_Result_9f986ba3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_9fde56c7 {
C0(Tstd_Map_fbadeb07),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_9fde56c7 { pub v: Arc<__nm_Tstrata_types_Result_9fde56c7> }

impl Tstrata_types_Result_9fde56c7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(Tstd_Map_fbadeb07 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_a3dd50c8 {
C0(Tstrata_types_Output),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_a3dd50c8 { pub v: Arc<__nm_Tstrata_types_Result_a3dd50c8> }

impl Tstrata_types_Result_a3dd50c8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_a483b3ec {
C0(Tstd_Option_477ee66a),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_a483b3ec { pub v: Arc<__nm_Tstrata_types_Result_a483b3ec> }

impl Tstrata_types_Result_a483b3ec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_ac914ddd {
C0(Tstd_Map_be31dcb4),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_ac914ddd { pub v: Arc<__nm_Tstrata_types_Result_ac914ddd> }

impl Tstrata_types_Result_ac914ddd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(Tstd_Map_be31dcb4 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_af4f4cf7 {
C0(Tstd_Option_e79a6ca2),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_af4f4cf7 { pub v: Arc<__nm_Tstrata_types_Result_af4f4cf7> }

impl Tstrata_types_Result_af4f4cf7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_af9d5fe1 {
C0(Tstd_Option_e67dac91),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_af9d5fe1 { pub v: Arc<__nm_Tstrata_types_Result_af9d5fe1> }

impl Tstrata_types_Result_af9d5fe1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_b0cdcc13 {
C0(Tstd_Option_a1c65d1b),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_b0cdcc13 { pub v: Arc<__nm_Tstrata_types_Result_b0cdcc13> }

impl Tstrata_types_Result_b0cdcc13 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_bf6b37d9 {
C0(u8),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_bf6b37d9 { pub v: Arc<__nm_Tstrata_types_Result_bf6b37d9> }

impl Tstrata_types_Result_bf6b37d9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_cc5ebdc6 {
C0(Tstrata_types_ViewDef),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cc5ebdc6 { pub v: Arc<__nm_Tstrata_types_Result_cc5ebdc6> }

impl Tstrata_types_Result_cc5ebdc6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(Tstrata_types_ViewDef { f_0: Tstrata_types_ViewId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Tstd_Map_fbadeb07 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_db3949fc {
C0(Tstd_Map_24ea284f),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_db3949fc { pub v: Arc<__nm_Tstrata_types_Result_db3949fc> }

impl Tstrata_types_Result_db3949fc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(Tstd_Map_24ea284f { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e536e12a {
C0(Tstrata_types_ObjectTypeDef),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e536e12a { pub v: Arc<__nm_Tstrata_types_Result_e536e12a> }

impl Tstrata_types_Result_e536e12a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e830d00b {
C0(Arc<str>),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e830d00b { pub v: Arc<__nm_Tstrata_types_Result_e830d00b> }

impl Tstrata_types_Result_e830d00b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_ef75d7ff {
C0(Tstrata_types_ViewSection),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_ef75d7ff { pub v: Arc<__nm_Tstrata_types_Result_ef75d7ff> }

impl Tstrata_types_Result_ef75d7ff {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(Tstrata_types_ViewSection { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstd_Map_be31dcb4 { f_0: Arc::new(Vec::new()) }, f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: 0u8, f_5: Tstd_Option_b8b0810d { v: Arc::new(__nm_Tstd_Option_b8b0810d::C0) }, f_6: Tstd_Option_cc8dbedf { v: Arc::new(__nm_Tstd_Option_cc8dbedf::C0) }, f_7: Tstd_Option_6e9b9f74 { v: Arc::new(__nm_Tstd_Option_6e9b9f74::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_fc8d3ee0 {
C0(Arc<Vec<Tstrata_types_TransitionResult>>),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fc8d3ee0 { pub v: Arc<__nm_Tstrata_types_Result_fc8d3ee0> }

impl Tstrata_types_Result_fc8d3ee0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_fda84735 {
C0(Tstrata_types_FieldId),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fda84735 { pub v: Arc<__nm_Tstrata_types_Result_fda84735> }

impl Tstrata_types_Result_fda84735 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(Tstrata_types_FieldId { f_0: Arc::<str>::from("") })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_SchemaChange {
C0(Tstrata_types_ObjectTypeId, Arc<str>),
C1(Tstrata_types_ObjectTypeId, Tstrata_types_FieldDef),
C2(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Arc<str>, Tstrata_types_ObjectTypeId, Tstrata_types_OnDelete, u8),
C3(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C4(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintDef),
C5(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C6(Tstrata_types_RoleDef),
C7(Tstrata_types_RoleId, Arc<Vec<Tstrata_types_Permission>>),
C8(Tstrata_types_PolicyDef),
C9(Tstrata_types_PolicyId),
C10(Tstrata_types_WorkflowDef),
C11(Tstrata_types_WorkflowId),
C12(Tstrata_types_QueryDef),
C13(Tstrata_types_QueryId),
C14(Tstrata_types_ViewDef),
C15(Tstrata_types_ViewId),
C16(Tstrata_types_TriggerDef),
C17(Tstrata_types_TriggerId),
C18(Tstrata_types_AutomationDef),
C19(Tstrata_types_WorkflowId),
C20(Tstrata_types_TenantOperationDef),
C21(Tstrata_types_TenantOperationId),
C22(Tstrata_types_ObjectTypeId, Tstrata_types_UniqueDef),
C23(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C24(Tstrata_types_SettingDef),
C25(Tstrata_types_SettingId),
C26(Tstrata_types_CapabilityDef),
C27(Tstrata_types_CapabilityName),
C28(Tstrata_types_LedgerUnitDecl),
C29(Tstrata_types_LedgerPoolDecl),
C30(Tstrata_types_LedgerLimit),
C31(Tstrata_types_LedgerDefinitionRef),
C32(Tstrata_types_ObjectTypeId, Tstrata_types_RetentionRule),
C33(Tstrata_types_ObjectTypeId),
C34(Tstrata_types_ObjectTypeId, Tstrata_types_PublicationDef),
C35(Tstrata_types_ObjectTypeId),
C36(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C37(Tstrata_types_ObjectTypeId),
C38(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C39(Tstrata_types_ObjectTypeId),
C40(Tstrata_types_ObjectTypeId, u8),
C41(Tstrata_types_RoleId),
C42(Tstrata_types_MailTemplateDecl),
C43(Tstrata_types_TemplateId),
C44(Tstrata_types_NoticeTemplateDecl),
C45(Tstrata_types_TemplateId),
C46(Tstrata_types_TokenDecl),
C47(Arc<str>),
C48(Tstrata_types_InstalledProduct),
C49(Tstrata_types_ProductId),
C50(Tstrata_types_ObjectTypeId, Arc<Vec<Tstrata_types_FieldId>>),
C51(Tstrata_types_ObjectTypeId),
C52(Tstrata_types_ObjectTypeId),
C53(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldId),
C54(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldId, Tstrata_types_FieldId),
C55(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldType, Tstrata_types_Expr, Tstrata_types_Expr, Tstd_Option_b2614e51),
C56(Arc<str>, Tstrata_types_UiElement),
C57(Arc<str>),
C58(Tstrata_types_HoldRule),
C59(Tstrata_types_HoldRuleId),
C60(Tstrata_types_SeparationDef),
C61(Tstrata_types_SeparationId),
}
#[derive(Clone)]
pub struct Tstrata_types_SchemaChange { pub v: Arc<__nm_Tstrata_types_SchemaChange> }

impl Tstrata_types_SchemaChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub struct Tstrata_types_StateDelta {
pub f_0: Tstrata_types_TenantId,
pub f_1: Tstd_Option_41bef1c5,
pub f_2: Tstrata_types_StateRevision,
pub f_3: u64,
pub f_4: u64,
pub f_5: Arc<Vec<Tstrata_types_DeltaOp>>,
}

impl Tstrata_types_StateDelta {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_SummaryChange {
C0(Arc<Vec<Tstrata_types_SummaryGroup>>),
C1(u8),
C2,
C3(Tstrata_types_SummaryState),
}
#[derive(Clone)]
pub struct Tstrata_types_SummaryChange { pub v: Arc<__nm_Tstrata_types_SummaryChange> }

impl Tstrata_types_SummaryChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_types_SummaryDelta {
pub f_0: Arc<str>,
pub f_1: Tstrata_types_SchemaVersion,
pub f_2: Tstrata_types_SummaryChange,
}

impl Tstrata_types_SummaryDelta {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_SummaryDelta { f_0: Arc::<str>::from(""), f_1: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_2: Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(Arc::new(Vec::new()))) } } }
}

#[derive(Clone)]
pub struct Tstrata_types_TransitionResult {
pub f_0: Tstrata_types_StateDelta,
pub f_1: Arc<Vec<Tstrata_types_DomainEvent>>,
pub f_2: Arc<Vec<Tstrata_types_Effect>>,
pub f_3: Arc<Vec<Tstrata_types_Check>>,
pub f_4: Tstrata_types_Output,
}

impl Tstrata_types_TransitionResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
}

pub fn k_std_Map_eq_05ba824a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a2: Tstd_Map_ce0fae1e, mut a3: Tstd_Map_ce0fae1e) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_f8850f8a| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
t_0 = k_std_Tuple2_eq_0db55953(a0);
t_1 = (&*(t_0))(a1);
t_2 = a2.f_0.clone();
t_3 = a3.f_0.clone();
return k_std_eq_array_c8d9d262_u(t_1, t_2, t_3);
}

pub fn k_std_Map_eq_5e9d33d7_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a2: Tstd_Map_fbadeb07, mut a3: Tstd_Map_fbadeb07) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = k_std_Tuple2_eq_646a374d(a0);
t_1 = (&*(t_0))(a1);
t_2 = a2.f_0.clone();
t_3 = a3.f_0.clone();
return k_std_eq_array_c45a5769_u(t_1, t_2, t_3);
}

pub fn k_std_Map_eq_839ff9e1(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { k_std_Map_eq_839ff9e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>) };
}

pub fn k_std_Map_eq_839ff9e1_l_0(mut cp_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { k_std_Map_eq_839ff9e1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>) };
}

pub fn k_std_Map_eq_839ff9e1_l_1(mut cp_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> u8 { k_std_Map_eq_839ff9e1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>) };
}

pub fn k_std_Map_eq_839ff9e1_l_2(mut cp_3: Tstd_Map_be31dcb4, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Map_be31dcb4) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>);
let mut t_8: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
t_5 = k_std_Tuple2_eq_d4a99ebc(cp_4);
t_7 = (&*(t_5))(cp_6);
t_8 = cp_3.f_0.clone();
t_9 = a0.f_0.clone();
return k_std_eq_array_532b1203_u(t_7, t_8, t_9);
}

pub fn k_std_Map_eq_839ff9e1_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a2: Tstd_Map_be31dcb4, mut a3: Tstd_Map_be31dcb4) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
t_0 = k_std_Tuple2_eq_d4a99ebc(a0);
t_1 = (&*(t_0))(a1);
t_2 = a2.f_0.clone();
t_3 = a3.f_0.clone();
return k_std_eq_array_532b1203_u(t_1, t_2, t_3);
}

pub fn k_std_Map_eq_a4c56ef8_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a2: Tstd_Map_43abfc77, mut a3: Tstd_Map_43abfc77) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
t_0 = k_std_Tuple2_eq_9b8f303c(a0);
t_1 = (&*(t_0))(a1);
t_2 = a2.f_0.clone();
t_3 = a3.f_0.clone();
return k_std_eq_array_5db3ea26_u(t_1, t_2, t_3);
}

pub fn k_std_Map_eq_d74e52a4_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a2: Tstd_Map_24ea284f, mut a3: Tstd_Map_24ea284f) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
t_0 = k_std_Tuple2_eq_8a424fd8(a0);
t_1 = (&*(t_0))(a1);
t_2 = a2.f_0.clone();
t_3 = a3.f_0.clone();
return k_std_eq_array_6c6d6652_u(t_1, t_2, t_3);
}

pub fn k_std_Map_eq_f462f580(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> { k_std_Map_eq_f462f580_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>>) };
}

pub fn k_std_Map_eq_f462f580_l_0(mut cp_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> { k_std_Map_eq_f462f580_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>) };
}

pub fn k_std_Map_eq_f462f580_l_1(mut cp_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> u8 { k_std_Map_eq_f462f580_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>) };
}

pub fn k_std_Map_eq_f462f580_l_2(mut cp_3: Tstd_Map_cca7c101, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Map_cca7c101) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_5e3756a3| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>);
let mut t_8: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
t_5 = k_std_Tuple2_eq_32c5998d(cp_4);
t_7 = (&*(t_5))(cp_6);
t_8 = cp_3.f_0.clone();
t_9 = a0.f_0.clone();
return k_std_eq_array_04abae75_u(t_7, t_8, t_9);
}

pub fn k_std_Map_eq_f8869516(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> { k_std_Map_eq_f8869516_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>>) };
}

pub fn k_std_Map_eq_f8869516_l_0(mut cp_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> { k_std_Map_eq_f8869516_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>) };
}

pub fn k_std_Map_eq_f8869516_l_1(mut cp_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> u8 { k_std_Map_eq_f8869516_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>) };
}

pub fn k_std_Map_eq_f8869516_l_2(mut cp_3: Tstd_Map_55f0dfeb, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Map_55f0dfeb) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_00fe6f7c| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>);
let mut t_8: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
t_5 = k_std_Tuple2_eq_57be95c7(cp_4);
t_7 = (&*(t_5))(cp_6);
t_8 = cp_3.f_0.clone();
t_9 = a0.f_0.clone();
return k_std_eq_array_85ea1722_u(t_7, t_8, t_9);
}

pub fn k_std_Option_cmp_28b4aa03_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>>, mut a1: Tstd_Option_3e83249f, mut a2: Tstd_Option_3e83249f) -> Tstd_Ordering {
let mut v_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut v_8: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut v_9: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>);
let mut t_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_2.clone(), x_5.clone());
if (t_6) != 0 {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_std_Option_cmp_8319e5e9_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>>, mut a1: Tstd_Option_19a690c6, mut a2: Tstd_Option_19a690c6) -> Tstd_Ordering {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut v_8: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_9: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>);
let mut t_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_2.clone(), x_5.clone());
if (t_6) != 0 {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_std_Option_cmp_cacbf1ff_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_fa0a2375) -> Tstd_Ordering {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut v_8: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_9: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>);
let mut t_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_2.clone(), x_5.clone());
if (t_6) != 0 {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_std_Option_cmp_fa44039e_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>, mut a1: Tstd_Option_04403683, mut a2: Tstd_Option_04403683) -> Tstd_Ordering {
let mut v_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut v_8: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_9: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>);
let mut t_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_2.clone(), x_5.clone());
if (t_6) != 0 {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_std_Option_eq_0134de23_u(mut a0: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>>, mut a1: Tstd_Option_d2b846bf, mut a2: Tstd_Option_d2b846bf) -> u8 {
let mut v_0: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut v_8: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> = (Arc::new(|_p0: Tstrata_types_TimeBucket| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_07407058_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>, mut a1: Tstd_Option_1e1b3699, mut a2: Tstd_Option_1e1b3699) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_08d00887_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>>, mut a1: Tstd_Option_b7a94a80, mut a2: Tstd_Option_b7a94a80) -> u8 {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut v_8: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_AggregateDef>>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_146fa005_u(mut a0: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>>, mut a1: Tstd_Option_7689685b, mut a2: Tstd_Option_7689685b) -> u8 {
let mut v_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut v_8: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> = (Arc::new(|_p0: Tstrata_types_AutomationState| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_264023c3_u(mut a0: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>, mut a1: Tstd_Option_4754939d, mut a2: Tstd_Option_4754939d) -> u8 {
let mut v_0: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut v_8: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_2f0e1cb7_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut a1: Tstd_Option_aee9d329, mut a2: Tstd_Option_aee9d329) -> u8 {
let mut v_0: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_8: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_StepName) -> u8> = (Arc::new(|_p0: Tstrata_types_StepName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_39d8a494_u(mut a0: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>, mut a1: Tstd_Option_b2614e51, mut a2: Tstd_Option_b2614e51) -> u8 {
let mut v_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_50ec1115_u(mut a0: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>>, mut a1: Tstd_Option_1397fb54, mut a2: Tstd_Option_1397fb54) -> u8 {
let mut v_0: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut v_8: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TreeDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_530533fe_u(mut a0: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>>, mut a1: Tstd_Option_ba93b7cf, mut a2: Tstd_Option_ba93b7cf) -> u8 {
let mut v_0: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut v_8: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8> = (Arc::new(|_p0: Tstrata_types_SendRecipient| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_58e64cba_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>, mut a1: Tstd_Option_a1c65d1b, mut a2: Tstd_Option_a1c65d1b) -> u8 {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_8: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_682f0d11_u(mut a0: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>>, mut a1: Tstd_Option_b8b0810d, mut a2: Tstd_Option_b8b0810d) -> u8 {
let mut v_0: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_8: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_6d1cce8d_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>>, mut a1: Tstd_Option_e247e6e2, mut a2: Tstd_Option_e247e6e2) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_904ec054_u(mut a0: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>>, mut a1: Tstd_Option_256324a5, mut a2: Tstd_Option_256324a5) -> u8 {
let mut v_0: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut v_8: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> = (Arc::new(|_p0: Tstrata_types_Normalisation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_977dbfea_u(mut a0: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>, mut a1: Tstd_Option_6e9b9f74, mut a2: Tstd_Option_6e9b9f74) -> u8 {
let mut v_0: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut v_8: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> = (Arc::new(|_p0: Tstd_Map_55f0dfeb| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_9a91f262_u(mut a0: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>>, mut a1: Tstd_Option_8bec8ae4, mut a2: Tstd_Option_8bec8ae4) -> u8 {
let mut v_0: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut v_8: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> = (Arc::new(|_p0: Tstrata_types_StepRetry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_a5a34006_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>>, mut a1: Tstd_Option_34f1e213, mut a2: Tstd_Option_34f1e213) -> u8 {
let mut v_0: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_a5fb75a9_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>>, mut a1: Tstd_Option_95a49c0d, mut a2: Tstd_Option_95a49c0d) -> u8 {
let mut v_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_abd4fb13_u(mut a0: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>>, mut a1: Tstd_Option_d492c3dc, mut a2: Tstd_Option_d492c3dc) -> u8 {
let mut v_0: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_8: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> = (Arc::new(|_p0: Tstrata_types_PersonalDeclaration| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_b3ca4b85_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a1: Tstd_Option_e67dac91, mut a2: Tstd_Option_e67dac91) -> u8 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_b8b18255_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>, mut a1: Tstd_Option_9106fc70, mut a2: Tstd_Option_9106fc70) -> u8 {
let mut v_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_bcc6a724_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a1: Tstd_Option_28e54c83, mut a2: Tstd_Option_28e54c83) -> u8 {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_c758743c_u(mut a0: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>>, mut a1: Tstd_Option_2ff8609c, mut a2: Tstd_Option_2ff8609c) -> u8 {
let mut v_0: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_8: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> = (Arc::new(|_p0: Tstrata_types_SummaryDecl| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_d797406e_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_fa0a2375) -> u8 {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_8: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_e39627b1_u(mut a0: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8>>, mut a1: Tstd_Option_d7e13fc9, mut a2: Tstd_Option_d7e13fc9) -> u8 {
let mut v_0: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut v_8: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SendReference) -> u8> = (Arc::new(|_p0: Tstrata_types_SendReference| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendReference) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_eab09e14_u(mut a0: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>, mut a1: Tstd_Option_cc8dbedf, mut a2: Tstd_Option_cc8dbedf) -> u8 {
let mut v_0: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut v_8: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> = (Arc::new(|_p0: Tstd_Map_cca7c101| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_ee7e3575_u(mut a0: Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>, mut a1: Tstd_Option_e79a6ca2, mut a2: Tstd_Option_e79a6ca2) -> u8 {
let mut v_0: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_8: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PublicationDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_f3259359_u(mut a0: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>, mut a1: Tstd_Option_a74aeb0f, mut a2: Tstd_Option_a74aeb0f) -> u8 {
let mut v_0: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_8: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Option_eq_fdf739c5_u(mut a0: Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>, mut a1: Tstd_Option_477ee66a, mut a2: Tstd_Option_477ee66a) -> u8 {
let mut v_0: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_8: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> = (Arc::new(|_p0: Tstrata_types_RetentionRule| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Set_eq_5f16b764_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>, mut a1: Tstd_Set_a4e5261e, mut a2: Tstd_Set_a4e5261e) -> u8 {
let mut t_0: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_0 = a1.f_0.clone();
t_1 = a2.f_0.clone();
return k_std_eq_array_efdb9331_u(a0, t_0, t_1);
}

pub fn k_std_Tuple2_cmp_04ec56b6(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { k_std_Tuple2_cmp_04ec56b6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_0(mut cp_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> {
return { let __c0 = cp_18; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { k_std_Tuple2_cmp_04ec56b6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_1(mut cp_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_16; let __c2 = cp_17; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Ordering { k_std_Tuple2_cmp_04ec56b6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_2(mut cp_3: Tstd_Tuple2_8f02d251, mut cp_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Ordering {
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>);
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>);
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
t_13 = (&*(t_11))(t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_std_Tuple2_cmp_5f72b2af(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { k_std_Tuple2_cmp_5f72b2af_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_0(mut cp_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> {
return { let __c0 = cp_18; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { k_std_Tuple2_cmp_5f72b2af_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_1(mut cp_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_17: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_16; let __c2 = cp_17; (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstd_Ordering { k_std_Tuple2_cmp_5f72b2af_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_2(mut cp_3: Tstd_Tuple2_da862ef4, mut cp_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_9: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_da862ef4) -> Tstd_Ordering {
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>);
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>);
let mut t_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
t_13 = (&*(t_11))(t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_std_Tuple2_eq_0db55953(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> { k_std_Tuple2_eq_0db55953_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_0(mut cp_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_f8850f8a| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> { k_std_Tuple2_eq_0db55953_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_1(mut cp_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_f8850f8a| -> u8 { k_std_Tuple2_eq_0db55953_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_2(mut cp_3: Tstd_Tuple2_f8850f8a, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_f8850f8a) -> u8 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_32c5998d(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> { k_std_Tuple2_eq_32c5998d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_0(mut cp_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_5e3756a3| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> { k_std_Tuple2_eq_32c5998d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_1(mut cp_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_5e3756a3| -> u8 { k_std_Tuple2_eq_32c5998d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_2(mut cp_3: Tstd_Tuple2_5e3756a3, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Tuple2_5e3756a3) -> u8 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RowMark) -> u8> = (Arc::new(|_p0: Tstrata_types_RowMark| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> u8>);
let mut t_12: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_57be95c7(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> { k_std_Tuple2_eq_57be95c7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_0(mut cp_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_00fe6f7c| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> { k_std_Tuple2_eq_57be95c7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_1(mut cp_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_00fe6f7c| -> u8 { k_std_Tuple2_eq_57be95c7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_2(mut cp_3: Tstd_Tuple2_00fe6f7c, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Tuple2_00fe6f7c) -> u8 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>);
let mut t_12: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_646a374d(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> { k_std_Tuple2_eq_646a374d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_0(mut cp_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> { k_std_Tuple2_eq_646a374d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_1(mut cp_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a0: Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> u8 { k_std_Tuple2_eq_646a374d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_2(mut cp_3: Tstd_Tuple2_12d38a66, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a0: Tstd_Tuple2_12d38a66) -> u8 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut t_12: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_7298701e_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>, mut a2: Tstd_Tuple2_33a57399, mut a3: Tstd_Tuple2_33a57399) -> u8 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_Action) -> u8> = (Arc::new(|_p0: Tstrata_types_Action| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>);
let mut t_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_Resource) -> u8> = (Arc::new(|_p0: Tstrata_types_Resource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> u8>);
let mut t_6: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut r_7: u8 = 0u8;
t_0 = a2.f_0.clone();
t_1 = (&*(a0))(t_0);
t_2 = a3.f_0.clone();
t_3 = (&*(t_1))(t_2);
if (t_3) != 0 {
t_4 = a2.f_1.clone();
t_5 = (&*(a1))(t_4);
t_6 = a3.f_1.clone();
r_7 = (&*(t_5))(t_6);
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_std_Tuple2_eq_8a424fd8(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> { k_std_Tuple2_eq_8a424fd8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> { k_std_Tuple2_eq_8a424fd8_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_1(mut cp_14: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a0: Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> u8 { k_std_Tuple2_eq_8a424fd8_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_2(mut cp_3: Tstd_Tuple2_f4f1e80d, mut cp_4: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a0: Tstd_Tuple2_f4f1e80d) -> u8 {
let mut t_5: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_StepName) -> u8> = (Arc::new(|_p0: Tstrata_types_StepName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> u8>);
let mut t_7: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>);
let mut t_12: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_9b8f303c(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> { k_std_Tuple2_eq_9b8f303c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> { k_std_Tuple2_eq_9b8f303c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_1(mut cp_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> u8 { k_std_Tuple2_eq_9b8f303c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_2(mut cp_3: Tstd_Tuple2_a2ca5eaf, mut cp_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_a2ca5eaf) -> u8 {
let mut t_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_Tuple2_eq_d4a99ebc(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { k_std_Tuple2_eq_d4a99ebc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_0(mut cp_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { k_std_Tuple2_eq_d4a99ebc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_1(mut cp_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> u8 { k_std_Tuple2_eq_d4a99ebc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_2(mut cp_3: Tstd_Tuple2_ee79482c, mut cp_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Tuple2_ee79482c) -> u8 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_12: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_std_array_all_18fb828a_u(mut a0: Arc<dyn Fn(Tstrata_types_Check) -> u8>, mut a1: Arc<Vec<Tstrata_types_Check>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_44989b9c_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>, mut a1: Arc<Vec<Tstrata_types_PolicyDef>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_72c0b847_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>, mut a1: Arc<Vec<Tstrata_types_WorkflowTransition>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_77ece951_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>, mut a1: Arc<Vec<Tstrata_types_ObjectTypeId>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_91142356_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_33a57399>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_d95f9cce_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_8f02d251>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_fdb59c1b_u(mut a0: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_bsearch_03d4d874_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId>, mut a2: Arc<Vec<Tstd_Tuple2_07461b06>>, mut a3: Tstrata_types_TemplateId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_3c1c58c6_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_109eaa50_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_7fef63ca_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_149a7f7a_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit>, mut a2: Arc<Vec<Tstd_Tuple2_6b78a7a0>>, mut a3: Tstrata_types_LedgerUnit) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_080623ad_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_1620ad59_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>, mut a2: Arc<Vec<Tstd_Tuple2_05976207>>, mut a3: Tstrata_types_WorkflowId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_26fc242e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_3453a48f_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName>, mut a2: Arc<Vec<Tstd_Tuple2_44ac1e82>>, mut a3: Tstrata_types_LedgerPoolName) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_55f92d9b_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_3cb7696a_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId>, mut a2: Arc<Vec<Tstd_Tuple2_b2b1ccab>>, mut a3: Tstrata_types_InvitationId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_8aec76c4_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4819fccd_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_f9984ca7_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4958cbe3_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId>, mut a2: Arc<Vec<Tstd_Tuple2_01560dd5>>, mut a3: Tstrata_types_HoldRuleId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_1fd3097a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4b12d323_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId>, mut a2: Arc<Vec<Tstd_Tuple2_cf495002>>, mut a3: Tstrata_types_ConstraintId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_1d451ca3_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_5fe42a4e_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>, mut a2: Arc<Vec<Tstd_Tuple2_8f02d251>>, mut a3: Tstd_Tuple2_8f02d251) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c5ee755e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_6c86a91a_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName>, mut a2: Arc<Vec<Tstd_Tuple2_50e573b2>>, mut a3: Tstrata_types_CapabilityName) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_628ec92d_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_727613c9_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId>, mut a2: Arc<Vec<Tstd_Tuple2_e0dbabe7>>, mut a3: Tstrata_types_TemplateId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_b8f81811_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_7aa2a58b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_49f3c07e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_88d123bf_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId>, mut a2: Arc<Vec<Tstd_Tuple2_91c38160>>, mut a3: Tstrata_types_TenantOperationId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_97f69103_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_9c0210a6_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a3: Tstrata_types_FieldId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c1f6dc16_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_9f1e1907_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e0ab5e9e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_a284b354_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId>, mut a2: Arc<Vec<Tstd_Tuple2_e24709cc>>, mut a3: Tstrata_types_ProductId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_a194bf58_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_afd0e7e0_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>, mut a2: Arc<Vec<Tstd_Tuple2_e6fda874>>, mut a3: Tstrata_types_HeldOperationId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9b1e5a36_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_b389034c_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId>, mut a2: Arc<Vec<Tstd_Tuple2_88be949b>>, mut a3: Tstrata_types_SeparationId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_bb5da1d2_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_bef02762_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_ce2945c9>>, mut a3: Tstrata_types_SettingId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0543f92a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_bfeb2877_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName>, mut a2: Arc<Vec<Tstd_Tuple2_f4f1e80d>>, mut a3: Tstrata_types_StepName) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9eab8ac2_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eca82a9e_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId>, mut a2: Arc<Vec<Tstd_Tuple2_1a9a23c6>>, mut a3: Tstrata_types_TeamId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6169e803_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eccdc63e_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId>, mut a2: Arc<Vec<Tstd_Tuple2_54c62a41>>, mut a3: Tstrata_types_TriggerId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_797026c1_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_f96e2c51_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>, mut a2: Arc<Vec<Tstd_Tuple2_243d0800>>, mut a3: Tstrata_types_RoleId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_b581b660_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_f976e9e7_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId>, mut a2: Arc<Vec<Tstd_Tuple2_2418c7fc>>, mut a3: Tstrata_types_ConstraintId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ad8bc7f3_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0543f92a_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_ce2945c9>>, mut a3: Tstrata_types_SettingId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_ce2945c9| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_080623ad_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit>, mut a2: Arc<Vec<Tstd_Tuple2_6b78a7a0>>, mut a3: Tstrata_types_LedgerUnit, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit> = (Arc::new(|_p0: Tstd_Tuple2_6b78a7a0| -> Tstrata_types_LedgerUnit { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_1d451ca3_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId>, mut a2: Arc<Vec<Tstd_Tuple2_cf495002>>, mut a3: Tstrata_types_ConstraintId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut t_8: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId> = (Arc::new(|_p0: Tstd_Tuple2_cf495002| -> Tstrata_types_ConstraintId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_1fd3097a_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId>, mut a2: Arc<Vec<Tstd_Tuple2_01560dd5>>, mut a3: Tstrata_types_HoldRuleId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_8: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId> = (Arc::new(|_p0: Tstd_Tuple2_01560dd5| -> Tstrata_types_HoldRuleId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_26fc242e_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>, mut a2: Arc<Vec<Tstd_Tuple2_05976207>>, mut a3: Tstrata_types_WorkflowId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId> = (Arc::new(|_p0: Tstd_Tuple2_05976207| -> Tstrata_types_WorkflowId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_3c1c58c6_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId>, mut a2: Arc<Vec<Tstd_Tuple2_07461b06>>, mut a3: Tstrata_types_TemplateId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId> = (Arc::new(|_p0: Tstd_Tuple2_07461b06| -> Tstrata_types_TemplateId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_49f3c07e_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_55f92d9b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName>, mut a2: Arc<Vec<Tstd_Tuple2_44ac1e82>>, mut a3: Tstrata_types_LedgerPoolName, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_8: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName> = (Arc::new(|_p0: Tstd_Tuple2_44ac1e82| -> Tstrata_types_LedgerPoolName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_6169e803_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId>, mut a2: Arc<Vec<Tstd_Tuple2_1a9a23c6>>, mut a3: Tstrata_types_TeamId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1a9a23c6 = Tstd_Tuple2_1a9a23c6::__nm_zero();
let mut t_8: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId> = (Arc::new(|_p0: Tstd_Tuple2_1a9a23c6| -> Tstrata_types_TeamId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_628ec92d_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName>, mut a2: Arc<Vec<Tstd_Tuple2_50e573b2>>, mut a3: Tstrata_types_CapabilityName, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_8: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName> = (Arc::new(|_p0: Tstd_Tuple2_50e573b2| -> Tstrata_types_CapabilityName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_797026c1_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId>, mut a2: Arc<Vec<Tstd_Tuple2_54c62a41>>, mut a3: Tstrata_types_TriggerId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_8: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId> = (Arc::new(|_p0: Tstd_Tuple2_54c62a41| -> Tstrata_types_TriggerId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_7fef63ca_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_8aec76c4_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId>, mut a2: Arc<Vec<Tstd_Tuple2_b2b1ccab>>, mut a3: Tstrata_types_InvitationId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_b2b1ccab = Tstd_Tuple2_b2b1ccab::__nm_zero();
let mut t_8: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId> = (Arc::new(|_p0: Tstd_Tuple2_b2b1ccab| -> Tstrata_types_InvitationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b2b1ccab>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_97f69103_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId>, mut a2: Arc<Vec<Tstd_Tuple2_91c38160>>, mut a3: Tstrata_types_TenantOperationId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_8: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId> = (Arc::new(|_p0: Tstd_Tuple2_91c38160| -> Tstrata_types_TenantOperationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_9b1e5a36_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>, mut a2: Arc<Vec<Tstd_Tuple2_e6fda874>>, mut a3: Tstrata_types_HeldOperationId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_8: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_9eab8ac2_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName>, mut a2: Arc<Vec<Tstd_Tuple2_f4f1e80d>>, mut a3: Tstrata_types_StepName, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_8: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> Tstrata_types_StepName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_a194bf58_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId>, mut a2: Arc<Vec<Tstd_Tuple2_e24709cc>>, mut a3: Tstrata_types_ProductId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_8: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId> = (Arc::new(|_p0: Tstd_Tuple2_e24709cc| -> Tstrata_types_ProductId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_ad8bc7f3_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId>, mut a2: Arc<Vec<Tstd_Tuple2_2418c7fc>>, mut a3: Tstrata_types_ConstraintId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut t_8: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId> = (Arc::new(|_p0: Tstd_Tuple2_2418c7fc| -> Tstrata_types_ConstraintId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_b581b660_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>, mut a2: Arc<Vec<Tstd_Tuple2_243d0800>>, mut a3: Tstrata_types_RoleId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId> = (Arc::new(|_p0: Tstd_Tuple2_243d0800| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_b8f81811_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId>, mut a2: Arc<Vec<Tstd_Tuple2_e0dbabe7>>, mut a3: Tstrata_types_TemplateId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId> = (Arc::new(|_p0: Tstd_Tuple2_e0dbabe7| -> Tstrata_types_TemplateId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_bb5da1d2_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId>, mut a2: Arc<Vec<Tstd_Tuple2_88be949b>>, mut a3: Tstrata_types_SeparationId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_8: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId> = (Arc::new(|_p0: Tstd_Tuple2_88be949b| -> Tstrata_types_SeparationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_c1f6dc16_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a3: Tstrata_types_FieldId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_c5ee755e_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>, mut a2: Arc<Vec<Tstd_Tuple2_8f02d251>>, mut a3: Tstd_Tuple2_8f02d251, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_8: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_e0ab5e9e_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_8c469107| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_f9984ca7_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_f132b38e| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_concat_0fd8fa07_u(mut a0: Arc<Vec<Tstd_Tuple2_a242547d>>, mut a1: Arc<Vec<Tstd_Tuple2_a242547d>>) -> Arc<Vec<Tstd_Tuple2_a242547d>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a242547d = Tstd_Tuple2_a242547d::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_14a561e9_u(mut a0: Arc<Vec<Tstrata_types_PrincipalId>>, mut a1: Arc<Vec<Tstrata_types_PrincipalId>>) -> Arc<Vec<Tstrata_types_PrincipalId>> {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_1543ed0d_u(mut a0: Arc<Vec<Tstd_Tuple2_e0dbabe7>>, mut a1: Arc<Vec<Tstd_Tuple2_e0dbabe7>>) -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_19007941_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_1f42022f_u(mut a0: Arc<Vec<Tstd_Tuple2_d585d050>>, mut a1: Arc<Vec<Tstd_Tuple2_d585d050>>) -> Arc<Vec<Tstd_Tuple2_d585d050>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_1fb030e1_u(mut a0: Arc<Vec<Tstd_Tuple2_dbd99d95>>, mut a1: Arc<Vec<Tstd_Tuple2_dbd99d95>>) -> Arc<Vec<Tstd_Tuple2_dbd99d95>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_240d6000_u(mut a0: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a1: Arc<Vec<Tstd_Tuple2_12d38a66>>) -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_2e1b9e9e_u(mut a0: Arc<Vec<Tstd_Tuple2_cd9fd621>>, mut a1: Arc<Vec<Tstd_Tuple2_cd9fd621>>) -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_3408456f_u(mut a0: Arc<Vec<Tstd_Tuple2_0a298ea2>>, mut a1: Arc<Vec<Tstd_Tuple2_0a298ea2>>) -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_366861c9_u(mut a0: Arc<Vec<Tstd_Tuple2_54c62a41>>, mut a1: Arc<Vec<Tstd_Tuple2_54c62a41>>) -> Arc<Vec<Tstd_Tuple2_54c62a41>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_3be11c0c_u(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_3d17393c_u(mut a0: Arc<Vec<Tstd_Tuple2_05976207>>, mut a1: Arc<Vec<Tstd_Tuple2_05976207>>) -> Arc<Vec<Tstd_Tuple2_05976207>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_43448a7a_u(mut a0: Arc<Vec<Tstd_Tuple2_cf495002>>, mut a1: Arc<Vec<Tstd_Tuple2_cf495002>>) -> Arc<Vec<Tstd_Tuple2_cf495002>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_6036334a_u(mut a0: Arc<Vec<Tstd_Tuple2_88be949b>>, mut a1: Arc<Vec<Tstd_Tuple2_88be949b>>) -> Arc<Vec<Tstd_Tuple2_88be949b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_7ee96cbc_u(mut a0: Arc<Vec<Tstd_Tuple2_44ac1e82>>, mut a1: Arc<Vec<Tstd_Tuple2_44ac1e82>>) -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_7f7bd3b1_u(mut a0: Arc<Vec<Tstd_Tuple2_e24709cc>>, mut a1: Arc<Vec<Tstd_Tuple2_e24709cc>>) -> Arc<Vec<Tstd_Tuple2_e24709cc>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_8505c6cc_u(mut a0: Arc<Vec<Tstd_Tuple2_2418c7fc>>, mut a1: Arc<Vec<Tstd_Tuple2_2418c7fc>>) -> Arc<Vec<Tstd_Tuple2_2418c7fc>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_88b21b70_u(mut a0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>) -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_8983ed0e_u(mut a0: Arc<Vec<Tstd_Tuple2_50e573b2>>, mut a1: Arc<Vec<Tstd_Tuple2_50e573b2>>) -> Arc<Vec<Tstd_Tuple2_50e573b2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_8d746505_u(mut a0: Arc<Vec<Tstd_Tuple2_ce2945c9>>, mut a1: Arc<Vec<Tstd_Tuple2_ce2945c9>>) -> Arc<Vec<Tstd_Tuple2_ce2945c9>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_9aadabf5_u(mut a0: Arc<Vec<Tstrata_types_EventBody>>, mut a1: Arc<Vec<Tstrata_types_EventBody>>) -> Arc<Vec<Tstrata_types_EventBody>> {
let mut t_0: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_9cd32787_u(mut a0: Arc<Vec<Tstrata_types_StateNeed>>, mut a1: Arc<Vec<Tstrata_types_StateNeed>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_a022c4f7_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_a4452def_u(mut a0: Arc<Vec<Tstd_Tuple2_01560dd5>>, mut a1: Arc<Vec<Tstd_Tuple2_01560dd5>>) -> Arc<Vec<Tstd_Tuple2_01560dd5>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_a6e108f0_u(mut a0: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>) -> Arc<Vec<Tstrata_types_DeltaOp>> {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_ab8a6fff_u(mut a0: Arc<Vec<Tstd_Tuple2_91c38160>>, mut a1: Arc<Vec<Tstd_Tuple2_91c38160>>) -> Arc<Vec<Tstd_Tuple2_91c38160>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_b1c4d4b8_u(mut a0: Arc<Vec<Tstd_Tuple2_8f02d251>>, mut a1: Arc<Vec<Tstd_Tuple2_8f02d251>>) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_b5c2b116_u(mut a0: Arc<Vec<Tstd_Tuple2_bb2985d5>>, mut a1: Arc<Vec<Tstd_Tuple2_bb2985d5>>) -> Arc<Vec<Tstd_Tuple2_bb2985d5>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_bb2985d5 = Tstd_Tuple2_bb2985d5::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_ba8e5c9e_u(mut a0: Arc<Vec<Tstd_Tuple2_e6fda874>>, mut a1: Arc<Vec<Tstd_Tuple2_e6fda874>>) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_bc0d977e_u(mut a0: Arc<Vec<Tstd_Tuple2_d72919e0>>, mut a1: Arc<Vec<Tstd_Tuple2_d72919e0>>) -> Arc<Vec<Tstd_Tuple2_d72919e0>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_be7bc777_u(mut a0: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a1: Arc<Vec<Tstd_Tuple2_ee79482c>>) -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_c0975376_u(mut a0: Arc<Vec<Tstd_Tuple2_243d0800>>, mut a1: Arc<Vec<Tstd_Tuple2_243d0800>>) -> Arc<Vec<Tstd_Tuple2_243d0800>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_c1d4241a_u(mut a0: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a1: Arc<Vec<Tstd_Tuple2_8c469107>>) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_ccb72f00_u(mut a0: Arc<Vec<Tstd_Tuple2_07461b06>>, mut a1: Arc<Vec<Tstd_Tuple2_07461b06>>) -> Arc<Vec<Tstd_Tuple2_07461b06>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_e8037f7d_u(mut a0: Arc<Vec<Tstd_Tuple2_6b78a7a0>>, mut a1: Arc<Vec<Tstd_Tuple2_6b78a7a0>>) -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_e8c55b4d_u(mut a0: Arc<Vec<Tstd_Tuple2_f4f1e80d>>, mut a1: Arc<Vec<Tstd_Tuple2_f4f1e80d>>) -> Arc<Vec<Tstd_Tuple2_f4f1e80d>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_f08d2bba_u(mut a0: Arc<Vec<Tstd_Tuple2_81d8a9a3>>, mut a1: Arc<Vec<Tstd_Tuple2_81d8a9a3>>) -> Arc<Vec<Tstd_Tuple2_81d8a9a3>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_fea6e689_u(mut a0: Arc<Vec<Tstd_Tuple2_21f6e423>>, mut a1: Arc<Vec<Tstd_Tuple2_21f6e423>>) -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_ff82fbb8_u(mut a0: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a1: Arc<Vec<Tstd_Tuple2_f132b38e>>) -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_filter_006e2f36_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>, mut a1: Arc<Vec<Tstrata_types_HeldOperation>>) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_0: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_11bcb6ea_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_8f02d251>>) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_2c14c909_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> u8>, mut a1: Arc<Vec<Tstrata_types_Action>>) -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_3150f626_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>, mut a1: Arc<Vec<Tstrata_types_ObjectTypeId>>) -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_3eb33eb5_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_e6fda874>>) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_8eab7c17_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>) -> Arc<Vec<Tstrata_types_LedgerLimit>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_filter_9aff1004_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>, mut a1: Arc<Vec<Tstrata_types_PolicyDef>>) -> Arc<Vec<Tstrata_types_PolicyDef>> {
let mut t_0: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_PolicyDef>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_insert_at_053a9e94_u(mut a0: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a1: Big, mut a2: Tstd_Tuple2_8c469107) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_c1d4241a_u(t_3, t_7);
}

pub fn k_std_array_insert_at_10e6f46d_u(mut a0: Arc<Vec<Tstd_Tuple2_cf495002>>, mut a1: Big, mut a2: Tstd_Tuple2_cf495002) -> Arc<Vec<Tstd_Tuple2_cf495002>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_43448a7a_u(t_3, t_7);
}

pub fn k_std_array_insert_at_162db3d6_u(mut a0: Arc<Vec<Tstd_Tuple2_dbd99d95>>, mut a1: Big, mut a2: Tstd_Tuple2_dbd99d95) -> Arc<Vec<Tstd_Tuple2_dbd99d95>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_1fb030e1_u(t_3, t_7);
}

pub fn k_std_array_insert_at_1cd7cece_u(mut a0: Arc<Vec<Tstd_Tuple2_a242547d>>, mut a1: Big, mut a2: Tstd_Tuple2_a242547d) -> Arc<Vec<Tstd_Tuple2_a242547d>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_0fd8fa07_u(t_3, t_7);
}

pub fn k_std_array_insert_at_1f97be98_u(mut a0: Arc<Vec<Tstd_Tuple2_d585d050>>, mut a1: Big, mut a2: Tstd_Tuple2_d585d050) -> Arc<Vec<Tstd_Tuple2_d585d050>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_1f42022f_u(t_3, t_7);
}

pub fn k_std_array_insert_at_2d8693f5_u(mut a0: Arc<Vec<Tstd_Tuple2_8f02d251>>, mut a1: Big, mut a2: Tstd_Tuple2_8f02d251) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_b1c4d4b8_u(t_3, t_7);
}

pub fn k_std_array_insert_at_35c4baa6_u(mut a0: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a1: Big, mut a2: Tstd_Tuple2_ee79482c) -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_be7bc777_u(t_3, t_7);
}

pub fn k_std_array_insert_at_36af7f3c_u(mut a0: Arc<Vec<Tstd_Tuple2_88be949b>>, mut a1: Big, mut a2: Tstd_Tuple2_88be949b) -> Arc<Vec<Tstd_Tuple2_88be949b>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_6036334a_u(t_3, t_7);
}

pub fn k_std_array_insert_at_3d45a356_u(mut a0: Arc<Vec<Tstd_Tuple2_e24709cc>>, mut a1: Big, mut a2: Tstd_Tuple2_e24709cc) -> Arc<Vec<Tstd_Tuple2_e24709cc>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_7f7bd3b1_u(t_3, t_7);
}

pub fn k_std_array_insert_at_3fd2795f_u(mut a0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a1: Big, mut a2: Tstd_Tuple2_a2ca5eaf) -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_88b21b70_u(t_3, t_7);
}

pub fn k_std_array_insert_at_409c90a1_u(mut a0: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a1: Big, mut a2: Tstd_Tuple2_12d38a66) -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_240d6000_u(t_3, t_7);
}

pub fn k_std_array_insert_at_4e6127f7_u(mut a0: Arc<Vec<Tstd_Tuple2_e6fda874>>, mut a1: Big, mut a2: Tstd_Tuple2_e6fda874) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_ba8e5c9e_u(t_3, t_7);
}

pub fn k_std_array_insert_at_5803892a_u(mut a0: Arc<Vec<Tstd_Tuple2_05976207>>, mut a1: Big, mut a2: Tstd_Tuple2_05976207) -> Arc<Vec<Tstd_Tuple2_05976207>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_3d17393c_u(t_3, t_7);
}

pub fn k_std_array_insert_at_78ebc9ac_u(mut a0: Arc<Vec<Tstd_Tuple2_6b78a7a0>>, mut a1: Big, mut a2: Tstd_Tuple2_6b78a7a0) -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_e8037f7d_u(t_3, t_7);
}

pub fn k_std_array_insert_at_86af1c34_u(mut a0: Arc<Vec<Tstd_Tuple2_e0dbabe7>>, mut a1: Big, mut a2: Tstd_Tuple2_e0dbabe7) -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_1543ed0d_u(t_3, t_7);
}

pub fn k_std_array_insert_at_9f0737a9_u(mut a0: Arc<Vec<Tstd_Tuple2_01560dd5>>, mut a1: Big, mut a2: Tstd_Tuple2_01560dd5) -> Arc<Vec<Tstd_Tuple2_01560dd5>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_a4452def_u(t_3, t_7);
}

pub fn k_std_array_insert_at_a0fdc29a_u(mut a0: Arc<Vec<Tstd_Tuple2_2418c7fc>>, mut a1: Big, mut a2: Tstd_Tuple2_2418c7fc) -> Arc<Vec<Tstd_Tuple2_2418c7fc>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_8505c6cc_u(t_3, t_7);
}

pub fn k_std_array_insert_at_a54d85b9_u(mut a0: Arc<Vec<Tstd_Tuple2_d72919e0>>, mut a1: Big, mut a2: Tstd_Tuple2_d72919e0) -> Arc<Vec<Tstd_Tuple2_d72919e0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_bc0d977e_u(t_3, t_7);
}

pub fn k_std_array_insert_at_a894833c_u(mut a0: Arc<Vec<Tstd_Tuple2_bb2985d5>>, mut a1: Big, mut a2: Tstd_Tuple2_bb2985d5) -> Arc<Vec<Tstd_Tuple2_bb2985d5>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_b5c2b116_u(t_3, t_7);
}

pub fn k_std_array_insert_at_a9194d80_u(mut a0: Arc<Vec<Tstrata_types_StateNeed>>, mut a1: Big, mut a2: Tstrata_types_StateNeed) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_9cd32787_u(t_3, t_7);
}

pub fn k_std_array_insert_at_aba11ede_u(mut a0: Arc<Vec<Tstd_Tuple2_07461b06>>, mut a1: Big, mut a2: Tstd_Tuple2_07461b06) -> Arc<Vec<Tstd_Tuple2_07461b06>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_ccb72f00_u(t_3, t_7);
}

pub fn k_std_array_insert_at_ae261d7b_u(mut a0: Arc<Vec<Tstd_Tuple2_54c62a41>>, mut a1: Big, mut a2: Tstd_Tuple2_54c62a41) -> Arc<Vec<Tstd_Tuple2_54c62a41>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_366861c9_u(t_3, t_7);
}

pub fn k_std_array_insert_at_b82a45e5_u(mut a0: Arc<Vec<Tstd_Tuple2_91c38160>>, mut a1: Big, mut a2: Tstd_Tuple2_91c38160) -> Arc<Vec<Tstd_Tuple2_91c38160>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_ab8a6fff_u(t_3, t_7);
}

pub fn k_std_array_insert_at_c10aebd4_u(mut a0: Arc<Vec<Tstd_Tuple2_44ac1e82>>, mut a1: Big, mut a2: Tstd_Tuple2_44ac1e82) -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_7ee96cbc_u(t_3, t_7);
}

pub fn k_std_array_insert_at_c7ef6de9_u(mut a0: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a1: Big, mut a2: Tstd_Tuple2_f132b38e) -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_ff82fbb8_u(t_3, t_7);
}

pub fn k_std_array_insert_at_c9e04804_u(mut a0: Arc<Vec<Tstd_Tuple2_21f6e423>>, mut a1: Big, mut a2: Tstd_Tuple2_21f6e423) -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_fea6e689_u(t_3, t_7);
}

pub fn k_std_array_insert_at_cf3f457c_u(mut a0: Arc<Vec<Tstd_Tuple2_ce2945c9>>, mut a1: Big, mut a2: Tstd_Tuple2_ce2945c9) -> Arc<Vec<Tstd_Tuple2_ce2945c9>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_8d746505_u(t_3, t_7);
}

pub fn k_std_array_insert_at_d064bd25_u(mut a0: Arc<Vec<Tstd_Tuple2_81d8a9a3>>, mut a1: Big, mut a2: Tstd_Tuple2_81d8a9a3) -> Arc<Vec<Tstd_Tuple2_81d8a9a3>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_f08d2bba_u(t_3, t_7);
}

pub fn k_std_array_insert_at_e1aab1d4_u(mut a0: Arc<Vec<Tstd_Tuple2_f4f1e80d>>, mut a1: Big, mut a2: Tstd_Tuple2_f4f1e80d) -> Arc<Vec<Tstd_Tuple2_f4f1e80d>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_e8c55b4d_u(t_3, t_7);
}

pub fn k_std_array_insert_at_e89bf02a_u(mut a0: Arc<Vec<Tstd_Tuple2_0a298ea2>>, mut a1: Big, mut a2: Tstd_Tuple2_0a298ea2) -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_3408456f_u(t_3, t_7);
}

pub fn k_std_array_insert_at_ec626fc1_u(mut a0: Arc<Vec<Tstd_Tuple2_cd9fd621>>, mut a1: Big, mut a2: Tstd_Tuple2_cd9fd621) -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_2e1b9e9e_u(t_3, t_7);
}

pub fn k_std_array_insert_at_eddd8093_u(mut a0: Arc<Vec<Tstd_Tuple2_243d0800>>, mut a1: Big, mut a2: Tstd_Tuple2_243d0800) -> Arc<Vec<Tstd_Tuple2_243d0800>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_c0975376_u(t_3, t_7);
}

pub fn k_std_array_insert_at_fff5af29_u(mut a0: Arc<Vec<Tstd_Tuple2_50e573b2>>, mut a1: Big, mut a2: Tstd_Tuple2_50e573b2) -> Arc<Vec<Tstd_Tuple2_50e573b2>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_8983ed0e_u(t_3, t_7);
}

pub fn k_std_array_merge_4a265121_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>, mut a2: Arc<Vec<Tstrata_types_LedgerLimit>>) -> Arc<Vec<Tstrata_types_LedgerLimit>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut t_8: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>);
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_39: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_61: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut r_62: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut r_63: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_7 = Tstd_Tuple2_799702c2 { f_0: t_5, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("std.array.merge");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
t_13 = t_8.f_1.clone();
t_14 = __nm_bofu((((t_13.len() as u64)) as u128));
t_15 = t_8.f_0.clone();
x_16 = __nm_bsub(t_14, t_15);
t_17 = t_8.f_0.clone();
t_18 = __nm_ble(x_0.clone(), t_17);
if (t_18) != 0 {
t_19 = t_8.f_0.clone();
t_20 = t_8.f_1.clone();
t_21 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_21, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_22 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_23 = { let mut __t = t_20; let __v = t_22; __nm_push("std.array.merge", &mut __t, __v); __t };
r_63 = Tstd_Tuple2_799702c2 { f_0: t_19, f_1: t_23 };
} else {
t_24 = __nm_ble(x_1.clone(), x_16.clone());
if (t_24) != 0 {
t_25 = t_8.f_0.clone();
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
t_28 = t_8.f_1.clone();
t_29 = t_8.f_0.clone();
t_30 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_31 = a1[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("std.array.merge", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_799702c2 { f_0: t_27, f_1: t_32 };
} else {
t_33 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_33, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_34 = a2[__nm_ix(((__nm_btos(x_16.clone())) as u64))].clone();
t_35 = (&*(a0.clone()))(t_34);
t_36 = t_8.f_0.clone();
t_37 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_38 = a1[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = (&*(t_35))(t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_40 = t_8.f_0.clone();
t_41 = t_8.f_1.clone();
t_42 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_42, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_43 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_44 = { let mut __t = t_41; let __v = t_43; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_799702c2 { f_0: t_40, f_1: t_44 };
}
__nm_Tstd_Ordering::C1 => {
t_45 = t_8.f_0.clone();
t_46 = Big::S(1i64);
t_47 = __nm_badd(t_45, t_46);
t_48 = t_8.f_1.clone();
t_49 = t_8.f_0.clone();
t_50 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (__nm_ble(t_50, t_49.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_51 = a1[__nm_ix(((__nm_btos(t_49)) as u64))].clone();
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_799702c2 { f_0: t_47, f_1: t_52 };
}
__nm_Tstd_Ordering::C2 => {
t_53 = t_8.f_0.clone();
t_54 = Big::S(1i64);
t_55 = __nm_badd(t_53, t_54);
t_56 = t_8.f_1.clone();
t_57 = t_8.f_0.clone();
t_58 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_59 = a1[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_799702c2 { f_0: t_55, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_63 = r_62;
}
t_8 = r_63;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8.f_1.clone();
}

pub fn k_std_array_remove_at_167351c1_u(mut a0: Arc<Vec<Tstd_Tuple2_d585d050>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_d585d050>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_1f42022f_u(t_2, t_10);
}

pub fn k_std_array_remove_at_17e527db_u(mut a0: Arc<Vec<Tstd_Tuple2_81d8a9a3>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_81d8a9a3>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_f08d2bba_u(t_2, t_10);
}

pub fn k_std_array_remove_at_2c1d95d3_u(mut a0: Arc<Vec<Tstd_Tuple2_d72919e0>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_d72919e0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_bc0d977e_u(t_2, t_10);
}

pub fn k_std_array_remove_at_357481db_u(mut a0: Arc<Vec<Tstd_Tuple2_54c62a41>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_54c62a41>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_366861c9_u(t_2, t_10);
}

pub fn k_std_array_remove_at_38b7c326_u(mut a0: Arc<Vec<Tstd_Tuple2_6b78a7a0>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_e8037f7d_u(t_2, t_10);
}

pub fn k_std_array_remove_at_39d96112_u(mut a0: Arc<Vec<Tstd_Tuple2_2418c7fc>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_2418c7fc>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_8505c6cc_u(t_2, t_10);
}

pub fn k_std_array_remove_at_4b35e278_u(mut a0: Arc<Vec<Tstd_Tuple2_dbd99d95>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_dbd99d95>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_1fb030e1_u(t_2, t_10);
}

pub fn k_std_array_remove_at_4f8a5eb8_u(mut a0: Arc<Vec<Tstd_Tuple2_243d0800>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_243d0800>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_c0975376_u(t_2, t_10);
}

pub fn k_std_array_remove_at_66f3fda5_u(mut a0: Arc<Vec<Tstd_Tuple2_bb2985d5>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_bb2985d5>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_b5c2b116_u(t_2, t_10);
}

pub fn k_std_array_remove_at_7f8ac939_u(mut a0: Arc<Vec<Tstd_Tuple2_cf495002>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_cf495002>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_43448a7a_u(t_2, t_10);
}

pub fn k_std_array_remove_at_81623ec8_u(mut a0: Arc<Vec<Tstd_Tuple2_a242547d>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_a242547d>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_0fd8fa07_u(t_2, t_10);
}

pub fn k_std_array_remove_at_90c4dbed_u(mut a0: Arc<Vec<Tstd_Tuple2_e0dbabe7>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_1543ed0d_u(t_2, t_10);
}

pub fn k_std_array_remove_at_928b6f87_u(mut a0: Arc<Vec<Tstd_Tuple2_50e573b2>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_50e573b2>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_8983ed0e_u(t_2, t_10);
}

pub fn k_std_array_remove_at_933c8293_u(mut a0: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_ff82fbb8_u(t_2, t_10);
}

pub fn k_std_array_remove_at_991bcfa7_u(mut a0: Arc<Vec<Tstd_Tuple2_88be949b>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_88be949b>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_6036334a_u(t_2, t_10);
}

pub fn k_std_array_remove_at_99e0351c_u(mut a0: Arc<Vec<Tstd_Tuple2_44ac1e82>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_7ee96cbc_u(t_2, t_10);
}

pub fn k_std_array_remove_at_9e3d67bb_u(mut a0: Arc<Vec<Tstd_Tuple2_07461b06>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_07461b06>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_ccb72f00_u(t_2, t_10);
}

pub fn k_std_array_remove_at_c22cf990_u(mut a0: Arc<Vec<Tstd_Tuple2_e24709cc>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_e24709cc>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_7f7bd3b1_u(t_2, t_10);
}

pub fn k_std_array_remove_at_c7c14dc4_u(mut a0: Arc<Vec<Tstd_Tuple2_0a298ea2>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_3408456f_u(t_2, t_10);
}

pub fn k_std_array_remove_at_d65cd659_u(mut a0: Arc<Vec<Tstd_Tuple2_01560dd5>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_01560dd5>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_a4452def_u(t_2, t_10);
}

pub fn k_std_array_remove_at_db49a851_u(mut a0: Arc<Vec<Tstd_Tuple2_ce2945c9>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_ce2945c9>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_8d746505_u(t_2, t_10);
}

pub fn k_std_array_remove_at_e0b5ab6c_u(mut a0: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_c1d4241a_u(t_2, t_10);
}

pub fn k_std_array_remove_at_e601312a_u(mut a0: Arc<Vec<Tstd_Tuple2_05976207>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_05976207>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_3d17393c_u(t_2, t_10);
}

pub fn k_std_array_remove_at_f0dd2603_u(mut a0: Arc<Vec<Tstd_Tuple2_cd9fd621>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_2e1b9e9e_u(t_2, t_10);
}

pub fn k_std_array_remove_at_fc02aa36_u(mut a0: Arc<Vec<Tstd_Tuple2_91c38160>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_91c38160>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_ab8a6fff_u(t_2, t_10);
}

pub fn k_std_array_sort_3cd471a2_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>) -> Arc<Vec<Tstrata_types_LedgerLimit>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_13 = a1;
} else {
t_3 = Big::S(2i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("division by zero")));
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_3cd471a2_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_11 = __nm_arr_slice("std.array.sort", a1, ((__nm_btos(x_4)) as u64), ((__nm_btos(t_9)) as u64));
t_12 = k_std_array_sort_3cd471a2_u(a0.clone(), t_11);
r_13 = k_std_array_merge_4a265121_u(a0, t_8, t_12);
}
return r_13;
}

pub fn k_std_eq_array_04abae75_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_5e3756a3>>, mut a2: Arc<Vec<Tstd_Tuple2_5e3756a3>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_5e3756a3| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_2a1b7027(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { k_std_eq_array_2a1b7027_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>) };
}

pub fn k_std_eq_array_2a1b7027_l_0(mut cp_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> {
return { let __c0 = a0; let __c1 = cp_24; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> u8 { k_std_eq_array_2a1b7027_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>) };
}

pub fn k_std_eq_array_2a1b7027_l_1(mut cp_2: Arc<Vec<Tstrata_types_FieldId>>, mut cp_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> u8 {
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_8: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
t_3 = __nm_bofu((((cp_2.len() as u64)) as u128));
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_2.len() as u64);
'l_L_12: loop {
__nm_tick("std.eq.array");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_2[__nm_ix(t_10)].clone();
t_13 = t_8.f_0.clone();
if (t_13) != 0 {
t_15 = (&*(cp_14.clone()))(t_9);
t_16 = t_8.f_1.clone();
t_17 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_18 = a0[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
r_19 = (&*(t_15))(t_18);
} else {
r_19 = 0u8;
}
t_20 = t_8.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_8 = Tstd_Tuple2_1cc43dc5 { f_0: r_19, f_1: t_22 };
t_10 = (t_10).wrapping_add(1u64);
}
r_23 = t_8.f_0.clone();
} else {
r_23 = 0u8;
}
return r_23;
}

pub fn k_std_eq_array_2a1b7027_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a1: Arc<Vec<Tstrata_types_FieldId>>, mut a2: Arc<Vec<Tstrata_types_FieldId>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_39107ebe_u(mut a0: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>>, mut a1: Arc<Vec<Tstrata_types_OrderKey>>, mut a2: Arc<Vec<Tstrata_types_OrderKey>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_532b1203_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a2: Arc<Vec<Tstd_Tuple2_ee79482c>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_5db3ea26_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_6c6d6652_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_f4f1e80d>>, mut a2: Arc<Vec<Tstd_Tuple2_f4f1e80d>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_6fe8360a_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>>, mut a1: Arc<Vec<Tstrata_types_WorkflowTransition>>, mut a2: Arc<Vec<Tstrata_types_WorkflowTransition>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_85ea1722_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_00fe6f7c>>, mut a2: Arc<Vec<Tstd_Tuple2_00fe6f7c>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_00fe6f7c| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_911c454d(mut a0: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> { k_std_eq_array_911c454d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>>) };
}

pub fn k_std_eq_array_911c454d_l_0(mut cp_24: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> {
return { let __c0 = a0; let __c1 = cp_24; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> u8 { k_std_eq_array_911c454d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>) };
}

pub fn k_std_eq_array_911c454d_l_1(mut cp_2: Arc<Vec<Tstrata_types_AggregateDef>>, mut cp_14: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> u8 {
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_8: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
t_3 = __nm_bofu((((cp_2.len() as u64)) as u128));
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_2.len() as u64);
'l_L_12: loop {
__nm_tick("std.eq.array");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_2[__nm_ix(t_10)].clone();
t_13 = t_8.f_0.clone();
if (t_13) != 0 {
t_15 = (&*(cp_14.clone()))(t_9);
t_16 = t_8.f_1.clone();
t_17 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_18 = a0[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
r_19 = (&*(t_15))(t_18);
} else {
r_19 = 0u8;
}
t_20 = t_8.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_8 = Tstd_Tuple2_1cc43dc5 { f_0: r_19, f_1: t_22 };
t_10 = (t_10).wrapping_add(1u64);
}
r_23 = t_8.f_0.clone();
} else {
r_23 = 0u8;
}
return r_23;
}

pub fn k_std_eq_array_c45a5769_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a2: Arc<Vec<Tstd_Tuple2_12d38a66>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_c8d9d262_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_f8850f8a>>, mut a2: Arc<Vec<Tstd_Tuple2_f8850f8a>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_f8850f8a| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_d159a09f_u(mut a0: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>>, mut a1: Arc<Vec<Tstrata_types_RenditionDef>>, mut a2: Arc<Vec<Tstrata_types_RenditionDef>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstrata_types_RenditionDef = Tstrata_types_RenditionDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstrata_types_RenditionDef = Tstrata_types_RenditionDef::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_eq_array_efdb9331_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>, mut a1: Arc<Vec<Tstrata_types_RoleId>>, mut a2: Arc<Vec<Tstrata_types_RoleId>>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_fst_00d812ab(mut a0: Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId {
return a0.f_0.clone();
}

pub fn k_std_fst_0c8d0715(mut a0: Tstd_Tuple2_ee79482c) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_std_fst_125d7984(mut a0: Tstd_Tuple2_f132b38e) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_std_fst_1abccb8a(mut a0: Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId {
return a0.f_0.clone();
}

pub fn k_std_fst_1c57d79a(mut a0: Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId {
return a0.f_0.clone();
}

pub fn k_std_fst_2b8482ec(mut a0: Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId {
return a0.f_0.clone();
}

pub fn k_std_fst_33507e66(mut a0: Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId {
return a0.f_0.clone();
}

pub fn k_std_fst_3ccc098b(mut a0: Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId {
return a0.f_0.clone();
}

pub fn k_std_fst_3e8b54df(mut a0: Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId {
return a0.f_0.clone();
}

pub fn k_std_fst_3e96a3a9(mut a0: Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit {
return a0.f_0.clone();
}

pub fn k_std_fst_4c80fbf1(mut a0: Tstd_Tuple2_8c469107) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_std_fst_5cc22417(mut a0: Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId {
return a0.f_0.clone();
}

pub fn k_std_fst_608925c7(mut a0: Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName {
return a0.f_0.clone();
}

pub fn k_std_fst_6290158f(mut a0: Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName {
return a0.f_0.clone();
}

pub fn k_std_fst_63fae1eb(mut a0: Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId {
return a0.f_0.clone();
}

pub fn k_std_fst_77ec9d6b(mut a0: Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId {
return a0.f_0.clone();
}

pub fn k_std_fst_874918c6(mut a0: Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId {
return a0.f_0.clone();
}

pub fn k_std_fst_9a768b0e(mut a0: Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId {
return a0.f_0.clone();
}

pub fn k_std_fst_b716c1e0(mut a0: Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId {
return a0.f_0.clone();
}

pub fn k_std_fst_b82e2d71(mut a0: Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId {
return a0.f_0.clone();
}

pub fn k_std_fst_dd6f7393(mut a0: Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId {
return a0.f_0.clone();
}

pub fn k_std_fst_e868ce7d(mut a0: Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName {
return a0.f_0.clone();
}

pub fn k_std_fst_fd6c919e(mut a0: Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId {
return a0.f_0.clone();
}

pub fn k_std_fst_fe1bcbf5(mut a0: Tstd_Tuple2_12d38a66) -> Arc<str> {
return a0.f_0.clone();
}

fn k_std_map_empty_2954f082__nm_init() -> Tstd_Map_a25d6b91 {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_54c62a41>::new());
return Tstd_Map_a25d6b91 { f_0: t_0 };
}

pub fn k_std_map_empty_2954f082() -> Tstd_Map_a25d6b91 {
thread_local! { static __NM_C: Tstd_Map_a25d6b91 = k_std_map_empty_2954f082__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_2c7b9743__nm_init() -> Tstd_Map_b34b1416 {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_01560dd5>::new());
return Tstd_Map_b34b1416 { f_0: t_0 };
}

pub fn k_std_map_empty_2c7b9743() -> Tstd_Map_b34b1416 {
thread_local! { static __NM_C: Tstd_Map_b34b1416 = k_std_map_empty_2c7b9743__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_2f84ad61__nm_init() -> Tstd_Map_fbadeb07 {
let mut t_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
return Tstd_Map_fbadeb07 { f_0: t_0 };
}

pub fn k_std_map_empty_2f84ad61() -> Tstd_Map_fbadeb07 {
thread_local! { static __NM_C: Tstd_Map_fbadeb07 = k_std_map_empty_2f84ad61__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_35cc26e1__nm_init() -> Tstd_Map_89c59361 {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
return Tstd_Map_89c59361 { f_0: t_0 };
}

pub fn k_std_map_empty_35cc26e1() -> Tstd_Map_89c59361 {
thread_local! { static __NM_C: Tstd_Map_89c59361 = k_std_map_empty_35cc26e1__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_40674507__nm_init() -> Tstd_Map_4319e4a8 {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_91c38160>::new());
return Tstd_Map_4319e4a8 { f_0: t_0 };
}

pub fn k_std_map_empty_40674507() -> Tstd_Map_4319e4a8 {
thread_local! { static __NM_C: Tstd_Map_4319e4a8 = k_std_map_empty_40674507__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_440c0bca__nm_init() -> Tstd_Map_2cf67cf9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_d585d050>::new());
return Tstd_Map_2cf67cf9 { f_0: t_0 };
}

pub fn k_std_map_empty_440c0bca() -> Tstd_Map_2cf67cf9 {
thread_local! { static __NM_C: Tstd_Map_2cf67cf9 = k_std_map_empty_440c0bca__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_4af37d18__nm_init() -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
return Tstd_Map_53439446 { f_0: t_0 };
}

pub fn k_std_map_empty_4af37d18() -> Tstd_Map_53439446 {
thread_local! { static __NM_C: Tstd_Map_53439446 = k_std_map_empty_4af37d18__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_4b941242__nm_init() -> Tstd_Map_d57eb5a3 {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_243d0800>::new());
return Tstd_Map_d57eb5a3 { f_0: t_0 };
}

pub fn k_std_map_empty_4b941242() -> Tstd_Map_d57eb5a3 {
thread_local! { static __NM_C: Tstd_Map_d57eb5a3 = k_std_map_empty_4b941242__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_4fdcabe6__nm_init() -> Tstd_Map_1df81b76 {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
return Tstd_Map_1df81b76 { f_0: t_0 };
}

pub fn k_std_map_empty_4fdcabe6() -> Tstd_Map_1df81b76 {
thread_local! { static __NM_C: Tstd_Map_1df81b76 = k_std_map_empty_4fdcabe6__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_51f5c724__nm_init() -> Tstd_Map_918c0c4a {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_6b78a7a0>::new());
return Tstd_Map_918c0c4a { f_0: t_0 };
}

pub fn k_std_map_empty_51f5c724() -> Tstd_Map_918c0c4a {
thread_local! { static __NM_C: Tstd_Map_918c0c4a = k_std_map_empty_51f5c724__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_6209f230__nm_init() -> Tstd_Map_59763ed2 {
let mut t_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_cf495002>::new());
return Tstd_Map_59763ed2 { f_0: t_0 };
}

pub fn k_std_map_empty_6209f230() -> Tstd_Map_59763ed2 {
thread_local! { static __NM_C: Tstd_Map_59763ed2 = k_std_map_empty_6209f230__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_635fc13a__nm_init() -> Tstd_Map_83000ed9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_81d8a9a3>::new());
return Tstd_Map_83000ed9 { f_0: t_0 };
}

pub fn k_std_map_empty_635fc13a() -> Tstd_Map_83000ed9 {
thread_local! { static __NM_C: Tstd_Map_83000ed9 = k_std_map_empty_635fc13a__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_6e5998d2__nm_init() -> Tstd_Map_2d8a65c3 {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
return Tstd_Map_2d8a65c3 { f_0: t_0 };
}

pub fn k_std_map_empty_6e5998d2() -> Tstd_Map_2d8a65c3 {
thread_local! { static __NM_C: Tstd_Map_2d8a65c3 = k_std_map_empty_6e5998d2__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_709d5aea__nm_init() -> Tstd_Map_32c06dab {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
return Tstd_Map_32c06dab { f_0: t_0 };
}

pub fn k_std_map_empty_709d5aea() -> Tstd_Map_32c06dab {
thread_local! { static __NM_C: Tstd_Map_32c06dab = k_std_map_empty_709d5aea__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_74140bed__nm_init() -> Tstd_Map_0cc11342 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_2418c7fc>::new());
return Tstd_Map_0cc11342 { f_0: t_0 };
}

pub fn k_std_map_empty_74140bed() -> Tstd_Map_0cc11342 {
thread_local! { static __NM_C: Tstd_Map_0cc11342 = k_std_map_empty_74140bed__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_80467b7b__nm_init() -> Tstd_Map_19741f96 {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_44ac1e82>::new());
return Tstd_Map_19741f96 { f_0: t_0 };
}

pub fn k_std_map_empty_80467b7b() -> Tstd_Map_19741f96 {
thread_local! { static __NM_C: Tstd_Map_19741f96 = k_std_map_empty_80467b7b__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_8547e1e9__nm_init() -> Tstd_Map_59c400e5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8c5ecf16>::new());
return Tstd_Map_59c400e5 { f_0: t_0 };
}

pub fn k_std_map_empty_8547e1e9() -> Tstd_Map_59c400e5 {
thread_local! { static __NM_C: Tstd_Map_59c400e5 = k_std_map_empty_8547e1e9__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_91e5b045__nm_init() -> Tstd_Map_31574068 {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_d72919e0>::new());
return Tstd_Map_31574068 { f_0: t_0 };
}

pub fn k_std_map_empty_91e5b045() -> Tstd_Map_31574068 {
thread_local! { static __NM_C: Tstd_Map_31574068 = k_std_map_empty_91e5b045__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_a1d39b7e__nm_init() -> Tstd_Map_c09b7cca {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a242547d>::new());
return Tstd_Map_c09b7cca { f_0: t_0 };
}

pub fn k_std_map_empty_a1d39b7e() -> Tstd_Map_c09b7cca {
thread_local! { static __NM_C: Tstd_Map_c09b7cca = k_std_map_empty_a1d39b7e__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_a2c469c7__nm_init() -> Tstd_Map_ca3cda9c {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_ce2945c9>::new());
return Tstd_Map_ca3cda9c { f_0: t_0 };
}

pub fn k_std_map_empty_a2c469c7() -> Tstd_Map_ca3cda9c {
thread_local! { static __NM_C: Tstd_Map_ca3cda9c = k_std_map_empty_a2c469c7__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_ab6a9b92__nm_init() -> Tstd_Map_c971934e {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_05976207>::new());
return Tstd_Map_c971934e { f_0: t_0 };
}

pub fn k_std_map_empty_ab6a9b92() -> Tstd_Map_c971934e {
thread_local! { static __NM_C: Tstd_Map_c971934e = k_std_map_empty_ab6a9b92__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_b421d5ee__nm_init() -> Tstd_Map_074347ad {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8c469107>::new());
return Tstd_Map_074347ad { f_0: t_0 };
}

pub fn k_std_map_empty_b421d5ee() -> Tstd_Map_074347ad {
thread_local! { static __NM_C: Tstd_Map_074347ad = k_std_map_empty_b421d5ee__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_bfe20ba6__nm_init() -> Tstd_Map_6067714f {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
return Tstd_Map_6067714f { f_0: t_0 };
}

pub fn k_std_map_empty_bfe20ba6() -> Tstd_Map_6067714f {
thread_local! { static __NM_C: Tstd_Map_6067714f = k_std_map_empty_bfe20ba6__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_c595c352__nm_init() -> Tstd_Map_d4f4b733 {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_50e573b2>::new());
return Tstd_Map_d4f4b733 { f_0: t_0 };
}

pub fn k_std_map_empty_c595c352() -> Tstd_Map_d4f4b733 {
thread_local! { static __NM_C: Tstd_Map_d4f4b733 = k_std_map_empty_c595c352__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_d25071cb__nm_init() -> Tstd_Map_43abfc77 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
return Tstd_Map_43abfc77 { f_0: t_0 };
}

pub fn k_std_map_empty_d25071cb() -> Tstd_Map_43abfc77 {
thread_local! { static __NM_C: Tstd_Map_43abfc77 = k_std_map_empty_d25071cb__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_de481d65__nm_init() -> Tstd_Map_19a9c94d {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
return Tstd_Map_19a9c94d { f_0: t_0 };
}

pub fn k_std_map_empty_de481d65() -> Tstd_Map_19a9c94d {
thread_local! { static __NM_C: Tstd_Map_19a9c94d = k_std_map_empty_de481d65__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_e2f99e6f__nm_init() -> Tstd_Map_8000f1a8 {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_bb2985d5>::new());
return Tstd_Map_8000f1a8 { f_0: t_0 };
}

pub fn k_std_map_empty_e2f99e6f() -> Tstd_Map_8000f1a8 {
thread_local! { static __NM_C: Tstd_Map_8000f1a8 = k_std_map_empty_e2f99e6f__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_e79d73a8__nm_init() -> Tstd_Map_f76c967d {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_88be949b>::new());
return Tstd_Map_f76c967d { f_0: t_0 };
}

pub fn k_std_map_empty_e79d73a8() -> Tstd_Map_f76c967d {
thread_local! { static __NM_C: Tstd_Map_f76c967d = k_std_map_empty_e79d73a8__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_f80e6202__nm_init() -> Tstd_Map_876041ad {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e24709cc>::new());
return Tstd_Map_876041ad { f_0: t_0 };
}

pub fn k_std_map_empty_f80e6202() -> Tstd_Map_876041ad {
thread_local! { static __NM_C: Tstd_Map_876041ad = k_std_map_empty_f80e6202__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_00560616(mut a0: Tstd_Map_b6eb4a85) -> Arc<Vec<Tstd_Tuple2_36398dd8>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_1310d60f(mut a0: Tstd_Map_c971934e) -> Arc<Vec<Tstd_Tuple2_05976207>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_1d1ceaac(mut a0: Tstd_Map_be31dcb4) -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_26f318e7(mut a0: Tstd_Map_d57eb5a3) -> Arc<Vec<Tstd_Tuple2_243d0800>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_2fe3e1f8(mut a0: Tstd_Map_b34b1416) -> Arc<Vec<Tstd_Tuple2_01560dd5>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_34121954(mut a0: Tstd_Map_24ea284f) -> Arc<Vec<Tstd_Tuple2_f4f1e80d>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_3eabed40(mut a0: Tstd_Map_918c0c4a) -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_4149ab7c(mut a0: Tstd_Map_ce0fae1e) -> Arc<Vec<Tstd_Tuple2_f8850f8a>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_45c2102e(mut a0: Tstd_Map_55f0dfeb) -> Arc<Vec<Tstd_Tuple2_00fe6f7c>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_72a575c4(mut a0: Tstd_Map_43abfc77) -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_7e9dbede(mut a0: Tstd_Map_89c59361) -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_8e3646ce(mut a0: Tstd_Map_1df81b76) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_8f7f0b54(mut a0: Tstd_Map_d4f4b733) -> Arc<Vec<Tstd_Tuple2_50e573b2>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_9d6fd27b(mut a0: Tstd_Map_cca7c101) -> Arc<Vec<Tstd_Tuple2_5e3756a3>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_a313cfc4(mut a0: Tstd_Map_f76c967d) -> Arc<Vec<Tstd_Tuple2_88be949b>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_a45aadf9(mut a0: Tstd_Map_59763ed2) -> Arc<Vec<Tstd_Tuple2_cf495002>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_b0fbc41a(mut a0: Tstd_Map_0cc11342) -> Arc<Vec<Tstd_Tuple2_2418c7fc>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_b3d51411(mut a0: Tstd_Map_19a9c94d) -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_c50de35e(mut a0: Tstd_Map_6067714f) -> Arc<Vec<Tstd_Tuple2_07461b06>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_c6eef0b2(mut a0: Tstd_Map_074347ad) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_d55b8157(mut a0: Tstd_Map_ba2d27d0) -> Arc<Vec<Tstd_Tuple2_b2b1ccab>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_df1ad85a(mut a0: Tstd_Map_a25d6b91) -> Arc<Vec<Tstd_Tuple2_54c62a41>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_e2bdb017(mut a0: Tstd_Map_19741f96) -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_eae4229a(mut a0: Tstd_Map_876041ad) -> Arc<Vec<Tstd_Tuple2_e24709cc>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_f6179a58(mut a0: Tstd_Map_ca3cda9c) -> Arc<Vec<Tstd_Tuple2_ce2945c9>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_086d788b_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4319e4a8, mut a2: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_7: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
x_0 = k_std_map_search_5a5a9471_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b25383ff(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C1(t_6)) };
} else {
r_7 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
return r_7;
}

pub fn k_std_map_get_09e8d271_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Tstd_Map_a25d6b91, mut a2: Tstrata_types_TriggerId) -> Tstd_Option_39bada3f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_6: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_7: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
x_0 = k_std_map_search_148571da_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_df1ad85a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_6)) };
} else {
r_7 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}
return r_7;
}

pub fn k_std_map_get_16f7a146_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>, mut a1: Tstd_Map_190c4ff7, mut a2: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_1a9a23c6 = Tstd_Tuple2_1a9a23c6::__nm_zero();
let mut t_6: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_7: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
x_0 = k_std_map_search_90f161d5_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_97213535(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C1(t_6)) };
} else {
r_7 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
return r_7;
}

pub fn k_std_map_get_45faa19e_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit) -> Tstd_Option_b2aeaf5b {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_6: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_7: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
x_0 = k_std_map_search_f9dcecbb_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3eabed40(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_b2aeaf5b { v: Arc::new(__nm_Tstd_Option_b2aeaf5b::C1(t_6)) };
} else {
r_7 = Tstd_Option_b2aeaf5b { v: Arc::new(__nm_Tstd_Option_b2aeaf5b::C0) };
}
return r_7;
}

pub fn k_std_map_get_6b3d96d6_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1df81b76, mut a2: Tstrata_types_HeldOperationId) -> Tstd_Option_e85340a8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_6: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut r_7: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
x_0 = k_std_map_search_96ce4988_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_8e3646ce(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C1(t_6)) };
} else {
r_7 = Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) };
}
return r_7;
}

pub fn k_std_map_get_6fda1a24_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId) -> Tstd_Option_67697896 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut t_6: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_7: Tstd_Option_67697896 = Tstd_Option_67697896::__nm_zero();
x_0 = k_std_map_search_01f78d7c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_a45aadf9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_67697896 { v: Arc::new(__nm_Tstd_Option_67697896::C1(t_6)) };
} else {
r_7 = Tstd_Option_67697896 { v: Arc::new(__nm_Tstd_Option_67697896::C0) };
}
return r_7;
}

pub fn k_std_map_get_9b4ae5b4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName) -> Tstd_Option_3b4505b3 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_6: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_7: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
x_0 = k_std_map_search_bf31497d_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_e2bdb017(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_3b4505b3 { v: Arc::new(__nm_Tstd_Option_3b4505b3::C1(t_6)) };
} else {
r_7 = Tstd_Option_3b4505b3 { v: Arc::new(__nm_Tstd_Option_3b4505b3::C0) };
}
return r_7;
}

pub fn k_std_map_get_a13c5efa_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Map_876041ad, mut a2: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_6: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_7: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
x_0 = k_std_map_search_4965aa4c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_eae4229a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C1(t_6)) };
} else {
r_7 = Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}
return r_7;
}

pub fn k_std_map_get_ab55f9eb_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<str>) -> Tstd_Option_52fe7aae {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_6: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut r_7: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
x_0 = k_std_map_search_f5fa43d9_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_c42aab45(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_52fe7aae { v: Arc::new(__nm_Tstd_Option_52fe7aae::C1(t_6)) };
} else {
r_7 = Tstd_Option_52fe7aae { v: Arc::new(__nm_Tstd_Option_52fe7aae::C0) };
}
return r_7;
}

pub fn k_std_map_get_ef65bc55_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_0cc11342, mut a2: Tstrata_types_ConstraintId) -> Tstd_Option_6ec737ea {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut t_6: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_7: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
x_0 = k_std_map_search_5fd5e822_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b0fbc41a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C1(t_6)) };
} else {
r_7 = Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) };
}
return r_7;
}

pub fn k_std_map_has_0c120a9d_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Tstd_Map_d4f4b733, mut a2: Tstrata_types_CapabilityName) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_cde291b7_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_17017063_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_d57eb5a3, mut a2: Tstrata_types_RoleId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_e07a42b4_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_30de03b5_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_01f78d7c_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_31559845_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_b2fb716a_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_549458a0_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b34b1416, mut a2: Tstrata_types_HoldRuleId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_91db5d58_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_5bd37e71_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_89c59361, mut a2: Tstrata_types_TemplateId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_e69d95d8_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_603daa88_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_8000f1a8, mut a2: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_be903263_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_68c960c3_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a1: Tstd_Map_83000ed9, mut a2: Tstrata_types_QueryId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_2a8e6f84_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_7cb01060_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c971934e, mut a2: Tstrata_types_WorkflowId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_10850c7f_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_9bc28bfd_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_f76c967d, mut a2: Tstrata_types_SeparationId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_0db37148_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_b0354769_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_bf31497d_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_bcf68d4e_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ba2d27d0, mut a2: Tstrata_types_InvitationId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_09bbe78a_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_c4ce051a_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2d8a65c3, mut a2: Tstrata_types_WorkflowId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_eb0c70f8_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_cccebae6_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_f9dcecbb_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_cfe66c13_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ca3cda9c, mut a2: Tstrata_types_SettingId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_cba6696d_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_de378564_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c09b7cca, mut a2: Tstrata_types_PolicyId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_f51d87bc_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_e04d1dcc_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_10015d1a_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_eacd6021_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2cf67cf9, mut a2: Tstrata_types_ViewId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_006802c6_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_has_ed48918e_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_6067714f, mut a2: Tstrata_types_TemplateId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a4d12656_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cec6db1_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<str>, mut a3: Tstrata_types_TokenDecl) -> Tstd_Map_19a9c94d {
let mut x_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_b3d51411(a1.clone());
x_1 = k_std_map_search_10015d1a_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_f132b38e { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_f132b38e { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_c7ef6de9_u(x_0, t_8, t_9);
}
return Tstd_Map_19a9c94d { f_0: r_10 };
}

pub fn k_std_map_insert_0e6b8331_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<str>, mut a3: Tstrata_types_ViewSection) -> Tstd_Map_fbadeb07 {
let mut x_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_c42aab45(a1.clone());
x_1 = k_std_map_search_f5fa43d9_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_12d38a66 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_12d38a66 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_409c90a1_u(x_0, t_8, t_9);
}
return Tstd_Map_fbadeb07 { f_0: r_10 };
}

pub fn k_std_map_insert_15326956_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_0cc11342, mut a2: Tstrata_types_ConstraintId, mut a3: Tstrata_types_UniqueDef) -> Tstd_Map_0cc11342 {
let mut x_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_b0fbc41a(a1.clone());
x_1 = k_std_map_search_5fd5e822_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_2418c7fc { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_2418c7fc { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a0fdc29a_u(x_0, t_8, t_9);
}
return Tstd_Map_0cc11342 { f_0: r_10 };
}

pub fn k_std_map_insert_26864234_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_32c06dab, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_FieldDef) -> Tstd_Map_32c06dab {
let mut x_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_c5154c12(a1.clone());
x_1 = k_std_map_search_42c6ea65_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_0a298ea2 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_0a298ea2 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_e89bf02a_u(x_0, t_8, t_9);
}
return Tstd_Map_32c06dab { f_0: r_10 };
}

pub fn k_std_map_insert_282c3bd8_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Map_876041ad, mut a2: Tstrata_types_ProductId, mut a3: Tstrata_types_InstalledProduct) -> Tstd_Map_876041ad {
let mut x_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_eae4229a(a1.clone());
x_1 = k_std_map_search_4965aa4c_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_e24709cc { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_e24709cc { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3d45a356_u(x_0, t_8, t_9);
}
return Tstd_Map_876041ad { f_0: r_10 };
}

pub fn k_std_map_insert_391452eb_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1df81b76, mut a2: Tstrata_types_HeldOperationId, mut a3: Tstrata_types_HeldOperation) -> Tstd_Map_1df81b76 {
let mut x_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_8e3646ce(a1.clone());
x_1 = k_std_map_search_96ce4988_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_e6fda874 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_e6fda874 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_4e6127f7_u(x_0, t_8, t_9);
}
return Tstd_Map_1df81b76 { f_0: r_10 };
}

pub fn k_std_map_insert_3e5051a7_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_31574068, mut a2: Tstrata_types_RoleId, mut a3: Arc<Vec<Tstrata_types_Permission>>) -> Tstd_Map_31574068 {
let mut x_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_36f3a1b3(a1.clone());
x_1 = k_std_map_search_1206b91e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_d72919e0 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_d72919e0 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a54d85b9_u(x_0, t_8, t_9);
}
return Tstd_Map_31574068 { f_0: r_10 };
}

pub fn k_std_map_insert_45005843_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_8000f1a8, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_ObjectTypeDef) -> Tstd_Map_8000f1a8 {
let mut x_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_bb2985d5 = Tstd_Tuple2_bb2985d5::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_bb2985d5 = Tstd_Tuple2_bb2985d5::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_f3fd00aa(a1.clone());
x_1 = k_std_map_search_be903263_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_bb2985d5 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_bb2985d5 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a894833c_u(x_0, t_8, t_9);
}
return Tstd_Map_8000f1a8 { f_0: r_10 };
}

pub fn k_std_map_insert_484331b6_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a1: Tstd_Map_83000ed9, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_types_QueryDef) -> Tstd_Map_83000ed9 {
let mut x_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_0d6dd72b(a1.clone());
x_1 = k_std_map_search_2a8e6f84_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_81d8a9a3 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_81d8a9a3 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_d064bd25_u(x_0, t_8, t_9);
}
return Tstd_Map_83000ed9 { f_0: r_10 };
}

pub fn k_std_map_insert_51512a07_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_43abfc77, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Expr) -> Tstd_Map_43abfc77 {
let mut x_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_72a575c4(a1.clone());
x_1 = k_std_map_search_a253e839_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_a2ca5eaf { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_a2ca5eaf { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3fd2795f_u(x_0, t_8, t_9);
}
return Tstd_Map_43abfc77 { f_0: r_10 };
}

pub fn k_std_map_insert_55485417_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c971934e, mut a2: Tstrata_types_WorkflowId, mut a3: Tstrata_types_WorkflowDef) -> Tstd_Map_c971934e {
let mut x_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_1310d60f(a1.clone());
x_1 = k_std_map_search_10850c7f_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_05976207 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_05976207 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_5803892a_u(x_0, t_8, t_9);
}
return Tstd_Map_c971934e { f_0: r_10 };
}

pub fn k_std_map_insert_5775c0c6_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Tstd_Map_d4f4b733, mut a2: Tstrata_types_CapabilityName, mut a3: Tstrata_types_CapabilityDef) -> Tstd_Map_d4f4b733 {
let mut x_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_8f7f0b54(a1.clone());
x_1 = k_std_map_search_cde291b7_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_50e573b2 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_50e573b2 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_fff5af29_u(x_0, t_8, t_9);
}
return Tstd_Map_d4f4b733 { f_0: r_10 };
}

pub fn k_std_map_insert_5d476e96_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName, mut a3: Tstrata_types_LedgerPoolDecl) -> Tstd_Map_19741f96 {
let mut x_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_e2bdb017(a1.clone());
x_1 = k_std_map_search_bf31497d_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_44ac1e82 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_44ac1e82 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_c10aebd4_u(x_0, t_8, t_9);
}
return Tstd_Map_19741f96 { f_0: r_10 };
}

pub fn k_std_map_insert_6f72ce72_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Arc<str>, mut a3: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
let mut x_0: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_a322c2ae(a1.clone());
x_1 = k_std_map_search_90a707bd_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_21f6e423 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_21f6e423 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_c9e04804_u(x_0, t_8, t_9);
}
return Tstd_Map_7ba94ddd { f_0: r_10 };
}

pub fn k_std_map_insert_7019178c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ca3cda9c, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingDef) -> Tstd_Map_ca3cda9c {
let mut x_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_f6179a58(a1.clone());
x_1 = k_std_map_search_cba6696d_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_ce2945c9 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_ce2945c9 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_cf3f457c_u(x_0, t_8, t_9);
}
return Tstd_Map_ca3cda9c { f_0: r_10 };
}

pub fn k_std_map_insert_7a2e7165_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2cf67cf9, mut a2: Tstrata_types_ViewId, mut a3: Tstrata_types_ViewDef) -> Tstd_Map_2cf67cf9 {
let mut x_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_54e8a46d(a1.clone());
x_1 = k_std_map_search_006802c6_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_d585d050 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_d585d050 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1f97be98_u(x_0, t_8, t_9);
}
return Tstd_Map_2cf67cf9 { f_0: r_10 };
}

pub fn k_std_map_insert_7d730fc7_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_be31dcb4, mut a2: Arc<str>, mut a3: Tstrata_types_ArgSource) -> Tstd_Map_be31dcb4 {
let mut x_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_1d1ceaac(a1.clone());
x_1 = k_std_map_search_0bde55d5_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_ee79482c { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_ee79482c { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_35c4baa6_u(x_0, t_8, t_9);
}
return Tstd_Map_be31dcb4 { f_0: r_10 };
}

pub fn k_std_map_insert_7e1520b1_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2d8a65c3, mut a2: Tstrata_types_WorkflowId, mut a3: Tstrata_types_AutomationDef) -> Tstd_Map_2d8a65c3 {
let mut x_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_1ebcd521(a1.clone());
x_1 = k_std_map_search_eb0c70f8_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_cd9fd621 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_cd9fd621 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_ec626fc1_u(x_0, t_8, t_9);
}
return Tstd_Map_2d8a65c3 { f_0: r_10 };
}

pub fn k_std_map_insert_80c0a0e4_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4319e4a8, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef) -> Tstd_Map_4319e4a8 {
let mut x_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_b25383ff(a1.clone());
x_1 = k_std_map_search_5a5a9471_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_91c38160 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_91c38160 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_b82a45e5_u(x_0, t_8, t_9);
}
return Tstd_Map_4319e4a8 { f_0: r_10 };
}

pub fn k_std_map_insert_80dcbb37_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId, mut a3: Tstrata_types_ConstraintDef) -> Tstd_Map_59763ed2 {
let mut x_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_a45aadf9(a1.clone());
x_1 = k_std_map_search_01f78d7c_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_cf495002 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_cf495002 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_10e6f46d_u(x_0, t_8, t_9);
}
return Tstd_Map_59763ed2 { f_0: r_10 };
}

pub fn k_std_map_insert_8b46477e_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b34b1416, mut a2: Tstrata_types_HoldRuleId, mut a3: Tstrata_types_HoldRule) -> Tstd_Map_b34b1416 {
let mut x_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_2fe3e1f8(a1.clone());
x_1 = k_std_map_search_91db5d58_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_01560dd5 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_01560dd5 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_9f0737a9_u(x_0, t_8, t_9);
}
return Tstd_Map_b34b1416 { f_0: r_10 };
}

pub fn k_std_map_insert_8bfa2cff_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_6067714f, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_NoticeTemplateDecl) -> Tstd_Map_6067714f {
let mut x_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_c50de35e(a1.clone());
x_1 = k_std_map_search_a4d12656_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_07461b06 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_07461b06 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_aba11ede_u(x_0, t_8, t_9);
}
return Tstd_Map_6067714f { f_0: r_10 };
}

pub fn k_std_map_insert_8c89215b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit, mut a3: Tstrata_types_LedgerUnitDecl) -> Tstd_Map_918c0c4a {
let mut x_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3eabed40(a1.clone());
x_1 = k_std_map_search_f9dcecbb_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_6b78a7a0 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_6b78a7a0 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_78ebc9ac_u(x_0, t_8, t_9);
}
return Tstd_Map_918c0c4a { f_0: r_10 };
}

pub fn k_std_map_insert_98859d7c_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Tstd_Map_24ea284f, mut a2: Tstrata_types_StepName, mut a3: Tstrata_types_AutomationStepDef) -> Tstd_Map_24ea284f {
let mut x_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_34121954(a1.clone());
x_1 = k_std_map_search_35deb4b6_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_f4f1e80d { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_f4f1e80d { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_e1aab1d4_u(x_0, t_8, t_9);
}
return Tstd_Map_24ea284f { f_0: r_10 };
}

pub fn k_std_map_insert_a112722b_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_53439446, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstd_Map_53439446 {
let mut x_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_53c3aff2(a1.clone());
x_1 = k_std_map_search_73125028_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_dbd99d95 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_dbd99d95 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_162db3d6_u(x_0, t_8, t_9);
}
return Tstd_Map_53439446 { f_0: r_10 };
}

pub fn k_std_map_insert_aa836071_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c09b7cca, mut a2: Tstrata_types_PolicyId, mut a3: Tstrata_types_PolicyDef) -> Tstd_Map_c09b7cca {
let mut x_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_a242547d = Tstd_Tuple2_a242547d::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_a242547d = Tstd_Tuple2_a242547d::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_07ada26e(a1.clone());
x_1 = k_std_map_search_f51d87bc_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_a242547d { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_a242547d { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1cd7cece_u(x_0, t_8, t_9);
}
return Tstd_Map_c09b7cca { f_0: r_10 };
}

pub fn k_std_map_insert_bce1e17f_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_89c59361, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_MailTemplateDecl) -> Tstd_Map_89c59361 {
let mut x_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_7e9dbede(a1.clone());
x_1 = k_std_map_search_e69d95d8_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_e0dbabe7 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_e0dbabe7 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_86af1c34_u(x_0, t_8, t_9);
}
return Tstd_Map_89c59361 { f_0: r_10 };
}

pub fn k_std_map_insert_bf87ebe7_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<str>, mut a3: Tstrata_types_UiElement) -> Tstd_Map_074347ad {
let mut x_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_c6eef0b2(a1.clone());
x_1 = k_std_map_search_b2fb716a_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_8c469107 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_8c469107 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_053a9e94_u(x_0, t_8, t_9);
}
return Tstd_Map_074347ad { f_0: r_10 };
}

pub fn k_std_map_insert_c0c5a642_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Tstd_Map_a25d6b91, mut a2: Tstrata_types_TriggerId, mut a3: Tstrata_types_TriggerDef) -> Tstd_Map_a25d6b91 {
let mut x_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_df1ad85a(a1.clone());
x_1 = k_std_map_search_148571da_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_54c62a41 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_54c62a41 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_ae261d7b_u(x_0, t_8, t_9);
}
return Tstd_Map_a25d6b91 { f_0: r_10 };
}

pub fn k_std_map_insert_db10e161_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_d57eb5a3, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_RoleDef) -> Tstd_Map_d57eb5a3 {
let mut x_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_26f318e7(a1.clone());
x_1 = k_std_map_search_e07a42b4_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_243d0800 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_243d0800 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_eddd8093_u(x_0, t_8, t_9);
}
return Tstd_Map_d57eb5a3 { f_0: r_10 };
}

pub fn k_std_map_insert_fcfffe62_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_f76c967d, mut a2: Tstrata_types_SeparationId, mut a3: Tstrata_types_SeparationDef) -> Tstd_Map_f76c967d {
let mut x_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_a313cfc4(a1.clone());
x_1 = k_std_map_search_0db37148_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_88be949b { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_88be949b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_36af7f3c_u(x_0, t_8, t_9);
}
return Tstd_Map_f76c967d { f_0: r_10 };
}

pub fn k_std_map_keys_3a6562bb(mut a0: Tstd_Map_b4c7e4e8) -> Arc<Vec<Tstrata_types_PrincipalId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_2e9cfd43>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_2e9cfd43) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstd_Tuple2_2e9cfd43| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2e9cfd43) -> Tstrata_types_PrincipalId>);
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_120b7e2e(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_2e9cfd43| -> Tstrata_types_PrincipalId { k_std_fst_94fbfa13(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2e9cfd43) -> Tstrata_types_PrincipalId>) };
t_2 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_keys_5249b320(mut a0: Tstd_Map_1df81b76) -> Arc<Vec<Tstrata_types_HeldOperationId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>);
let mut t_2: Arc<Vec<Tstrata_types_HeldOperationId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_8e3646ce(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperationId { k_std_fst_dd6f7393(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>) };
t_2 = Arc::new(Vec::<Tstrata_types_HeldOperationId>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_keys_76c50f89(mut a0: Tstd_Map_32c06dab) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_0a298ea2| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldId>);
let mut t_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_c5154c12(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_0a298ea2| -> Tstrata_types_FieldId { k_std_fst_dbdd47f9(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldId>) };
t_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_of_entries_180b9938_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_243d0800>>) -> Tstd_Map_d57eb5a3 {
let mut t_0: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_1: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_2: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
t_0 = k_std_map_empty_4b941242();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.of_entries");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.clone();
t_7 = t_2.f_1.clone();
t_1 = k_std_map_insert_db10e161_u(a0.clone(), t_1, t_6, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_of_entries_752415e7_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_e6fda874>>) -> Tstd_Map_1df81b76 {
let mut t_0: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_1: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_2: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_7: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
t_0 = k_std_map_empty_4fdcabe6();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.of_entries");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.clone();
t_7 = t_2.f_1.clone();
t_1 = k_std_map_insert_391452eb_u(a0.clone(), t_1, t_6, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_remove_01df0bef_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_f76c967d, mut a2: Tstrata_types_SeparationId) -> Tstd_Map_f76c967d {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
x_0 = k_std_map_search_0db37148_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_a313cfc4(a1);
t_4 = k_std_array_remove_at_991bcfa7_u(t_3, x_0);
r_5 = Tstd_Map_f76c967d { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_14086a6b_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_d57eb5a3, mut a2: Tstrata_types_RoleId) -> Tstd_Map_d57eb5a3 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
x_0 = k_std_map_search_e07a42b4_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_26f318e7(a1);
t_4 = k_std_array_remove_at_4f8a5eb8_u(t_3, x_0);
r_5 = Tstd_Map_d57eb5a3 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_17d352f2_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b34b1416, mut a2: Tstrata_types_HoldRuleId) -> Tstd_Map_b34b1416 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
x_0 = k_std_map_search_91db5d58_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_2fe3e1f8(a1);
t_4 = k_std_array_remove_at_d65cd659_u(t_3, x_0);
r_5 = Tstd_Map_b34b1416 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_19f6969d_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Map_876041ad, mut a2: Tstrata_types_ProductId) -> Tstd_Map_876041ad {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
x_0 = k_std_map_search_4965aa4c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_eae4229a(a1);
t_4 = k_std_array_remove_at_c22cf990_u(t_3, x_0);
r_5 = Tstd_Map_876041ad { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_2919062d_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_0cc11342, mut a2: Tstrata_types_ConstraintId) -> Tstd_Map_0cc11342 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
x_0 = k_std_map_search_5fd5e822_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b0fbc41a(a1);
t_4 = k_std_array_remove_at_39d96112_u(t_3, x_0);
r_5 = Tstd_Map_0cc11342 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_2d915d96_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_8000f1a8, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Map_8000f1a8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
x_0 = k_std_map_search_be903263_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_f3fd00aa(a1);
t_4 = k_std_array_remove_at_66f3fda5_u(t_3, x_0);
r_5 = Tstd_Map_8000f1a8 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_2e3a8cee_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_53439446, mut a2: Tstrata_types_FieldId) -> Tstd_Map_53439446 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
x_0 = k_std_map_search_73125028_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_53c3aff2(a1);
t_4 = k_std_array_remove_at_4b35e278_u(t_3, x_0);
r_5 = Tstd_Map_53439446 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_42f33e69_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c971934e, mut a2: Tstrata_types_WorkflowId) -> Tstd_Map_c971934e {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
x_0 = k_std_map_search_10850c7f_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_1310d60f(a1);
t_4 = k_std_array_remove_at_e601312a_u(t_3, x_0);
r_5 = Tstd_Map_c971934e { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_4cd6658a_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ca3cda9c, mut a2: Tstrata_types_SettingId) -> Tstd_Map_ca3cda9c {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
x_0 = k_std_map_search_cba6696d_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_f6179a58(a1);
t_4 = k_std_array_remove_at_db49a851_u(t_3, x_0);
r_5 = Tstd_Map_ca3cda9c { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_5366be11_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2d8a65c3, mut a2: Tstrata_types_WorkflowId) -> Tstd_Map_2d8a65c3 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
x_0 = k_std_map_search_eb0c70f8_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_1ebcd521(a1);
t_4 = k_std_array_remove_at_f0dd2603_u(t_3, x_0);
r_5 = Tstd_Map_2d8a65c3 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_5a2e0fe2_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName) -> Tstd_Map_19741f96 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
x_0 = k_std_map_search_bf31497d_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_e2bdb017(a1);
t_4 = k_std_array_remove_at_99e0351c_u(t_3, x_0);
r_5 = Tstd_Map_19741f96 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_6044d2df_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit) -> Tstd_Map_918c0c4a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
x_0 = k_std_map_search_f9dcecbb_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3eabed40(a1);
t_4 = k_std_array_remove_at_38b7c326_u(t_3, x_0);
r_5 = Tstd_Map_918c0c4a { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_7860ebb6_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<str>) -> Tstd_Map_074347ad {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
x_0 = k_std_map_search_b2fb716a_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_c6eef0b2(a1);
t_4 = k_std_array_remove_at_e0b5ab6c_u(t_3, x_0);
r_5 = Tstd_Map_074347ad { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_86c1510a_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId) -> Tstd_Map_59763ed2 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
x_0 = k_std_map_search_01f78d7c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_a45aadf9(a1);
t_4 = k_std_array_remove_at_7f8ac939_u(t_3, x_0);
r_5 = Tstd_Map_59763ed2 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_97187290_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_6067714f, mut a2: Tstrata_types_TemplateId) -> Tstd_Map_6067714f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
x_0 = k_std_map_search_a4d12656_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_c50de35e(a1);
t_4 = k_std_array_remove_at_9e3d67bb_u(t_3, x_0);
r_5 = Tstd_Map_6067714f { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_9b64e575_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Tstd_Map_a25d6b91, mut a2: Tstrata_types_TriggerId) -> Tstd_Map_a25d6b91 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
x_0 = k_std_map_search_148571da_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_df1ad85a(a1);
t_4 = k_std_array_remove_at_357481db_u(t_3, x_0);
r_5 = Tstd_Map_a25d6b91 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_9e7d5083_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<str>) -> Tstd_Map_19a9c94d {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
x_0 = k_std_map_search_10015d1a_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b3d51411(a1);
t_4 = k_std_array_remove_at_933c8293_u(t_3, x_0);
r_5 = Tstd_Map_19a9c94d { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_a066a0de_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Tstd_Map_d4f4b733, mut a2: Tstrata_types_CapabilityName) -> Tstd_Map_d4f4b733 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
x_0 = k_std_map_search_cde291b7_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_8f7f0b54(a1);
t_4 = k_std_array_remove_at_928b6f87_u(t_3, x_0);
r_5 = Tstd_Map_d4f4b733 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_bd8bf77f_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2cf67cf9, mut a2: Tstrata_types_ViewId) -> Tstd_Map_2cf67cf9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
x_0 = k_std_map_search_006802c6_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_54e8a46d(a1);
t_4 = k_std_array_remove_at_167351c1_u(t_3, x_0);
r_5 = Tstd_Map_2cf67cf9 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_d05eee02_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_32c06dab, mut a2: Tstrata_types_FieldId) -> Tstd_Map_32c06dab {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
x_0 = k_std_map_search_42c6ea65_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_c5154c12(a1);
t_4 = k_std_array_remove_at_c7c14dc4_u(t_3, x_0);
r_5 = Tstd_Map_32c06dab { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_d0bd5da1_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4319e4a8, mut a2: Tstrata_types_TenantOperationId) -> Tstd_Map_4319e4a8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
x_0 = k_std_map_search_5a5a9471_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b25383ff(a1);
t_4 = k_std_array_remove_at_fc02aa36_u(t_3, x_0);
r_5 = Tstd_Map_4319e4a8 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_d64c36e7_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_31574068, mut a2: Tstrata_types_RoleId) -> Tstd_Map_31574068 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
x_0 = k_std_map_search_1206b91e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_36f3a1b3(a1);
t_4 = k_std_array_remove_at_2c1d95d3_u(t_3, x_0);
r_5 = Tstd_Map_31574068 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_e6697e34_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_89c59361, mut a2: Tstrata_types_TemplateId) -> Tstd_Map_89c59361 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
x_0 = k_std_map_search_e69d95d8_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_7e9dbede(a1);
t_4 = k_std_array_remove_at_90c4dbed_u(t_3, x_0);
r_5 = Tstd_Map_89c59361 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_efe48f0d_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a1: Tstd_Map_83000ed9, mut a2: Tstrata_types_QueryId) -> Tstd_Map_83000ed9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
x_0 = k_std_map_search_2a8e6f84_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_0d6dd72b(a1);
t_4 = k_std_array_remove_at_17e527db_u(t_3, x_0);
r_5 = Tstd_Map_83000ed9 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_fc451507_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c09b7cca, mut a2: Tstrata_types_PolicyId) -> Tstd_Map_c09b7cca {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
x_0 = k_std_map_search_f51d87bc_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_07ada26e(a1);
t_4 = k_std_array_remove_at_81623ec8_u(t_3, x_0);
r_5 = Tstd_Map_c09b7cca { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_search_01f78d7c_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId> = (Arc::new(|_p0: Tstd_Tuple2_cf495002| -> Tstrata_types_ConstraintId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_cf495002| -> Tstrata_types_ConstraintId { k_std_fst_5cc22417(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId>) };
t_1 = k_std_map_entries_a45aadf9(a1);
return k_std_array_bsearch_4b12d323_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_09bbe78a_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ba2d27d0, mut a2: Tstrata_types_InvitationId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId> = (Arc::new(|_p0: Tstd_Tuple2_b2b1ccab| -> Tstrata_types_InvitationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_b2b1ccab>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_b2b1ccab| -> Tstrata_types_InvitationId { k_std_fst_3ccc098b(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId>) };
t_1 = k_std_map_entries_d55b8157(a1);
return k_std_array_bsearch_3cb7696a_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_0bde55d5_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_be31dcb4, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> Arc<str> { k_std_fst_0c8d0715(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<str>>) };
t_1 = k_std_map_entries_1d1ceaac(a1);
return k_std_array_bsearch_109eaa50_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_0db37148_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_f76c967d, mut a2: Tstrata_types_SeparationId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId> = (Arc::new(|_p0: Tstd_Tuple2_88be949b| -> Tstrata_types_SeparationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_88be949b| -> Tstrata_types_SeparationId { k_std_fst_fd6c919e(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId>) };
t_1 = k_std_map_entries_a313cfc4(a1);
return k_std_array_bsearch_b389034c_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_10015d1a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_f132b38e| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_f132b38e| -> Arc<str> { k_std_fst_125d7984(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<str>>) };
t_1 = k_std_map_entries_b3d51411(a1);
return k_std_array_bsearch_4819fccd_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_10850c7f_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Tstd_Map_c971934e, mut a2: Tstrata_types_WorkflowId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId> = (Arc::new(|_p0: Tstd_Tuple2_05976207| -> Tstrata_types_WorkflowId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_05976207| -> Tstrata_types_WorkflowId { k_std_fst_3e8b54df(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>) };
t_1 = k_std_map_entries_1310d60f(a1);
return k_std_array_bsearch_1620ad59_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_148571da_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Tstd_Map_a25d6b91, mut a2: Tstrata_types_TriggerId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId> = (Arc::new(|_p0: Tstd_Tuple2_54c62a41| -> Tstrata_types_TriggerId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_54c62a41| -> Tstrata_types_TriggerId { k_std_fst_63fae1eb(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId>) };
t_1 = k_std_map_entries_df1ad85a(a1);
return k_std_array_bsearch_eccdc63e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_35deb4b6_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Tstd_Map_24ea284f, mut a2: Tstrata_types_StepName) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> Tstrata_types_StepName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName>);
let mut t_1: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> Tstrata_types_StepName { k_std_fst_6290158f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName>) };
t_1 = k_std_map_entries_34121954(a1);
return k_std_array_bsearch_bfeb2877_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_4965aa4c_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Map_876041ad, mut a2: Tstrata_types_ProductId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId> = (Arc::new(|_p0: Tstd_Tuple2_e24709cc| -> Tstrata_types_ProductId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_e24709cc| -> Tstrata_types_ProductId { k_std_fst_1c57d79a(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId>) };
t_1 = k_std_map_entries_eae4229a(a1);
return k_std_array_bsearch_a284b354_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_5a5a9471_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4319e4a8, mut a2: Tstrata_types_TenantOperationId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId> = (Arc::new(|_p0: Tstd_Tuple2_91c38160| -> Tstrata_types_TenantOperationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_91c38160| -> Tstrata_types_TenantOperationId { k_std_fst_00d812ab(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId>) };
t_1 = k_std_map_entries_b25383ff(a1);
return k_std_array_bsearch_88d123bf_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_5fd5e822_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_0cc11342, mut a2: Tstrata_types_ConstraintId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId> = (Arc::new(|_p0: Tstd_Tuple2_2418c7fc| -> Tstrata_types_ConstraintId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_2418c7fc| -> Tstrata_types_ConstraintId { k_std_fst_b716c1e0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId>) };
t_1 = k_std_map_entries_b0fbc41a(a1);
return k_std_array_bsearch_f976e9e7_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_90f161d5_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>, mut a1: Tstd_Map_190c4ff7, mut a2: Tstrata_types_TeamId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId> = (Arc::new(|_p0: Tstd_Tuple2_1a9a23c6| -> Tstrata_types_TeamId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_1a9a23c6| -> Tstrata_types_TeamId { k_std_fst_1abccb8a(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId>) };
t_1 = k_std_map_entries_97213535(a1);
return k_std_array_bsearch_eca82a9e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_91db5d58_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b34b1416, mut a2: Tstrata_types_HoldRuleId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId> = (Arc::new(|_p0: Tstd_Tuple2_01560dd5| -> Tstrata_types_HoldRuleId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_01560dd5| -> Tstrata_types_HoldRuleId { k_std_fst_9a768b0e(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId>) };
t_1 = k_std_map_entries_2fe3e1f8(a1);
return k_std_array_bsearch_4958cbe3_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_96ce4988_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1df81b76, mut a2: Tstrata_types_HeldOperationId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperationId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperationId { k_std_fst_dd6f7393(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId>) };
t_1 = k_std_map_entries_8e3646ce(a1);
return k_std_array_bsearch_afd0e7e0_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_a253e839_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_43abfc77, mut a2: Tstrata_types_FieldId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> Tstrata_types_FieldId { k_std_fst_33507e66(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>) };
t_1 = k_std_map_entries_72a575c4(a1);
return k_std_array_bsearch_9c0210a6_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_a4d12656_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_6067714f, mut a2: Tstrata_types_TemplateId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId> = (Arc::new(|_p0: Tstd_Tuple2_07461b06| -> Tstrata_types_TemplateId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_07461b06| -> Tstrata_types_TemplateId { k_std_fst_77ec9d6b(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId>) };
t_1 = k_std_map_entries_c50de35e(a1);
return k_std_array_bsearch_03d4d874_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_b2fb716a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_8c469107| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8c469107| -> Arc<str> { k_std_fst_4c80fbf1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<str>>) };
t_1 = k_std_map_entries_c6eef0b2(a1);
return k_std_array_bsearch_9f1e1907_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_bf31497d_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName> = (Arc::new(|_p0: Tstd_Tuple2_44ac1e82| -> Tstrata_types_LedgerPoolName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName>);
let mut t_1: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_44ac1e82| -> Tstrata_types_LedgerPoolName { k_std_fst_e868ce7d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName>) };
t_1 = k_std_map_entries_e2bdb017(a1);
return k_std_array_bsearch_3453a48f_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_cba6696d_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ca3cda9c, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_ce2945c9| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_ce2945c9| -> Tstrata_types_SettingId { k_std_fst_874918c6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_f6179a58(a1);
return k_std_array_bsearch_bef02762_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_cde291b7_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Tstd_Map_d4f4b733, mut a2: Tstrata_types_CapabilityName) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName> = (Arc::new(|_p0: Tstd_Tuple2_50e573b2| -> Tstrata_types_CapabilityName { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName>);
let mut t_1: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_50e573b2| -> Tstrata_types_CapabilityName { k_std_fst_608925c7(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName>) };
t_1 = k_std_map_entries_8f7f0b54(a1);
return k_std_array_bsearch_6c86a91a_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_e07a42b4_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Tstd_Map_d57eb5a3, mut a2: Tstrata_types_RoleId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId> = (Arc::new(|_p0: Tstd_Tuple2_243d0800| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_243d0800| -> Tstrata_types_RoleId { k_std_fst_b82e2d71(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>) };
t_1 = k_std_map_entries_26f318e7(a1);
return k_std_array_bsearch_f96e2c51_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_e69d95d8_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Tstd_Map_89c59361, mut a2: Tstrata_types_TemplateId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId> = (Arc::new(|_p0: Tstd_Tuple2_e0dbabe7| -> Tstrata_types_TemplateId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_e0dbabe7| -> Tstrata_types_TemplateId { k_std_fst_2b8482ec(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId>) };
t_1 = k_std_map_entries_7e9dbede(a1);
return k_std_array_bsearch_727613c9_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_f5fa43d9_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> Arc<str> { k_std_fst_fe1bcbf5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<str>>) };
t_1 = k_std_map_entries_c42aab45(a1);
return k_std_array_bsearch_7aa2a58b_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_f9dcecbb_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit> = (Arc::new(|_p0: Tstd_Tuple2_6b78a7a0| -> Tstrata_types_LedgerUnit { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit>);
let mut t_1: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_6b78a7a0| -> Tstrata_types_LedgerUnit { k_std_fst_3e96a3a9(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit>) };
t_1 = k_std_map_entries_3eabed40(a1);
return k_std_array_bsearch_149a7f7a_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_130262b0(mut a0: Tstd_Map_d4f4b733) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_8f7f0b54(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_25989d45(mut a0: Tstd_Map_19741f96) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_e2bdb017(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_335da5fe(mut a0: Tstd_Map_ca3cda9c) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_f6179a58(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_3a1e7d04(mut a0: Tstd_Map_19a9c94d) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b3d51411(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_4db867b1(mut a0: Tstd_Map_074347ad) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_c6eef0b2(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_5f135411(mut a0: Tstd_Map_f76c967d) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_a313cfc4(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_859c9dce(mut a0: Tstd_Map_b34b1416) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_2fe3e1f8(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_8631b0f4(mut a0: Tstd_Map_918c0c4a) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_3eabed40(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_8d6fbd6d(mut a0: Tstd_Map_a25d6b91) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_df1ad85a(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_acf2da74(mut a0: Tstd_Map_6067714f) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_c50de35e(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_af0dfc35(mut a0: Tstd_Map_2d8a65c3) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_1ebcd521(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_aff80e60(mut a0: Tstd_Map_876041ad) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_eae4229a(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_b371c417(mut a0: Tstd_Map_31574068) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_36f3a1b3(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_bda0d391(mut a0: Tstd_Map_0cc11342) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b0fbc41a(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_c3eb92cc(mut a0: Tstd_Map_89c59361) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_7e9dbede(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_size_cb0e5958(mut a0: Tstd_Map_4319e4a8) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b25383ff(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_map_values_074bcf29(mut a0: Tstd_Map_1df81b76) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperation> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperation { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperation>);
let mut t_2: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_8e3646ce(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> Tstrata_types_HeldOperation { k_std_snd_b3dbbc08(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperation>) };
t_2 = Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_0e7cc881(mut a0: Tstd_Map_8000f1a8) -> Arc<Vec<Tstrata_types_ObjectTypeDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_bb2985d5) -> Tstrata_types_ObjectTypeDef> = (Arc::new(|_p0: Tstd_Tuple2_bb2985d5| -> Tstrata_types_ObjectTypeDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_bb2985d5) -> Tstrata_types_ObjectTypeDef>);
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_f3fd00aa(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_bb2985d5| -> Tstrata_types_ObjectTypeDef { k_std_snd_44ef4369(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_bb2985d5) -> Tstrata_types_ObjectTypeDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_ObjectTypeDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_1c697a39(mut a0: Tstd_Map_0cc11342) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_UniqueDef> = (Arc::new(|_p0: Tstd_Tuple2_2418c7fc| -> Tstrata_types_UniqueDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_UniqueDef>);
let mut t_2: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_b0fbc41a(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_2418c7fc| -> Tstrata_types_UniqueDef { k_std_snd_e8a5b84b(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2418c7fc) -> Tstrata_types_UniqueDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_24f5f66b(mut a0: Tstd_Map_2cf67cf9) -> Arc<Vec<Tstrata_types_ViewDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewDef> = (Arc::new(|_p0: Tstd_Tuple2_d585d050| -> Tstrata_types_ViewDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewDef>);
let mut t_2: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_54e8a46d(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_d585d050| -> Tstrata_types_ViewDef { k_std_snd_1f50b446(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_ViewDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_2725ca6a(mut a0: Tstd_Map_83000ed9) -> Arc<Vec<Tstrata_types_QueryDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_81d8a9a3) -> Tstrata_types_QueryDef> = (Arc::new(|_p0: Tstd_Tuple2_81d8a9a3| -> Tstrata_types_QueryDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_81d8a9a3) -> Tstrata_types_QueryDef>);
let mut t_2: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_0d6dd72b(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_81d8a9a3| -> Tstrata_types_QueryDef { k_std_snd_707fe6c2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_81d8a9a3) -> Tstrata_types_QueryDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_QueryDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_8ee93d36(mut a0: Tstd_Map_59763ed2) -> Arc<Vec<Tstrata_types_ConstraintDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintDef> = (Arc::new(|_p0: Tstd_Tuple2_cf495002| -> Tstrata_types_ConstraintDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintDef>);
let mut t_2: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_a45aadf9(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_cf495002| -> Tstrata_types_ConstraintDef { k_std_snd_b872f614(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_ConstraintDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_94d30da9(mut a0: Tstd_Map_b34b1416) -> Arc<Vec<Tstrata_types_HoldRule>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRule> = (Arc::new(|_p0: Tstd_Tuple2_01560dd5| -> Tstrata_types_HoldRule { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRule>);
let mut t_2: Arc<Vec<Tstrata_types_HoldRule>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_2fe3e1f8(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_01560dd5| -> Tstrata_types_HoldRule { k_std_snd_f4157c4e(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRule>) };
t_2 = Arc::new(Vec::<Tstrata_types_HoldRule>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_bef05adb(mut a0: Tstd_Map_a25d6b91) -> Arc<Vec<Tstrata_types_TriggerDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerDef> = (Arc::new(|_p0: Tstd_Tuple2_54c62a41| -> Tstrata_types_TriggerDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerDef>);
let mut t_2: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_df1ad85a(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_54c62a41| -> Tstrata_types_TriggerDef { k_std_snd_49612453(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_c92b1204(mut a0: Tstd_Map_c971934e) -> Arc<Vec<Tstrata_types_WorkflowDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowDef> = (Arc::new(|_p0: Tstd_Tuple2_05976207| -> Tstrata_types_WorkflowDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowDef>);
let mut t_2: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_1310d60f(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_05976207| -> Tstrata_types_WorkflowDef { k_std_snd_156d531e(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_WorkflowDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_e3472a93(mut a0: Tstd_Map_32c06dab) -> Arc<Vec<Tstrata_types_FieldDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldDef> = (Arc::new(|_p0: Tstd_Tuple2_0a298ea2| -> Tstrata_types_FieldDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldDef>);
let mut t_2: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_c5154c12(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_0a298ea2| -> Tstrata_types_FieldDef { k_std_snd_d3d3871f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_FieldDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_e7ba4442(mut a0: Tstd_Map_2d8a65c3) -> Arc<Vec<Tstrata_types_AutomationDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_cd9fd621) -> Tstrata_types_AutomationDef> = (Arc::new(|_p0: Tstd_Tuple2_cd9fd621| -> Tstrata_types_AutomationDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cd9fd621) -> Tstrata_types_AutomationDef>);
let mut t_2: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_1ebcd521(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_cd9fd621| -> Tstrata_types_AutomationDef { k_std_snd_df263f99(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_cd9fd621) -> Tstrata_types_AutomationDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_f9310c84(mut a0: Tstd_Map_24ea284f) -> Arc<Vec<Tstrata_types_AutomationStepDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_AutomationStepDef> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> Tstrata_types_AutomationStepDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_AutomationStepDef>);
let mut t_2: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_34121954(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> Tstrata_types_AutomationStepDef { k_std_snd_406c0ad0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Tstrata_types_AutomationStepDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_AutomationStepDef>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_set_diff_3a92a483_u(mut a0: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>, mut a1: Tstd_Set_1aa56dfa, mut a2: Tstd_Set_1aa56dfa) -> Tstd_Set_1aa56dfa {
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_5: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
t_4 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_std_set_diff_3a92a483_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_5 = k_std_set_elements_900ebbb8(a1);
t_6 = k_std_array_filter_9e4ccc7b_u(t_4, t_5);
return Tstd_Set_1aa56dfa { f_0: t_6 };
}

pub fn k_std_set_diff_3a92a483_u_l_0(mut cp_1: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_1aa56dfa, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_3: u8 = 0u8;
t_3 = k_std_set_has_81408bc7_u(cp_1, cp_2, a0);
return ((t_3) ^ (1u8));
}

pub fn k_std_set_elements_13839851(mut a0: Tstd_Set_b3bc1daf) -> Arc<Vec<Tstd_Tuple2_da862ef4>> {
return a0.f_0.clone();
}

pub fn k_std_set_elements_e635f88a(mut a0: Tstd_Set_bdc8c710) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return a0.f_0.clone();
}

pub fn k_std_set_elements_f70c683a(mut a0: Tstd_Set_be3942e6) -> Arc<Vec<Tstrata_types_SettingLevel>> {
return a0.f_0.clone();
}

fn k_std_set_empty_3e935d9a__nm_init() -> Tstd_Set_bdc8c710 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
return Tstd_Set_bdc8c710 { f_0: t_0 };
}

pub fn k_std_set_empty_3e935d9a() -> Tstd_Set_bdc8c710 {
thread_local! { static __NM_C: Tstd_Set_bdc8c710 = k_std_set_empty_3e935d9a__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_set_empty_e303dcfe__nm_init() -> Tstd_Set_434a496e {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
return Tstd_Set_434a496e { f_0: t_0 };
}

pub fn k_std_set_empty_e303dcfe() -> Tstd_Set_434a496e {
thread_local! { static __NM_C: Tstd_Set_434a496e = k_std_set_empty_e303dcfe__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_set_empty_f826041f__nm_init() -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
return Tstd_Set_129b97bf { f_0: t_0 };
}

pub fn k_std_set_empty_f826041f() -> Tstd_Set_129b97bf {
thread_local! { static __NM_C: Tstd_Set_129b97bf = k_std_set_empty_f826041f__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_set_has_fc4c0a4e_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut a1: Tstd_Set_bdc8c710, mut a2: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_0: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>);
let mut t_3: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
t_0 = Big::S(0i64);
t_2 = { (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8f02d251 { k_std_set_has_fc4c0a4e_u_l_1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>) };
t_3 = k_std_set_elements_e635f88a(a1);
t_4 = k_std_array_bsearch_5fe42a4e_u(a0, t_2, t_3, a2);
return __nm_ble(t_0, t_4);
}

pub fn k_std_set_has_fc4c0a4e_u_l_1(mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251 {
return a0;
}

pub fn k_std_set_insert_76d61f50_u_l_0(mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_PrincipalId {
return a0;
}

pub fn k_std_set_insert_cc1161f9_u(mut a0: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>, mut a1: Tstd_Set_434a496e, mut a2: Tstrata_types_StateNeed) -> Tstd_Set_434a496e {
let mut t_1: Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstrata_types_StateNeed>);
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Tstrata_types_StateNeed { k_std_set_insert_cc1161f9_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstrata_types_StateNeed>) };
t_2 = k_std_set_elements_51b64cf8(a1.clone());
x_3 = k_std_array_bsearch_431c2d02_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_51b64cf8(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_a9194d80_u(t_6, t_9, a2);
r_11 = Tstd_Set_434a496e { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_cc1161f9_u_l_0(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_StateNeed {
return a0;
}

pub fn k_std_set_insert_cf303724_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut a1: Tstd_Set_bdc8c710, mut a2: Tstd_Tuple2_8f02d251) -> Tstd_Set_bdc8c710 {
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>);
let mut t_2: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8f02d251 { k_std_set_insert_cf303724_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251>) };
t_2 = k_std_set_elements_e635f88a(a1.clone());
x_3 = k_std_array_bsearch_5fe42a4e_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_e635f88a(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_2d8693f5_u(t_6, t_9, a2);
r_11 = Tstd_Set_bdc8c710 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_cf303724_u_l_0(mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8f02d251 {
return a0;
}

pub fn k_std_set_inter_84826825_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut a1: Tstd_Set_bdc8c710, mut a2: Tstd_Set_bdc8c710) -> Tstd_Set_bdc8c710 {
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_4: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_3 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_std_set_inter_84826825_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_4 = k_std_set_elements_e635f88a(a1);
t_5 = k_std_array_filter_11bcb6ea_u(t_3, t_4);
return Tstd_Set_bdc8c710 { f_0: t_5 };
}

pub fn k_std_set_inter_84826825_u_l_0(mut cp_1: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
return k_std_set_has_fc4c0a4e_u(cp_1, cp_2, a0);
}

pub fn k_std_set_inter_dbadedf4_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Set_ea0251ef, mut a2: Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef {
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut t_4: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_3 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_std_set_inter_dbadedf4_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_4 = k_std_set_elements_f0e6db89(a1);
t_5 = k_std_array_filter_3150f626_u(t_3, t_4);
return Tstd_Set_ea0251ef { f_0: t_5 };
}

pub fn k_std_set_inter_dbadedf4_u_l_0(mut cp_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_std_set_has_8a7a6b7d_u(cp_1, cp_2, a0);
}

pub fn k_std_set_of_array_d69bd383_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_types_RoleId>>) -> Tstd_Set_a4e5261e {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_1c7e9b02();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_d807bca6_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_set_of_array_d9fc5f50_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_types_ObjectTypeId>>) -> Tstd_Set_ea0251ef {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_a40026b3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_05310601_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_set_of_array_e6506419_u(mut a0: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_e303dcfe();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_cc1161f9_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_set_size_2cbcf477(mut a0: Tstd_Set_b3bc1daf) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_13839851(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_set_size_5167944a(mut a0: Tstd_Set_bdc8c710) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_e635f88a(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_set_size_6b6855a1(mut a0: Tstd_Set_ea0251ef) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_f0e6db89(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_set_size_ba4be943(mut a0: Tstd_Set_9f8c6afd) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_78e553b6(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_set_size_fe7323d7(mut a0: Tstd_Set_129b97bf) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_46e3272e(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_std_set_union_14dbc0a2_u(mut a0: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>, mut a1: Tstd_Set_434a496e, mut a2: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_elements_51b64cf8(a2);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.union");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_cc1161f9_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_snd_156d531e(mut a0: Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowDef {
return a0.f_1.clone();
}

pub fn k_std_snd_1f50b446(mut a0: Tstd_Tuple2_d585d050) -> Tstrata_types_ViewDef {
return a0.f_1.clone();
}

pub fn k_std_snd_406c0ad0(mut a0: Tstd_Tuple2_f4f1e80d) -> Tstrata_types_AutomationStepDef {
return a0.f_1.clone();
}

pub fn k_std_snd_44ef4369(mut a0: Tstd_Tuple2_bb2985d5) -> Tstrata_types_ObjectTypeDef {
return a0.f_1.clone();
}

pub fn k_std_snd_49612453(mut a0: Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerDef {
return a0.f_1.clone();
}

pub fn k_std_snd_707fe6c2(mut a0: Tstd_Tuple2_81d8a9a3) -> Tstrata_types_QueryDef {
return a0.f_1.clone();
}

pub fn k_std_snd_b3dbbc08(mut a0: Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperation {
return a0.f_1.clone();
}

pub fn k_std_snd_b872f614(mut a0: Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintDef {
return a0.f_1.clone();
}

pub fn k_std_snd_d3d3871f(mut a0: Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldDef {
return a0.f_1.clone();
}

pub fn k_std_snd_df263f99(mut a0: Tstd_Tuple2_cd9fd621) -> Tstrata_types_AutomationDef {
return a0.f_1.clone();
}

pub fn k_std_snd_e8a5b84b(mut a0: Tstd_Tuple2_2418c7fc) -> Tstrata_types_UniqueDef {
return a0.f_1.clone();
}

pub fn k_std_snd_f4157c4e(mut a0: Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRule {
return a0.f_1.clone();
}

pub fn k_strata_kernel_debug_array_01dc73ff_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_WorkflowTransition>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_0976565c_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationLeg>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_0eeff4a1(mut a0: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<str>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<str> { k_strata_kernel_debug_array_0eeff4a1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_array_0eeff4a1_l_0(mut cp_7: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<str>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str> {
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
x_8 = (&*(cp_7.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = __nm_cat(&*(v_9), &*(Arc::<str>::from(", ")));
t_11 = __nm_cat(&*(t_10), &*(x_8));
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
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_14));
return __nm_cat(&*(t_15), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_18f53501_u(mut a0: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_UiField>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_UiField = Tstrata_types_UiField::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_1a8ce570_u(mut a0: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_OrderKey>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_2293952b(mut a0: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<str>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_UiOption>>| -> Arc<str> { k_strata_kernel_debug_array_2293952b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_array_2293952b_l_0(mut cp_7: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<str>>, mut a0: Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str> {
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_UiOption = Tstrata_types_UiOption::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
x_8 = (&*(cp_7.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = __nm_cat(&*(v_9), &*(Arc::<str>::from(", ")));
t_11 = __nm_cat(&*(t_10), &*(x_8));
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
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_14));
return __nm_cat(&*(t_15), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_4d3acff7_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_7d70232b_u(mut a0: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_EntityRef>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_83cba083_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u(mut a0: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_Permission>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_ce32e12b_u(mut a0: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_RenditionDef>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_RenditionDef = Tstrata_types_RenditionDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_fa74faa7(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<str> { k_strata_kernel_debug_array_fa74faa7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_array_fa74faa7_l_0(mut cp_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str> {
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
x_8 = (&*(cp_7.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = __nm_cat(&*(v_9), &*(Arc::<str>::from(", ")));
t_11 = __nm_cat(&*(t_10), &*(x_8));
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
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_14));
return __nm_cat(&*(t_15), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_array_fa74faa7_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = (&*(a0.clone()))(t_2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_cat(&*(v_7), &*(Arc::<str>::from(", ")));
t_9 = __nm_cat(&*(t_8), &*(x_6));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from("]")));
}

pub fn k_strata_kernel_debug_map_09d13429(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> { k_strata_kernel_debug_map_09d13429_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>>) };
}

pub fn k_strata_kernel_debug_map_09d13429_l_0(mut cp_24: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> Arc<str> { k_strata_kernel_debug_map_09d13429_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_map_09d13429_l_1(mut cp_9: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut cp_13: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>, mut a0: Tstd_Map_be31dcb4) -> Arc<str> {
let mut t_2: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_2 = k_std_map_entries_1d1ceaac(a0);
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = t_5.f_0.clone();
t_11 = (&*(cp_9.clone()))(t_10);
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(": ")));
t_14 = t_5.f_1.clone();
t_15 = (&*(cp_13.clone()))(t_14);
x_16 = __nm_cat(&*(t_12), &*(t_15));
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = __nm_cat(&*(v_17), &*(Arc::<str>::from(", ")));
t_19 = __nm_cat(&*(t_18), &*(x_16));
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_21 = __f0.clone();
r_22 = v_21;
}
_ => {
__nm_trap();
}
}
}
t_23 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_22));
return __nm_cat(&*(t_23), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_09d13429_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>, mut a2: Tstd_Map_be31dcb4) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_1d1ceaac(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_2c32c180_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<str>>, mut a2: Tstd_Map_24ea284f) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_34121954(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_2eb61954(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>> { k_strata_kernel_debug_map_2eb61954_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>>) };
}

pub fn k_strata_kernel_debug_map_2eb61954_l_0(mut cp_24: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> Arc<str> { k_strata_kernel_debug_map_2eb61954_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_map_2eb61954_l_1(mut cp_9: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut cp_13: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>, mut a0: Tstd_Map_55f0dfeb) -> Arc<str> {
let mut t_2: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_2 = k_std_map_entries_45c2102e(a0);
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = t_5.f_0.clone();
t_11 = (&*(cp_9.clone()))(t_10);
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(": ")));
t_14 = t_5.f_1.clone();
t_15 = (&*(cp_13.clone()))(t_14);
x_16 = __nm_cat(&*(t_12), &*(t_15));
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = __nm_cat(&*(v_17), &*(Arc::<str>::from(", ")));
t_19 = __nm_cat(&*(t_18), &*(x_16));
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_21 = __f0.clone();
r_22 = v_21;
}
_ => {
__nm_trap();
}
}
}
t_23 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_22));
return __nm_cat(&*(t_23), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_67010ebf_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>, mut a2: Tstd_Map_ce0fae1e) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_4149ab7c(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_674aecb4(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>> { k_strata_kernel_debug_map_674aecb4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>>) };
}

pub fn k_strata_kernel_debug_map_674aecb4_l_0(mut cp_24: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> Arc<str> { k_strata_kernel_debug_map_674aecb4_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>) };
}

pub fn k_strata_kernel_debug_map_674aecb4_l_1(mut cp_9: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut cp_13: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>, mut a0: Tstd_Map_cca7c101) -> Arc<str> {
let mut t_2: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_2 = k_std_map_entries_9d6fd27b(a0);
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = t_5.f_0.clone();
t_11 = (&*(cp_9.clone()))(t_10);
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(": ")));
t_14 = t_5.f_1.clone();
t_15 = (&*(cp_13.clone()))(t_14);
x_16 = __nm_cat(&*(t_12), &*(t_15));
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = __nm_cat(&*(v_17), &*(Arc::<str>::from(", ")));
t_19 = __nm_cat(&*(t_18), &*(x_16));
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_21 = __f0.clone();
r_22 = v_21;
}
_ => {
__nm_trap();
}
}
}
t_23 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_22));
return __nm_cat(&*(t_23), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<str>>, mut a2: Tstd_Map_b6eb4a85) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_00560616(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_dd8188b6_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>, mut a2: Tstd_Map_43abfc77) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_72a575c4(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_map_f3ec8519_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<str>>, mut a1: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<str>>, mut a2: Tstd_Map_fbadeb07) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = k_std_map_entries_c42aab45(a2);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = (&*(a0.clone()))(t_7);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_1.clone();
t_11 = (&*(a1.clone()))(t_10);
x_12 = __nm_cat(&*(t_9), &*(t_11));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(v_13), &*(Arc::<str>::from(", ")));
t_15 = __nm_cat(&*(t_14), &*(x_12));
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_option_0264567f_u(mut a0: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<str>>, mut a1: Tstd_Option_d20b2e08) -> Arc<str> {
let mut v_0: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d20b2e08::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_0a0063dc_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>, mut a1: Tstd_Option_1e1b3699) -> Arc<str> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_0d732686_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str>>, mut a1: Tstd_Option_b7a94a80) -> Arc<str> {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_0f63f1bc_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>>, mut a1: Tstd_Option_34f1e213) -> Arc<str> {
let mut v_0: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_150f0175_u(mut a0: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<str>>, mut a1: Tstd_Option_3624ff86) -> Arc<str> {
let mut v_0: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_3624ff86::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_1c5cd39e_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<str>>, mut a1: Tstd_Option_e247e6e2) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_1def8fc2_u(mut a0: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<str>>, mut a1: Tstd_Option_1397fb54) -> Arc<str> {
let mut v_0: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_1f5f57a2_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>, mut a1: Tstd_Option_28e54c83) -> Arc<str> {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_248b9a38_u(mut a0: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<str>>, mut a1: Tstd_Option_d2b846bf) -> Arc<str> {
let mut v_0: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<str>>, mut a1: Tstd_Option_95a49c0d) -> Arc<str> {
let mut v_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_2cf76081_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<str>>, mut a1: Tstd_Option_28ed1865) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_31a740ac_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>, mut a1: Tstd_Option_9106fc70) -> Arc<str> {
let mut v_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_36f795ea_u(mut a0: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<str>>, mut a1: Tstd_Option_ba93b7cf) -> Arc<str> {
let mut v_0: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_38635440_u(mut a0: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<str>>, mut a1: Tstd_Option_5fb31810) -> Arc<str> {
let mut v_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_5fb31810::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_38f43224_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>, mut a1: Tstd_Option_e67dac91) -> Arc<str> {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_44252ed0_u(mut a0: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>, mut a1: Tstd_Option_b2614e51) -> Arc<str> {
let mut v_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_46f475b2_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<str>>, mut a1: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_4d8398e4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<str>>, mut a1: Tstd_Option_fa0a2375) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_4e17a5b7_u(mut a0: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<str>>, mut a1: Tstd_Option_d492c3dc) -> Arc<str> {
let mut v_0: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_4ee7440e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<str>>, mut a1: Tstd_Option_36a743c9) -> Arc<str> {
let mut v_0: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_5ce268f0_u(mut a0: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>, mut a1: Tstd_Option_cc8dbedf) -> Arc<str> {
let mut v_0: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_61f0970e_u(mut a0: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<str>>, mut a1: Tstd_Option_8bec8ae4) -> Arc<str> {
let mut v_0: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_6945fc0d_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str>>, mut a1: Tstd_Option_a1c65d1b) -> Arc<str> {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u(mut a0: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<str>>, mut a1: Tstd_Option_eecd993a) -> Arc<str> {
let mut v_0: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_eecd993a::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_81f40686_u(mut a0: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>, mut a1: Tstd_Option_6e9b9f74) -> Arc<str> {
let mut v_0: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_83604a6b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<str>>, mut a1: Tstd_Option_eb0c804e) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_9177956c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>, mut a1: Tstd_Option_0a901e80) -> Arc<str> {
let mut v_0: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_92a326a6_u(mut a0: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>, mut a1: Tstd_Option_a74aeb0f) -> Arc<str> {
let mut v_0: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_948d7582_u(mut a0: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<str>>, mut a1: Tstd_Option_2ff8609c) -> Arc<str> {
let mut v_0: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_9649b3b6_u(mut a0: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<str>>, mut a1: Tstd_Option_b8b0810d) -> Arc<str> {
let mut v_0: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_9fb543c1_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<str>>, mut a1: Tstd_Option_94b86190) -> Arc<str> {
let mut v_0: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_a184bfe8_u(mut a0: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<str>>, mut a1: Tstd_Option_7689685b) -> Arc<str> {
let mut v_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_a7394fce_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<str>>, mut a1: Tstd_Option_3c059af0) -> Arc<str> {
let mut v_0: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_a993a11c_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<str>>, mut a1: Tstd_Option_3e83249f) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_afd5c027_u(mut a0: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<str>>, mut a1: Tstd_Option_d7e13fc9) -> Arc<str> {
let mut v_0: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<str>>, mut a1: Tstd_Option_7b468963) -> Arc<str> {
let mut v_0: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u(mut a0: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<str>>, mut a1: Tstd_Option_f2a84d40) -> Arc<str> {
let mut v_0: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_f2a84d40::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_d29c8328_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>, mut a1: Tstd_Option_aee9d329) -> Arc<str> {
let mut v_0: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_de8a8c2f_u(mut a0: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>, mut a1: Tstd_Option_4754939d) -> Arc<str> {
let mut v_0: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_dfee56b9_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<str>>, mut a1: Tstd_Option_04403683) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_e3a20f73_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<str>>, mut a1: Tstd_Option_be921c6a) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_option_ef8088c7_u(mut a0: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<str>>, mut a1: Tstd_Option_256324a5) -> Arc<str> {
let mut v_0: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_set_6944618d_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<str>>, mut a1: Tstd_Set_be3942e6) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
t_0 = k_std_set_elements_f70c683a(a1);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.set");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(v_8), &*(Arc::<str>::from(", ")));
t_10 = __nm_cat(&*(t_9), &*(x_7));
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_13));
return __nm_cat(&*(t_14), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_set_75d164ee_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<str>>, mut a1: Tstd_Set_ce3f58bf) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectAction>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
t_0 = k_std_set_elements_1cbeed7f(a1);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.set");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(v_8), &*(Arc::<str>::from(", ")));
t_10 = __nm_cat(&*(t_9), &*(x_7));
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_13));
return __nm_cat(&*(t_14), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_set_787cea31_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<str>>, mut a1: Tstd_Set_52c34521) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
t_0 = k_std_set_elements_39aac489(a1);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.set");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(v_8), &*(Arc::<str>::from(", ")));
t_10 = __nm_cat(&*(t_9), &*(x_7));
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_13));
return __nm_cat(&*(t_14), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_debug_set_9a013951_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>, mut a1: Tstd_Set_a4e5261e) -> Arc<str> {
let mut t_0: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
t_0 = k_std_set_elements_7ed4fff1(a1);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.set");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(v_8), &*(Arc::<str>::from(", ")));
t_10 = __nm_cat(&*(t_9), &*(x_7));
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_13));
return __nm_cat(&*(t_14), &*(Arc::<str>::from("}")));
}

pub fn k_strata_kernel_json_array_1590090c_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_36516a42_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_4687d4fb_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_TenantOperationLeg>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_5146b9ca_u(mut a0: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_RenditionDef>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_77b9ccd3(mut a0: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_51a06575>>| -> Tstrata_types_Json { k_strata_kernel_json_array_77b9ccd3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_array_77b9ccd3_l_0(mut cp_1: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>, mut a0: Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_2 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(cp_1.clone()))(a0[__nm_ix(t_3)].clone()); __nm_push("strata.kernel.json.array", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_2)) };
}

pub fn k_strata_kernel_json_array_98bedeb1_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_cae96dfd_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_dc70fd3b_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_fdd6fec1_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<Vec<Arc<str>>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_option_0da92973_u(mut a0: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>, mut a1: Tstd_Option_c3522f9c) -> Tstrata_types_Json {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_1b2c3a45_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>, mut a1: Tstd_Option_55a4d743) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_267e642b(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_28e54c83| -> Tstrata_types_Json { k_strata_kernel_json_option_267e642b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_option_267e642b_l_0(mut cp_2: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a0: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_3 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
r_3 = (&*(cp_2))(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_option_267e642b_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a1: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_2f10ff15_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>, mut a1: Tstd_Option_36a743c9) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_6232c0f8_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>, mut a1: Tstd_Option_113152d7) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_8fb20fcc_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a1: Tstd_Option_c822ccc5) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_9f9e26de_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: Tstd_Option_dc91a3d8) -> Tstrata_types_Json {
let mut v_0: u64 = 0u64;
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_option_b6d06282_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>, mut a1: Tstd_Option_f234e490) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
r_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_0 = __f0.clone();
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_json_set_31bb4736(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { k_strata_kernel_json_set_31bb4736_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_set_31bb4736_l_0(mut cp_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>, mut a0: Tstd_Set_a4e5261e) -> Tstrata_types_Json {
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
t_1 = k_std_set_elements_7ed4fff1(a0);
t_3 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
{ let __v = (&*(cp_2.clone()))(t_1[__nm_ix(t_4)].clone()); __nm_push("strata.kernel.json.set", &mut t_3, __v); }
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_3)) };
}

pub fn k_strata_kernel_json_set_ee4419bf_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>, mut a1: Tstd_Set_129b97bf) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = k_std_set_elements_46e3272e(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_2 = 0u64;
t_3 = (t_0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
{ let __v = (&*(a0.clone()))(t_0[__nm_ix(t_2)].clone()); __nm_push("strata.kernel.json.set", &mut t_1, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_1)) };
}

pub fn k_strata_kernel_json_tuple2_0a2ec1e0(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> { k_strata_kernel_json_tuple2_0a2ec1e0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>) };
}

pub fn k_strata_kernel_json_tuple2_0a2ec1e0_l_0(mut cp_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { k_strata_kernel_json_tuple2_0a2ec1e0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_tuple2_0a2ec1e0_l_1(mut cp_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_7: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>, mut a0: Tstd_Tuple2_51a06575) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_2 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_4 = a0.f_0.clone();
t_5 = (&*(cp_3))(t_4);
t_6 = { let mut __t = t_2; let __v = t_5; __nm_push("strata.kernel.json.tuple2", &mut __t, __v); __t };
t_8 = a0.f_1.clone();
t_9 = (&*(cp_7))(t_8);
t_10 = { let mut __t = t_6; let __v = t_9; __nm_push("strata.kernel.json.tuple2", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_10)) };
}

pub fn k_strata_kernel_json_tuple4_ec23b125_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>, mut a2: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>, mut a3: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>, mut a4: Tstd_Tuple4_c8c9642c) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_51a06575>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = a4.f_0.clone();
t_2 = (&*(a0))(t_1);
t_3 = { let mut __t = t_0; let __v = t_2; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_4 = a4.f_1.clone();
t_5 = (&*(a1))(t_4);
t_6 = { let mut __t = t_3; let __v = t_5; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_7 = a4.f_2.clone();
t_8 = (&*(a2))(t_7);
t_9 = { let mut __t = t_6; let __v = t_8; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_10 = a4.f_3.clone();
t_11 = (&*(a3))(t_10);
t_12 = { let mut __t = t_9; let __v = t_11; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_12)) };
}

pub fn k_strata_kernel_json_tuple5_781b5de1_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>, mut a2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>, mut a3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>, mut a4: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a5: Tstd_Tuple5_5f6c2af9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = a5.f_0.clone();
t_2 = (&*(a0))(t_1);
t_3 = { let mut __t = t_0; let __v = t_2; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_4 = a5.f_1.clone();
t_5 = (&*(a1))(t_4);
t_6 = { let mut __t = t_3; let __v = t_5; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_7 = a5.f_2.clone();
t_8 = (&*(a2))(t_7);
t_9 = { let mut __t = t_6; let __v = t_8; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_10 = a5.f_3.clone();
t_11 = (&*(a3))(t_10);
t_12 = { let mut __t = t_9; let __v = t_11; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_13 = a5.f_4.clone();
t_14 = (&*(a4))(t_13);
t_15 = { let mut __t = t_12; let __v = t_14; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_15)) };
}

pub fn k_strata_types_Action_eq_8bce0108(mut a0: Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Action| -> u8 { k_strata_types_Action_eq_8bce0108_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>) };
}

pub fn k_strata_types_Action_eq_8bce0108_l_0(mut cp_1: Tstrata_types_Action, mut a0: Tstrata_types_Action) -> u8 {
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_Action::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_Action::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_types_Action::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_types_Action::C4 => {
r_2 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_Action::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_types_Action::C2 => {
r_4 = Big::S(2i64);
}
__nm_Tstrata_types_Action::C3 => {
r_4 = Big::S(3i64);
}
__nm_Tstrata_types_Action::C4 => {
r_4 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_3, x_5);
if (t_6) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_7 = 1u8;
}
__nm_Tstrata_types_Action::C1 => {
r_7 = 1u8;
}
__nm_Tstrata_types_Action::C2 => {
r_7 = 1u8;
}
__nm_Tstrata_types_Action::C3 => {
r_7 = 1u8;
}
__nm_Tstrata_types_Action::C4 => {
r_7 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_types_AggregateDef_eq_0a62e4e8(mut a0: Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_types_AggregateDef_eq_0a62e4e8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
}

pub fn k_strata_types_AggregateDef_eq_0a62e4e8_l_0(mut cp_1: Tstrata_types_AggregateDef, mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut t_2: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_3: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_6: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_13: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_14: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_17: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_18: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_21: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_22: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u32 = 0u32;
let mut t_28: u32 = 0u32;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>> = (Arc::new(|_p0: Tstrata_types_TimeBucket| -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>>);
let mut t_31: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_32: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>>);
let mut t_35: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_36: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut r_44: u8 = 0u8;
let mut r_45: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_AggregateId_eq_ff20ac64_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_5, t_6);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_9 = cp_1.f_2.clone();
t_10 = a0.f_2.clone();
t_11 = k_std_Option_eq_b3ca4b85_u(t_8, t_9, t_10);
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_13 = cp_1.f_3.clone();
t_14 = a0.f_3.clone();
t_15 = k_std_Option_eq_b3ca4b85_u(t_12, t_13, t_14);
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_17 = cp_1.f_4.clone();
t_18 = a0.f_4.clone();
t_19 = k_std_Option_eq_b3ca4b85_u(t_16, t_17, t_18);
if (t_19) != 0 {
t_20 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_21 = cp_1.f_5.clone();
t_22 = a0.f_5.clone();
t_23 = k_std_Option_eq_b86af179_u(t_20, t_21, t_22);
if (t_23) != 0 {
t_24 = cp_1.f_6.clone();
t_25 = a0.f_6.clone();
t_26 = k_std_eq_bool_1051e979_u(t_24, t_25);
if (t_26) != 0 {
t_27 = cp_1.f_7.clone();
t_28 = a0.f_7.clone();
t_29 = k_std_eq_u32_707facfb_u(t_27, t_28);
if (t_29) != 0 {
t_30 = { (Arc::new(move |_a0: Tstrata_types_TimeBucket| -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> { k_strata_types_TimeBucket_eq_a5bcab24(_a0) }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>>) };
t_31 = cp_1.f_8.clone();
t_32 = a0.f_8.clone();
t_33 = k_std_Option_eq_0134de23_u(t_30, t_31, t_32);
if (t_33) != 0 {
t_34 = { (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> { k_strata_types_SummaryDecl_eq_3a8cb45e(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>>) };
t_35 = cp_1.f_9.clone();
t_36 = a0.f_9.clone();
r_37 = k_std_Option_eq_c758743c_u(t_34, t_35, t_36);
} else {
r_37 = 0u8;
}
r_38 = r_37;
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
r_41 = r_40;
} else {
r_41 = 0u8;
}
r_42 = r_41;
} else {
r_42 = 0u8;
}
r_43 = r_42;
} else {
r_43 = 0u8;
}
r_44 = r_43;
} else {
r_44 = 0u8;
}
r_45 = r_44;
} else {
r_45 = 0u8;
}
return r_45;
}

pub fn k_strata_types_AggregateId_eq_ff20ac64(mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> u8 { k_strata_types_AggregateId_eq_ff20ac64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>) };
}

pub fn k_strata_types_AggregateId_eq_ff20ac64_l_0(mut cp_1: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateId) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_ArgSource_eq_ec30aabd(mut a0: Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_types_ArgSource_eq_ec30aabd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
}

pub fn k_strata_types_ArgSource_eq_ec30aabd_l_0(mut cp_1: Tstrata_types_ArgSource, mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_16: Big = Big::default();
let mut x_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_26: u8 = 0u8;
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_42: u8 = 0u8;
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut v_52: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_53: u8 = 0u8;
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_2 = __f0.clone();
r_8 = Big::S(0i64);
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_3 = __f0.clone();
r_8 = Big::S(1i64);
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_4 = __f0.clone();
r_8 = Big::S(2i64);
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_8 = Big::S(3i64);
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_7 = __f0.clone();
r_8 = Big::S(4i64);
}
__nm_Tstrata_types_ArgSource::C5 => {
r_8 = Big::S(5i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_10 = __f0.clone();
r_16 = Big::S(0i64);
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_11 = __f0.clone();
r_16 = Big::S(1i64);
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_12 = __f0.clone();
r_16 = Big::S(2i64);
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_16 = Big::S(3i64);
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_15 = __f0.clone();
r_16 = Big::S(4i64);
}
__nm_Tstrata_types_ArgSource::C5 => {
r_16 = Big::S(5i64);
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = __nm_beq(x_9, x_17);
if (t_18) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_20 = __f0.clone();
r_26 = k_std_eq_str_3d2bf7a2_u(v_19, v_20);
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_21 = __f0.clone();
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_22 = __f0.clone();
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_25 = __f0.clone();
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_26 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_26;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_27 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_28 = __f0.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_29 = __f0.clone();
r_34 = k_std_eq_str_3d2bf7a2_u(v_27, v_29);
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_30 = __f0.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_33 = __f0.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_34 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_34;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_35 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_36 = __f0.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_37 = __f0.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_38 = __f0.clone();
r_42 = k_strata_types_Value_eq_f48447d0_u(v_35, v_38);
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_41 = __f0.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_42 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_42;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_45 = __f0.clone();
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_46 = __f0.clone();
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_47 = __f0.clone();
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
t_50 = k_std_eq_str_3d2bf7a2_u(v_43, v_48);
if (t_50) != 0 {
r_51 = k_std_eq_str_3d2bf7a2_u(v_44, v_49);
} else {
r_51 = 0u8;
}
r_53 = r_51;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_52 = __f0.clone();
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_53 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_53;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_54 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_55 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_56 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_57 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_60 = __f0.clone();
r_61 = k_strata_types_SettingId_eq_2c123bba_u(v_54, v_60);
}
__nm_Tstrata_types_ArgSource::C5 => {
r_61 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_62 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_62;
} else {
r_63 = 0u8;
}
return r_63;
}

pub fn k_strata_types_AutomationDef_eq_f187706c_u(mut a0: Tstrata_types_AutomationDef, mut a1: Tstrata_types_AutomationDef) -> u8 {
let mut t_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_7: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_14: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>);
let mut t_18: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_19: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_22: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_23: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_26: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_27: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
let mut t_30: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_31: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>> = (Arc::new(|_p0: Tstrata_types_AutomationState| -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>>);
let mut t_34: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_35: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut r_44: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_WorkflowId_eq_48098d37_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_std_eq_str_3d2bf7a2_u(t_3, t_4);
if (t_5) != 0 {
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
t_8 = k_strata_types_RunAs_eq_5535ee60_u(t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_10 = a0.f_3.clone();
t_11 = a1.f_3.clone();
t_12 = k_std_Option_eq_bcc6a724_u(t_9, t_10, t_11);
if (t_12) != 0 {
t_13 = a0.f_4.clone();
t_14 = a1.f_4.clone();
t_15 = k_strata_types_StepName_eq_64bf1a56_u(t_13, t_14);
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> { k_strata_types_AutomationStepDef_eq_e06e9c99(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) };
t_18 = a0.f_5.clone();
t_19 = a1.f_5.clone();
t_20 = k_std_Map_eq_d74e52a4_u(t_16, t_17, t_18, t_19);
if (t_20) != 0 {
t_21 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_22 = a0.f_6.clone();
t_23 = a1.f_6.clone();
t_24 = k_std_Option_eq_07407058_u(t_21, t_22, t_23);
if (t_24) != 0 {
t_25 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_26 = a0.f_7.clone();
t_27 = a1.f_7.clone();
t_28 = k_std_Option_eq_39d8a494_u(t_25, t_26, t_27);
if (t_28) != 0 {
t_29 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
t_30 = a0.f_8.clone();
t_31 = a1.f_8.clone();
t_32 = k_std_Option_eq_b8b18255_u(t_29, t_30, t_31);
if (t_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_AutomationState| -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> { k_strata_types_AutomationState_eq_8be894b7(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>>) };
t_34 = a0.f_9.clone();
t_35 = a1.f_9.clone();
r_36 = k_std_Option_eq_146fa005_u(t_33, t_34, t_35);
} else {
r_36 = 0u8;
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_38 = r_37;
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
r_41 = r_40;
} else {
r_41 = 0u8;
}
r_42 = r_41;
} else {
r_42 = 0u8;
}
r_43 = r_42;
} else {
r_43 = 0u8;
}
r_44 = r_43;
} else {
r_44 = 0u8;
}
return r_44;
}

pub fn k_strata_types_AutomationState_eq_8be894b7(mut a0: Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AutomationState| -> u8 { k_strata_types_AutomationState_eq_8be894b7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>) };
}

pub fn k_strata_types_AutomationState_eq_8be894b7_l_0(mut cp_1: Tstrata_types_AutomationState, mut a0: Tstrata_types_AutomationState) -> u8 {
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_AutomationState::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_AutomationState::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_AutomationState::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_types_AutomationState::C2 => {
r_4 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_3, x_5);
if (t_6) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_7 = 1u8;
}
__nm_Tstrata_types_AutomationState::C1 => {
r_7 = 1u8;
}
__nm_Tstrata_types_AutomationState::C2 => {
r_7 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_types_AutomationStepDef_eq_e06e9c99(mut a0: Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> u8 { k_strata_types_AutomationStepDef_eq_e06e9c99_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>) };
}

pub fn k_strata_types_AutomationStepDef_eq_e06e9c99_l_0(mut cp_1: Tstrata_types_AutomationStepDef, mut a0: Tstrata_types_AutomationStepDef) -> u8 {
let mut t_2: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_3: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut t_6: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_7: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepRetry| -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>>);
let mut t_10: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_11: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut t_14: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_15: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut t_18: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_19: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_AutomationStep_eq_1d554c95_u(t_2, t_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
t_6 = cp_1.f_1.clone();
t_7 = a0.f_1.clone();
t_8 = k_std_Option_eq_2f0e1cb7_u(t_5, t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_StepRetry| -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> { k_strata_types_StepRetry_eq_6ab365c4(_a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>>) };
t_10 = cp_1.f_2.clone();
t_11 = a0.f_2.clone();
t_12 = k_std_Option_eq_9a91f262_u(t_9, t_10, t_11);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
t_14 = cp_1.f_3.clone();
t_15 = a0.f_3.clone();
t_16 = k_std_Option_eq_f3259359_u(t_13, t_14, t_15);
if (t_16) != 0 {
t_17 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
t_18 = cp_1.f_4.clone();
t_19 = a0.f_4.clone();
r_20 = k_std_Option_eq_2f0e1cb7_u(t_17, t_18, t_19);
} else {
r_20 = 0u8;
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_22 = r_21;
} else {
r_22 = 0u8;
}
r_23 = r_22;
} else {
r_23 = 0u8;
}
return r_23;
}

pub fn k_strata_types_AutomationStep_eq_1d554c95_u(mut a0: Tstrata_types_AutomationStep, mut a1: Tstrata_types_AutomationStep) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_25: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_28: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_29: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_37: u32 = 0u32;
let mut v_38: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_39: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_40: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_41: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_42: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Arc<str> = Arc::<str>::from("");
let mut v_58: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_59: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_61: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_65: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_66: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_67: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_70: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_71: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_72: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_75: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_76: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_80: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_81: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_82: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_83: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_84: u32 = 0u32;
let mut v_85: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_86: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_87: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_88: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_89: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_90: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_91: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_92: Big = Big::default();
let mut x_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_99: u8 = 0u8;
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_101: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_102: u8 = 0u8;
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_113: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_114: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_115: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_117: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_118: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_119: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_120: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_121: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_122: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_123: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_124: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_125: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_126: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_127: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_128: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_129: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_130: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_134: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_135: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_136: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_137: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_138: u32 = 0u32;
let mut v_139: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_140: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_141: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_142: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_143: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_144: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_145: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_146: u8 = 0u8;
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_155: u8 = 0u8;
let mut t_156: u8 = 0u8;
let mut t_157: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_158: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_159: u8 = 0u8;
let mut r_160: u8 = 0u8;
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_166: Arc<str> = Arc::<str>::from("");
let mut v_167: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_168: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_169: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_170: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_171: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_172: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_173: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_174: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_175: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_176: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_177: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_178: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_179: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_180: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_181: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_182: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_183: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_184: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_185: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_186: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_187: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_188: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_189: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_190: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_191: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_192: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_193: u32 = 0u32;
let mut v_194: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_195: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_196: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_197: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_198: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_199: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_200: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_201: u8 = 0u8;
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_208: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_211: u8 = 0u8;
let mut r_212: u8 = 0u8;
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_214: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_216: Arc<str> = Arc::<str>::from("");
let mut v_217: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_218: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_219: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_220: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_221: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_222: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_223: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_224: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_225: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_226: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_227: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_228: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_229: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_230: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_231: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_232: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_233: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_234: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_235: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_238: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_239: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_240: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_241: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_242: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_243: u32 = 0u32;
let mut v_244: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_245: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_246: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_247: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_248: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_249: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_250: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_251: u8 = 0u8;
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_254: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_255: Arc<str> = Arc::<str>::from("");
let mut v_256: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_257: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_260: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_262: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_264: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_265: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_266: Arc<str> = Arc::<str>::from("");
let mut t_267: u8 = 0u8;
let mut t_268: u8 = 0u8;
let mut t_269: u8 = 0u8;
let mut r_270: u8 = 0u8;
let mut r_271: u8 = 0u8;
let mut r_272: u8 = 0u8;
let mut v_273: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_274: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_275: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_276: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_277: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_278: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_279: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_280: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_281: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_282: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_283: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_284: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_285: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_286: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_287: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_288: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_289: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_290: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_291: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_292: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_293: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_294: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_295: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_296: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_297: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_298: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_299: u32 = 0u32;
let mut v_300: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_301: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_302: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_303: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_304: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_305: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_306: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_307: u8 = 0u8;
let mut v_308: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_309: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_310: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_311: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_312: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_313: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_314: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_315: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_316: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_317: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_318: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_319: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_320: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_321: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_322: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_323: Arc<str> = Arc::<str>::from("");
let mut v_324: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_325: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_326: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_327: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_328: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_329: u8 = 0u8;
let mut t_330: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_331: u8 = 0u8;
let mut t_332: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_333: u8 = 0u8;
let mut t_334: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>>);
let mut t_335: u8 = 0u8;
let mut t_336: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut r_337: u8 = 0u8;
let mut r_338: u8 = 0u8;
let mut r_339: u8 = 0u8;
let mut r_340: u8 = 0u8;
let mut v_341: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_342: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_343: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_344: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_345: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_346: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_347: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_348: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_349: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_350: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_351: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_352: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_353: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_354: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_355: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_356: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_357: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_358: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_359: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_360: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_361: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_362: u32 = 0u32;
let mut v_363: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_364: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_365: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_366: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_367: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_368: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_369: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_370: u8 = 0u8;
let mut v_371: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_372: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_373: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_374: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_375: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_376: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_379: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_380: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_381: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_382: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_383: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_384: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_385: Arc<str> = Arc::<str>::from("");
let mut v_386: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_387: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_388: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_389: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_390: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_391: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_392: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_393: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_394: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_395: u8 = 0u8;
let mut t_396: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_397: u8 = 0u8;
let mut t_398: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>>);
let mut t_399: u8 = 0u8;
let mut t_400: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_401: u8 = 0u8;
let mut r_402: u8 = 0u8;
let mut r_403: u8 = 0u8;
let mut v_404: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_405: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_406: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_407: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_408: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_409: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_410: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_411: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_412: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_413: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_414: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_415: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_416: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_417: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_418: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_419: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_420: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_421: u32 = 0u32;
let mut v_422: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_423: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_424: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_425: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_426: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_427: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_428: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_429: u8 = 0u8;
let mut v_430: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_431: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_432: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_433: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_434: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_435: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_436: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_437: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_438: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_439: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_440: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_441: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_442: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_443: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_444: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_445: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_446: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_447: Arc<str> = Arc::<str>::from("");
let mut v_448: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_449: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_450: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_451: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_452: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_453: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_454: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_455: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_456: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_457: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_458: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_459: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_460: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_461: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_462: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_463: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_464: u8 = 0u8;
let mut t_465: u8 = 0u8;
let mut t_466: u8 = 0u8;
let mut t_467: u8 = 0u8;
let mut t_468: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>> = (Arc::new(|_p0: Tstrata_types_SendRecipient| -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>>);
let mut t_469: u8 = 0u8;
let mut t_470: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8>> = (Arc::new(|_p0: Tstrata_types_SendReference| -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8>>);
let mut t_471: u8 = 0u8;
let mut t_472: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut r_473: u8 = 0u8;
let mut r_474: u8 = 0u8;
let mut r_475: u8 = 0u8;
let mut r_476: u8 = 0u8;
let mut r_477: u8 = 0u8;
let mut r_478: u8 = 0u8;
let mut v_479: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_480: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_481: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_482: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_483: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_484: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_485: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_486: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_487: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_488: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_489: u32 = 0u32;
let mut v_490: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_491: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_492: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_493: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_494: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_495: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_496: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_497: u8 = 0u8;
let mut v_498: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_499: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_500: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_501: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_502: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_503: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_504: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_505: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_506: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_507: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_508: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_509: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_510: Arc<str> = Arc::<str>::from("");
let mut v_511: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_512: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_513: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_514: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_515: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_516: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_517: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_518: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_519: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_520: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_521: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_522: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_523: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_524: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_525: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_526: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_527: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_528: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_529: u8 = 0u8;
let mut t_530: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_531: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_532: u8 = 0u8;
let mut v_533: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_534: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_535: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_536: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_537: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_538: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_539: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_540: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_541: u32 = 0u32;
let mut v_542: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_543: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_544: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_545: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_546: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_547: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_548: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_549: u8 = 0u8;
let mut v_550: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_551: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_552: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_553: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_554: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_555: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_556: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_557: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_558: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_559: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_560: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_561: Arc<str> = Arc::<str>::from("");
let mut v_562: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_563: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_564: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_565: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_566: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_567: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_568: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_569: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_570: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_571: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_572: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_573: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_574: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_575: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_576: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_577: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_578: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_579: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_580: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_581: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_582: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_583: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_584: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_585: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_586: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_587: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_588: u32 = 0u32;
let mut v_589: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_590: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_591: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_592: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_593: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_594: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_595: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_596: u8 = 0u8;
let mut v_597: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_598: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_599: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_600: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_601: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_602: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_603: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_604: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_605: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_606: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_607: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_608: Arc<str> = Arc::<str>::from("");
let mut v_609: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_610: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_611: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_612: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_613: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_614: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_615: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_616: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_617: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_618: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_619: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_620: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_621: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_622: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_623: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_624: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_625: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_626: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_627: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_628: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_629: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_630: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_631: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_632: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_633: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_634: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_635: u32 = 0u32;
let mut v_636: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_637: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_638: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_639: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_640: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_641: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_642: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_643: u8 = 0u8;
let mut v_644: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_645: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_646: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_647: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_648: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_649: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_650: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_651: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_652: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_653: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_654: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_655: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_656: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_657: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_658: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_659: Arc<str> = Arc::<str>::from("");
let mut v_660: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_661: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_662: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_663: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_664: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_665: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_666: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_667: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_668: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_669: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_670: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_671: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_672: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_673: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_674: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_675: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_676: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_677: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_678: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_679: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_680: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_681: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_682: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_683: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_684: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_685: u8 = 0u8;
let mut t_686: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>>);
let mut t_687: u8 = 0u8;
let mut t_688: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_689: u8 = 0u8;
let mut t_690: u8 = 0u8;
let mut r_691: u8 = 0u8;
let mut r_692: u8 = 0u8;
let mut r_693: u8 = 0u8;
let mut r_694: u8 = 0u8;
let mut v_695: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_696: u32 = 0u32;
let mut v_697: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_698: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_699: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_700: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_701: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_702: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_703: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_704: u8 = 0u8;
let mut v_705: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_706: u32 = 0u32;
let mut v_707: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_708: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_709: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_710: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_711: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_712: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_713: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_714: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_715: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_716: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_717: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_718: Arc<str> = Arc::<str>::from("");
let mut v_719: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_720: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_721: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_722: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_723: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_724: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_725: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_726: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_727: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_728: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_729: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_730: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_731: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_732: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_733: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_734: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_735: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_736: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_737: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_738: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_739: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_740: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_741: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_742: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_743: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_744: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_745: u32 = 0u32;
let mut v_746: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_747: u8 = 0u8;
let mut t_748: u8 = 0u8;
let mut r_749: u8 = 0u8;
let mut r_750: u8 = 0u8;
let mut v_751: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_752: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_753: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_754: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_755: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_756: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_757: u8 = 0u8;
let mut v_758: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_759: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_760: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_761: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_762: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_763: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_764: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_765: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_766: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_767: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_768: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_769: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_770: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_771: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_772: Arc<str> = Arc::<str>::from("");
let mut v_773: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_774: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_775: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_776: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_777: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_778: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_779: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_780: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_781: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_782: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_783: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_784: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_785: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_786: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_787: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_788: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_789: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_790: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_791: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_792: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_793: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_794: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_795: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_796: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_797: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_798: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_799: u32 = 0u32;
let mut v_800: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_801: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_802: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_803: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_804: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_805: u8 = 0u8;
let mut t_806: u8 = 0u8;
let mut t_807: u8 = 0u8;
let mut r_808: u8 = 0u8;
let mut r_809: u8 = 0u8;
let mut r_810: u8 = 0u8;
let mut v_811: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_812: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_813: u8 = 0u8;
let mut v_814: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_815: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_816: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_817: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_818: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_819: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_820: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_821: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_822: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_823: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_824: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_825: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_826: Arc<str> = Arc::<str>::from("");
let mut v_827: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_828: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_829: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_830: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_831: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_832: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_833: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_834: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_835: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_836: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_837: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_838: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_839: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_840: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_841: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_842: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_843: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_844: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_845: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_846: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_847: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_848: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_849: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_850: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_851: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_852: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_853: u32 = 0u32;
let mut v_854: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_855: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_856: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_857: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_858: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_859: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_860: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_861: u8 = 0u8;
let mut t_862: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_863: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_864: u8 = 0u8;
let mut r_865: u8 = 0u8;
let mut r_866: u8 = 0u8;
let mut r_867: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_45 = Big::S(0i64);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_45 = Big::S(1i64);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_45 = Big::S(2i64);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_45 = Big::S(3i64);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
r_45 = Big::S(4i64);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
r_45 = Big::S(5i64);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
v_23 = __f3.clone();
v_24 = __f4.clone();
v_25 = __f5.clone();
v_26 = __f6.clone();
r_45 = Big::S(6i64);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_45 = Big::S(7i64);
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0.clone();
r_45 = Big::S(8i64);
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0.clone();
r_45 = Big::S(9i64);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
v_35 = __f4.clone();
r_45 = Big::S(10i64);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_45 = Big::S(11i64);
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
r_45 = Big::S(12i64);
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_45 = Big::S(13i64);
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_45 = Big::S(14i64);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_92 = Big::S(0i64);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
r_92 = Big::S(1i64);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_92 = Big::S(2i64);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
v_57 = __f3.clone();
r_92 = Big::S(3i64);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
v_61 = __f3.clone();
v_62 = __f4.clone();
r_92 = Big::S(4i64);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
v_66 = __f3.clone();
r_92 = Big::S(5i64);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
v_70 = __f3.clone();
v_71 = __f4.clone();
v_72 = __f5.clone();
v_73 = __f6.clone();
r_92 = Big::S(6i64);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_92 = Big::S(7i64);
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_76 = __f0.clone();
r_92 = Big::S(8i64);
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_77 = __f0.clone();
r_92 = Big::S(9i64);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
v_80 = __f2.clone();
v_81 = __f3.clone();
v_82 = __f4.clone();
r_92 = Big::S(10i64);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
r_92 = Big::S(11i64);
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
r_92 = Big::S(12i64);
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_92 = Big::S(13i64);
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_92 = Big::S(14i64);
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
t_94 = __nm_beq(x_46, x_93);
if (t_94) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_95, v_97);
if (t_99) != 0 {
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_101 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_102 = k_std_Map_eq_a4c56ef8_u(t_100, t_101, v_96, v_98);
} else {
r_102 = 0u8;
}
r_146 = r_102;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
v_110 = __f2.clone();
v_111 = __f3.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
v_114 = __f2.clone();
v_115 = __f3.clone();
v_116 = __f4.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
v_120 = __f3.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
v_124 = __f3.clone();
v_125 = __f4.clone();
v_126 = __f5.clone();
v_127 = __f6.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_130 = __f0.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_131 = __f0.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
v_134 = __f2.clone();
v_135 = __f3.clone();
v_136 = __f4.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
v_139 = __f2.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
v_142 = __f2.clone();
v_143 = __f3.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_146;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
t_155 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_147, v_152);
if (t_155) != 0 {
t_156 = k_strata_types_Expr_eq_d8adcf0d_u(v_148, v_153);
if (t_156) != 0 {
t_157 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_158 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_159 = k_std_Map_eq_a4c56ef8_u(t_157, t_158, v_149, v_154);
} else {
r_159 = 0u8;
}
r_160 = r_159;
} else {
r_160 = 0u8;
}
r_201 = r_160;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
v_165 = __f2.clone();
v_166 = __f3.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
v_169 = __f2.clone();
v_170 = __f3.clone();
v_171 = __f4.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
v_175 = __f3.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_176 = __f0.clone();
v_177 = __f1.clone();
v_178 = __f2.clone();
v_179 = __f3.clone();
v_180 = __f4.clone();
v_181 = __f5.clone();
v_182 = __f6.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_185 = __f0.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_186 = __f0.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_187 = __f0.clone();
v_188 = __f1.clone();
v_189 = __f2.clone();
v_190 = __f3.clone();
v_191 = __f4.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
v_194 = __f2.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
v_197 = __f2.clone();
v_198 = __f3.clone();
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
r_201 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_201;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_204 = __f0.clone();
v_205 = __f1.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
v_208 = __f2.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_202, v_209);
if (t_211) != 0 {
r_212 = k_strata_types_Expr_eq_d8adcf0d_u(v_203, v_210);
} else {
r_212 = 0u8;
}
r_251 = r_212;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
v_215 = __f2.clone();
v_216 = __f3.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
v_219 = __f2.clone();
v_220 = __f3.clone();
v_221 = __f4.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
v_224 = __f2.clone();
v_225 = __f3.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_226 = __f0.clone();
v_227 = __f1.clone();
v_228 = __f2.clone();
v_229 = __f3.clone();
v_230 = __f4.clone();
v_231 = __f5.clone();
v_232 = __f6.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_233 = __f0.clone();
v_234 = __f1.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_235 = __f0.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_236 = __f0.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_237 = __f0.clone();
v_238 = __f1.clone();
v_239 = __f2.clone();
v_240 = __f3.clone();
v_241 = __f4.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
v_244 = __f2.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_245 = __f0.clone();
v_246 = __f1.clone();
v_247 = __f2.clone();
v_248 = __f3.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
r_251 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_251;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
v_254 = __f2.clone();
v_255 = __f3.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_256 = __f0.clone();
v_257 = __f1.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_263 = __f0.clone();
v_264 = __f1.clone();
v_265 = __f2.clone();
v_266 = __f3.clone();
t_267 = k_strata_types_Expr_eq_d8adcf0d_u(v_252, v_263);
if (t_267) != 0 {
t_268 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_253, v_264);
if (t_268) != 0 {
t_269 = k_strata_types_Expr_eq_d8adcf0d_u(v_254, v_265);
if (t_269) != 0 {
r_270 = k_std_eq_str_3d2bf7a2_u(v_255, v_266);
} else {
r_270 = 0u8;
}
r_271 = r_270;
} else {
r_271 = 0u8;
}
r_272 = r_271;
} else {
r_272 = 0u8;
}
r_307 = r_272;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_273 = __f0.clone();
v_274 = __f1.clone();
v_275 = __f2.clone();
v_276 = __f3.clone();
v_277 = __f4.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
v_280 = __f2.clone();
v_281 = __f3.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_282 = __f0.clone();
v_283 = __f1.clone();
v_284 = __f2.clone();
v_285 = __f3.clone();
v_286 = __f4.clone();
v_287 = __f5.clone();
v_288 = __f6.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_289 = __f0.clone();
v_290 = __f1.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_291 = __f0.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_292 = __f0.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_293 = __f0.clone();
v_294 = __f1.clone();
v_295 = __f2.clone();
v_296 = __f3.clone();
v_297 = __f4.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_298 = __f0.clone();
v_299 = __f1.clone();
v_300 = __f2.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
v_303 = __f2.clone();
v_304 = __f3.clone();
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_305 = __f0.clone();
v_306 = __f1.clone();
r_307 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_307;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_308 = __f0.clone();
v_309 = __f1.clone();
v_310 = __f2.clone();
v_311 = __f3.clone();
v_312 = __f4.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_313 = __f0.clone();
v_314 = __f1.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_315 = __f0.clone();
v_316 = __f1.clone();
v_317 = __f2.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_318 = __f0.clone();
v_319 = __f1.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_320 = __f0.clone();
v_321 = __f1.clone();
v_322 = __f2.clone();
v_323 = __f3.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_324 = __f0.clone();
v_325 = __f1.clone();
v_326 = __f2.clone();
v_327 = __f3.clone();
v_328 = __f4.clone();
t_329 = k_strata_types_TemplateId_eq_670d6872_u(v_308, v_324);
if (t_329) != 0 {
t_330 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_331 = k_std_Option_eq_bcc6a724_u(t_330, v_309, v_325);
if (t_331) != 0 {
t_332 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_333 = k_std_Option_eq_bcc6a724_u(t_332, v_310, v_326);
if (t_333) != 0 {
t_334 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> { k_strata_types_SegmentId_eq_70eafeff(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>>) };
t_335 = k_std_Option_eq_a5a34006_u(t_334, v_311, v_327);
if (t_335) != 0 {
t_336 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
r_337 = k_std_Option_eq_63c8ca36_u(t_336, v_312, v_328);
} else {
r_337 = 0u8;
}
r_338 = r_337;
} else {
r_338 = 0u8;
}
r_339 = r_338;
} else {
r_339 = 0u8;
}
r_340 = r_339;
} else {
r_340 = 0u8;
}
r_370 = r_340;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_341 = __f0.clone();
v_342 = __f1.clone();
v_343 = __f2.clone();
v_344 = __f3.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_345 = __f0.clone();
v_346 = __f1.clone();
v_347 = __f2.clone();
v_348 = __f3.clone();
v_349 = __f4.clone();
v_350 = __f5.clone();
v_351 = __f6.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_352 = __f0.clone();
v_353 = __f1.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_354 = __f0.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_355 = __f0.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_356 = __f0.clone();
v_357 = __f1.clone();
v_358 = __f2.clone();
v_359 = __f3.clone();
v_360 = __f4.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_361 = __f0.clone();
v_362 = __f1.clone();
v_363 = __f2.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_364 = __f0.clone();
v_365 = __f1.clone();
v_366 = __f2.clone();
v_367 = __f3.clone();
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_368 = __f0.clone();
v_369 = __f1.clone();
r_370 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_370;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_371 = __f0.clone();
v_372 = __f1.clone();
v_373 = __f2.clone();
v_374 = __f3.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_375 = __f0.clone();
v_376 = __f1.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_377 = __f0.clone();
v_378 = __f1.clone();
v_379 = __f2.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_380 = __f0.clone();
v_381 = __f1.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_382 = __f0.clone();
v_383 = __f1.clone();
v_384 = __f2.clone();
v_385 = __f3.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_386 = __f0.clone();
v_387 = __f1.clone();
v_388 = __f2.clone();
v_389 = __f3.clone();
v_390 = __f4.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_391 = __f0.clone();
v_392 = __f1.clone();
v_393 = __f2.clone();
v_394 = __f3.clone();
t_395 = k_strata_types_TemplateId_eq_670d6872_u(v_371, v_391);
if (t_395) != 0 {
t_396 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_397 = k_std_Option_eq_bcc6a724_u(t_396, v_372, v_392);
if (t_397) != 0 {
t_398 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> { k_strata_types_SegmentId_eq_70eafeff(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>>) };
t_399 = k_std_Option_eq_a5a34006_u(t_398, v_373, v_393);
if (t_399) != 0 {
t_400 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_401 = k_std_Option_eq_bcc6a724_u(t_400, v_374, v_394);
} else {
r_401 = 0u8;
}
r_402 = r_401;
} else {
r_402 = 0u8;
}
r_403 = r_402;
} else {
r_403 = 0u8;
}
r_429 = r_403;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_404 = __f0.clone();
v_405 = __f1.clone();
v_406 = __f2.clone();
v_407 = __f3.clone();
v_408 = __f4.clone();
v_409 = __f5.clone();
v_410 = __f6.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_411 = __f0.clone();
v_412 = __f1.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_413 = __f0.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_414 = __f0.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_415 = __f0.clone();
v_416 = __f1.clone();
v_417 = __f2.clone();
v_418 = __f3.clone();
v_419 = __f4.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_420 = __f0.clone();
v_421 = __f1.clone();
v_422 = __f2.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_423 = __f0.clone();
v_424 = __f1.clone();
v_425 = __f2.clone();
v_426 = __f3.clone();
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_427 = __f0.clone();
v_428 = __f1.clone();
r_429 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_429;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_430 = __f0.clone();
v_431 = __f1.clone();
v_432 = __f2.clone();
v_433 = __f3.clone();
v_434 = __f4.clone();
v_435 = __f5.clone();
v_436 = __f6.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_437 = __f0.clone();
v_438 = __f1.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_439 = __f0.clone();
v_440 = __f1.clone();
v_441 = __f2.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_442 = __f0.clone();
v_443 = __f1.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_444 = __f0.clone();
v_445 = __f1.clone();
v_446 = __f2.clone();
v_447 = __f3.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_448 = __f0.clone();
v_449 = __f1.clone();
v_450 = __f2.clone();
v_451 = __f3.clone();
v_452 = __f4.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_453 = __f0.clone();
v_454 = __f1.clone();
v_455 = __f2.clone();
v_456 = __f3.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_457 = __f0.clone();
v_458 = __f1.clone();
v_459 = __f2.clone();
v_460 = __f3.clone();
v_461 = __f4.clone();
v_462 = __f5.clone();
v_463 = __f6.clone();
t_464 = k_strata_types_MessageCategoryId_eq_93a07191_u(v_430, v_457);
if (t_464) != 0 {
t_465 = k_strata_types_TemplateId_eq_670d6872_u(v_431, v_458);
if (t_465) != 0 {
t_466 = k_strata_types_Timestamp_eq_9e38908b_u(v_432, v_459);
if (t_466) != 0 {
t_467 = k_strata_types_Timestamp_eq_9e38908b_u(v_433, v_460);
if (t_467) != 0 {
t_468 = { (Arc::new(move |_a0: Tstrata_types_SendRecipient| -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8> { k_strata_types_SendRecipient_eq_a9ed265d(_a0) }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>>) };
t_469 = k_std_Option_eq_530533fe_u(t_468, v_434, v_461);
if (t_469) != 0 {
t_470 = { (Arc::new(move |_a0: Tstrata_types_SendReference| -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8> { k_strata_types_SendReference_eq_9e5f6787(_a0) }) as Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8>>) };
t_471 = k_std_Option_eq_e39627b1_u(t_470, v_435, v_462);
if (t_471) != 0 {
t_472 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
r_473 = k_std_Option_eq_63c8ca36_u(t_472, v_436, v_463);
} else {
r_473 = 0u8;
}
r_474 = r_473;
} else {
r_474 = 0u8;
}
r_475 = r_474;
} else {
r_475 = 0u8;
}
r_476 = r_475;
} else {
r_476 = 0u8;
}
r_477 = r_476;
} else {
r_477 = 0u8;
}
r_478 = r_477;
} else {
r_478 = 0u8;
}
r_497 = r_478;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_479 = __f0.clone();
v_480 = __f1.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_481 = __f0.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_482 = __f0.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_483 = __f0.clone();
v_484 = __f1.clone();
v_485 = __f2.clone();
v_486 = __f3.clone();
v_487 = __f4.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_488 = __f0.clone();
v_489 = __f1.clone();
v_490 = __f2.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_491 = __f0.clone();
v_492 = __f1.clone();
v_493 = __f2.clone();
v_494 = __f3.clone();
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_495 = __f0.clone();
v_496 = __f1.clone();
r_497 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_497;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_498 = __f0.clone();
v_499 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_500 = __f0.clone();
v_501 = __f1.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_502 = __f0.clone();
v_503 = __f1.clone();
v_504 = __f2.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_505 = __f0.clone();
v_506 = __f1.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_507 = __f0.clone();
v_508 = __f1.clone();
v_509 = __f2.clone();
v_510 = __f3.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_511 = __f0.clone();
v_512 = __f1.clone();
v_513 = __f2.clone();
v_514 = __f3.clone();
v_515 = __f4.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_516 = __f0.clone();
v_517 = __f1.clone();
v_518 = __f2.clone();
v_519 = __f3.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_520 = __f0.clone();
v_521 = __f1.clone();
v_522 = __f2.clone();
v_523 = __f3.clone();
v_524 = __f4.clone();
v_525 = __f5.clone();
v_526 = __f6.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_527 = __f0.clone();
v_528 = __f1.clone();
t_529 = k_strata_types_Identifier_eq_9359d15f_u(v_498, v_527);
if (t_529) != 0 {
t_530 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_531 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_532 = k_std_Map_eq_05ba824a_u(t_530, t_531, v_499, v_528);
} else {
r_532 = 0u8;
}
r_549 = r_532;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_533 = __f0.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_534 = __f0.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_535 = __f0.clone();
v_536 = __f1.clone();
v_537 = __f2.clone();
v_538 = __f3.clone();
v_539 = __f4.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_540 = __f0.clone();
v_541 = __f1.clone();
v_542 = __f2.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_543 = __f0.clone();
v_544 = __f1.clone();
v_545 = __f2.clone();
v_546 = __f3.clone();
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_547 = __f0.clone();
v_548 = __f1.clone();
r_549 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_549;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_550 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_551 = __f0.clone();
v_552 = __f1.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_553 = __f0.clone();
v_554 = __f1.clone();
v_555 = __f2.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_556 = __f0.clone();
v_557 = __f1.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_558 = __f0.clone();
v_559 = __f1.clone();
v_560 = __f2.clone();
v_561 = __f3.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_562 = __f0.clone();
v_563 = __f1.clone();
v_564 = __f2.clone();
v_565 = __f3.clone();
v_566 = __f4.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_567 = __f0.clone();
v_568 = __f1.clone();
v_569 = __f2.clone();
v_570 = __f3.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_571 = __f0.clone();
v_572 = __f1.clone();
v_573 = __f2.clone();
v_574 = __f3.clone();
v_575 = __f4.clone();
v_576 = __f5.clone();
v_577 = __f6.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_578 = __f0.clone();
v_579 = __f1.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_580 = __f0.clone();
r_596 = k_strata_types_DurationMs_eq_136da20b_u(v_550, v_580);
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_581 = __f0.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_582 = __f0.clone();
v_583 = __f1.clone();
v_584 = __f2.clone();
v_585 = __f3.clone();
v_586 = __f4.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_587 = __f0.clone();
v_588 = __f1.clone();
v_589 = __f2.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_590 = __f0.clone();
v_591 = __f1.clone();
v_592 = __f2.clone();
v_593 = __f3.clone();
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_594 = __f0.clone();
v_595 = __f1.clone();
r_596 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_596;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_597 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_598 = __f0.clone();
v_599 = __f1.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_600 = __f0.clone();
v_601 = __f1.clone();
v_602 = __f2.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_603 = __f0.clone();
v_604 = __f1.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_605 = __f0.clone();
v_606 = __f1.clone();
v_607 = __f2.clone();
v_608 = __f3.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_609 = __f0.clone();
v_610 = __f1.clone();
v_611 = __f2.clone();
v_612 = __f3.clone();
v_613 = __f4.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_614 = __f0.clone();
v_615 = __f1.clone();
v_616 = __f2.clone();
v_617 = __f3.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_618 = __f0.clone();
v_619 = __f1.clone();
v_620 = __f2.clone();
v_621 = __f3.clone();
v_622 = __f4.clone();
v_623 = __f5.clone();
v_624 = __f6.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_625 = __f0.clone();
v_626 = __f1.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_627 = __f0.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_628 = __f0.clone();
r_643 = k_strata_types_Expr_eq_d8adcf0d_u(v_597, v_628);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_629 = __f0.clone();
v_630 = __f1.clone();
v_631 = __f2.clone();
v_632 = __f3.clone();
v_633 = __f4.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_634 = __f0.clone();
v_635 = __f1.clone();
v_636 = __f2.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_637 = __f0.clone();
v_638 = __f1.clone();
v_639 = __f2.clone();
v_640 = __f3.clone();
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_641 = __f0.clone();
v_642 = __f1.clone();
r_643 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_643;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_644 = __f0.clone();
v_645 = __f1.clone();
v_646 = __f2.clone();
v_647 = __f3.clone();
v_648 = __f4.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_649 = __f0.clone();
v_650 = __f1.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_651 = __f0.clone();
v_652 = __f1.clone();
v_653 = __f2.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_654 = __f0.clone();
v_655 = __f1.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_656 = __f0.clone();
v_657 = __f1.clone();
v_658 = __f2.clone();
v_659 = __f3.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_660 = __f0.clone();
v_661 = __f1.clone();
v_662 = __f2.clone();
v_663 = __f3.clone();
v_664 = __f4.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_665 = __f0.clone();
v_666 = __f1.clone();
v_667 = __f2.clone();
v_668 = __f3.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_669 = __f0.clone();
v_670 = __f1.clone();
v_671 = __f2.clone();
v_672 = __f3.clone();
v_673 = __f4.clone();
v_674 = __f5.clone();
v_675 = __f6.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_676 = __f0.clone();
v_677 = __f1.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_678 = __f0.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_679 = __f0.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_680 = __f0.clone();
v_681 = __f1.clone();
v_682 = __f2.clone();
v_683 = __f3.clone();
v_684 = __f4.clone();
t_685 = k_strata_types_Expr_eq_d8adcf0d_u(v_644, v_680);
if (t_685) != 0 {
t_686 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> { k_strata_types_ObjectTypeId_eq_ee014195(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>>) };
t_687 = k_std_Option_eq_6d1cce8d_u(t_686, v_645, v_681);
if (t_687) != 0 {
t_688 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_689 = k_std_Option_eq_bcc6a724_u(t_688, v_646, v_682);
if (t_689) != 0 {
t_690 = k_strata_types_StepName_eq_64bf1a56_u(v_647, v_683);
if (t_690) != 0 {
r_691 = k_strata_types_StepName_eq_64bf1a56_u(v_648, v_684);
} else {
r_691 = 0u8;
}
r_692 = r_691;
} else {
r_692 = 0u8;
}
r_693 = r_692;
} else {
r_693 = 0u8;
}
r_694 = r_693;
} else {
r_694 = 0u8;
}
r_704 = r_694;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_695 = __f0.clone();
v_696 = __f1.clone();
v_697 = __f2.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_698 = __f0.clone();
v_699 = __f1.clone();
v_700 = __f2.clone();
v_701 = __f3.clone();
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_702 = __f0.clone();
v_703 = __f1.clone();
r_704 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_704;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_705 = __f0.clone();
v_706 = __f1.clone();
v_707 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_708 = __f0.clone();
v_709 = __f1.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_710 = __f0.clone();
v_711 = __f1.clone();
v_712 = __f2.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_713 = __f0.clone();
v_714 = __f1.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_715 = __f0.clone();
v_716 = __f1.clone();
v_717 = __f2.clone();
v_718 = __f3.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_719 = __f0.clone();
v_720 = __f1.clone();
v_721 = __f2.clone();
v_722 = __f3.clone();
v_723 = __f4.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_724 = __f0.clone();
v_725 = __f1.clone();
v_726 = __f2.clone();
v_727 = __f3.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_728 = __f0.clone();
v_729 = __f1.clone();
v_730 = __f2.clone();
v_731 = __f3.clone();
v_732 = __f4.clone();
v_733 = __f5.clone();
v_734 = __f6.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_735 = __f0.clone();
v_736 = __f1.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_737 = __f0.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_738 = __f0.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_739 = __f0.clone();
v_740 = __f1.clone();
v_741 = __f2.clone();
v_742 = __f3.clone();
v_743 = __f4.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_744 = __f0.clone();
v_745 = __f1.clone();
v_746 = __f2.clone();
t_747 = k_strata_types_SegmentId_eq_70eafeff_u(v_705, v_744);
if (t_747) != 0 {
t_748 = k_std_eq_u32_707facfb_u(v_706, v_745);
if (t_748) != 0 {
r_749 = k_strata_types_StepName_eq_64bf1a56_u(v_707, v_746);
} else {
r_749 = 0u8;
}
r_750 = r_749;
} else {
r_750 = 0u8;
}
r_757 = r_750;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_751 = __f0.clone();
v_752 = __f1.clone();
v_753 = __f2.clone();
v_754 = __f3.clone();
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_755 = __f0.clone();
v_756 = __f1.clone();
r_757 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_757;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_758 = __f0.clone();
v_759 = __f1.clone();
v_760 = __f2.clone();
v_761 = __f3.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_762 = __f0.clone();
v_763 = __f1.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_764 = __f0.clone();
v_765 = __f1.clone();
v_766 = __f2.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_767 = __f0.clone();
v_768 = __f1.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_769 = __f0.clone();
v_770 = __f1.clone();
v_771 = __f2.clone();
v_772 = __f3.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_773 = __f0.clone();
v_774 = __f1.clone();
v_775 = __f2.clone();
v_776 = __f3.clone();
v_777 = __f4.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_778 = __f0.clone();
v_779 = __f1.clone();
v_780 = __f2.clone();
v_781 = __f3.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_782 = __f0.clone();
v_783 = __f1.clone();
v_784 = __f2.clone();
v_785 = __f3.clone();
v_786 = __f4.clone();
v_787 = __f5.clone();
v_788 = __f6.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_789 = __f0.clone();
v_790 = __f1.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_791 = __f0.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_792 = __f0.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_793 = __f0.clone();
v_794 = __f1.clone();
v_795 = __f2.clone();
v_796 = __f3.clone();
v_797 = __f4.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_798 = __f0.clone();
v_799 = __f1.clone();
v_800 = __f2.clone();
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_801 = __f0.clone();
v_802 = __f1.clone();
v_803 = __f2.clone();
v_804 = __f3.clone();
t_805 = k_strata_types_PolicyId_eq_5f0816e1_u(v_758, v_801);
if (t_805) != 0 {
t_806 = k_strata_types_DurationMs_eq_136da20b_u(v_759, v_802);
if (t_806) != 0 {
t_807 = k_strata_types_StepName_eq_64bf1a56_u(v_760, v_803);
if (t_807) != 0 {
r_808 = k_strata_types_StepName_eq_64bf1a56_u(v_761, v_804);
} else {
r_808 = 0u8;
}
r_809 = r_808;
} else {
r_809 = 0u8;
}
r_810 = r_809;
} else {
r_810 = 0u8;
}
r_813 = r_810;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_811 = __f0.clone();
v_812 = __f1.clone();
r_813 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_813;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_866 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_814 = __f0.clone();
v_815 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_816 = __f0.clone();
v_817 = __f1.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_818 = __f0.clone();
v_819 = __f1.clone();
v_820 = __f2.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_821 = __f0.clone();
v_822 = __f1.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_823 = __f0.clone();
v_824 = __f1.clone();
v_825 = __f2.clone();
v_826 = __f3.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_827 = __f0.clone();
v_828 = __f1.clone();
v_829 = __f2.clone();
v_830 = __f3.clone();
v_831 = __f4.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_832 = __f0.clone();
v_833 = __f1.clone();
v_834 = __f2.clone();
v_835 = __f3.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_836 = __f0.clone();
v_837 = __f1.clone();
v_838 = __f2.clone();
v_839 = __f3.clone();
v_840 = __f4.clone();
v_841 = __f5.clone();
v_842 = __f6.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_843 = __f0.clone();
v_844 = __f1.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_845 = __f0.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_846 = __f0.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_847 = __f0.clone();
v_848 = __f1.clone();
v_849 = __f2.clone();
v_850 = __f3.clone();
v_851 = __f4.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_852 = __f0.clone();
v_853 = __f1.clone();
v_854 = __f2.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_855 = __f0.clone();
v_856 = __f1.clone();
v_857 = __f2.clone();
v_858 = __f3.clone();
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_859 = __f0.clone();
v_860 = __f1.clone();
t_861 = k_strata_types_TenantOperationId_eq_14ff8681_u(v_814, v_859);
if (t_861) != 0 {
t_862 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_863 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_864 = k_std_Map_eq_05ba824a_u(t_862, t_863, v_815, v_860);
} else {
r_864 = 0u8;
}
r_865 = r_864;
}
_ => {
__nm_trap();
}
}
}
r_866 = r_865;
}
_ => {
__nm_trap();
}
}
}
r_867 = r_866;
} else {
r_867 = 0u8;
}
return r_867;
}

pub fn k_strata_types_CapabilityName_cmp_66e8d360(mut a0: Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Tstd_Ordering { k_strata_types_CapabilityName_cmp_66e8d360_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>) };
}

pub fn k_strata_types_CapabilityName_cmp_66e8d360_l_0(mut cp_1: Tstrata_types_CapabilityName, mut a0: Tstrata_types_CapabilityName) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_ConstraintId_cmp_19766963(mut a0: Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Tstd_Ordering { k_strata_types_ConstraintId_cmp_19766963_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_l_0(mut cp_1: Tstrata_types_ConstraintId, mut a0: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_ConstraintId_cmp_19766963_u(mut a0: Tstrata_types_ConstraintId, mut a1: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_ConstraintId_eq_b198476f_u(mut a0: Tstrata_types_ConstraintId, mut a1: Tstrata_types_ConstraintId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_DataSubject_eq_e764c435_u(mut a0: Tstrata_types_DataSubject, mut a1: Tstrata_types_DataSubject) -> u8 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_10 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_8 = __f0.clone();
r_9 = k_strata_types_FieldId_eq_929a38f5_u(v_7, v_8);
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_DurationMs_eq_136da20b(mut a0: Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_DurationMs| -> u8 { k_strata_types_DurationMs_eq_136da20b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>) };
}

pub fn k_strata_types_DurationMs_eq_136da20b_l_0(mut cp_1: Tstrata_types_DurationMs, mut a0: Tstrata_types_DurationMs) -> u8 {
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_u64_3c6fe15f_u(t_2, t_3);
}

pub fn k_strata_types_DurationMs_eq_136da20b_u(mut a0: Tstrata_types_DurationMs, mut a1: Tstrata_types_DurationMs) -> u8 {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_u64_3c6fe15f_u(t_0, t_1);
}

pub fn k_strata_types_EmailAddress_eq_61d43e25_u(mut a0: Tstrata_types_EmailAddress, mut a1: Tstrata_types_EmailAddress) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_FieldDef_eq_2d64e660_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_21: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>> = (Arc::new(|_p0: Tstrata_types_PersonalDeclaration| -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>>);
let mut t_24: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_25: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>> = (Arc::new(|_p0: Tstrata_types_Normalisation| -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>>);
let mut t_28: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_29: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_FieldId_eq_929a38f5_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_std_eq_str_3d2bf7a2_u(t_3, t_4);
if (t_5) != 0 {
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
t_8 = k_strata_types_FieldType_eq_ed28b960_u(t_6, t_7);
if (t_8) != 0 {
t_9 = a0.f_3.clone();
t_10 = a1.f_3.clone();
t_11 = k_std_eq_bool_1051e979_u(t_9, t_10);
if (t_11) != 0 {
t_12 = a0.f_4.clone();
t_13 = a1.f_4.clone();
t_14 = k_std_eq_bool_1051e979_u(t_12, t_13);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_16 = a0.f_5.clone();
t_17 = a1.f_5.clone();
t_18 = k_std_Option_eq_bcc6a724_u(t_15, t_16, t_17);
if (t_18) != 0 {
t_19 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_20 = a0.f_6.clone();
t_21 = a1.f_6.clone();
t_22 = k_std_Option_eq_bcc6a724_u(t_19, t_20, t_21);
if (t_22) != 0 {
t_23 = { (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> { k_strata_types_PersonalDeclaration_eq_b6b4913a(_a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>>) };
t_24 = a0.f_7.clone();
t_25 = a1.f_7.clone();
t_26 = k_std_Option_eq_abd4fb13_u(t_23, t_24, t_25);
if (t_26) != 0 {
t_27 = { (Arc::new(move |_a0: Tstrata_types_Normalisation| -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> { k_strata_types_Normalisation_eq_2499cd6a(_a0) }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>>) };
t_28 = a0.f_8.clone();
t_29 = a1.f_8.clone();
t_30 = k_std_Option_eq_904ec054_u(t_27, t_28, t_29);
if (t_30) != 0 {
t_31 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_32 = a0.f_9.clone();
t_33 = a1.f_9.clone();
r_34 = k_std_Option_eq_bcc6a724_u(t_31, t_32, t_33);
} else {
r_34 = 0u8;
}
r_35 = r_34;
} else {
r_35 = 0u8;
}
r_36 = r_35;
} else {
r_36 = 0u8;
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_38 = r_37;
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
r_41 = r_40;
} else {
r_41 = 0u8;
}
r_42 = r_41;
} else {
r_42 = 0u8;
}
return r_42;
}

pub fn k_strata_types_FieldType_eq_ed28b960_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_12: u64 = 0u64;
let mut v_13: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_33: u64 = 0u64;
let mut v_34: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_35: u8 = 0u8;
let mut v_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_37: u64 = 0u64;
let mut v_38: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_41: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_43: u64 = 0u64;
let mut v_44: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>>);
let mut r_49: u8 = 0u8;
let mut r_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
let mut tcp_a0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut tcp_a1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
'l_tail: loop {
__nm_tick("strata.types.FieldType");
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = Big::S(0i64);
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = Big::S(1i64);
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = Big::S(2i64);
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = Big::S(3i64);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = Big::S(4i64);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = Big::S(5i64);
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_6 = Big::S(6i64);
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = Big::S(7i64);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_14 = Big::S(0i64);
}
__nm_Tstrata_types_FieldType::C1 => {
r_14 = Big::S(1i64);
}
__nm_Tstrata_types_FieldType::C2 => {
r_14 = Big::S(2i64);
}
__nm_Tstrata_types_FieldType::C3 => {
r_14 = Big::S(3i64);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_14 = Big::S(4i64);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_10 = __f0.clone();
r_14 = Big::S(5i64);
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_14 = Big::S(6i64);
}
__nm_Tstrata_types_FieldType::C7 => {
r_14 = Big::S(7i64);
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
t_16 = __nm_beq(x_7, x_15);
if (t_16) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_52 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_52 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_52 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_52 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_17, v_19);
if (t_21) != 0 {
r_22 = k_strata_types_OnDelete_eq_aa966df6_u(v_18, v_20);
} else {
r_22 = 0u8;
}
r_27 = r_22;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_52 = r_27;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_28 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_31 = __f0.clone();
tcp_a0 = v_28;
tcp_a1 = v_31;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_35 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_52 = r_35;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_41 = __f0.clone();
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_46 = k_std_eq_array_fec4136d_u(t_45, v_36, v_42);
if (t_46) != 0 {
t_47 = k_std_eq_u64_3c6fe15f_u(v_37, v_43);
if (t_47) != 0 {
t_48 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> { k_strata_types_RenditionDef_eq_dec804a0(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>>) };
r_49 = k_std_eq_array_d159a09f_u(t_48, v_38, v_44);
} else {
r_49 = 0u8;
}
r_50 = r_49;
} else {
r_50 = 0u8;
}
r_51 = r_50;
}
__nm_Tstrata_types_FieldType::C7 => {
r_51 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
__nm_Tstrata_types_FieldType::C7 => {
r_52 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = 0u8;
}
return r_53;
}
}

pub fn k_strata_types_HeldOperationId_cmp_996c561b(mut a0: Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Tstd_Ordering { k_strata_types_HeldOperationId_cmp_996c561b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_HeldOperationId_cmp_996c561b_l_0(mut cp_1: Tstrata_types_HeldOperationId, mut a0: Tstrata_types_HeldOperationId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded(mut a0: Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Tstd_Ordering { k_strata_types_HoldRuleId_cmp_8eca5ded_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded_l_0(mut cp_1: Tstrata_types_HoldRuleId, mut a0: Tstrata_types_HoldRuleId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_HoldState_eq_953db6cf_u(mut a0: Tstrata_types_HoldState, mut a1: Tstrata_types_HoldState) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_HoldState::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_HoldState::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_HoldState::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_HoldState::C2 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_types_Identifier_eq_9359d15f_u(mut a0: Tstrata_types_Identifier, mut a1: Tstrata_types_Identifier) -> u8 {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_strata_types_Uuid_eq_808983e9_u(t_0, t_1);
}

pub fn k_strata_types_InvitationId_cmp_faf3d958(mut a0: Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Tstd_Ordering { k_strata_types_InvitationId_cmp_faf3d958_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_InvitationId_cmp_faf3d958_l_0(mut cp_1: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9(mut a0: Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Tstd_Ordering { k_strata_types_LedgerAmount_cmp_526942f9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9_l_0(mut cp_1: Tstrata_types_LedgerAmount, mut a0: Tstrata_types_LedgerAmount) -> Tstd_Ordering {
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_i64_bee64939_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c(mut a0: Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstd_Ordering { k_strata_types_LedgerLimit_cmp_9a85570c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c_l_0(mut cp_1: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> Tstd_Ordering {
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_7: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_11: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_15: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_17: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_18: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_19: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_20: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>>);
let mut t_22: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut t_23: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut t_24: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_27: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_28: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_29: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_30: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_31: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_32: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_33: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_34: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_35: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_36: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_37: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_38: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_39: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_40: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_LedgerUnit_cmp_4ddc6f6a_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_40 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_6 = cp_1.f_1.clone();
t_7 = a0.f_1.clone();
t_8 = k_std_Option_cmp_cacbf1ff_u(t_5, t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_39 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { k_strata_types_LedgerAmount_cmp_526942f9(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>) };
t_10 = cp_1.f_2.clone();
t_11 = a0.f_2.clone();
t_12 = k_std_Option_cmp_fa44039e_u(t_9, t_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_38 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { k_strata_types_LedgerAmount_cmp_526942f9(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>) };
t_14 = cp_1.f_3.clone();
t_15 = a0.f_3.clone();
t_16 = k_std_Option_cmp_fa44039e_u(t_13, t_14, t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_37 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_17 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_18 = cp_1.f_4.clone();
t_19 = a0.f_4.clone();
t_20 = k_std_Option_cmp_b4c06439_u(t_17, t_18, t_19);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_36 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_21 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> { k_strata_types_LedgerPeriod_cmp_08efea63(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>>) };
t_22 = cp_1.f_5.clone();
t_23 = a0.f_5.clone();
t_24 = k_std_Option_cmp_28b4aa03_u(t_21, t_22, t_23);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_35 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_25 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> { k_strata_types_LedgerScope_cmp_c542dab1(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>>) };
t_26 = cp_1.f_6.clone();
t_27 = a0.f_6.clone();
t_28 = k_std_Option_cmp_8319e5e9_u(t_25, t_26, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_34 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_29 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_bool_a94df41e(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_30 = cp_1.f_7.clone();
t_31 = a0.f_7.clone();
t_32 = k_std_Option_cmp_4f70d97c_u(t_29, t_30, t_31);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_33 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_33 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_33 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
}
__nm_Tstd_Ordering::C2 => {
r_34 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
__nm_Tstd_Ordering::C2 => {
r_35 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
__nm_Tstd_Ordering::C2 => {
r_36 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
__nm_Tstd_Ordering::C2 => {
r_37 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
__nm_Tstd_Ordering::C2 => {
r_38 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
__nm_Tstd_Ordering::C2 => {
r_39 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
__nm_Tstd_Ordering::C2 => {
r_40 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8(mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstd_Ordering { k_strata_types_LedgerOwner_cmp_5f87f7d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8_l_0(mut cp_1: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerOwner) -> Tstd_Ordering {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_16: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_17: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_18: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_21: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_22: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_23: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_24: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_25: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_26: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_2 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_6 = __f0.clone();
r_8 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = __nm_blt(x_5.clone(), x_9.clone());
if (t_10) != 0 {
r_26 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_11 = __nm_blt(x_9, x_5);
if (t_11) != 0 {
r_25 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_types_PrincipalId_cmp_9022100c_u(v_12, v_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_17;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_19 = __f0.clone();
r_23 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_types_LedgerPoolName_cmp_98c5684b_u(v_18, v_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_22 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_22 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_22 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

pub fn k_strata_types_LedgerOwner_eq_b29c5b6e(mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> u8 { k_strata_types_LedgerOwner_eq_b29c5b6e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>) };
}

pub fn k_strata_types_LedgerOwner_eq_b29c5b6e_l_0(mut cp_1: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerOwner) -> u8 {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_14: u8 = 0u8;
let mut v_15: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_17: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_2 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_6 = __f0.clone();
r_8 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = __nm_beq(x_5, x_9);
if (t_10) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_11 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_12 = __f0.clone();
r_14 = k_strata_types_PrincipalId_eq_f32e258b_u(v_11, v_12);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_13 = __f0.clone();
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_14;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_15 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_16 = __f0.clone();
r_18 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_17 = __f0.clone();
r_18 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_15, v_17);
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
return r_20;
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63(mut a0: Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Tstd_Ordering { k_strata_types_LedgerPeriod_cmp_08efea63_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63_l_0(mut cp_1: Tstrata_types_LedgerPeriod, mut a0: Tstrata_types_LedgerPeriod) -> Tstd_Ordering {
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_9: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_2 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_4 = Big::S(2i64);
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_4 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_3.clone(), x_5.clone());
if (t_6) != 0 {
r_10 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_3);
if (t_7) != 0 {
r_9 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_8 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_8 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_8 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_8 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
r_10 = r_9;
}
return r_10;
}

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b(mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstd_Ordering { k_strata_types_LedgerPoolName_cmp_98c5684b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b_l_0(mut cp_1: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_LedgerPoolName_eq_c1f66e0f_u(mut a0: Tstrata_types_LedgerPoolName, mut a1: Tstrata_types_LedgerPoolName) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1(mut a0: Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Tstd_Ordering { k_strata_types_LedgerScope_cmp_c542dab1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1_l_0(mut cp_1: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerScope) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstd_Ordering { k_strata_types_LedgerUnit_cmp_4ddc6f6a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>) };
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_l_0(mut cp_1: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerUnit) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_LedgerUnit_eq_f08e7539_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstrata_types_LedgerUnit) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_MessageCategoryId_eq_93a07191_u(mut a0: Tstrata_types_MessageCategoryId, mut a1: Tstrata_types_MessageCategoryId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_Normalisation_eq_2499cd6a(mut a0: Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Normalisation| -> u8 { k_strata_types_Normalisation_eq_2499cd6a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>) };
}

pub fn k_strata_types_Normalisation_eq_2499cd6a_l_0(mut cp_1: Tstrata_types_Normalisation, mut a0: Tstrata_types_Normalisation) -> u8 {
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_Normalisation::C1 => {
r_2 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_Normalisation::C1 => {
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_3, x_5);
if (t_6) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_7 = 1u8;
}
__nm_Tstrata_types_Normalisation::C1 => {
r_7 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_types_ObjectTypeId_eq_ee014195(mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_types_ObjectTypeId_eq_ee014195_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_types_ObjectTypeId_eq_ee014195_l_0(mut cp_1: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_OnDelete_eq_aa966df6_u(mut a0: Tstrata_types_OnDelete, mut a1: Tstrata_types_OnDelete) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_OnDelete::C1 => {
r_0 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_OnDelete::C1 => {
r_2 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_OnDelete::C1 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_types_OrderKey_eq_4f722fea(mut a0: Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_OrderKey| -> u8 { k_strata_types_OrderKey_eq_4f722fea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>) };
}

pub fn k_strata_types_OrderKey_eq_4f722fea_l_0(mut cp_1: Tstrata_types_OrderKey, mut a0: Tstrata_types_OrderKey) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_str_3d2bf7a2_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
r_7 = k_std_eq_bool_1051e979_u(t_5, t_6);
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_types_PersonalDeclaration_eq_b6b4913a(mut a0: Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> u8 { k_strata_types_PersonalDeclaration_eq_b6b4913a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>) };
}

pub fn k_strata_types_PersonalDeclaration_eq_b6b4913a_l_0(mut cp_1: Tstrata_types_PersonalDeclaration, mut a0: Tstrata_types_PersonalDeclaration) -> u8 {
let mut t_2: Tstrata_types_PersonalKind = Tstrata_types_PersonalKind::__nm_zero();
let mut t_3: Tstrata_types_PersonalKind = Tstrata_types_PersonalKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_6: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_PersonalKind_eq_db907383_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_DataSubject_eq_e764c435_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
r_10 = k_std_eq_bool_1051e979_u(t_8, t_9);
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_PersonalKind_eq_db907383_u(mut a0: Tstrata_types_PersonalKind, mut a1: Tstrata_types_PersonalKind) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_PersonalKind::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_0 = Big::S(4i64);
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_0 = Big::S(5i64);
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_0 = Big::S(6i64);
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_0 = Big::S(7i64);
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_0 = Big::S(8i64);
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_0 = Big::S(9i64);
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_0 = Big::S(10i64);
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_0 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_PersonalKind::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_2 = Big::S(4i64);
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_2 = Big::S(5i64);
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_2 = Big::S(6i64);
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_2 = Big::S(7i64);
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_2 = Big::S(8i64);
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_2 = Big::S(9i64);
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_2 = Big::S(10i64);
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_2 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_PersonalKind::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_5 = 1u8;
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_types_PolicyId_cmp_5090e73e_u(mut a0: Tstrata_types_PolicyId, mut a1: Tstrata_types_PolicyId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_PolicyId_eq_5f0816e1_u(mut a0: Tstrata_types_PolicyId, mut a1: Tstrata_types_PolicyId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_PrincipalId_eq_f32e258b(mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> u8 { k_strata_types_PrincipalId_eq_f32e258b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>) };
}

pub fn k_strata_types_PrincipalId_eq_f32e258b_l_0(mut cp_1: Tstrata_types_PrincipalId, mut a0: Tstrata_types_PrincipalId) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e(mut a0: Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ProductId| -> Tstd_Ordering { k_strata_types_ProductId_cmp_4ebbee3e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e_l_0(mut cp_1: Tstrata_types_ProductId, mut a0: Tstrata_types_ProductId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_PublicationDef_eq_026cc2e1(mut a0: Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PublicationDef| -> u8 { k_strata_types_PublicationDef_eq_026cc2e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>) };
}

pub fn k_strata_types_PublicationDef_eq_026cc2e1_l_0(mut cp_1: Tstrata_types_PublicationDef, mut a0: Tstrata_types_PublicationDef) -> u8 {
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_23: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_24: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>>);
let mut t_27: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_28: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_31: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_32: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_FieldId_eq_929a38f5_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_std_eq_str_3d2bf7a2_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_str_3d2bf7a2_u(t_8, t_9);
if (t_10) != 0 {
t_11 = cp_1.f_3.clone();
t_12 = a0.f_3.clone();
t_13 = k_std_eq_str_3d2bf7a2_u(t_11, t_12);
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_15 = cp_1.f_4.clone();
t_16 = a0.f_4.clone();
t_17 = k_std_Option_eq_63c8ca36_u(t_14, t_15, t_16);
if (t_17) != 0 {
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_19 = cp_1.f_5.clone();
t_20 = a0.f_5.clone();
t_21 = k_std_Option_eq_63c8ca36_u(t_18, t_19, t_20);
if (t_21) != 0 {
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_23 = cp_1.f_6.clone();
t_24 = a0.f_6.clone();
t_25 = k_std_Option_eq_b3ca4b85_u(t_22, t_23, t_24);
if (t_25) != 0 {
t_26 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> { k_strata_types_WorkflowId_eq_48098d37(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>>) };
t_27 = cp_1.f_7.clone();
t_28 = a0.f_7.clone();
t_29 = k_std_Option_eq_a5fb75a9_u(t_26, t_27, t_28);
if (t_29) != 0 {
t_30 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_31 = cp_1.f_8.clone();
t_32 = a0.f_8.clone();
r_33 = k_std_Option_eq_b3ca4b85_u(t_30, t_31, t_32);
} else {
r_33 = 0u8;
}
r_34 = r_33;
} else {
r_34 = 0u8;
}
r_35 = r_34;
} else {
r_35 = 0u8;
}
r_36 = r_35;
} else {
r_36 = 0u8;
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_38 = r_37;
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
return r_40;
}

pub fn k_strata_types_QueryDef_eq_7e1e37d1_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_QueryDef) -> u8 {
let mut t_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_7: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>>);
let mut t_15: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_19: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_20: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>);
let mut t_23: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>>);
let mut t_24: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_25: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_28: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>);
let mut t_29: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_30: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_TreeDef| -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>>);
let mut t_33: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_34: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_QueryId_eq_87ddd27b_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_3, t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_7 = a0.f_2.clone();
t_8 = a1.f_2.clone();
t_9 = k_std_Option_eq_bcc6a724_u(t_6, t_7, t_8);
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_11 = a0.f_3.clone();
t_12 = a1.f_3.clone();
t_13 = k_std_Set_eq_22a2ff86_u(t_10, t_11, t_12);
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_OrderKey| -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> { k_strata_types_OrderKey_eq_4f722fea(_a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>>) };
t_15 = a0.f_4.clone();
t_16 = a1.f_4.clone();
t_17 = k_std_eq_array_39107ebe_u(t_14, t_15, t_16);
if (t_17) != 0 {
t_18 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_19 = a0.f_5.clone();
t_20 = a1.f_5.clone();
t_21 = k_std_Option_eq_b86af179_u(t_18, t_19, t_20);
if (t_21) != 0 {
t_22 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> { k_strata_types_AggregateDef_eq_0a62e4e8(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>) };
t_23 = k_std_eq_array_911c454d(t_22);
t_24 = a0.f_6.clone();
t_25 = a1.f_6.clone();
t_26 = k_std_Option_eq_08d00887_u(t_23, t_24, t_25);
if (t_26) != 0 {
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_28 = k_std_eq_array_2a1b7027(t_27);
t_29 = a0.f_7.clone();
t_30 = a1.f_7.clone();
t_31 = k_std_Option_eq_58e64cba_u(t_28, t_29, t_30);
if (t_31) != 0 {
t_32 = { (Arc::new(move |_a0: Tstrata_types_TreeDef| -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> { k_strata_types_TreeDef_eq_71a376d0(_a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>>) };
t_33 = a0.f_8.clone();
t_34 = a1.f_8.clone();
r_35 = k_std_Option_eq_50ec1115_u(t_32, t_33, t_34);
} else {
r_35 = 0u8;
}
r_36 = r_35;
} else {
r_36 = 0u8;
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_38 = r_37;
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
r_41 = r_40;
} else {
r_41 = 0u8;
}
r_42 = r_41;
} else {
r_42 = 0u8;
}
return r_42;
}

pub fn k_strata_types_QueryId_cmp_af888ddf_u(mut a0: Tstrata_types_QueryId, mut a1: Tstrata_types_QueryId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_QueryId_eq_87ddd27b_u(mut a0: Tstrata_types_QueryId, mut a1: Tstrata_types_QueryId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_RenditionDef_eq_dec804a0(mut a0: Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> u8 { k_strata_types_RenditionDef_eq_dec804a0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>) };
}

pub fn k_strata_types_RenditionDef_eq_dec804a0_l_0(mut cp_1: Tstrata_types_RenditionDef, mut a0: Tstrata_types_RenditionDef) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: u32 = 0u32;
let mut t_6: u32 = 0u32;
let mut t_7: u8 = 0u8;
let mut t_8: u32 = 0u32;
let mut t_9: u32 = 0u32;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_str_3d2bf7a2_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_std_eq_u32_707facfb_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_u32_707facfb_u(t_8, t_9);
if (t_10) != 0 {
t_11 = cp_1.f_3.clone();
t_12 = a0.f_3.clone();
r_13 = k_std_eq_str_3d2bf7a2_u(t_11, t_12);
} else {
r_13 = 0u8;
}
r_14 = r_13;
} else {
r_14 = 0u8;
}
r_15 = r_14;
} else {
r_15 = 0u8;
}
return r_15;
}

pub fn k_strata_types_Resource_eq_ea274497(mut a0: Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Resource| -> u8 { k_strata_types_Resource_eq_ea274497_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> u8>) };
}

pub fn k_strata_types_Resource_eq_ea274497_l_0(mut cp_1: Tstrata_types_Resource, mut a0: Tstrata_types_Resource) -> u8 {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_14: u8 = 0u8;
let mut v_15: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>>);
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = Big::S(2i64);
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = Big::S(3i64);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_6 = __f0.clone();
r_8 = Big::S(0i64);
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = Big::S(1i64);
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = Big::S(2i64);
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = Big::S(3i64);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_7 = __f0.clone();
r_8 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = __nm_beq(x_5, x_9);
if (t_10) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_11 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_12 = __f0.clone();
r_14 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_11, v_12);
}
__nm_Tstrata_types_Resource::C1 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_13 = __f0.clone();
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_20 = r_14;
}
__nm_Tstrata_types_Resource::C1 => {
r_20 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_20 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_20 = 1u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_15 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_16 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8> { k_strata_types_LedgerUnit_eq_f08e7539(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>>) };
r_19 = k_std_Option_eq_f03ce51c_u(t_18, v_15, v_17);
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
return r_21;
}

pub fn k_strata_types_RetentionRule_eq_1598f730(mut a0: Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RetentionRule| -> u8 { k_strata_types_RetentionRule_eq_1598f730_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>) };
}

pub fn k_strata_types_RetentionRule_eq_1598f730_l_0(mut cp_1: Tstrata_types_RetentionRule, mut a0: Tstrata_types_RetentionRule) -> u8 {
let mut t_2: u32 = 0u32;
let mut t_3: u32 = 0u32;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_6: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut r_7: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_u32_707facfb_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
r_7 = k_strata_types_RetentionStart_eq_ee5b88d1_u(t_5, t_6);
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_types_RetentionStart_eq_ee5b88d1_u(mut a0: Tstrata_types_RetentionStart, mut a1: Tstrata_types_RetentionStart) -> u8 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_1 = Big::S(1i64);
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_10 = 1u8;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_10 = 1u8;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_8 = __f0.clone();
r_9 = k_strata_types_FieldId_eq_929a38f5_u(v_7, v_8);
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_RoleId_eq_72a603d0(mut a0: Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_types_RoleId_eq_72a603d0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
}

pub fn k_strata_types_RoleId_eq_72a603d0_l_0(mut cp_1: Tstrata_types_RoleId, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_RowJoin_eq_85f7a29a(mut a0: Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RowJoin| -> u8 { k_strata_types_RowJoin_eq_85f7a29a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>) };
}

pub fn k_strata_types_RowJoin_eq_85f7a29a_l_0(mut cp_1: Tstrata_types_RowJoin, mut a0: Tstrata_types_RowJoin) -> u8 {
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_6: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_14: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>);
let mut t_15: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_16: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_QueryId_eq_87ddd27b_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_AggregateId_eq_ff20ac64_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_str_3d2bf7a2_u(t_8, t_9);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_12 = k_std_Map_eq_839ff9e1(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_14 = (&*(t_12))(t_13);
t_15 = cp_1.f_3.clone();
t_16 = a0.f_3.clone();
r_17 = k_std_Option_eq_264023c3_u(t_14, t_15, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_types_RowMark_eq_33f90301(mut a0: Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RowMark| -> u8 { k_strata_types_RowMark_eq_33f90301_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> u8>) };
}

pub fn k_strata_types_RowMark_eq_33f90301_l_0(mut cp_1: Tstrata_types_RowMark, mut a0: Tstrata_types_RowMark) -> u8 {
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_6: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_14: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>);
let mut t_15: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_16: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_QueryId_eq_87ddd27b_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_AggregateId_eq_ff20ac64_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_str_3d2bf7a2_u(t_8, t_9);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_12 = k_std_Map_eq_839ff9e1(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_14 = (&*(t_12))(t_13);
t_15 = cp_1.f_3.clone();
t_16 = a0.f_3.clone();
r_17 = k_std_Option_eq_264023c3_u(t_14, t_15, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_types_RunAs_eq_5535ee60_u(mut a0: Tstrata_types_RunAs, mut a1: Tstrata_types_RunAs) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
t_1 = a0.f_0.clone();
t_2 = a1.f_0.clone();
return k_std_Set_eq_5f16b764_u(t_0, t_1, t_2);
}

pub fn k_strata_types_SchemaVersion_eq_e65f4111_u(mut a0: Tstrata_types_SchemaVersion, mut a1: Tstrata_types_SchemaVersion) -> u8 {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_u64_3c6fe15f_u(t_0, t_1);
}

pub fn k_strata_types_SegmentId_eq_70eafeff(mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_types_SegmentId_eq_70eafeff_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
}

pub fn k_strata_types_SegmentId_eq_70eafeff_l_0(mut cp_1: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
let mut t_2: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_3: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_strata_types_Uuid_eq_808983e9_u(t_2, t_3);
}

pub fn k_strata_types_SegmentId_eq_70eafeff_u(mut a0: Tstrata_types_SegmentId, mut a1: Tstrata_types_SegmentId) -> u8 {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_strata_types_Uuid_eq_808983e9_u(t_0, t_1);
}

pub fn k_strata_types_SendRecipient_eq_a9ed265d(mut a0: Tstrata_types_SendRecipient) -> Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SendRecipient| -> u8 { k_strata_types_SendRecipient_eq_a9ed265d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> u8>) };
}

pub fn k_strata_types_SendRecipient_eq_a9ed265d_l_0(mut cp_1: Tstrata_types_SendRecipient, mut a0: Tstrata_types_SendRecipient) -> u8 {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_17: u8 = 0u8;
let mut v_18: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_22: u8 = 0u8;
let mut v_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut v_26: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_2 = __f0.clone();
r_5 = Big::S(0i64);
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_3 = __f0.clone();
r_5 = Big::S(1i64);
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_4 = __f0.clone();
r_5 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_7 = __f0.clone();
r_10 = Big::S(0i64);
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_8 = __f0.clone();
r_10 = Big::S(1i64);
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_9 = __f0.clone();
r_10 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = __nm_beq(x_6, x_11);
if (t_12) != 0 {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_13 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_14 = __f0.clone();
r_17 = k_strata_types_PrincipalId_eq_f32e258b_u(v_13, v_14);
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_15 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_16 = __f0.clone();
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_17;
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_19 = __f0.clone();
r_22 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_20 = __f0.clone();
r_22 = k_strata_types_EmailAddress_eq_61d43e25_u(v_18, v_20);
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_21 = __f0.clone();
r_22 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_22;
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_23 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_24 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_25 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_26 = __f0.clone();
r_27 = k_strata_types_SegmentId_eq_70eafeff_u(v_23, v_26);
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
return r_29;
}

pub fn k_strata_types_SendReference_eq_9e5f6787(mut a0: Tstrata_types_SendReference) -> Arc<dyn Fn(Tstrata_types_SendReference) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SendReference| -> u8 { k_strata_types_SendReference_eq_9e5f6787_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SendReference) -> u8>) };
}

pub fn k_strata_types_SendReference_eq_9e5f6787_l_0(mut cp_1: Tstrata_types_SendReference, mut a0: Tstrata_types_SendReference) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b(mut a0: Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Tstd_Ordering { k_strata_types_SeparationId_cmp_674b3f4b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b_l_0(mut cp_1: Tstrata_types_SeparationId, mut a0: Tstrata_types_SeparationId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_SettingId_cmp_3ef80148(mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstd_Ordering { k_strata_types_SettingId_cmp_3ef80148_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_SettingId_cmp_3ef80148_l_0(mut cp_1: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_SettingId_eq_2c123bba_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_StepName_cmp_44501c21(mut a0: Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepName| -> Tstd_Ordering { k_strata_types_StepName_cmp_44501c21_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>) };
}

pub fn k_strata_types_StepName_cmp_44501c21_l_0(mut cp_1: Tstrata_types_StepName, mut a0: Tstrata_types_StepName) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_StepName_eq_64bf1a56(mut a0: Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepName| -> u8 { k_strata_types_StepName_eq_64bf1a56_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> u8>) };
}

pub fn k_strata_types_StepName_eq_64bf1a56_l_0(mut cp_1: Tstrata_types_StepName, mut a0: Tstrata_types_StepName) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_StepName_eq_64bf1a56_u(mut a0: Tstrata_types_StepName, mut a1: Tstrata_types_StepName) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_StepRetry_eq_6ab365c4(mut a0: Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepRetry| -> u8 { k_strata_types_StepRetry_eq_6ab365c4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>) };
}

pub fn k_strata_types_StepRetry_eq_6ab365c4_l_0(mut cp_1: Tstrata_types_StepRetry, mut a0: Tstrata_types_StepRetry) -> u8 {
let mut t_2: u32 = 0u32;
let mut t_3: u32 = 0u32;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut t_6: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_7: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut t_10: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_11: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_u32_707facfb_u(t_2, t_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
t_6 = cp_1.f_1.clone();
t_7 = a0.f_1.clone();
t_8 = k_std_Option_eq_f3259359_u(t_5, t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
t_10 = cp_1.f_2.clone();
t_11 = a0.f_2.clone();
r_12 = k_std_Option_eq_f3259359_u(t_9, t_10, t_11);
} else {
r_12 = 0u8;
}
r_13 = r_12;
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_strata_types_SummaryDecl_eq_3a8cb45e(mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> u8 { k_strata_types_SummaryDecl_eq_3a8cb45e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>) };
}

pub fn k_strata_types_SummaryDecl_eq_3a8cb45e_l_0(mut cp_1: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_SummaryDecl) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_8: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut r_9: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
t_3 = cp_1.f_0.clone();
t_4 = a0.f_0.clone();
t_5 = k_std_Set_eq_5f16b764_u(t_2, t_3, t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_7 = cp_1.f_1.clone();
t_8 = a0.f_1.clone();
r_9 = k_std_Option_eq_b86af179_u(t_6, t_7, t_8);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_strata_types_TeamId_cmp_a2d988ce(mut a0: Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstd_Ordering { k_strata_types_TeamId_cmp_a2d988ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_TeamId_cmp_a2d988ce_l_0(mut cp_1: Tstrata_types_TeamId, mut a0: Tstrata_types_TeamId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_TemplateId_cmp_c32069f7(mut a0: Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Tstd_Ordering { k_strata_types_TemplateId_cmp_c32069f7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_TemplateId_cmp_c32069f7_l_0(mut cp_1: Tstrata_types_TemplateId, mut a0: Tstrata_types_TemplateId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_TemplateId_eq_670d6872_u(mut a0: Tstrata_types_TemplateId, mut a1: Tstrata_types_TemplateId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6(mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Tstd_Ordering { k_strata_types_TenantOperationId_cmp_177f04a6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6_l_0(mut cp_1: Tstrata_types_TenantOperationId, mut a0: Tstrata_types_TenantOperationId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_TenantOperationId_eq_14ff8681_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_TenantOperationId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_TimeBucketUnit_eq_ddc7d5f8_u(mut a0: Tstrata_types_TimeBucketUnit, mut a1: Tstrata_types_TimeBucketUnit) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_0 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_types_TimeBucket_eq_a5bcab24(mut a0: Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TimeBucket| -> u8 { k_strata_types_TimeBucket_eq_a5bcab24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>) };
}

pub fn k_strata_types_TimeBucket_eq_a5bcab24_l_0(mut cp_1: Tstrata_types_TimeBucket, mut a0: Tstrata_types_TimeBucket) -> u8 {
let mut t_2: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut t_3: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>> = (Arc::new(|_p0: i64| -> Arc<dyn Fn(i64) -> u8> { __nm_trap() }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>>);
let mut t_6: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_7: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_10: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_11: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_TimeBucketUnit_eq_ddc7d5f8_u(t_2, t_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: i64| -> Arc<dyn Fn(i64) -> u8> { k_std_eq_i64_efb48aa2(_a0) }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>>) };
t_6 = cp_1.f_1.clone();
t_7 = a0.f_1.clone();
t_8 = k_std_Option_eq_9bb3911e_u(t_5, t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_10 = cp_1.f_2.clone();
t_11 = a0.f_2.clone();
r_12 = k_std_Option_eq_b86af179_u(t_9, t_10, t_11);
} else {
r_12 = 0u8;
}
r_13 = r_12;
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_strata_types_Timestamp_eq_9e38908b(mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> u8 { k_strata_types_Timestamp_eq_9e38908b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>) };
}

pub fn k_strata_types_Timestamp_eq_9e38908b_l_0(mut cp_1: Tstrata_types_Timestamp, mut a0: Tstrata_types_Timestamp) -> u8 {
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_i64_efb48aa2_u(t_2, t_3);
}

pub fn k_strata_types_Timestamp_eq_9e38908b_u(mut a0: Tstrata_types_Timestamp, mut a1: Tstrata_types_Timestamp) -> u8 {
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_i64_efb48aa2_u(t_0, t_1);
}

pub fn k_strata_types_TreeDef_eq_71a376d0(mut a0: Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TreeDef| -> u8 { k_strata_types_TreeDef_eq_71a376d0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>) };
}

pub fn k_strata_types_TreeDef_eq_71a376d0_l_0(mut cp_1: Tstrata_types_TreeDef, mut a0: Tstrata_types_TreeDef) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u32 = 0u32;
let mut t_9: u32 = 0u32;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_str_3d2bf7a2_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_std_eq_str_3d2bf7a2_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
r_10 = k_std_eq_u32_707facfb_u(t_8, t_9);
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246(mut a0: Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Tstd_Ordering { k_strata_types_TriggerId_cmp_3c6b0246_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_l_0(mut cp_1: Tstrata_types_TriggerId, mut a0: Tstrata_types_TriggerId) -> Tstd_Ordering {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_cmp_str_ffdd67d4_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_u(mut a0: Tstrata_types_TriggerId, mut a1: Tstrata_types_TriggerId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_TriggerId_eq_bd3e3219_u(mut a0: Tstrata_types_TriggerId, mut a1: Tstrata_types_TriggerId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_Uuid_eq_808983e9_u(mut a0: Tstrata_types_Uuid, mut a1: Tstrata_types_Uuid) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_ViewDef_eq_a25380da_u(mut a0: Tstrata_types_ViewDef, mut a1: Tstrata_types_ViewDef) -> u8 {
let mut t_0: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_1: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>);
let mut t_11: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_12: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_ViewId_eq_65b841fe_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_std_eq_str_3d2bf7a2_u(t_3, t_4);
if (t_5) != 0 {
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
t_8 = k_std_eq_str_3d2bf7a2_u(t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> { k_strata_types_ViewSection_eq_bc1e26cb(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) };
t_11 = a0.f_3.clone();
t_12 = a1.f_3.clone();
r_13 = k_std_Map_eq_5e9d33d7_u(t_9, t_10, t_11, t_12);
} else {
r_13 = 0u8;
}
r_14 = r_13;
} else {
r_14 = 0u8;
}
r_15 = r_14;
} else {
r_15 = 0u8;
}
return r_15;
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_u(mut a0: Tstrata_types_ViewId, mut a1: Tstrata_types_ViewId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_ViewId_eq_65b841fe_u(mut a0: Tstrata_types_ViewId, mut a1: Tstrata_types_ViewId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_ViewSection_eq_bc1e26cb(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_types_ViewSection_eq_bc1e26cb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
}

pub fn k_strata_types_ViewSection_eq_bc1e26cb_l_0(mut cp_1: Tstrata_types_ViewSection, mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_7: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_8: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_11: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>>);
let mut t_22: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_23: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>> = (Arc::new(|_p0: Tstrata_types_RowMark| -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>);
let mut t_28: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> = (Arc::new(|_p0: Tstd_Map_cca7c101| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>);
let mut t_29: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_30: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>>);
let mut t_34: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>);
let mut t_35: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> = (Arc::new(|_p0: Tstd_Map_55f0dfeb| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>);
let mut t_36: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_37: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut r_38: u8 = 0u8;
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut r_44: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_QueryId_eq_87ddd27b_u(t_2, t_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_7 = cp_1.f_1.clone();
t_8 = a0.f_1.clone();
t_9 = k_std_Map_eq_839ff9e1_u(t_5, t_6, t_7, t_8);
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_11 = cp_1.f_2.clone();
t_12 = a0.f_2.clone();
t_13 = k_std_eq_array_2a1b7027_u(t_10, t_11, t_12);
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_15 = cp_1.f_3.clone();
t_16 = a0.f_3.clone();
t_17 = k_std_eq_array_2a1b7027_u(t_14, t_15, t_16);
if (t_17) != 0 {
t_18 = cp_1.f_4.clone();
t_19 = a0.f_4.clone();
t_20 = k_std_eq_bool_1051e979_u(t_18, t_19);
if (t_20) != 0 {
t_21 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> { k_strata_types_AggregateId_eq_ff20ac64(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>>) };
t_22 = cp_1.f_5.clone();
t_23 = a0.f_5.clone();
t_24 = k_std_Option_eq_682f0d11_u(t_21, t_22, t_23);
if (t_24) != 0 {
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_26 = k_std_Map_eq_f462f580(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_RowMark| -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> { k_strata_types_RowMark_eq_33f90301(_a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) };
t_28 = (&*(t_26))(t_27);
t_29 = cp_1.f_6.clone();
t_30 = a0.f_6.clone();
t_31 = k_std_Option_eq_eab09e14_u(t_28, t_29, t_30);
if (t_31) != 0 {
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_33 = k_std_Map_eq_f8869516(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_RowJoin| -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> { k_strata_types_RowJoin_eq_85f7a29a(_a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) };
t_35 = (&*(t_33))(t_34);
t_36 = cp_1.f_7.clone();
t_37 = a0.f_7.clone();
r_38 = k_std_Option_eq_977dbfea_u(t_35, t_36, t_37);
} else {
r_38 = 0u8;
}
r_39 = r_38;
} else {
r_39 = 0u8;
}
r_40 = r_39;
} else {
r_40 = 0u8;
}
r_41 = r_40;
} else {
r_41 = 0u8;
}
r_42 = r_41;
} else {
r_42 = 0u8;
}
r_43 = r_42;
} else {
r_43 = 0u8;
}
r_44 = r_43;
} else {
r_44 = 0u8;
}
return r_44;
}

pub fn k_strata_types_WorkflowDef_eq_55e65b68_u(mut a0: Tstrata_types_WorkflowDef, mut a1: Tstrata_types_WorkflowDef) -> u8 {
let mut t_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>>);
let mut t_14: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_WorkflowId_eq_48098d37_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_3, t_4);
if (t_5) != 0 {
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
t_8 = k_strata_types_FieldId_eq_929a38f5_u(t_6, t_7);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_10 = a0.f_3.clone();
t_11 = a1.f_3.clone();
t_12 = k_std_Set_eq_22a2ff86_u(t_9, t_10, t_11);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> { k_strata_types_WorkflowTransition_eq_915b5024(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>>) };
t_14 = a0.f_4.clone();
t_15 = a1.f_4.clone();
r_16 = k_std_eq_array_6fe8360a_u(t_13, t_14, t_15);
} else {
r_16 = 0u8;
}
r_17 = r_16;
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_types_WorkflowId_cmp_c259c6a7_u(mut a0: Tstrata_types_WorkflowId, mut a1: Tstrata_types_WorkflowId) -> Tstd_Ordering {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_std_cmp_str_ffdd67d4_u(t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_WorkflowId_eq_48098d37(mut a0: Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> u8 { k_strata_types_WorkflowId_eq_48098d37_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>) };
}

pub fn k_strata_types_WorkflowId_eq_48098d37_l_0(mut cp_1: Tstrata_types_WorkflowId, mut a0: Tstrata_types_WorkflowId) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_2, t_3);
}

pub fn k_strata_types_WorkflowId_eq_48098d37_u(mut a0: Tstrata_types_WorkflowId, mut a1: Tstrata_types_WorkflowId) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_0, t_1);
}

pub fn k_strata_types_WorkflowTransition_eq_915b5024(mut a0: Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_types_WorkflowTransition_eq_915b5024_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
}

pub fn k_strata_types_WorkflowTransition_eq_915b5024_l_0(mut cp_1: Tstrata_types_WorkflowTransition, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_17: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_18: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_std_eq_str_3d2bf7a2_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_std_eq_str_3d2bf7a2_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_str_3d2bf7a2_u(t_8, t_9);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_12 = cp_1.f_3.clone();
t_13 = a0.f_3.clone();
t_14 = k_std_Option_eq_bcc6a724_u(t_11, t_12, t_13);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_16 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_17 = cp_1.f_4.clone();
t_18 = a0.f_4.clone();
r_19 = k_std_Map_eq_a4c56ef8_u(t_15, t_16, t_17, t_18);
} else {
r_19 = 0u8;
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_22 = r_21;
} else {
r_22 = 0u8;
}
return r_22;
}

