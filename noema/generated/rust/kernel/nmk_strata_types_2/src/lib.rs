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
pub struct Tstd_Map_3ac76d80 {
pub f_0: Arc<Vec<Tstd_Tuple2_beea50e4>>,
}

impl Tstd_Map_3ac76d80 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_3ac76d80 { f_0: Arc::new(Vec::new()) } }
}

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
pub enum __nm_Tstd_Option_01f6520e {
C0,
C1(Tstd_Tuple2_72ac6b2c),
}
#[derive(Clone)]
pub struct Tstd_Option_01f6520e { pub v: Arc<__nm_Tstd_Option_01f6520e> }

impl Tstd_Option_01f6520e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) } }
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
pub enum __nm_Tstd_Option_2433a560 {
C0,
C1(Tstd_Map_32c06dab),
}
#[derive(Clone)]
pub struct Tstd_Option_2433a560 { pub v: Arc<__nm_Tstd_Option_2433a560> }

impl Tstd_Option_2433a560 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) } }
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
pub enum __nm_Tstd_Option_81423e43 {
C0,
C1(Tstrata_types_SettingDef),
}
#[derive(Clone)]
pub struct Tstd_Option_81423e43 { pub v: Arc<__nm_Tstd_Option_81423e43> }

impl Tstd_Option_81423e43 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_93418ad5 {
C0,
C1(Tstrata_types_LedgerLimit),
}
#[derive(Clone)]
pub struct Tstd_Option_93418ad5 { pub v: Arc<__nm_Tstd_Option_93418ad5> }

impl Tstd_Option_93418ad5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) } }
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
pub enum __nm_Tstd_Option_f1785a97 {
C0,
C1(Tstrata_types_AutomationStepDef),
}
#[derive(Clone)]
pub struct Tstd_Option_f1785a97 { pub v: Arc<__nm_Tstd_Option_f1785a97> }

impl Tstd_Option_f1785a97 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_f1785a97 { v: Arc::new(__nm_Tstd_Option_f1785a97::C0) } }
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
pub struct Tstd_Set_1f9950f9 {
pub f_0: Arc<Vec<Tstrata_types_StepName>>,
}

impl Tstd_Set_1f9950f9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_1f9950f9 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Set_25cfe336 {
pub f_0: Arc<Vec<Tstrata_types_ProductId>>,
}

impl Tstd_Set_25cfe336 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_25cfe336 { f_0: Arc::new(Vec::new()) } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_09a90051 { f_0: Tstrata_types_State { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) }, f_2: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_168a05a7 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: u8,
}

impl Tstd_Tuple2_168a05a7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_168a05a7 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_19b4253f {
pub f_0: Tstrata_types_Result_bf59562b,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_19b4253f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_19b4253f { f_0: Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(Arc::new(String::new()))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2095af4f {
pub f_0: Tstrata_types_Record,
pub f_1: Tstrata_types_Record,
}

impl Tstd_Tuple2_2095af4f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2095af4f { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2e382d75 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_types_TenantState,
}

impl Tstd_Tuple2_2e382d75 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2e382d75 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_33a57399 {
pub f_0: Tstrata_types_Action,
pub f_1: Tstrata_types_Resource,
}

impl Tstd_Tuple2_33a57399 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_33a57399 { f_0: Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) }, f_1: Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) })) } } }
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
pub struct Tstd_Tuple2_4f77ba47 {
pub f_0: Tstd_Map_32c06dab,
pub f_1: Arc<Vec<Arc<String>>>,
}

impl Tstd_Tuple2_4f77ba47 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4f77ba47 { f_0: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5c9deaf4 {
pub f_0: Arc<String>,
pub f_1: Tstrata_types_PrincipalId,
}

impl Tstd_Tuple2_5c9deaf4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c9deaf4 { f_0: Arc::new(String::new()), f_1: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) } } }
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
pub struct Tstd_Tuple2_72ac6b2c {
pub f_0: Tstrata_types_ErrorKind,
pub f_1: Arc<String>,
}

impl Tstd_Tuple2_72ac6b2c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_72ac6b2c { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::new(String::new()) } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_8c5ecf16 { f_0: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } }, f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8f02d251 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
}

impl Tstd_Tuple2_8f02d251 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_978c4f4b {
pub f_0: Tstd_Option_ac72a09a,
pub f_1: Tstd_Set_25cfe336,
}

impl Tstd_Tuple2_978c4f4b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_978c4f4b { f_0: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_1: Tstd_Set_25cfe336 { f_0: Arc::new(Vec::new()) } } }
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
pub f_0: Arc<String>,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_9bbf397c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9bbf397c { f_0: Arc::new(String::new()), f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9d685bf5 {
pub f_0: Tstrata_types_DomainError,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_9d685bf5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9d685bf5 { f_0: Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a5ce7670 {
pub f_0: Tstrata_types_WorkflowId,
pub f_1: Arc<String>,
}

impl Tstd_Tuple2_a5ce7670 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a5ce7670 { f_0: Tstrata_types_WorkflowId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ab385f68 {
pub f_0: Arc<Vec<Arc<String>>>,
pub f_1: Tstd_Map_3ac76d80,
}

impl Tstd_Tuple2_ab385f68 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ab385f68 { f_0: Arc::new(Vec::new()), f_1: Tstd_Map_3ac76d80 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b7ab344a {
pub f_0: Tstd_Option_e6c55bcd,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_b7ab344a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b7ab344a { f_0: Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_bec4c5af {
pub f_0: Tstd_Map_32c06dab,
pub f_1: u8,
}

impl Tstd_Tuple2_bec4c5af {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_bec4c5af { f_0: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_1: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_beea50e4 {
pub f_0: Tstd_Tuple3_5490c036,
pub f_1: Big,
}

impl Tstd_Tuple2_beea50e4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_beea50e4 { f_0: Tstd_Tuple3_5490c036 { f_0: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RoleId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) } }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_da862ef4 {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
}

impl Tstd_Tuple2_da862ef4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_da862ef4 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e69f42ba {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_types_TransitionResult,
}

impl Tstd_Tuple2_e69f42ba {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e69f42ba { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_16466d56 {
pub f_0: Tstrata_types_TenantOperationPostingOwner,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstd_Option_28e54c83,
}

impl Tstd_Tuple3_16466d56 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_16466d56 { f_0: Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C0) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_1c1ab26c {
pub f_0: Tstrata_types_ObjectTypeDef,
pub f_1: Tstrata_types_FieldDef,
pub f_2: u8,
}

impl Tstd_Tuple3_1c1ab26c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_1c1ab26c { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstrata_types_FieldDef { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) }, f_3: 0u8, f_4: 0u8, f_5: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_6: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_7: Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) }, f_8: Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) }, f_9: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) } }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_5490c036 {
pub f_0: Tstrata_types_PrincipalId,
pub f_1: Tstrata_types_RoleId,
pub f_2: Tstrata_types_ObjectTypeId,
}

impl Tstd_Tuple3_5490c036 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_5490c036 { f_0: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RoleId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) } } }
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
pub struct Tstd_Tuple4_4e479f68 {
pub f_0: Tstrata_types_QueryId,
pub f_1: Tstrata_types_AggregateId,
pub f_2: Arc<String>,
pub f_3: Tstd_Option_4754939d,
}

impl Tstd_Tuple4_4e479f68 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_4e479f68 { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_2: Arc::new(String::new()), f_3: Tstd_Option_4754939d { v: Arc::new(__nm_Tstd_Option_4754939d::C0) } } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple4_c8c9642c { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_2: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_5f6c2af9 {
pub f_0: Arc<String>,
pub f_1: Tstrata_types_TenantId,
pub f_2: Tstrata_types_LedgerOwner,
pub f_3: Tstrata_types_LedgerUnit,
pub f_4: Arc<String>,
}

impl Tstd_Tuple5_5f6c2af9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_5f6c2af9 { f_0: Arc::new(String::new()), f_1: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) })) }, f_3: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_types_AutomationDecline {
pub f_0: Tstrata_types_TriggerId,
pub f_1: Tstrata_types_WorkflowId,
pub f_2: u64,
pub f_3: u32,
pub f_4: Tstrata_types_AutomationExceptionReason,
pub f_5: Arc<String>,
}

impl Tstrata_types_AutomationDecline {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_AutomationDecline { f_0: Tstrata_types_TriggerId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_WorkflowId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: 0u32, f_4: Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) }, f_5: Arc::new(String::new()) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_AutomationStart { f_0: Tstrata_types_TriggerId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_WorkflowId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: 0u32, f_4: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_DeltaOp {
C0(Arc<String>),
C1(Tstrata_types_TenantSchema),
C2(Tstrata_types_PrincipalId, Tstd_Set_a4e5261e),
C3(Tstrata_types_Record),
C4(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId),
C5(Tstrata_types_SettingOverride),
C6(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Arc<String>),
C7(Tstrata_types_SettingId, u64),
C8(Tstrata_types_LedgerDelta),
C9(Tstrata_types_SummaryDelta),
}
#[derive(Clone)]
pub struct Tstrata_types_DeltaOp { pub v: Arc<__nm_Tstrata_types_DeltaOp> }

impl Tstrata_types_DeltaOp {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_types_DomainEvent {
pub f_0: Tstrata_types_TenantId,
pub f_1: u64,
pub f_2: Tstrata_types_StateRevision,
pub f_3: Tstrata_types_Timestamp,
pub f_4: Tstrata_types_Principal,
pub f_5: Arc<String>,
pub f_6: Tstrata_types_EventBody,
}

impl Tstrata_types_DomainEvent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_DomainEvent { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: 0u64, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_5: Arc::new(String::new()), f_6: Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(Arc::new(String::new()))) } } }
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
pub fn __nm_zero() -> Self { Tstrata_types_ErasedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_EventBody {
C0(Arc<String>),
C1(Tstrata_types_SchemaVersion, Arc<Vec<Arc<String>>>, u64),
C2(Tstrata_types_PrincipalId, Tstd_Set_a4e5261e),
C3(Tstrata_types_Record),
C4(Tstrata_types_Record, Tstrata_types_Record, Tstd_Option_ccceeea5),
C5(Tstrata_types_Record),
C6(Tstrata_types_WorkflowId, Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C7(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Arc<String>),
C8(Tstrata_types_LedgerAccountId, Tstrata_types_LedgerOwner, Tstrata_types_LedgerUnit, Tstrata_types_LedgerScope, Tstrata_types_LedgerAmount, Tstrata_types_LedgerAmount, Tstrata_types_LedgerAmount, u64, Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_EventBody { pub v: Arc<__nm_Tstrata_types_EventBody> }

impl Tstrata_types_EventBody {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(Arc::new(String::new()))) } }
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
C0(Arc<String>, Tstrata_types_PrincipalId),
C1(Arc<Vec<Tstrata_types_SchemaChange>>, Tstd_Option_5fb31810, Tstrata_types_ExistingData),
C2(Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C3(Tstrata_types_PrincipalId, Tstrata_types_RoleId, Tstrata_types_ObjectTypeId, Tstrata_types_Expr),
C4(Tstrata_types_PrincipalId, Tstrata_types_RoleId),
C5(Tstrata_types_TeamId, Arc<String>),
C6(Tstrata_types_TeamId, Tstrata_types_RoleId),
C7(Tstrata_types_TeamId, Tstrata_types_RoleId),
C8(Tstrata_types_TeamId, Tstrata_types_PrincipalId),
C9(Tstrata_types_TeamId, Tstrata_types_PrincipalId),
C10(Tstrata_types_InvitationId, Arc<String>, Tstd_Set_a4e5261e),
C11(Tstrata_types_InvitationId),
C12(Tstrata_types_InvitationId),
C13(Tstrata_types_ObjectTypeId, Tstd_Map_53439446),
C14(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, Tstd_Map_53439446, Tstd_Option_dc91a3d8),
C15(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, Tstd_Option_dc91a3d8),
C16(Tstrata_types_PrincipalId, Tstd_Option_e247e6e2, Tstd_Option_9c2dd50d, Arc<Vec<Tstrata_types_ObjectTypeId>>, Arc<Vec<Tstrata_types_InvitationId>>),
C17(Tstrata_types_SettingId, Tstrata_types_SettingLevel, Tstd_Option_55a4d743, Tstd_Option_c822ccc5, u64),
C18(Tstrata_types_TenantOperationId, Tstd_Map_7ba94ddd, Arc<String>),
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
pub fn __nm_zero() -> Self { Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(Arc::new(String::new()), Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_types_LedgerDefinitionRef { v: Arc::new(__nm_Tstrata_types_LedgerDefinitionRef::C0(Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(Tstrata_types_LedgerAccount { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) }, f_2: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_LedgerScope { f_0: Arc::new(String::new()) }, f_4: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Arc::new(Vec::new()), f_8: Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_LedgerLeg { f_0: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) })) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerPostingRequest {
pub f_0: Tstrata_types_LedgerOwner,
pub f_1: Tstrata_types_LedgerUnit,
pub f_2: Tstrata_types_LedgerAmount,
pub f_3: Arc<String>,
pub f_4: Arc<String>,
pub f_5: Tstd_Option_dc91a3d8,
pub f_6: Tstd_Option_19a690c6,
}

impl Tstrata_types_LedgerPostingRequest {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerPostingRequest { f_0: Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) })) }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::new(String::new()), f_4: Arc::new(String::new()), f_5: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_6: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerPostingResult {
pub f_0: Tstrata_types_LedgerEntry,
pub f_1: Tstrata_types_LedgerBalance,
pub f_2: u8,
}

impl Tstrata_types_LedgerPostingResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::new(String::new()), f_4: Arc::new(String::new()), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_types_LedgerTransaction {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
pub f_3: Tstd_Option_1e1b3699,
pub f_4: Arc<Vec<Tstrata_types_LedgerLeg>>,
}

impl Tstrata_types_LedgerTransaction {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_LedgerTransaction { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Output {
C0,
C1(Tstrata_types_SchemaVersion),
C2,
C3(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, u64),
C4(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId),
C5(Arc<Vec<Tstrata_types_ErasedRecord>>, u8, Arc<Vec<Tstrata_types_TeamId>>, Arc<Vec<Tstrata_types_InvitationId>>, Arc<Vec<Arc<String>>>, u8, Tstd_Option_e247e6e2, Tstd_Option_9c2dd50d),
C6(u64, u8, Tstd_Option_9c2dd50d),
C7(Tstrata_types_SettingId, u64),
C8(Tstrata_types_TenantOperationId, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Tstrata_types_LedgerEntry>>),
C9(Arc<Vec<Tstrata_types_LedgerPostingResult>>),
C10(Tstrata_types_ObjectTypeId, Arc<Vec<Tstrata_types_RecordId>>, Arc<Vec<Arc<String>>>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0debdeea { pub v: Arc<__nm_Tstrata_types_Result_0debdeea> }

impl Tstrata_types_Result_0debdeea {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_0f72eef0 {
C0(Tstd_Tuple2_b7ab344a),
C1(Tstd_Tuple2_9d685bf5),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0f72eef0 { pub v: Arc<__nm_Tstrata_types_Result_0f72eef0> }

impl Tstrata_types_Result_0f72eef0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(Tstd_Tuple2_b7ab344a { f_0: Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) }, f_1: Arc::new(Vec::new()) })) } }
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_11cfdfbe { pub v: Arc<__nm_Tstrata_types_Result_11cfdfbe> }

impl Tstrata_types_Result_11cfdfbe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, Tstd_Map_43abfc77 { f_0: Arc::new(Vec::new()) })) })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(Tstd_Tuple2_09a90051 { f_0: Tstrata_types_State { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) }, f_2: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_335fe3b6 {
C0(Tstd_Map_43abfc77),
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_51e0da99 { pub v: Arc<__nm_Tstrata_types_Result_51e0da99> }

impl Tstrata_types_Result_51e0da99 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5281cd8e {
C0(Tstrata_types_Shape),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5281cd8e { pub v: Arc<__nm_Tstrata_types_Result_5281cd8e> }

impl Tstrata_types_Result_5281cd8e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5a91c367 {
C0(Arc<Vec<Tstrata_types_AggregateDef>>),
C1(Arc<String>),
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
C1(Arc<String>),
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cc5ebdc6 { pub v: Arc<__nm_Tstrata_types_Result_cc5ebdc6> }

impl Tstrata_types_Result_cc5ebdc6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(Tstrata_types_ViewDef { f_0: Tstrata_types_ViewId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Tstd_Map_fbadeb07 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_db3949fc {
C0(Tstd_Map_24ea284f),
C1(Arc<String>),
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e536e12a { pub v: Arc<__nm_Tstrata_types_Result_e536e12a> }

impl Tstrata_types_Result_e536e12a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e830d00b {
C0(Arc<String>),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e830d00b { pub v: Arc<__nm_Tstrata_types_Result_e830d00b> }

impl Tstrata_types_Result_e830d00b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_ed3f608f {
C0(Arc<Vec<Tstrata_types_Check>>),
C1(Tstd_Tuple2_9d685bf5),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_ed3f608f { pub v: Arc<__nm_Tstrata_types_Result_ed3f608f> }

impl Tstrata_types_Result_ed3f608f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_ef75d7ff {
C0(Tstrata_types_ViewSection),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_ef75d7ff { pub v: Arc<__nm_Tstrata_types_Result_ef75d7ff> }

impl Tstrata_types_Result_ef75d7ff {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(Tstrata_types_ViewSection { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstd_Map_be31dcb4 { f_0: Arc::new(Vec::new()) }, f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: 0u8, f_5: Tstd_Option_b8b0810d { v: Arc::new(__nm_Tstd_Option_b8b0810d::C0) }, f_6: Tstd_Option_cc8dbedf { v: Arc::new(__nm_Tstd_Option_cc8dbedf::C0) }, f_7: Tstd_Option_6e9b9f74 { v: Arc::new(__nm_Tstd_Option_6e9b9f74::C0) } })) } }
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fda84735 { pub v: Arc<__nm_Tstrata_types_Result_fda84735> }

impl Tstrata_types_Result_fda84735 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(Tstrata_types_FieldId { f_0: Arc::new(String::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_SchemaChange {
C0(Tstrata_types_ObjectTypeId, Arc<String>),
C1(Tstrata_types_ObjectTypeId, Tstrata_types_FieldDef),
C2(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Arc<String>, Tstrata_types_ObjectTypeId, Tstrata_types_OnDelete, u8),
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
C47(Arc<String>),
C48(Tstrata_types_InstalledProduct),
C49(Tstrata_types_ProductId),
C50(Tstrata_types_ObjectTypeId, Arc<Vec<Tstrata_types_FieldId>>),
C51(Tstrata_types_ObjectTypeId),
C52(Tstrata_types_ObjectTypeId),
C53(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldId),
C54(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldId, Tstrata_types_FieldId),
C55(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_FieldType, Tstrata_types_Expr, Tstrata_types_Expr, Tstd_Option_b2614e51),
C56(Arc<String>, Tstrata_types_UiElement),
C57(Arc<String>),
C58(Tstrata_types_HoldRule),
C59(Tstrata_types_HoldRuleId),
C60(Tstrata_types_SeparationDef),
C61(Tstrata_types_SeparationId),
}
#[derive(Clone)]
pub struct Tstrata_types_SchemaChange { pub v: Arc<__nm_Tstrata_types_SchemaChange> }

impl Tstrata_types_SchemaChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, Arc::new(String::new()))) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) } }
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
pub f_0: Arc<String>,
pub f_1: Tstrata_types_SchemaVersion,
pub f_2: Tstrata_types_SummaryChange,
}

impl Tstrata_types_SummaryDelta {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_SummaryDelta { f_0: Arc::new(String::new()), f_1: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_2: Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(Arc::new(Vec::new()))) } } }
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
pub fn __nm_zero() -> Self { Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
}

pub fn k_std_Map_eq_05ba824a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a2: Tstd_Map_ce0fae1e, mut a3: Tstd_Map_ce0fae1e) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_f8850f8a| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>);
t_0 = k_std_Tuple2_eq_0db55953(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_c8d9d262_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Map_eq_5e9d33d7_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a2: Tstd_Map_fbadeb07, mut a3: Tstd_Map_fbadeb07) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>);
t_0 = k_std_Tuple2_eq_646a374d(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_c45a5769_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Map_eq_839ff9e1(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { k_std_Map_eq_839ff9e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>) };
}

pub fn k_std_Map_eq_839ff9e1_l_0(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { k_std_Map_eq_839ff9e1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>) };
}

pub fn k_std_Map_eq_839ff9e1_l_1(mut cp_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> {
return { let __c0 = a0; let __c1 = cp_8; let __c2 = cp_9; (Arc::new(move |_a0: Tstd_Map_be31dcb4| -> u8 { k_std_Map_eq_839ff9e1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>) };
}

pub fn k_std_Map_eq_839ff9e1_l_2(mut cp_3: Tstd_Map_be31dcb4, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Map_be31dcb4) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>);
t_5 = k_std_Tuple2_eq_d4a99ebc(cp_4);
t_7 = (&*(t_5))(cp_6);
return k_std_eq_array_532b1203_u(t_7, cp_3.f_0, a0.f_0);
}

pub fn k_std_Map_eq_839ff9e1_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a2: Tstd_Map_be31dcb4, mut a3: Tstd_Map_be31dcb4) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>);
t_0 = k_std_Tuple2_eq_d4a99ebc(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_532b1203_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Map_eq_a4c56ef8_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a2: Tstd_Map_43abfc77, mut a3: Tstd_Map_43abfc77) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>);
t_0 = k_std_Tuple2_eq_9b8f303c(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_5db3ea26_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Map_eq_d74e52a4_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a2: Tstd_Map_24ea284f, mut a3: Tstd_Map_24ea284f) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>>);
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>);
t_0 = k_std_Tuple2_eq_8a424fd8(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_6c6d6652_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Map_eq_f462f580(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> { k_std_Map_eq_f462f580_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>>) };
}

pub fn k_std_Map_eq_f462f580_l_0(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> { k_std_Map_eq_f462f580_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>) };
}

pub fn k_std_Map_eq_f462f580_l_1(mut cp_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> {
return { let __c0 = a0; let __c1 = cp_8; let __c2 = cp_9; (Arc::new(move |_a0: Tstd_Map_cca7c101| -> u8 { k_std_Map_eq_f462f580_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>) };
}

pub fn k_std_Map_eq_f462f580_l_2(mut cp_3: Tstd_Map_cca7c101, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Map_cca7c101) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_5e3756a3| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>);
t_5 = k_std_Tuple2_eq_32c5998d(cp_4);
t_7 = (&*(t_5))(cp_6);
return k_std_eq_array_04abae75_u(t_7, cp_3.f_0, a0.f_0);
}

pub fn k_std_Map_eq_f8869516(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> { k_std_Map_eq_f8869516_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>>) };
}

pub fn k_std_Map_eq_f8869516_l_0(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> { k_std_Map_eq_f8869516_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>) };
}

pub fn k_std_Map_eq_f8869516_l_1(mut cp_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> {
return { let __c0 = a0; let __c1 = cp_8; let __c2 = cp_9; (Arc::new(move |_a0: Tstd_Map_55f0dfeb| -> u8 { k_std_Map_eq_f8869516_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>) };
}

pub fn k_std_Map_eq_f8869516_l_2(mut cp_3: Tstd_Map_55f0dfeb, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_6: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Map_55f0dfeb) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_00fe6f7c| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>);
t_5 = k_std_Tuple2_eq_57be95c7(cp_4);
t_7 = (&*(t_5))(cp_6);
return k_std_eq_array_85ea1722_u(t_7, cp_3.f_0, a0.f_0);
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
r_16 = k_std_Option_cmp_28b4aa03_u_k9c75786a();
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = k_std_Option_cmp_28b4aa03_u_k1917d7d8();
} else {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_14 = k_std_Option_cmp_28b4aa03_u_kc0ef3559();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_13 = k_std_Option_cmp_28b4aa03_u_kc0ef3559();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_9 = __f0;
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_12 = k_std_Option_cmp_28b4aa03_u_k9c75786a();
}
__nm_Tstd_Ordering::C1 => {
r_12 = k_std_Option_cmp_28b4aa03_u_kc0ef3559();
}
__nm_Tstd_Ordering::C2 => {
r_12 = k_std_Option_cmp_28b4aa03_u_k1917d7d8();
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
r_16 = k_std_Option_cmp_8319e5e9_u_k9db436a4();
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = k_std_Option_cmp_8319e5e9_u_k13884bda();
} else {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_14 = k_std_Option_cmp_8319e5e9_u_kea36151b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_13 = k_std_Option_cmp_8319e5e9_u_kea36151b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_9 = __f0;
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_12 = k_std_Option_cmp_8319e5e9_u_k9db436a4();
}
__nm_Tstd_Ordering::C1 => {
r_12 = k_std_Option_cmp_8319e5e9_u_kea36151b();
}
__nm_Tstd_Ordering::C2 => {
r_12 = k_std_Option_cmp_8319e5e9_u_k13884bda();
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
r_16 = k_std_Option_cmp_cacbf1ff_u_k2eef4a1b();
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = k_std_Option_cmp_cacbf1ff_u_k4ceb3f9a();
} else {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_14 = k_std_Option_cmp_cacbf1ff_u_k86310f5e();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_13 = k_std_Option_cmp_cacbf1ff_u_k86310f5e();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_9 = __f0;
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_12 = k_std_Option_cmp_cacbf1ff_u_k2eef4a1b();
}
__nm_Tstd_Ordering::C1 => {
r_12 = k_std_Option_cmp_cacbf1ff_u_k86310f5e();
}
__nm_Tstd_Ordering::C2 => {
r_12 = k_std_Option_cmp_cacbf1ff_u_k4ceb3f9a();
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
r_16 = k_std_Option_cmp_fa44039e_u_k59e18191();
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_15 = k_std_Option_cmp_fa44039e_u_k0319f915();
} else {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_14 = k_std_Option_cmp_fa44039e_u_k0c762984();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_13 = k_std_Option_cmp_fa44039e_u_k0c762984();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_9 = __f0;
t_10 = (&*(a0))(v_8);
t_11 = (&*(t_10))(v_9);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_12 = k_std_Option_cmp_fa44039e_u_k59e18191();
}
__nm_Tstd_Ordering::C1 => {
r_12 = k_std_Option_cmp_fa44039e_u_k0c762984();
}
__nm_Tstd_Ordering::C2 => {
r_12 = k_std_Option_cmp_fa44039e_u_k0319f915();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7689685b::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7689685b::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4754939d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4754939d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_8 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_8 = __f0;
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
return k_std_eq_array_efdb9331_u(a0, a1.f_0, a2.f_0);
}

pub fn k_std_Tuple2_cmp_04ec56b6(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { k_std_Tuple2_cmp_04ec56b6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_0(mut cp_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { k_std_Tuple2_cmp_04ec56b6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_1(mut cp_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_12; let __c2 = cp_13; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Ordering { k_std_Tuple2_cmp_04ec56b6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>) };
}

pub fn k_std_Tuple2_cmp_04ec56b6_l_2(mut cp_3: Tstd_Tuple2_8f02d251, mut cp_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Ordering {
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>);
let mut t_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>);
let mut t_9: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_11 = k_std_Tuple2_cmp_04ec56b6_kf63dbeab();
}
__nm_Tstd_Ordering::C1 => {
t_8 = (&*(cp_7))(cp_3.f_1);
t_9 = (&*(t_8))(a0.f_1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_10 = k_std_Tuple2_cmp_04ec56b6_kf63dbeab();
}
__nm_Tstd_Ordering::C1 => {
r_10 = k_std_Tuple2_cmp_04ec56b6_k9ebd76a1();
}
__nm_Tstd_Ordering::C2 => {
r_10 = k_std_Tuple2_cmp_04ec56b6_kf45352e9();
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
__nm_Tstd_Ordering::C2 => {
r_11 = k_std_Tuple2_cmp_04ec56b6_kf45352e9();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_std_Tuple2_cmp_5f72b2af(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { k_std_Tuple2_cmp_5f72b2af_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_0(mut cp_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { k_std_Tuple2_cmp_5f72b2af_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_1(mut cp_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_13: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_12; let __c2 = cp_13; (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstd_Ordering { k_std_Tuple2_cmp_5f72b2af_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>) };
}

pub fn k_std_Tuple2_cmp_5f72b2af_l_2(mut cp_3: Tstd_Tuple2_da862ef4, mut cp_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut cp_7: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple2_da862ef4) -> Tstd_Ordering {
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>);
let mut t_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>);
let mut t_9: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_11 = k_std_Tuple2_cmp_5f72b2af_kbc6b7d5d();
}
__nm_Tstd_Ordering::C1 => {
t_8 = (&*(cp_7))(cp_3.f_1);
t_9 = (&*(t_8))(a0.f_1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_10 = k_std_Tuple2_cmp_5f72b2af_kbc6b7d5d();
}
__nm_Tstd_Ordering::C1 => {
r_10 = k_std_Tuple2_cmp_5f72b2af_kd5d5445b();
}
__nm_Tstd_Ordering::C2 => {
r_10 = k_std_Tuple2_cmp_5f72b2af_k3803c3ba();
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
__nm_Tstd_Ordering::C2 => {
r_11 = k_std_Tuple2_cmp_5f72b2af_k3803c3ba();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_std_Tuple2_eq_0db55953(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> { k_std_Tuple2_eq_0db55953_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_f8850f8a| -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> { k_std_Tuple2_eq_0db55953_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_f8850f8a) -> Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_f8850f8a| -> u8 { k_std_Tuple2_eq_0db55953_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>) };
}

pub fn k_std_Tuple2_eq_0db55953_l_2(mut cp_3: Tstd_Tuple2_f8850f8a, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_f8850f8a) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_32c5998d(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> { k_std_Tuple2_eq_32c5998d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_5e3756a3| -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> { k_std_Tuple2_eq_32c5998d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Tuple2_5e3756a3) -> Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_5e3756a3| -> u8 { k_std_Tuple2_eq_32c5998d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>) };
}

pub fn k_std_Tuple2_eq_32c5998d_l_2(mut cp_3: Tstd_Tuple2_5e3756a3, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>, mut a0: Tstd_Tuple2_5e3756a3) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RowMark) -> u8> = (Arc::new(|_p0: Tstrata_types_RowMark| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_57be95c7(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> { k_std_Tuple2_eq_57be95c7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_00fe6f7c| -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> { k_std_Tuple2_eq_57be95c7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Tuple2_00fe6f7c) -> Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_00fe6f7c| -> u8 { k_std_Tuple2_eq_57be95c7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>) };
}

pub fn k_std_Tuple2_eq_57be95c7_l_2(mut cp_3: Tstd_Tuple2_00fe6f7c, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>, mut a0: Tstd_Tuple2_00fe6f7c) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_646a374d(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> { k_std_Tuple2_eq_646a374d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> { k_std_Tuple2_eq_646a374d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a0: Tstd_Tuple2_12d38a66) -> Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> u8 { k_std_Tuple2_eq_646a374d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>) };
}

pub fn k_std_Tuple2_eq_646a374d_l_2(mut cp_3: Tstd_Tuple2_12d38a66, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>, mut a0: Tstd_Tuple2_12d38a66) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_7298701e_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>, mut a2: Tstd_Tuple2_33a57399, mut a3: Tstd_Tuple2_33a57399) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_Action) -> u8> = (Arc::new(|_p0: Tstrata_types_Action| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>);
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_Resource) -> u8> = (Arc::new(|_p0: Tstrata_types_Resource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> u8>);
let mut r_3: u8 = 0u8;
t_0 = (&*(a0))(a2.f_0);
t_1 = (&*(t_0))(a3.f_0);
if (t_1) != 0 {
t_2 = (&*(a1))(a2.f_1);
r_3 = (&*(t_2))(a3.f_1);
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_std_Tuple2_eq_8a424fd8(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> { k_std_Tuple2_eq_8a424fd8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> { k_std_Tuple2_eq_8a424fd8_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_1(mut cp_10: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a0: Tstd_Tuple2_f4f1e80d) -> Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_f4f1e80d| -> u8 { k_std_Tuple2_eq_8a424fd8_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>) };
}

pub fn k_std_Tuple2_eq_8a424fd8_l_2(mut cp_3: Tstd_Tuple2_f4f1e80d, mut cp_4: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>, mut a0: Tstd_Tuple2_f4f1e80d) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_StepName) -> u8> = (Arc::new(|_p0: Tstrata_types_StepName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_9b8f303c(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> { k_std_Tuple2_eq_9b8f303c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> { k_std_Tuple2_eq_9b8f303c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_1(mut cp_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_a2ca5eaf) -> Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> u8 { k_std_Tuple2_eq_9b8f303c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>) };
}

pub fn k_std_Tuple2_eq_9b8f303c_l_2(mut cp_3: Tstd_Tuple2_a2ca5eaf, mut cp_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>, mut a0: Tstd_Tuple2_a2ca5eaf) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple2_eq_d4a99ebc(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> { k_std_Tuple2_eq_d4a99ebc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> { k_std_Tuple2_eq_d4a99ebc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Tuple2_ee79482c) -> Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> u8 { k_std_Tuple2_eq_d4a99ebc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>) };
}

pub fn k_std_Tuple2_eq_d4a99ebc_l_2(mut cp_3: Tstd_Tuple2_ee79482c, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>, mut a0: Tstd_Tuple2_ee79482c) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_Tuple3_cmp_10996f90(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { k_std_Tuple3_cmp_10996f90_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>) };
}

pub fn k_std_Tuple3_cmp_10996f90_l_0(mut cp_22: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { k_std_Tuple3_cmp_10996f90_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>) };
}

pub fn k_std_Tuple3_cmp_10996f90_l_1(mut cp_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>, mut cp_21: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = a0; (Arc::new(move |_a0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { k_std_Tuple3_cmp_10996f90_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>) };
}

pub fn k_std_Tuple3_cmp_10996f90_l_2(mut cp_17: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>, mut cp_18: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut cp_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_17; let __c2 = cp_18; let __c3 = cp_19; (Arc::new(move |_a0: Tstd_Tuple3_5490c036| -> Tstd_Ordering { k_std_Tuple3_cmp_10996f90_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>) };
}

pub fn k_std_Tuple3_cmp_10996f90_l_3(mut cp_4: Tstd_Tuple3_5490c036, mut cp_5: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>, mut cp_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut cp_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a0: Tstd_Tuple3_5490c036) -> Tstd_Ordering {
let mut t_6: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>);
let mut t_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>);
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_6 = (&*(cp_5))(cp_4.f_0);
t_7 = (&*(t_6))(a0.f_0);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_16 = k_std_Tuple3_cmp_10996f90_k196200f8();
}
__nm_Tstd_Ordering::C1 => {
t_9 = (&*(cp_8))(cp_4.f_1);
t_10 = (&*(t_9))(a0.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_15 = k_std_Tuple3_cmp_10996f90_k196200f8();
}
__nm_Tstd_Ordering::C1 => {
t_12 = (&*(cp_11))(cp_4.f_2);
t_13 = (&*(t_12))(a0.f_2);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_14 = k_std_Tuple3_cmp_10996f90_k196200f8();
}
__nm_Tstd_Ordering::C1 => {
r_14 = k_std_Tuple3_cmp_10996f90_ka8f124e7();
}
__nm_Tstd_Ordering::C2 => {
r_14 = k_std_Tuple3_cmp_10996f90_kdcfd52b3();
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
__nm_Tstd_Ordering::C2 => {
r_15 = k_std_Tuple3_cmp_10996f90_kdcfd52b3();
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
__nm_Tstd_Ordering::C2 => {
r_16 = k_std_Tuple3_cmp_10996f90_kdcfd52b3();
}
_ => {
__nm_trap();
}
}
}
return r_16;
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

pub fn k_std_array_any_0985f0ca_u(mut a0: Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>, mut a1: Arc<Vec<Tstrata_types_EntityRef>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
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

pub fn k_std_array_any_354c1bc1_u(mut a0: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>, mut a1: Arc<Vec<Tstrata_types_ArgSource>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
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

pub fn k_std_array_any_69022441_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> u8>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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

pub fn k_std_array_any_8517e7e8_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>, mut a1: Arc<Vec<Tstrata_types_FieldDef>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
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

pub fn k_std_array_any_9f370724_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>, mut a1: Arc<Vec<Tstrata_types_WorkflowDef>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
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

pub fn k_std_array_any_b535d3c4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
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

pub fn k_std_array_any_c42d920b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>, mut a1: Arc<Vec<Tstrata_types_LedgerAccount>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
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

pub fn k_std_array_any_e06f10a6_u(mut a0: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>, mut a1: Arc<Vec<Tstrata_types_ScopedRole>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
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

pub fn k_std_array_bsearch_109eaa50_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a3: Arc<String>) -> Big {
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

pub fn k_std_array_bsearch_15d404b0_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId>, mut a2: Arc<Vec<Tstd_Tuple2_d585d050>>, mut a3: Tstrata_types_ViewId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_d4cafb12_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_1620ad59_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId>, mut a2: Arc<Vec<Tstd_Tuple2_05976207>>, mut a3: Tstrata_types_WorkflowId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_26fc242e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_1da9e355_u(mut a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036>, mut a2: Arc<Vec<Tstd_Tuple2_beea50e4>>, mut a3: Tstd_Tuple3_5490c036) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_939ce722_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_3ce6ae67_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName>, mut a2: Arc<Vec<Tstrata_types_StepName>>, mut a3: Tstrata_types_StepName) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9b0af18c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4819fccd_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a3: Arc<String>) -> Big {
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

pub fn k_std_array_bsearch_7aa2a58b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a3: Arc<String>) -> Big {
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

pub fn k_std_array_bsearch_9f1e1907_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a3: Arc<String>) -> Big {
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

pub fn k_std_array_bsearch_a9d66e9c_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>, mut a2: Arc<Vec<Tstrata_types_ProductId>>, mut a3: Tstrata_types_ProductId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_4b73a497_u(a0, a1, a2, a3, t_0, t_1);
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_49f3c07e_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_12d38a66>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_4b73a497_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>, mut a2: Arc<Vec<Tstrata_types_ProductId>>, mut a3: Tstrata_types_ProductId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_8: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstrata_types_ProductId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>);
let mut tcp_a2: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_7fef63ca_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_ee79482c>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_939ce722_u(mut a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036>, mut a2: Arc<Vec<Tstd_Tuple2_beea50e4>>, mut a3: Tstd_Tuple3_5490c036, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut t_8: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036> = (Arc::new(|_p0: Tstd_Tuple2_beea50e4| -> Tstd_Tuple3_5490c036 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_9b0af18c_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName>, mut a2: Arc<Vec<Tstrata_types_StepName>>, mut a3: Tstrata_types_StepName, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_8: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstrata_types_StepName { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName>);
let mut tcp_a2: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_d4cafb12_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId>, mut a2: Arc<Vec<Tstd_Tuple2_d585d050>>, mut a3: Tstrata_types_ViewId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut t_8: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId> = (Arc::new(|_p0: Tstd_Tuple2_d585d050| -> Tstrata_types_ViewId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_e0ab5e9e_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_8c469107>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_8c469107| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_bsearch_go_f9984ca7_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_f132b38e>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_f132b38e| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_std_array_concat_403d0817_u(mut a0: Arc<Vec<Tstrata_types_ProductId>>, mut a1: Arc<Vec<Tstrata_types_ProductId>>) -> Arc<Vec<Tstrata_types_ProductId>> {
let mut t_0: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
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

pub fn k_std_array_concat_82d616dd_u(mut a0: Arc<Vec<Tstrata_types_StepName>>, mut a1: Arc<Vec<Tstrata_types_StepName>>) -> Arc<Vec<Tstrata_types_StepName>> {
let mut t_0: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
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

pub fn k_std_array_concat_c5ef80f9_u(mut a0: Arc<Vec<Tstd_Tuple2_beea50e4>>, mut a1: Arc<Vec<Tstd_Tuple2_beea50e4>>) -> Arc<Vec<Tstd_Tuple2_beea50e4>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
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
t_0 = k_std_array_filter_006e2f36_u_ke666861a();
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

fn k_std_array_filter_006e2f36_u_ke666861a__nm_init() -> Arc<Vec<Tstrata_types_HeldOperation>> {
return Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}

pub fn k_std_array_filter_006e2f36_u_ke666861a() -> Arc<Vec<Tstrata_types_HeldOperation>> { __nm_konst(333899262692342395u64, "k_std_array_filter_006e2f36_u_ke666861a", k_std_array_filter_006e2f36_u_ke666861a__nm_init) }

pub fn k_std_array_filter_11bcb6ea_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_8f02d251>>) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_11bcb6ea_u_k177868e6();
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

fn k_std_array_filter_11bcb6ea_u_k177868e6__nm_init() -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}

pub fn k_std_array_filter_11bcb6ea_u_k177868e6() -> Arc<Vec<Tstd_Tuple2_8f02d251>> { __nm_konst(8519442949935568305u64, "k_std_array_filter_11bcb6ea_u_k177868e6", k_std_array_filter_11bcb6ea_u_k177868e6__nm_init) }

pub fn k_std_array_filter_2c14c909_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> u8>, mut a1: Arc<Vec<Tstrata_types_Action>>) -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_2c14c909_u_kda7056a3();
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

fn k_std_array_filter_2c14c909_u_kda7056a3__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
return Arc::new(Vec::<Tstrata_types_Action>::new());
}

pub fn k_std_array_filter_2c14c909_u_kda7056a3() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(9818675749753676415u64, "k_std_array_filter_2c14c909_u_kda7056a3", k_std_array_filter_2c14c909_u_kda7056a3__nm_init) }

pub fn k_std_array_filter_3150f626_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>, mut a1: Arc<Vec<Tstrata_types_ObjectTypeId>>) -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_3150f626_u_kfbe7480e();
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

fn k_std_array_filter_3150f626_u_kfbe7480e__nm_init() -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
return Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}

pub fn k_std_array_filter_3150f626_u_kfbe7480e() -> Arc<Vec<Tstrata_types_ObjectTypeId>> { __nm_konst(2244927171897417492u64, "k_std_array_filter_3150f626_u_kfbe7480e", k_std_array_filter_3150f626_u_kfbe7480e__nm_init) }

pub fn k_std_array_filter_3eb33eb5_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_e6fda874>>) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_3eb33eb5_u_k67b2554b();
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

fn k_std_array_filter_3eb33eb5_u_k67b2554b__nm_init() -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
return Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
}

pub fn k_std_array_filter_3eb33eb5_u_k67b2554b() -> Arc<Vec<Tstd_Tuple2_e6fda874>> { __nm_konst(4207685969895956936u64, "k_std_array_filter_3eb33eb5_u_k67b2554b", k_std_array_filter_3eb33eb5_u_k67b2554b__nm_init) }

pub fn k_std_array_filter_8eab7c17_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>) -> Arc<Vec<Tstrata_types_LedgerLimit>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_8eab7c17_u_k0a2be912();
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

fn k_std_array_filter_8eab7c17_u_k0a2be912__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_std_array_filter_8eab7c17_u_k0a2be912() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(7908026272566080614u64, "k_std_array_filter_8eab7c17_u_k0a2be912", k_std_array_filter_8eab7c17_u_k0a2be912__nm_init) }

pub fn k_std_array_filter_9aff1004_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>, mut a1: Arc<Vec<Tstrata_types_PolicyDef>>) -> Arc<Vec<Tstrata_types_PolicyDef>> {
let mut t_0: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_9aff1004_u_kaf1ede78();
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

fn k_std_array_filter_9aff1004_u_kaf1ede78__nm_init() -> Arc<Vec<Tstrata_types_PolicyDef>> {
return Arc::new(Vec::<Tstrata_types_PolicyDef>::new());
}

pub fn k_std_array_filter_9aff1004_u_kaf1ede78() -> Arc<Vec<Tstrata_types_PolicyDef>> { __nm_konst(11691307806752534627u64, "k_std_array_filter_9aff1004_u_kaf1ede78", k_std_array_filter_9aff1004_u_kaf1ede78__nm_init) }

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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_b1c4d4b8_u(t_3, t_7);
}

pub fn k_std_array_insert_at_325b1ad8_u(mut a0: Arc<Vec<Tstrata_types_ProductId>>, mut a1: Big, mut a2: Tstrata_types_ProductId) -> Arc<Vec<Tstrata_types_ProductId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_403d0817_u(t_3, t_7);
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_3d17393c_u(t_3, t_7);
}

pub fn k_std_array_insert_at_7139bd6d_u(mut a0: Arc<Vec<Tstd_Tuple2_beea50e4>>, mut a1: Big, mut a2: Tstd_Tuple2_beea50e4) -> Arc<Vec<Tstd_Tuple2_beea50e4>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_c5ef80f9_u(t_3, t_7);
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_1543ed0d_u(t_3, t_7);
}

pub fn k_std_array_insert_at_88cd0314_u(mut a0: Arc<Vec<Tstrata_types_PrincipalId>>, mut a1: Big, mut a2: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_PrincipalId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_14a561e9_u(t_3, t_7);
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_3408456f_u(t_3, t_7);
}

pub fn k_std_array_insert_at_eac5feda_u(mut a0: Arc<Vec<Tstrata_types_StepName>>, mut a1: Big, mut a2: Tstrata_types_StepName) -> Arc<Vec<Tstrata_types_StepName>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_82d616dd_u(t_3, t_7);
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut t_5: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut t_6: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut x_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>);
let mut t_26: Big = Big::default();
let mut t_27: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_28: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_42: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut r_43: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
let mut r_44: Tstd_Tuple2_799702c2 = Tstd_Tuple2_799702c2::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = k_std_array_merge_4a265121_u_k284a9889();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("std.array.merge");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = __nm_bofu((((t_6.f_1.len() as u64)) as u128));
x_12 = __nm_bsub(t_11, t_6.f_0.clone());
t_13 = __nm_ble(x_0.clone(), t_6.f_0.clone());
if (t_13) != 0 {
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_14, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_15 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_16 = { let mut __t = t_6.f_1; let __v = t_15; __nm_push("std.array.merge", &mut __t, __v); __t };
r_44 = Tstd_Tuple2_799702c2 { f_0: t_6.f_0, f_1: t_16 };
} else {
t_17 = __nm_ble(x_1.clone(), x_12.clone());
if (t_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_6.f_0.clone(), t_18);
t_20 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_22 = { let mut __t = t_6.f_1; let __v = t_21; __nm_push("std.array.merge", &mut __t, __v); __t };
r_43 = Tstd_Tuple2_799702c2 { f_0: t_19, f_1: t_22 };
} else {
t_23 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_23, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = a2[__nm_ix(((__nm_btos(x_12.clone())) as u64))].clone();
t_25 = (&*(a0.clone()))(t_24);
t_26 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_27 = a1[__nm_ix(((__nm_btos(t_6.f_0.clone())) as u64))].clone();
t_28 = (&*(t_25))(t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
t_29 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_29, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_31 = { let mut __t = t_6.f_1; let __v = t_30; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_799702c2 { f_0: t_6.f_0, f_1: t_31 };
}
__nm_Tstd_Ordering::C1 => {
t_32 = Big::S(1i64);
t_33 = __nm_badd(t_6.f_0.clone(), t_32);
t_34 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_35 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_36 = { let mut __t = t_6.f_1; let __v = t_35; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_799702c2 { f_0: t_33, f_1: t_36 };
}
__nm_Tstd_Ordering::C2 => {
t_37 = Big::S(1i64);
t_38 = __nm_badd(t_6.f_0.clone(), t_37);
t_39 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_41 = { let mut __t = t_6.f_1; let __v = t_40; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_799702c2 { f_0: t_38, f_1: t_41 };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
r_44 = r_43;
}
t_6 = r_44;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6.f_1;
}

fn k_std_array_merge_4a265121_u_k284a9889__nm_init() -> Tstd_Tuple2_799702c2 {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
return Tstd_Tuple2_799702c2 { f_0: t_0, f_1: t_1 };
}

pub fn k_std_array_merge_4a265121_u_k284a9889() -> Tstd_Tuple2_799702c2 { __nm_konst(4283230872869348930u64, "k_std_array_merge_4a265121_u_k284a9889", k_std_array_merge_4a265121_u_k284a9889__nm_init) }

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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.array.sort", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_3cd471a2_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_5e3756a3| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5e3756a3) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
}

pub fn k_std_eq_array_2a1b7027(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { k_std_eq_array_2a1b7027_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>) };
}

pub fn k_std_eq_array_2a1b7027_l_0(mut cp_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> {
return { let __c0 = a0; let __c1 = cp_21; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> u8 { k_std_eq_array_2a1b7027_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>) };
}

pub fn k_std_eq_array_2a1b7027_l_1(mut cp_2: Arc<Vec<Tstrata_types_FieldId>>, mut cp_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> u8 {
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_8: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_15: Big = Big::default();
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: u8 = 0u8;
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
if (t_8.f_0) != 0 {
t_14 = (&*(cp_13.clone()))(t_9);
t_15 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_8.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_16 = a0[__nm_ix(((__nm_btos(t_8.f_1.clone())) as u64))].clone();
r_17 = (&*(t_14))(t_16);
} else {
r_17 = 0u8;
}
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_8.f_1, t_18);
t_8 = Tstd_Tuple2_1cc43dc5 { f_0: r_17, f_1: t_19 };
t_10 = (t_10).wrapping_add(1u64);
}
r_20 = t_8.f_0;
} else {
r_20 = 0u8;
}
return r_20;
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
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_f4f1e80d| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f4f1e80d) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_00fe6f7c| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_00fe6f7c) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
}

pub fn k_std_eq_array_911c454d(mut a0: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> { k_std_eq_array_911c454d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>>) };
}

pub fn k_std_eq_array_911c454d_l_0(mut cp_21: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> {
return { let __c0 = a0; let __c1 = cp_21; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> u8 { k_std_eq_array_911c454d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>) };
}

pub fn k_std_eq_array_911c454d_l_1(mut cp_2: Arc<Vec<Tstrata_types_AggregateDef>>, mut cp_13: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> u8 {
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_8: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_14: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_15: Big = Big::default();
let mut t_16: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: u8 = 0u8;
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
if (t_8.f_0) != 0 {
t_14 = (&*(cp_13.clone()))(t_9);
t_15 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_8.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_16 = a0[__nm_ix(((__nm_btos(t_8.f_1.clone())) as u64))].clone();
r_17 = (&*(t_14))(t_16);
} else {
r_17 = 0u8;
}
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_8.f_1, t_18);
t_8 = Tstd_Tuple2_1cc43dc5 { f_0: r_17, f_1: t_19 };
t_10 = (t_10).wrapping_add(1u64);
}
r_20 = t_8.f_0;
} else {
r_20 = 0u8;
}
return r_20;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_f8850f8a| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f8850f8a) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_RenditionDef = Tstrata_types_RenditionDef::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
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
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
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
if (t_5.f_0) != 0 {
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
}

pub fn k_std_fst_00d812ab(mut a0: Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationId {
return a0.f_0;
}

pub fn k_std_fst_04860d2c(mut a0: Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId {
return a0.f_0;
}

pub fn k_std_fst_0c8d0715(mut a0: Tstd_Tuple2_ee79482c) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_fst_125d7984(mut a0: Tstd_Tuple2_f132b38e) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_fst_1abccb8a(mut a0: Tstd_Tuple2_1a9a23c6) -> Tstrata_types_TeamId {
return a0.f_0;
}

pub fn k_std_fst_1c57d79a(mut a0: Tstd_Tuple2_e24709cc) -> Tstrata_types_ProductId {
return a0.f_0;
}

pub fn k_std_fst_2b8482ec(mut a0: Tstd_Tuple2_e0dbabe7) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_std_fst_33507e66(mut a0: Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId {
return a0.f_0;
}

pub fn k_std_fst_3ccc098b(mut a0: Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationId {
return a0.f_0;
}

pub fn k_std_fst_3e8b54df(mut a0: Tstd_Tuple2_05976207) -> Tstrata_types_WorkflowId {
return a0.f_0;
}

pub fn k_std_fst_3e96a3a9(mut a0: Tstd_Tuple2_6b78a7a0) -> Tstrata_types_LedgerUnit {
return a0.f_0;
}

pub fn k_std_fst_4c80fbf1(mut a0: Tstd_Tuple2_8c469107) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_fst_5cc22417(mut a0: Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintId {
return a0.f_0;
}

pub fn k_std_fst_608925c7(mut a0: Tstd_Tuple2_50e573b2) -> Tstrata_types_CapabilityName {
return a0.f_0;
}

pub fn k_std_fst_6290158f(mut a0: Tstd_Tuple2_f4f1e80d) -> Tstrata_types_StepName {
return a0.f_0;
}

pub fn k_std_fst_63fae1eb(mut a0: Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerId {
return a0.f_0;
}

pub fn k_std_fst_77ec9d6b(mut a0: Tstd_Tuple2_07461b06) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_std_fst_874918c6(mut a0: Tstd_Tuple2_ce2945c9) -> Tstrata_types_SettingId {
return a0.f_0;
}

pub fn k_std_fst_9a768b0e(mut a0: Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRuleId {
return a0.f_0;
}

pub fn k_std_fst_b716c1e0(mut a0: Tstd_Tuple2_2418c7fc) -> Tstrata_types_ConstraintId {
return a0.f_0;
}

pub fn k_std_fst_b82e2d71(mut a0: Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId {
return a0.f_0;
}

pub fn k_std_fst_dd6f7393(mut a0: Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperationId {
return a0.f_0;
}

pub fn k_std_fst_e2821bb1(mut a0: Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036 {
return a0.f_0;
}

pub fn k_std_fst_e868ce7d(mut a0: Tstd_Tuple2_44ac1e82) -> Tstrata_types_LedgerPoolName {
return a0.f_0;
}

pub fn k_std_fst_fd6c919e(mut a0: Tstd_Tuple2_88be949b) -> Tstrata_types_SeparationId {
return a0.f_0;
}

pub fn k_std_fst_fe1bcbf5(mut a0: Tstd_Tuple2_12d38a66) -> Arc<String> {
return a0.f_0;
}

fn k_std_map_empty_2954f082__nm_init() -> Tstd_Map_a25d6b91 {
return k_std_map_empty_2954f082_k196857d8();
}

pub fn k_std_map_empty_2954f082() -> Tstd_Map_a25d6b91 { __nm_konst(10579163429426552723u64, "k_std_map_empty_2954f082", k_std_map_empty_2954f082__nm_init) }

fn k_std_map_empty_2954f082_k196857d8__nm_init() -> Tstd_Map_a25d6b91 {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_54c62a41>::new());
return Tstd_Map_a25d6b91 { f_0: t_0 };
}

pub fn k_std_map_empty_2954f082_k196857d8() -> Tstd_Map_a25d6b91 { __nm_konst(13562682343220706241u64, "k_std_map_empty_2954f082_k196857d8", k_std_map_empty_2954f082_k196857d8__nm_init) }

fn k_std_map_empty_2c7b9743__nm_init() -> Tstd_Map_b34b1416 {
return k_std_map_empty_2c7b9743_k71e12cac();
}

pub fn k_std_map_empty_2c7b9743() -> Tstd_Map_b34b1416 { __nm_konst(6283283179608023092u64, "k_std_map_empty_2c7b9743", k_std_map_empty_2c7b9743__nm_init) }

fn k_std_map_empty_2c7b9743_k71e12cac__nm_init() -> Tstd_Map_b34b1416 {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_01560dd5>::new());
return Tstd_Map_b34b1416 { f_0: t_0 };
}

pub fn k_std_map_empty_2c7b9743_k71e12cac() -> Tstd_Map_b34b1416 { __nm_konst(11362806172303630751u64, "k_std_map_empty_2c7b9743_k71e12cac", k_std_map_empty_2c7b9743_k71e12cac__nm_init) }

fn k_std_map_empty_2f84ad61__nm_init() -> Tstd_Map_fbadeb07 {
return k_std_map_empty_2f84ad61_kdecafb71();
}

pub fn k_std_map_empty_2f84ad61() -> Tstd_Map_fbadeb07 { __nm_konst(16141659592737171771u64, "k_std_map_empty_2f84ad61", k_std_map_empty_2f84ad61__nm_init) }

fn k_std_map_empty_2f84ad61_kdecafb71__nm_init() -> Tstd_Map_fbadeb07 {
let mut t_0: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
return Tstd_Map_fbadeb07 { f_0: t_0 };
}

pub fn k_std_map_empty_2f84ad61_kdecafb71() -> Tstd_Map_fbadeb07 { __nm_konst(378283065101349889u64, "k_std_map_empty_2f84ad61_kdecafb71", k_std_map_empty_2f84ad61_kdecafb71__nm_init) }

fn k_std_map_empty_35cc26e1__nm_init() -> Tstd_Map_89c59361 {
return k_std_map_empty_35cc26e1_ka927d684();
}

pub fn k_std_map_empty_35cc26e1() -> Tstd_Map_89c59361 { __nm_konst(3941723868221268174u64, "k_std_map_empty_35cc26e1", k_std_map_empty_35cc26e1__nm_init) }

fn k_std_map_empty_35cc26e1_ka927d684__nm_init() -> Tstd_Map_89c59361 {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
return Tstd_Map_89c59361 { f_0: t_0 };
}

pub fn k_std_map_empty_35cc26e1_ka927d684() -> Tstd_Map_89c59361 { __nm_konst(2052838578859204062u64, "k_std_map_empty_35cc26e1_ka927d684", k_std_map_empty_35cc26e1_ka927d684__nm_init) }

fn k_std_map_empty_40674507__nm_init() -> Tstd_Map_4319e4a8 {
return k_std_map_empty_40674507_kabceeab0();
}

pub fn k_std_map_empty_40674507() -> Tstd_Map_4319e4a8 { __nm_konst(4761745922001174350u64, "k_std_map_empty_40674507", k_std_map_empty_40674507__nm_init) }

fn k_std_map_empty_40674507_kabceeab0__nm_init() -> Tstd_Map_4319e4a8 {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_91c38160>::new());
return Tstd_Map_4319e4a8 { f_0: t_0 };
}

pub fn k_std_map_empty_40674507_kabceeab0() -> Tstd_Map_4319e4a8 { __nm_konst(38582549378700639u64, "k_std_map_empty_40674507_kabceeab0", k_std_map_empty_40674507_kabceeab0__nm_init) }

fn k_std_map_empty_440c0bca__nm_init() -> Tstd_Map_2cf67cf9 {
return k_std_map_empty_440c0bca_kdc2e6839();
}

pub fn k_std_map_empty_440c0bca() -> Tstd_Map_2cf67cf9 { __nm_konst(18161842714986294499u64, "k_std_map_empty_440c0bca", k_std_map_empty_440c0bca__nm_init) }

fn k_std_map_empty_440c0bca_kdc2e6839__nm_init() -> Tstd_Map_2cf67cf9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_d585d050>::new());
return Tstd_Map_2cf67cf9 { f_0: t_0 };
}

pub fn k_std_map_empty_440c0bca_kdc2e6839() -> Tstd_Map_2cf67cf9 { __nm_konst(2509676119351751586u64, "k_std_map_empty_440c0bca_kdc2e6839", k_std_map_empty_440c0bca_kdc2e6839__nm_init) }

fn k_std_map_empty_4af37d18__nm_init() -> Tstd_Map_53439446 {
return k_std_map_empty_4af37d18_k333182f6();
}

pub fn k_std_map_empty_4af37d18() -> Tstd_Map_53439446 { __nm_konst(15827110238351245123u64, "k_std_map_empty_4af37d18", k_std_map_empty_4af37d18__nm_init) }

fn k_std_map_empty_4af37d18_k333182f6__nm_init() -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
return Tstd_Map_53439446 { f_0: t_0 };
}

pub fn k_std_map_empty_4af37d18_k333182f6() -> Tstd_Map_53439446 { __nm_konst(14891439545366117364u64, "k_std_map_empty_4af37d18_k333182f6", k_std_map_empty_4af37d18_k333182f6__nm_init) }

fn k_std_map_empty_4b941242__nm_init() -> Tstd_Map_d57eb5a3 {
return k_std_map_empty_4b941242_k64209372();
}

pub fn k_std_map_empty_4b941242() -> Tstd_Map_d57eb5a3 { __nm_konst(2672498502740534774u64, "k_std_map_empty_4b941242", k_std_map_empty_4b941242__nm_init) }

fn k_std_map_empty_4b941242_k64209372__nm_init() -> Tstd_Map_d57eb5a3 {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_243d0800>::new());
return Tstd_Map_d57eb5a3 { f_0: t_0 };
}

pub fn k_std_map_empty_4b941242_k64209372() -> Tstd_Map_d57eb5a3 { __nm_konst(16445881359706797669u64, "k_std_map_empty_4b941242_k64209372", k_std_map_empty_4b941242_k64209372__nm_init) }

fn k_std_map_empty_4fdcabe6__nm_init() -> Tstd_Map_1df81b76 {
return k_std_map_empty_4fdcabe6_kaa10bc49();
}

pub fn k_std_map_empty_4fdcabe6() -> Tstd_Map_1df81b76 { __nm_konst(15562729694839188649u64, "k_std_map_empty_4fdcabe6", k_std_map_empty_4fdcabe6__nm_init) }

fn k_std_map_empty_4fdcabe6_kaa10bc49__nm_init() -> Tstd_Map_1df81b76 {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
return Tstd_Map_1df81b76 { f_0: t_0 };
}

pub fn k_std_map_empty_4fdcabe6_kaa10bc49() -> Tstd_Map_1df81b76 { __nm_konst(7926580268492959422u64, "k_std_map_empty_4fdcabe6_kaa10bc49", k_std_map_empty_4fdcabe6_kaa10bc49__nm_init) }

fn k_std_map_empty_51f5c724__nm_init() -> Tstd_Map_918c0c4a {
return k_std_map_empty_51f5c724_k11ac2deb();
}

pub fn k_std_map_empty_51f5c724() -> Tstd_Map_918c0c4a { __nm_konst(4514191766023156379u64, "k_std_map_empty_51f5c724", k_std_map_empty_51f5c724__nm_init) }

fn k_std_map_empty_51f5c724_k11ac2deb__nm_init() -> Tstd_Map_918c0c4a {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_6b78a7a0>::new());
return Tstd_Map_918c0c4a { f_0: t_0 };
}

pub fn k_std_map_empty_51f5c724_k11ac2deb() -> Tstd_Map_918c0c4a { __nm_konst(17529362187671739705u64, "k_std_map_empty_51f5c724_k11ac2deb", k_std_map_empty_51f5c724_k11ac2deb__nm_init) }

fn k_std_map_empty_6209f230__nm_init() -> Tstd_Map_59763ed2 {
return k_std_map_empty_6209f230_k4663cd54();
}

pub fn k_std_map_empty_6209f230() -> Tstd_Map_59763ed2 { __nm_konst(17421632729034436785u64, "k_std_map_empty_6209f230", k_std_map_empty_6209f230__nm_init) }

fn k_std_map_empty_6209f230_k4663cd54__nm_init() -> Tstd_Map_59763ed2 {
let mut t_0: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_cf495002>::new());
return Tstd_Map_59763ed2 { f_0: t_0 };
}

pub fn k_std_map_empty_6209f230_k4663cd54() -> Tstd_Map_59763ed2 { __nm_konst(16202707989858646921u64, "k_std_map_empty_6209f230_k4663cd54", k_std_map_empty_6209f230_k4663cd54__nm_init) }

fn k_std_map_empty_635fc13a__nm_init() -> Tstd_Map_83000ed9 {
return k_std_map_empty_635fc13a_kb184d214();
}

pub fn k_std_map_empty_635fc13a() -> Tstd_Map_83000ed9 { __nm_konst(16003290225654914342u64, "k_std_map_empty_635fc13a", k_std_map_empty_635fc13a__nm_init) }

fn k_std_map_empty_635fc13a_kb184d214__nm_init() -> Tstd_Map_83000ed9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_81d8a9a3>::new());
return Tstd_Map_83000ed9 { f_0: t_0 };
}

pub fn k_std_map_empty_635fc13a_kb184d214() -> Tstd_Map_83000ed9 { __nm_konst(10387788875786922674u64, "k_std_map_empty_635fc13a_kb184d214", k_std_map_empty_635fc13a_kb184d214__nm_init) }

fn k_std_map_empty_6e5998d2__nm_init() -> Tstd_Map_2d8a65c3 {
return k_std_map_empty_6e5998d2_k78c278d9();
}

pub fn k_std_map_empty_6e5998d2() -> Tstd_Map_2d8a65c3 { __nm_konst(14461350367597826188u64, "k_std_map_empty_6e5998d2", k_std_map_empty_6e5998d2__nm_init) }

fn k_std_map_empty_6e5998d2_k78c278d9__nm_init() -> Tstd_Map_2d8a65c3 {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
return Tstd_Map_2d8a65c3 { f_0: t_0 };
}

pub fn k_std_map_empty_6e5998d2_k78c278d9() -> Tstd_Map_2d8a65c3 { __nm_konst(3174561074708809833u64, "k_std_map_empty_6e5998d2_k78c278d9", k_std_map_empty_6e5998d2_k78c278d9__nm_init) }

fn k_std_map_empty_6e9bd860__nm_init() -> Tstd_Map_3ac76d80 {
return k_std_map_empty_6e9bd860_k81c1614f();
}

pub fn k_std_map_empty_6e9bd860() -> Tstd_Map_3ac76d80 { __nm_konst(16890678964525267828u64, "k_std_map_empty_6e9bd860", k_std_map_empty_6e9bd860__nm_init) }

fn k_std_map_empty_6e9bd860_k81c1614f__nm_init() -> Tstd_Map_3ac76d80 {
let mut t_0: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_beea50e4>::new());
return Tstd_Map_3ac76d80 { f_0: t_0 };
}

pub fn k_std_map_empty_6e9bd860_k81c1614f() -> Tstd_Map_3ac76d80 { __nm_konst(15405542652086357474u64, "k_std_map_empty_6e9bd860_k81c1614f", k_std_map_empty_6e9bd860_k81c1614f__nm_init) }

fn k_std_map_empty_709d5aea__nm_init() -> Tstd_Map_32c06dab {
return k_std_map_empty_709d5aea_kd0d132f8();
}

pub fn k_std_map_empty_709d5aea() -> Tstd_Map_32c06dab { __nm_konst(5005469783062617321u64, "k_std_map_empty_709d5aea", k_std_map_empty_709d5aea__nm_init) }

fn k_std_map_empty_709d5aea_kd0d132f8__nm_init() -> Tstd_Map_32c06dab {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
return Tstd_Map_32c06dab { f_0: t_0 };
}

pub fn k_std_map_empty_709d5aea_kd0d132f8() -> Tstd_Map_32c06dab { __nm_konst(5983918244484513489u64, "k_std_map_empty_709d5aea_kd0d132f8", k_std_map_empty_709d5aea_kd0d132f8__nm_init) }

fn k_std_map_empty_74140bed__nm_init() -> Tstd_Map_0cc11342 {
return k_std_map_empty_74140bed_k70b8088f();
}

pub fn k_std_map_empty_74140bed() -> Tstd_Map_0cc11342 { __nm_konst(16552882739809487490u64, "k_std_map_empty_74140bed", k_std_map_empty_74140bed__nm_init) }

fn k_std_map_empty_74140bed_k70b8088f__nm_init() -> Tstd_Map_0cc11342 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_2418c7fc>::new());
return Tstd_Map_0cc11342 { f_0: t_0 };
}

pub fn k_std_map_empty_74140bed_k70b8088f() -> Tstd_Map_0cc11342 { __nm_konst(15045099898303165178u64, "k_std_map_empty_74140bed_k70b8088f", k_std_map_empty_74140bed_k70b8088f__nm_init) }

fn k_std_map_empty_80467b7b__nm_init() -> Tstd_Map_19741f96 {
return k_std_map_empty_80467b7b_k1abc59b0();
}

pub fn k_std_map_empty_80467b7b() -> Tstd_Map_19741f96 { __nm_konst(1349987749738990375u64, "k_std_map_empty_80467b7b", k_std_map_empty_80467b7b__nm_init) }

fn k_std_map_empty_80467b7b_k1abc59b0__nm_init() -> Tstd_Map_19741f96 {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_44ac1e82>::new());
return Tstd_Map_19741f96 { f_0: t_0 };
}

pub fn k_std_map_empty_80467b7b_k1abc59b0() -> Tstd_Map_19741f96 { __nm_konst(17428104359368296803u64, "k_std_map_empty_80467b7b_k1abc59b0", k_std_map_empty_80467b7b_k1abc59b0__nm_init) }

fn k_std_map_empty_8547e1e9__nm_init() -> Tstd_Map_59c400e5 {
return k_std_map_empty_8547e1e9_k6348640d();
}

pub fn k_std_map_empty_8547e1e9() -> Tstd_Map_59c400e5 { __nm_konst(9365321027407361759u64, "k_std_map_empty_8547e1e9", k_std_map_empty_8547e1e9__nm_init) }

fn k_std_map_empty_8547e1e9_k6348640d__nm_init() -> Tstd_Map_59c400e5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8c5ecf16>::new());
return Tstd_Map_59c400e5 { f_0: t_0 };
}

pub fn k_std_map_empty_8547e1e9_k6348640d() -> Tstd_Map_59c400e5 { __nm_konst(6348282941450729928u64, "k_std_map_empty_8547e1e9_k6348640d", k_std_map_empty_8547e1e9_k6348640d__nm_init) }

fn k_std_map_empty_91e5b045__nm_init() -> Tstd_Map_31574068 {
return k_std_map_empty_91e5b045_kbc5cb0e7();
}

pub fn k_std_map_empty_91e5b045() -> Tstd_Map_31574068 { __nm_konst(4500862602044608849u64, "k_std_map_empty_91e5b045", k_std_map_empty_91e5b045__nm_init) }

fn k_std_map_empty_91e5b045_kbc5cb0e7__nm_init() -> Tstd_Map_31574068 {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_d72919e0>::new());
return Tstd_Map_31574068 { f_0: t_0 };
}

pub fn k_std_map_empty_91e5b045_kbc5cb0e7() -> Tstd_Map_31574068 { __nm_konst(17370434844337482228u64, "k_std_map_empty_91e5b045_kbc5cb0e7", k_std_map_empty_91e5b045_kbc5cb0e7__nm_init) }

fn k_std_map_empty_a1d39b7e__nm_init() -> Tstd_Map_c09b7cca {
return k_std_map_empty_a1d39b7e_k6d7ea42e();
}

pub fn k_std_map_empty_a1d39b7e() -> Tstd_Map_c09b7cca { __nm_konst(9727063784327121117u64, "k_std_map_empty_a1d39b7e", k_std_map_empty_a1d39b7e__nm_init) }

fn k_std_map_empty_a1d39b7e_k6d7ea42e__nm_init() -> Tstd_Map_c09b7cca {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a242547d>::new());
return Tstd_Map_c09b7cca { f_0: t_0 };
}

pub fn k_std_map_empty_a1d39b7e_k6d7ea42e() -> Tstd_Map_c09b7cca { __nm_konst(2589460063014154657u64, "k_std_map_empty_a1d39b7e_k6d7ea42e", k_std_map_empty_a1d39b7e_k6d7ea42e__nm_init) }

fn k_std_map_empty_a2c469c7__nm_init() -> Tstd_Map_ca3cda9c {
return k_std_map_empty_a2c469c7_k9458420e();
}

pub fn k_std_map_empty_a2c469c7() -> Tstd_Map_ca3cda9c { __nm_konst(16591839263320968419u64, "k_std_map_empty_a2c469c7", k_std_map_empty_a2c469c7__nm_init) }

fn k_std_map_empty_a2c469c7_k9458420e__nm_init() -> Tstd_Map_ca3cda9c {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_ce2945c9>::new());
return Tstd_Map_ca3cda9c { f_0: t_0 };
}

pub fn k_std_map_empty_a2c469c7_k9458420e() -> Tstd_Map_ca3cda9c { __nm_konst(12498519378085858682u64, "k_std_map_empty_a2c469c7_k9458420e", k_std_map_empty_a2c469c7_k9458420e__nm_init) }

fn k_std_map_empty_ab6a9b92__nm_init() -> Tstd_Map_c971934e {
return k_std_map_empty_ab6a9b92_kb71b94b7();
}

pub fn k_std_map_empty_ab6a9b92() -> Tstd_Map_c971934e { __nm_konst(2766423721760368312u64, "k_std_map_empty_ab6a9b92", k_std_map_empty_ab6a9b92__nm_init) }

fn k_std_map_empty_ab6a9b92_kb71b94b7__nm_init() -> Tstd_Map_c971934e {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_05976207>::new());
return Tstd_Map_c971934e { f_0: t_0 };
}

pub fn k_std_map_empty_ab6a9b92_kb71b94b7() -> Tstd_Map_c971934e { __nm_konst(8887916806103805756u64, "k_std_map_empty_ab6a9b92_kb71b94b7", k_std_map_empty_ab6a9b92_kb71b94b7__nm_init) }

fn k_std_map_empty_b421d5ee__nm_init() -> Tstd_Map_074347ad {
return k_std_map_empty_b421d5ee_kd6151b8f();
}

pub fn k_std_map_empty_b421d5ee() -> Tstd_Map_074347ad { __nm_konst(2447797181558901169u64, "k_std_map_empty_b421d5ee", k_std_map_empty_b421d5ee__nm_init) }

fn k_std_map_empty_b421d5ee_kd6151b8f__nm_init() -> Tstd_Map_074347ad {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8c469107>::new());
return Tstd_Map_074347ad { f_0: t_0 };
}

pub fn k_std_map_empty_b421d5ee_kd6151b8f() -> Tstd_Map_074347ad { __nm_konst(9610575246460968430u64, "k_std_map_empty_b421d5ee_kd6151b8f", k_std_map_empty_b421d5ee_kd6151b8f__nm_init) }

fn k_std_map_empty_bfe20ba6__nm_init() -> Tstd_Map_6067714f {
return k_std_map_empty_bfe20ba6_ka57af6ad();
}

pub fn k_std_map_empty_bfe20ba6() -> Tstd_Map_6067714f { __nm_konst(12545754043809319439u64, "k_std_map_empty_bfe20ba6", k_std_map_empty_bfe20ba6__nm_init) }

fn k_std_map_empty_bfe20ba6_ka57af6ad__nm_init() -> Tstd_Map_6067714f {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
return Tstd_Map_6067714f { f_0: t_0 };
}

pub fn k_std_map_empty_bfe20ba6_ka57af6ad() -> Tstd_Map_6067714f { __nm_konst(17530562270021600379u64, "k_std_map_empty_bfe20ba6_ka57af6ad", k_std_map_empty_bfe20ba6_ka57af6ad__nm_init) }

fn k_std_map_empty_c595c352__nm_init() -> Tstd_Map_d4f4b733 {
return k_std_map_empty_c595c352_k5d3bfbb1();
}

pub fn k_std_map_empty_c595c352() -> Tstd_Map_d4f4b733 { __nm_konst(539417756249874516u64, "k_std_map_empty_c595c352", k_std_map_empty_c595c352__nm_init) }

fn k_std_map_empty_c595c352_k5d3bfbb1__nm_init() -> Tstd_Map_d4f4b733 {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_50e573b2>::new());
return Tstd_Map_d4f4b733 { f_0: t_0 };
}

pub fn k_std_map_empty_c595c352_k5d3bfbb1() -> Tstd_Map_d4f4b733 { __nm_konst(10281543620569580345u64, "k_std_map_empty_c595c352_k5d3bfbb1", k_std_map_empty_c595c352_k5d3bfbb1__nm_init) }

fn k_std_map_empty_d25071cb__nm_init() -> Tstd_Map_43abfc77 {
return k_std_map_empty_d25071cb_kc5bba94d();
}

pub fn k_std_map_empty_d25071cb() -> Tstd_Map_43abfc77 { __nm_konst(1047952212237816535u64, "k_std_map_empty_d25071cb", k_std_map_empty_d25071cb__nm_init) }

fn k_std_map_empty_d25071cb_kc5bba94d__nm_init() -> Tstd_Map_43abfc77 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
return Tstd_Map_43abfc77 { f_0: t_0 };
}

pub fn k_std_map_empty_d25071cb_kc5bba94d() -> Tstd_Map_43abfc77 { __nm_konst(7940099478371395683u64, "k_std_map_empty_d25071cb_kc5bba94d", k_std_map_empty_d25071cb_kc5bba94d__nm_init) }

fn k_std_map_empty_de481d65__nm_init() -> Tstd_Map_19a9c94d {
return k_std_map_empty_de481d65_kbb94797d();
}

pub fn k_std_map_empty_de481d65() -> Tstd_Map_19a9c94d { __nm_konst(3560719202409009089u64, "k_std_map_empty_de481d65", k_std_map_empty_de481d65__nm_init) }

fn k_std_map_empty_de481d65_kbb94797d__nm_init() -> Tstd_Map_19a9c94d {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
return Tstd_Map_19a9c94d { f_0: t_0 };
}

pub fn k_std_map_empty_de481d65_kbb94797d() -> Tstd_Map_19a9c94d { __nm_konst(6547033506160699341u64, "k_std_map_empty_de481d65_kbb94797d", k_std_map_empty_de481d65_kbb94797d__nm_init) }

fn k_std_map_empty_e2f99e6f__nm_init() -> Tstd_Map_8000f1a8 {
return k_std_map_empty_e2f99e6f_k597d8c8b();
}

pub fn k_std_map_empty_e2f99e6f() -> Tstd_Map_8000f1a8 { __nm_konst(8024597027164388295u64, "k_std_map_empty_e2f99e6f", k_std_map_empty_e2f99e6f__nm_init) }

fn k_std_map_empty_e2f99e6f_k597d8c8b__nm_init() -> Tstd_Map_8000f1a8 {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_bb2985d5>::new());
return Tstd_Map_8000f1a8 { f_0: t_0 };
}

pub fn k_std_map_empty_e2f99e6f_k597d8c8b() -> Tstd_Map_8000f1a8 { __nm_konst(15266834502439314223u64, "k_std_map_empty_e2f99e6f_k597d8c8b", k_std_map_empty_e2f99e6f_k597d8c8b__nm_init) }

fn k_std_map_empty_e79d73a8__nm_init() -> Tstd_Map_f76c967d {
return k_std_map_empty_e79d73a8_k9455102d();
}

pub fn k_std_map_empty_e79d73a8() -> Tstd_Map_f76c967d { __nm_konst(14415223646020741982u64, "k_std_map_empty_e79d73a8", k_std_map_empty_e79d73a8__nm_init) }

fn k_std_map_empty_e79d73a8_k9455102d__nm_init() -> Tstd_Map_f76c967d {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_88be949b>::new());
return Tstd_Map_f76c967d { f_0: t_0 };
}

pub fn k_std_map_empty_e79d73a8_k9455102d() -> Tstd_Map_f76c967d { __nm_konst(7854118112929981472u64, "k_std_map_empty_e79d73a8_k9455102d", k_std_map_empty_e79d73a8_k9455102d__nm_init) }

fn k_std_map_empty_f80e6202__nm_init() -> Tstd_Map_876041ad {
return k_std_map_empty_f80e6202_k017c9f5b();
}

pub fn k_std_map_empty_f80e6202() -> Tstd_Map_876041ad { __nm_konst(13097449462892936559u64, "k_std_map_empty_f80e6202", k_std_map_empty_f80e6202__nm_init) }

fn k_std_map_empty_f80e6202_k017c9f5b__nm_init() -> Tstd_Map_876041ad {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e24709cc>::new());
return Tstd_Map_876041ad { f_0: t_0 };
}

pub fn k_std_map_empty_f80e6202_k017c9f5b() -> Tstd_Map_876041ad { __nm_konst(12988917775569178301u64, "k_std_map_empty_f80e6202_k017c9f5b", k_std_map_empty_f80e6202_k017c9f5b__nm_init) }

pub fn k_std_map_entries_00560616(mut a0: Tstd_Map_b6eb4a85) -> Arc<Vec<Tstd_Tuple2_36398dd8>> {
return a0.f_0;
}

pub fn k_std_map_entries_1310d60f(mut a0: Tstd_Map_c971934e) -> Arc<Vec<Tstd_Tuple2_05976207>> {
return a0.f_0;
}

pub fn k_std_map_entries_1d1ceaac(mut a0: Tstd_Map_be31dcb4) -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
return a0.f_0;
}

pub fn k_std_map_entries_220faf6d(mut a0: Tstd_Map_6a04d885) -> Arc<Vec<Tstd_Tuple2_ca22d448>> {
return a0.f_0;
}

pub fn k_std_map_entries_26f318e7(mut a0: Tstd_Map_d57eb5a3) -> Arc<Vec<Tstd_Tuple2_243d0800>> {
return a0.f_0;
}

pub fn k_std_map_entries_2fe3e1f8(mut a0: Tstd_Map_b34b1416) -> Arc<Vec<Tstd_Tuple2_01560dd5>> {
return a0.f_0;
}

pub fn k_std_map_entries_34121954(mut a0: Tstd_Map_24ea284f) -> Arc<Vec<Tstd_Tuple2_f4f1e80d>> {
return a0.f_0;
}

pub fn k_std_map_entries_3eabed40(mut a0: Tstd_Map_918c0c4a) -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
return a0.f_0;
}

pub fn k_std_map_entries_4149ab7c(mut a0: Tstd_Map_ce0fae1e) -> Arc<Vec<Tstd_Tuple2_f8850f8a>> {
return a0.f_0;
}

pub fn k_std_map_entries_45c2102e(mut a0: Tstd_Map_55f0dfeb) -> Arc<Vec<Tstd_Tuple2_00fe6f7c>> {
return a0.f_0;
}

pub fn k_std_map_entries_54e8a46d(mut a0: Tstd_Map_2cf67cf9) -> Arc<Vec<Tstd_Tuple2_d585d050>> {
return a0.f_0;
}

pub fn k_std_map_entries_72a575c4(mut a0: Tstd_Map_43abfc77) -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
return a0.f_0;
}

pub fn k_std_map_entries_7e78d808(mut a0: Tstd_Map_3ac76d80) -> Arc<Vec<Tstd_Tuple2_beea50e4>> {
return a0.f_0;
}

pub fn k_std_map_entries_7e9dbede(mut a0: Tstd_Map_89c59361) -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
return a0.f_0;
}

pub fn k_std_map_entries_8e3646ce(mut a0: Tstd_Map_1df81b76) -> Arc<Vec<Tstd_Tuple2_e6fda874>> {
return a0.f_0;
}

pub fn k_std_map_entries_8f7f0b54(mut a0: Tstd_Map_d4f4b733) -> Arc<Vec<Tstd_Tuple2_50e573b2>> {
return a0.f_0;
}

pub fn k_std_map_entries_9d6fd27b(mut a0: Tstd_Map_cca7c101) -> Arc<Vec<Tstd_Tuple2_5e3756a3>> {
return a0.f_0;
}

pub fn k_std_map_entries_a313cfc4(mut a0: Tstd_Map_f76c967d) -> Arc<Vec<Tstd_Tuple2_88be949b>> {
return a0.f_0;
}

pub fn k_std_map_entries_a45aadf9(mut a0: Tstd_Map_59763ed2) -> Arc<Vec<Tstd_Tuple2_cf495002>> {
return a0.f_0;
}

pub fn k_std_map_entries_b0fbc41a(mut a0: Tstd_Map_0cc11342) -> Arc<Vec<Tstd_Tuple2_2418c7fc>> {
return a0.f_0;
}

pub fn k_std_map_entries_b3d51411(mut a0: Tstd_Map_19a9c94d) -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
return a0.f_0;
}

pub fn k_std_map_entries_c50de35e(mut a0: Tstd_Map_6067714f) -> Arc<Vec<Tstd_Tuple2_07461b06>> {
return a0.f_0;
}

pub fn k_std_map_entries_c6eef0b2(mut a0: Tstd_Map_074347ad) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
return a0.f_0;
}

pub fn k_std_map_entries_d55b8157(mut a0: Tstd_Map_ba2d27d0) -> Arc<Vec<Tstd_Tuple2_b2b1ccab>> {
return a0.f_0;
}

pub fn k_std_map_entries_df1ad85a(mut a0: Tstd_Map_a25d6b91) -> Arc<Vec<Tstd_Tuple2_54c62a41>> {
return a0.f_0;
}

pub fn k_std_map_entries_e2bdb017(mut a0: Tstd_Map_19741f96) -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
return a0.f_0;
}

pub fn k_std_map_entries_eae4229a(mut a0: Tstd_Map_876041ad) -> Arc<Vec<Tstd_Tuple2_e24709cc>> {
return a0.f_0;
}

pub fn k_std_map_entries_f6179a58(mut a0: Tstd_Map_ca3cda9c) -> Arc<Vec<Tstd_Tuple2_ce2945c9>> {
return a0.f_0;
}

pub fn k_std_map_get_074f7c47_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_ca3cda9c, mut a2: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut r_6: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = k_std_map_search_cba6696d_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_f6179a58(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_074f7c47_u_k8b16b0dc();
}
return r_6;
}

fn k_std_map_get_074f7c47_u_k8b16b0dc__nm_init() -> Tstd_Option_81423e43 {
return Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}

pub fn k_std_map_get_074f7c47_u_k8b16b0dc() -> Tstd_Option_81423e43 { __nm_konst(7287148141933646289u64, "k_std_map_get_074f7c47_u_k8b16b0dc", k_std_map_get_074f7c47_u_k8b16b0dc__nm_init) }

pub fn k_std_map_get_086d788b_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4319e4a8, mut a2: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut r_6: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
x_0 = k_std_map_search_5a5a9471_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b25383ff(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_086d788b_u_kf1b81104();
}
return r_6;
}

fn k_std_map_get_086d788b_u_kf1b81104__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_std_map_get_086d788b_u_kf1b81104() -> Tstd_Option_113152d7 { __nm_konst(13073818478594008521u64, "k_std_map_get_086d788b_u_kf1b81104", k_std_map_get_086d788b_u_kf1b81104__nm_init) }

pub fn k_std_map_get_09e8d271_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Tstd_Map_a25d6b91, mut a2: Tstrata_types_TriggerId) -> Tstd_Option_39bada3f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut r_6: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
x_0 = k_std_map_search_148571da_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_df1ad85a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_09e8d271_u_k48bc985a();
}
return r_6;
}

fn k_std_map_get_09e8d271_u_k48bc985a__nm_init() -> Tstd_Option_39bada3f {
return Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}

pub fn k_std_map_get_09e8d271_u_k48bc985a() -> Tstd_Option_39bada3f { __nm_konst(15716176930098465385u64, "k_std_map_get_09e8d271_u_k48bc985a", k_std_map_get_09e8d271_u_k48bc985a__nm_init) }

pub fn k_std_map_get_16f7a146_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>, mut a1: Tstd_Map_190c4ff7, mut a2: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_1a9a23c6 = Tstd_Tuple2_1a9a23c6::__nm_zero();
let mut r_6: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
x_0 = k_std_map_search_90f161d5_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_97213535(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_16f7a146_u_k74d2cf8c();
}
return r_6;
}

fn k_std_map_get_16f7a146_u_k74d2cf8c__nm_init() -> Tstd_Option_f234e490 {
return Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}

pub fn k_std_map_get_16f7a146_u_k74d2cf8c() -> Tstd_Option_f234e490 { __nm_konst(4170537506570390111u64, "k_std_map_get_16f7a146_u_k74d2cf8c", k_std_map_get_16f7a146_u_k74d2cf8c__nm_init) }

fn k_std_map_get_23246807_u_k6f7c5c05__nm_init() -> Tstd_Option_f1785a97 {
return Tstd_Option_f1785a97 { v: Arc::new(__nm_Tstd_Option_f1785a97::C0) };
}

pub fn k_std_map_get_23246807_u_k6f7c5c05() -> Tstd_Option_f1785a97 { __nm_konst(10510498981774079853u64, "k_std_map_get_23246807_u_k6f7c5c05", k_std_map_get_23246807_u_k6f7c5c05__nm_init) }

pub fn k_std_map_get_45faa19e_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Tstd_Map_918c0c4a, mut a2: Tstrata_types_LedgerUnit) -> Tstd_Option_b2aeaf5b {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut r_6: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
x_0 = k_std_map_search_f9dcecbb_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3eabed40(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_b2aeaf5b { v: Arc::new(__nm_Tstd_Option_b2aeaf5b::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_45faa19e_u_k1cbed2bf();
}
return r_6;
}

fn k_std_map_get_45faa19e_u_k1cbed2bf__nm_init() -> Tstd_Option_b2aeaf5b {
return Tstd_Option_b2aeaf5b { v: Arc::new(__nm_Tstd_Option_b2aeaf5b::C0) };
}

pub fn k_std_map_get_45faa19e_u_k1cbed2bf() -> Tstd_Option_b2aeaf5b { __nm_konst(9081852907341221846u64, "k_std_map_get_45faa19e_u_k1cbed2bf", k_std_map_get_45faa19e_u_k1cbed2bf__nm_init) }

pub fn k_std_map_get_6b3d96d6_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1df81b76, mut a2: Tstrata_types_HeldOperationId) -> Tstd_Option_e85340a8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut r_6: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
x_0 = k_std_map_search_96ce4988_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_8e3646ce(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_6b3d96d6_u_kb58bd3ba();
}
return r_6;
}

fn k_std_map_get_6b3d96d6_u_kb58bd3ba__nm_init() -> Tstd_Option_e85340a8 {
return Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) };
}

pub fn k_std_map_get_6b3d96d6_u_kb58bd3ba() -> Tstd_Option_e85340a8 { __nm_konst(9095553189060961792u64, "k_std_map_get_6b3d96d6_u_kb58bd3ba", k_std_map_get_6b3d96d6_u_kb58bd3ba__nm_init) }

pub fn k_std_map_get_6fda1a24_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_59763ed2, mut a2: Tstrata_types_ConstraintId) -> Tstd_Option_67697896 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_cf495002>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_cf495002 = Tstd_Tuple2_cf495002::__nm_zero();
let mut r_6: Tstd_Option_67697896 = Tstd_Option_67697896::__nm_zero();
x_0 = k_std_map_search_01f78d7c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_a45aadf9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_67697896 { v: Arc::new(__nm_Tstd_Option_67697896::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_6fda1a24_u_kb395dbc8();
}
return r_6;
}

fn k_std_map_get_6fda1a24_u_kb395dbc8__nm_init() -> Tstd_Option_67697896 {
return Tstd_Option_67697896 { v: Arc::new(__nm_Tstd_Option_67697896::C0) };
}

pub fn k_std_map_get_6fda1a24_u_kb395dbc8() -> Tstd_Option_67697896 { __nm_konst(15802990160060395871u64, "k_std_map_get_6fda1a24_u_kb395dbc8", k_std_map_get_6fda1a24_u_kb395dbc8__nm_init) }

pub fn k_std_map_get_9b4ae5b4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Tstd_Map_19741f96, mut a2: Tstrata_types_LedgerPoolName) -> Tstd_Option_3b4505b3 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut r_6: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
x_0 = k_std_map_search_bf31497d_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_e2bdb017(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_3b4505b3 { v: Arc::new(__nm_Tstd_Option_3b4505b3::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_9b4ae5b4_u_kaa56591b();
}
return r_6;
}

fn k_std_map_get_9b4ae5b4_u_kaa56591b__nm_init() -> Tstd_Option_3b4505b3 {
return Tstd_Option_3b4505b3 { v: Arc::new(__nm_Tstd_Option_3b4505b3::C0) };
}

pub fn k_std_map_get_9b4ae5b4_u_kaa56591b() -> Tstd_Option_3b4505b3 { __nm_konst(3530263967105068268u64, "k_std_map_get_9b4ae5b4_u_kaa56591b", k_std_map_get_9b4ae5b4_u_kaa56591b__nm_init) }

pub fn k_std_map_get_a13c5efa_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Map_876041ad, mut a2: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut r_6: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
x_0 = k_std_map_search_4965aa4c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_eae4229a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_a13c5efa_u_k2dc051d2();
}
return r_6;
}

fn k_std_map_get_a13c5efa_u_k2dc051d2__nm_init() -> Tstd_Option_a250239d {
return Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}

pub fn k_std_map_get_a13c5efa_u_k2dc051d2() -> Tstd_Option_a250239d { __nm_konst(18128469108836302635u64, "k_std_map_get_a13c5efa_u_k2dc051d2", k_std_map_get_a13c5efa_u_k2dc051d2__nm_init) }

pub fn k_std_map_get_ab55f9eb_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<String>) -> Tstd_Option_52fe7aae {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut r_6: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
x_0 = k_std_map_search_f5fa43d9_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_c42aab45(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_52fe7aae { v: Arc::new(__nm_Tstd_Option_52fe7aae::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_ab55f9eb_u_ke1d71b45();
}
return r_6;
}

fn k_std_map_get_ab55f9eb_u_ke1d71b45__nm_init() -> Tstd_Option_52fe7aae {
return Tstd_Option_52fe7aae { v: Arc::new(__nm_Tstd_Option_52fe7aae::C0) };
}

pub fn k_std_map_get_ab55f9eb_u_ke1d71b45() -> Tstd_Option_52fe7aae { __nm_konst(14427100515463901395u64, "k_std_map_get_ab55f9eb_u_ke1d71b45", k_std_map_get_ab55f9eb_u_ke1d71b45__nm_init) }

pub fn k_std_map_get_da988c1c_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2cf67cf9, mut a2: Tstrata_types_ViewId) -> Tstd_Option_7596ef2f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut r_6: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
x_0 = k_std_map_search_006802c6_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_54e8a46d(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_7596ef2f { v: Arc::new(__nm_Tstd_Option_7596ef2f::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_da988c1c_u_kfe0b0419();
}
return r_6;
}

fn k_std_map_get_da988c1c_u_kfe0b0419__nm_init() -> Tstd_Option_7596ef2f {
return Tstd_Option_7596ef2f { v: Arc::new(__nm_Tstd_Option_7596ef2f::C0) };
}

pub fn k_std_map_get_da988c1c_u_kfe0b0419() -> Tstd_Option_7596ef2f { __nm_konst(12105924380667227700u64, "k_std_map_get_da988c1c_u_kfe0b0419", k_std_map_get_da988c1c_u_kfe0b0419__nm_init) }

pub fn k_std_map_get_ef65bc55_u(mut a0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>, mut a1: Tstd_Map_0cc11342, mut a2: Tstrata_types_ConstraintId) -> Tstd_Option_6ec737ea {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_2418c7fc = Tstd_Tuple2_2418c7fc::__nm_zero();
let mut r_6: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
x_0 = k_std_map_search_5fd5e822_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b0fbc41a(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_ef65bc55_u_k0b761ce6();
}
return r_6;
}

fn k_std_map_get_ef65bc55_u_k0b761ce6__nm_init() -> Tstd_Option_6ec737ea {
return Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) };
}

pub fn k_std_map_get_ef65bc55_u_k0b761ce6() -> Tstd_Option_6ec737ea { __nm_konst(18137830088696599072u64, "k_std_map_get_ef65bc55_u_k0b761ce6", k_std_map_get_ef65bc55_u_k0b761ce6__nm_init) }

pub fn k_std_map_get_or_5107f015_u(mut a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>, mut a1: Tstd_Map_3ac76d80, mut a2: Tstd_Tuple3_5490c036, mut a3: Big) -> Big {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut r_6: Big = Big::default();
x_0 = k_std_map_search_21a18c04_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_7e78d808(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get_or", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = t_5.f_1;
} else {
r_6 = a3;
}
return r_6;
}

pub fn k_std_map_has_03842140_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Tstd_Map_24ea284f, mut a2: Tstrata_types_StepName) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_35deb4b6_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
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

pub fn k_std_map_has_31559845_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<String>) -> u8 {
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

pub fn k_std_map_has_e04d1dcc_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<String>) -> u8 {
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

pub fn k_std_map_insert_0cec6db1_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<String>, mut a3: Tstrata_types_TokenDecl) -> Tstd_Map_19a9c94d {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_0e6b8331_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<String>, mut a3: Tstrata_types_ViewSection) -> Tstd_Map_fbadeb07 {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_4e160822_u(mut a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>, mut a1: Tstd_Map_3ac76d80, mut a2: Tstd_Tuple3_5490c036, mut a3: Big) -> Tstd_Map_3ac76d80 {
let mut x_0: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_7e78d808(a1.clone());
x_1 = k_std_map_search_21a18c04_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_beea50e4 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_beea50e4 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_7139bd6d_u(x_0, t_8, t_9);
}
return Tstd_Map_3ac76d80 { f_0: r_10 };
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_6f72ce72_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Arc<String>, mut a3: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_7d730fc7_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_be31dcb4, mut a2: Arc<String>, mut a3: Tstrata_types_ArgSource) -> Tstd_Map_be31dcb4 {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_bf87ebe7_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<String>, mut a3: Tstrata_types_UiElement) -> Tstd_Map_074347ad {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_keys_3954ef05(mut a0: Tstd_Map_43abfc77) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_a2ca5eaf| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>);
let mut t_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_72a575c4(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_a2ca5eaf| -> Tstrata_types_FieldId { k_std_fst_33507e66(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a2ca5eaf) -> Tstrata_types_FieldId>) };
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

pub fn k_std_map_keys_ba6a3fde(mut a0: Tstd_Map_d57eb5a3) -> Arc<Vec<Tstrata_types_RoleId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId> = (Arc::new(|_p0: Tstd_Tuple2_243d0800| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>);
let mut t_2: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_26f318e7(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_243d0800| -> Tstrata_types_RoleId { k_std_fst_b82e2d71(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_243d0800) -> Tstrata_types_RoleId>) };
t_2 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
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
t_1 = k_std_map_insert_db10e161_u(a0.clone(), t_1, t_2.f_0, t_2.f_1);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_of_entries_6cbb4cd3_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_0a298ea2>>) -> Tstd_Map_32c06dab {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_2: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_empty_709d5aea();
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
t_1 = k_std_map_insert_26864234_u(a0.clone(), t_1, t_2.f_0, t_2.f_1);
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
t_1 = k_std_map_insert_391452eb_u(a0.clone(), t_1, t_2.f_0, t_2.f_1);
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

pub fn k_std_map_remove_7860ebb6_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<String>) -> Tstd_Map_074347ad {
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

pub fn k_std_map_remove_9e7d5083_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<String>) -> Tstd_Map_19a9c94d {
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

pub fn k_std_map_search_006802c6_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a1: Tstd_Map_2cf67cf9, mut a2: Tstrata_types_ViewId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId> = (Arc::new(|_p0: Tstd_Tuple2_d585d050| -> Tstrata_types_ViewId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_d585d050| -> Tstrata_types_ViewId { k_std_fst_04860d2c(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d585d050) -> Tstrata_types_ViewId>) };
t_1 = k_std_map_entries_54e8a46d(a1);
return k_std_array_bsearch_15d404b0_u(a0, t_0, t_1, a2);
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

pub fn k_std_map_search_0bde55d5_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_be31dcb4, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> Arc<String> { k_std_fst_0c8d0715(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Arc<String>>) };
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

pub fn k_std_map_search_10015d1a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_19a9c94d, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_f132b38e| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_f132b38e| -> Arc<String> { k_std_fst_125d7984(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Arc<String>>) };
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

pub fn k_std_map_search_21a18c04_u(mut a0: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>, mut a1: Tstd_Map_3ac76d80, mut a2: Tstd_Tuple3_5490c036) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036> = (Arc::new(|_p0: Tstd_Tuple2_beea50e4| -> Tstd_Tuple3_5490c036 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036>);
let mut t_1: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_beea50e4| -> Tstd_Tuple3_5490c036 { k_std_fst_e2821bb1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_beea50e4) -> Tstd_Tuple3_5490c036>) };
t_1 = k_std_map_entries_7e78d808(a1);
return k_std_array_bsearch_1da9e355_u(a0, t_0, t_1, a2);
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

pub fn k_std_map_search_b2fb716a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_074347ad, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_8c469107| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8c469107| -> Arc<String> { k_std_fst_4c80fbf1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8c469107) -> Arc<String>>) };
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

pub fn k_std_map_search_f5fa43d9_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_fbadeb07, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_12d38a66| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_12d38a66| -> Arc<String> { k_std_fst_fe1bcbf5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_12d38a66) -> Arc<String>>) };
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

pub fn k_std_map_size_009a48ad(mut a0: Tstd_Map_8000f1a8) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_f3fd00aa(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_130262b0(mut a0: Tstd_Map_d4f4b733) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_8f7f0b54(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_25989d45(mut a0: Tstd_Map_19741f96) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_e2bdb017(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_335da5fe(mut a0: Tstd_Map_ca3cda9c) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_f6179a58(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_3a1e7d04(mut a0: Tstd_Map_19a9c94d) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b3d51411(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_4db867b1(mut a0: Tstd_Map_074347ad) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_c6eef0b2(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_5f135411(mut a0: Tstd_Map_f76c967d) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_a313cfc4(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_859c9dce(mut a0: Tstd_Map_b34b1416) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_2fe3e1f8(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_8631b0f4(mut a0: Tstd_Map_918c0c4a) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_3eabed40(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_8d6fbd6d(mut a0: Tstd_Map_a25d6b91) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_df1ad85a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_a1607198(mut a0: Tstd_Map_24ea284f) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_34121954(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_acf2da74(mut a0: Tstd_Map_6067714f) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_c50de35e(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_af0dfc35(mut a0: Tstd_Map_2d8a65c3) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_1ebcd521(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_aff80e60(mut a0: Tstd_Map_876041ad) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_eae4229a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_b371c417(mut a0: Tstd_Map_31574068) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_36f3a1b3(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_bda0d391(mut a0: Tstd_Map_0cc11342) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_2418c7fc>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b0fbc41a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_c3eb92cc(mut a0: Tstd_Map_89c59361) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_7e9dbede(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_cb0e5958(mut a0: Tstd_Map_4319e4a8) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_b25383ff(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_d50f4068(mut a0: Tstd_Map_32c06dab) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_c5154c12(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_dbaeead2(mut a0: Tstd_Map_83000ed9) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_0d6dd72b(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_size_fe54ebdb(mut a0: Tstd_Map_c09b7cca) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_07ada26e(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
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

pub fn k_std_map_values_0d00efc3(mut a0: Tstd_Map_6a04d885) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstrata_types_LedgerAccount> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstrata_types_LedgerAccount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstrata_types_LedgerAccount>);
let mut t_2: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_220faf6d(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstrata_types_LedgerAccount { k_std_snd_7686d0e3(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstrata_types_LedgerAccount>) };
t_2 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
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

pub fn k_std_map_values_991a66a1(mut a0: Tstd_Map_ba2d27d0) -> Arc<Vec<Tstrata_types_InvitationDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b2b1ccab>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationDef> = (Arc::new(|_p0: Tstd_Tuple2_b2b1ccab| -> Tstrata_types_InvitationDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationDef>);
let mut t_2: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_d55b8157(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_b2b1ccab| -> Tstrata_types_InvitationDef { k_std_snd_4cdf9981(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_InvitationDef>::new());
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

pub fn k_std_map_values_9b75d126(mut a0: Tstd_Map_876041ad) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_InstalledProduct> = (Arc::new(|_p0: Tstd_Tuple2_e24709cc| -> Tstrata_types_InstalledProduct { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_InstalledProduct>);
let mut t_2: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_eae4229a(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_e24709cc| -> Tstrata_types_InstalledProduct { k_std_snd_b1a9b974(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e24709cc) -> Tstrata_types_InstalledProduct>) };
t_2 = Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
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

pub fn k_std_map_values_9d67bb69(mut a0: Tstd_Map_be31dcb4) -> Arc<Vec<Tstrata_types_ArgSource>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Tstrata_types_ArgSource> = (Arc::new(|_p0: Tstd_Tuple2_ee79482c| -> Tstrata_types_ArgSource { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Tstrata_types_ArgSource>);
let mut t_2: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_1d1ceaac(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_ee79482c| -> Tstrata_types_ArgSource { k_std_snd_ee5519b3(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ee79482c) -> Tstrata_types_ArgSource>) };
t_2 = Arc::new(Vec::<Tstrata_types_ArgSource>::new());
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

pub fn k_std_map_values_bea09c15(mut a0: Tstd_Map_4319e4a8) -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationDef> = (Arc::new(|_p0: Tstd_Tuple2_91c38160| -> Tstrata_types_TenantOperationDef { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationDef>);
let mut t_2: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_b25383ff(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_91c38160| -> Tstrata_types_TenantOperationDef { k_std_snd_fef9136f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationDef>) };
t_2 = Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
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
return a0.f_0;
}

pub fn k_std_set_elements_5042d8cf(mut a0: Tstd_Set_1f9950f9) -> Arc<Vec<Tstrata_types_StepName>> {
return a0.f_0;
}

pub fn k_std_set_elements_9ac1a3bf(mut a0: Tstd_Set_25cfe336) -> Arc<Vec<Tstrata_types_ProductId>> {
return a0.f_0;
}

pub fn k_std_set_elements_e635f88a(mut a0: Tstd_Set_bdc8c710) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return a0.f_0;
}

pub fn k_std_set_elements_f70c683a(mut a0: Tstd_Set_be3942e6) -> Arc<Vec<Tstrata_types_SettingLevel>> {
return a0.f_0;
}

fn k_std_set_empty_3e935d9a__nm_init() -> Tstd_Set_bdc8c710 {
return k_std_set_empty_3e935d9a_kf6edcc91();
}

pub fn k_std_set_empty_3e935d9a() -> Tstd_Set_bdc8c710 { __nm_konst(14100348218302112983u64, "k_std_set_empty_3e935d9a", k_std_set_empty_3e935d9a__nm_init) }

fn k_std_set_empty_3e935d9a_kf6edcc91__nm_init() -> Tstd_Set_bdc8c710 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
return Tstd_Set_bdc8c710 { f_0: t_0 };
}

pub fn k_std_set_empty_3e935d9a_kf6edcc91() -> Tstd_Set_bdc8c710 { __nm_konst(6707078805820591327u64, "k_std_set_empty_3e935d9a_kf6edcc91", k_std_set_empty_3e935d9a_kf6edcc91__nm_init) }

fn k_std_set_empty_c03e4919__nm_init() -> Tstd_Set_25cfe336 {
return k_std_set_empty_c03e4919_k50abdc84();
}

pub fn k_std_set_empty_c03e4919() -> Tstd_Set_25cfe336 { __nm_konst(822921151138332929u64, "k_std_set_empty_c03e4919", k_std_set_empty_c03e4919__nm_init) }

fn k_std_set_empty_c03e4919_k50abdc84__nm_init() -> Tstd_Set_25cfe336 {
let mut t_0: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_ProductId>::new());
return Tstd_Set_25cfe336 { f_0: t_0 };
}

pub fn k_std_set_empty_c03e4919_k50abdc84() -> Tstd_Set_25cfe336 { __nm_konst(10562142750455262250u64, "k_std_set_empty_c03e4919_k50abdc84", k_std_set_empty_c03e4919_k50abdc84__nm_init) }

fn k_std_set_empty_e303dcfe__nm_init() -> Tstd_Set_434a496e {
return k_std_set_empty_e303dcfe_k08f5c494();
}

pub fn k_std_set_empty_e303dcfe() -> Tstd_Set_434a496e { __nm_konst(18417581582684554626u64, "k_std_set_empty_e303dcfe", k_std_set_empty_e303dcfe__nm_init) }

fn k_std_set_empty_e303dcfe_k08f5c494__nm_init() -> Tstd_Set_434a496e {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
return Tstd_Set_434a496e { f_0: t_0 };
}

pub fn k_std_set_empty_e303dcfe_k08f5c494() -> Tstd_Set_434a496e { __nm_konst(4785738909987758823u64, "k_std_set_empty_e303dcfe_k08f5c494", k_std_set_empty_e303dcfe_k08f5c494__nm_init) }

fn k_std_set_empty_f826041f__nm_init() -> Tstd_Set_129b97bf {
return k_std_set_empty_f826041f_k2a66f031();
}

pub fn k_std_set_empty_f826041f() -> Tstd_Set_129b97bf { __nm_konst(11042552268531444255u64, "k_std_set_empty_f826041f", k_std_set_empty_f826041f__nm_init) }

fn k_std_set_empty_f826041f_k2a66f031__nm_init() -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
return Tstd_Set_129b97bf { f_0: t_0 };
}

pub fn k_std_set_empty_f826041f_k2a66f031() -> Tstd_Set_129b97bf { __nm_konst(5125651050890017155u64, "k_std_set_empty_f826041f_k2a66f031", k_std_set_empty_f826041f_k2a66f031__nm_init) }

fn k_std_set_empty_fc792955__nm_init() -> Tstd_Set_1f9950f9 {
return k_std_set_empty_fc792955_kdc1a9cfc();
}

pub fn k_std_set_empty_fc792955() -> Tstd_Set_1f9950f9 { __nm_konst(8848790968872792466u64, "k_std_set_empty_fc792955", k_std_set_empty_fc792955__nm_init) }

fn k_std_set_empty_fc792955_kdc1a9cfc__nm_init() -> Tstd_Set_1f9950f9 {
let mut t_0: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_StepName>::new());
return Tstd_Set_1f9950f9 { f_0: t_0 };
}

pub fn k_std_set_empty_fc792955_kdc1a9cfc() -> Tstd_Set_1f9950f9 { __nm_konst(17378435271205170459u64, "k_std_set_empty_fc792955_kdc1a9cfc", k_std_set_empty_fc792955_kdc1a9cfc__nm_init) }

pub fn k_std_set_has_ad8573f0_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Set_25cfe336, mut a2: Tstrata_types_ProductId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstrata_types_ProductId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>);
let mut t_3: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
t_0 = Big::S(0i64);
t_2 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Tstrata_types_ProductId { k_std_set_has_ad8573f0_u_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>) };
t_3 = k_std_set_elements_9ac1a3bf(a1);
t_4 = k_std_array_bsearch_a9d66e9c_u(a0, t_2, t_3, a2);
return __nm_ble(t_0, t_4);
}

pub fn k_std_set_has_ad8573f0_u_l_1(mut a0: Tstrata_types_ProductId) -> Tstrata_types_ProductId {
return a0;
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

pub fn k_std_set_insert_69d37aac_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>, mut a1: Tstd_Set_25cfe336, mut a2: Tstrata_types_ProductId) -> Tstd_Set_25cfe336 {
let mut t_1: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstrata_types_ProductId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>);
let mut t_2: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_types_ProductId>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Tstrata_types_ProductId { k_std_set_insert_69d37aac_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_ProductId>) };
t_2 = k_std_set_elements_9ac1a3bf(a1.clone());
x_3 = k_std_array_bsearch_a9d66e9c_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_9ac1a3bf(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_325b1ad8_u(t_6, t_9, a2);
r_11 = Tstd_Set_25cfe336 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_69d37aac_u_l_0(mut a0: Tstrata_types_ProductId) -> Tstrata_types_ProductId {
return a0;
}

pub fn k_std_set_insert_76d61f50_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>, mut a1: Tstd_Set_129b97bf, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_129b97bf {
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_PrincipalId>);
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_PrincipalId { k_std_set_insert_76d61f50_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_PrincipalId>) };
t_2 = k_std_set_elements_46e3272e(a1.clone());
x_3 = k_std_array_bsearch_3c5267ea_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_46e3272e(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_88cd0314_u(t_6, t_9, a2);
r_11 = Tstd_Set_129b97bf { f_0: t_10 };
}
return r_11;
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

pub fn k_std_set_insert_e9a3b042_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>, mut a1: Tstd_Set_1f9950f9, mut a2: Tstrata_types_StepName) -> Tstd_Set_1f9950f9 {
let mut t_1: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstrata_types_StepName { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName>);
let mut t_2: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Tstrata_types_StepName { k_std_set_insert_e9a3b042_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_StepName>) };
t_2 = k_std_set_elements_5042d8cf(a1.clone());
x_3 = k_std_array_bsearch_3ce6ae67_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_5042d8cf(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_eac5feda_u(t_6, t_9, a2);
r_11 = Tstd_Set_1f9950f9 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_e9a3b042_u_l_0(mut a0: Tstrata_types_StepName) -> Tstrata_types_StepName {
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

pub fn k_std_set_singleton_787f1cf2(mut a0: Tstrata_types_SettingLevel) -> Tstd_Set_be3942e6 {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
t_0 = k_std_set_singleton_787f1cf2_k9c832d42();
t_1 = { let mut __t = t_0; let __v = a0; __nm_push("std.set.singleton", &mut __t, __v); __t };
return Tstd_Set_be3942e6 { f_0: t_1 };
}

fn k_std_set_singleton_787f1cf2_k9c832d42__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
return Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
}

pub fn k_std_set_singleton_787f1cf2_k9c832d42() -> Arc<Vec<Tstrata_types_SettingLevel>> { __nm_konst(6314970920893379018u64, "k_std_set_singleton_787f1cf2_k9c832d42", k_std_set_singleton_787f1cf2_k9c832d42__nm_init) }

pub fn k_std_set_size_29fe46a7(mut a0: Tstd_Set_ce3f58bf) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_ObjectAction>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_1cbeed7f(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_size_2cbcf477(mut a0: Tstd_Set_b3bc1daf) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_13839851(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_size_5167944a(mut a0: Tstd_Set_bdc8c710) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_e635f88a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_size_6b6855a1(mut a0: Tstd_Set_ea0251ef) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_f0e6db89(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_size_ba4be943(mut a0: Tstd_Set_9f8c6afd) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_78e553b6(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_size_fe7323d7(mut a0: Tstd_Set_129b97bf) -> Big {
let mut t_0: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_46e3272e(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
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
return a0.f_1;
}

pub fn k_std_snd_1f50b446(mut a0: Tstd_Tuple2_d585d050) -> Tstrata_types_ViewDef {
return a0.f_1;
}

pub fn k_std_snd_406c0ad0(mut a0: Tstd_Tuple2_f4f1e80d) -> Tstrata_types_AutomationStepDef {
return a0.f_1;
}

pub fn k_std_snd_44ef4369(mut a0: Tstd_Tuple2_bb2985d5) -> Tstrata_types_ObjectTypeDef {
return a0.f_1;
}

pub fn k_std_snd_49612453(mut a0: Tstd_Tuple2_54c62a41) -> Tstrata_types_TriggerDef {
return a0.f_1;
}

pub fn k_std_snd_4cdf9981(mut a0: Tstd_Tuple2_b2b1ccab) -> Tstrata_types_InvitationDef {
return a0.f_1;
}

pub fn k_std_snd_707fe6c2(mut a0: Tstd_Tuple2_81d8a9a3) -> Tstrata_types_QueryDef {
return a0.f_1;
}

pub fn k_std_snd_7686d0e3(mut a0: Tstd_Tuple2_ca22d448) -> Tstrata_types_LedgerAccount {
return a0.f_1;
}

pub fn k_std_snd_b1a9b974(mut a0: Tstd_Tuple2_e24709cc) -> Tstrata_types_InstalledProduct {
return a0.f_1;
}

pub fn k_std_snd_b3dbbc08(mut a0: Tstd_Tuple2_e6fda874) -> Tstrata_types_HeldOperation {
return a0.f_1;
}

pub fn k_std_snd_b872f614(mut a0: Tstd_Tuple2_cf495002) -> Tstrata_types_ConstraintDef {
return a0.f_1;
}

pub fn k_std_snd_d3d3871f(mut a0: Tstd_Tuple2_0a298ea2) -> Tstrata_types_FieldDef {
return a0.f_1;
}

pub fn k_std_snd_df263f99(mut a0: Tstd_Tuple2_cd9fd621) -> Tstrata_types_AutomationDef {
return a0.f_1;
}

pub fn k_std_snd_e8a5b84b(mut a0: Tstd_Tuple2_2418c7fc) -> Tstrata_types_UniqueDef {
return a0.f_1;
}

pub fn k_std_snd_ee5519b3(mut a0: Tstd_Tuple2_ee79482c) -> Tstrata_types_ArgSource {
return a0.f_1;
}

pub fn k_std_snd_f4157c4e(mut a0: Tstd_Tuple2_01560dd5) -> Tstrata_types_HoldRule {
return a0.f_1;
}

pub fn k_std_snd_fef9136f(mut a0: Tstd_Tuple2_91c38160) -> Tstrata_types_TenantOperationDef {
return a0.f_1;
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

pub fn k_strata_kernel_json_array_fdd6fec1_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<Vec<Arc<String>>>) -> Tstrata_types_Json {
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_1 = k_strata_kernel_json_option_0da92973_u_kb470acd1();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_0da92973_u_kb470acd1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_0da92973_u_kb470acd1() -> Tstrata_types_Json { __nm_konst(7267808384908272532u64, "k_strata_kernel_json_option_0da92973_u_kb470acd1", k_strata_kernel_json_option_0da92973_u_kb470acd1__nm_init) }

pub fn k_strata_kernel_json_option_1b2c3a45_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>, mut a1: Tstd_Option_55a4d743) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_1 = k_strata_kernel_json_option_1b2c3a45_u_k4058839d();
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_1b2c3a45_u_k4058839d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_1b2c3a45_u_k4058839d() -> Tstrata_types_Json { __nm_konst(775244422580252984u64, "k_strata_kernel_json_option_1b2c3a45_u_k4058839d", k_strata_kernel_json_option_1b2c3a45_u_k4058839d__nm_init) }

pub fn k_strata_kernel_json_option_267e642b(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_28e54c83| -> Tstrata_types_Json { k_strata_kernel_json_option_267e642b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>) };
}

fn k_strata_kernel_json_option_267e642b_k070d4b81__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_267e642b_k070d4b81() -> Tstrata_types_Json { __nm_konst(14162416739919269374u64, "k_strata_kernel_json_option_267e642b_k070d4b81", k_strata_kernel_json_option_267e642b_k070d4b81__nm_init) }

pub fn k_strata_kernel_json_option_267e642b_l_0(mut cp_2: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a0: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_3 = k_strata_kernel_json_option_267e642b_k070d4b81();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_1 = k_strata_kernel_json_option_267e642b_u_k78c22466();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_267e642b_u_k78c22466__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_267e642b_u_k78c22466() -> Tstrata_types_Json { __nm_konst(18375740786553264493u64, "k_strata_kernel_json_option_267e642b_u_k78c22466", k_strata_kernel_json_option_267e642b_u_k78c22466__nm_init) }

pub fn k_strata_kernel_json_option_2f10ff15_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>, mut a1: Tstd_Option_36a743c9) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_1 = k_strata_kernel_json_option_2f10ff15_u_k9d73992e();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_2f10ff15_u_k9d73992e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_2f10ff15_u_k9d73992e() -> Tstrata_types_Json { __nm_konst(15174897617238989826u64, "k_strata_kernel_json_option_2f10ff15_u_k9d73992e", k_strata_kernel_json_option_2f10ff15_u_k9d73992e__nm_init) }

pub fn k_strata_kernel_json_option_6232c0f8_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>, mut a1: Tstd_Option_113152d7) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_1 = k_strata_kernel_json_option_6232c0f8_u_k97658c61();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_6232c0f8_u_k97658c61__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_6232c0f8_u_k97658c61() -> Tstrata_types_Json { __nm_konst(13038633070918611916u64, "k_strata_kernel_json_option_6232c0f8_u_k97658c61", k_strata_kernel_json_option_6232c0f8_u_k97658c61__nm_init) }

pub fn k_strata_kernel_json_option_8fb20fcc_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a1: Tstd_Option_c822ccc5) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_1 = k_strata_kernel_json_option_8fb20fcc_u_kac2599ff();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_8fb20fcc_u_kac2599ff__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_8fb20fcc_u_kac2599ff() -> Tstrata_types_Json { __nm_konst(8626929350576236290u64, "k_strata_kernel_json_option_8fb20fcc_u_kac2599ff", k_strata_kernel_json_option_8fb20fcc_u_kac2599ff__nm_init) }

pub fn k_strata_kernel_json_option_9f9e26de_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: Tstd_Option_dc91a3d8) -> Tstrata_types_Json {
let mut v_0: u64 = 0u64;
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_1 = k_strata_kernel_json_option_9f9e26de_u_k1be21c2c();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_9f9e26de_u_k1be21c2c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_9f9e26de_u_k1be21c2c() -> Tstrata_types_Json { __nm_konst(17250692281703752117u64, "k_strata_kernel_json_option_9f9e26de_u_k1be21c2c", k_strata_kernel_json_option_9f9e26de_u_k1be21c2c__nm_init) }

pub fn k_strata_kernel_json_option_b6d06282_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>, mut a1: Tstd_Option_f234e490) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
r_1 = k_strata_kernel_json_option_b6d06282_u_k8a971204();
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_b6d06282_u_k8a971204__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_b6d06282_u_k8a971204() -> Tstrata_types_Json { __nm_konst(10762652167461674742u64, "k_strata_kernel_json_option_b6d06282_u_k8a971204", k_strata_kernel_json_option_b6d06282_u_k8a971204__nm_init) }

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

fn k_strata_kernel_json_tuple2_0a2ec1e0_k43baa89a__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_tuple2_0a2ec1e0_k43baa89a() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(16185110318094109759u64, "k_strata_kernel_json_tuple2_0a2ec1e0_k43baa89a", k_strata_kernel_json_tuple2_0a2ec1e0_k43baa89a__nm_init) }

pub fn k_strata_kernel_json_tuple2_0a2ec1e0_l_0(mut cp_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { k_strata_kernel_json_tuple2_0a2ec1e0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_tuple2_0a2ec1e0_l_1(mut cp_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_6: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>, mut a0: Tstd_Tuple2_51a06575) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_2 = k_strata_kernel_json_tuple2_0a2ec1e0_k43baa89a();
t_4 = (&*(cp_3))(a0.f_0);
t_5 = { let mut __t = t_2; let __v = t_4; __nm_push("strata.kernel.json.tuple2", &mut __t, __v); __t };
t_7 = (&*(cp_6))(a0.f_1);
t_8 = { let mut __t = t_5; let __v = t_7; __nm_push("strata.kernel.json.tuple2", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_8)) };
}

pub fn k_strata_kernel_json_tuple4_ec23b125_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>, mut a2: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>, mut a3: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>, mut a4: Tstd_Tuple4_c8c9642c) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_json_tuple4_ec23b125_u_ke3018a9a();
t_1 = (&*(a0))(a4.f_0);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_3 = (&*(a1))(a4.f_1);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_5 = (&*(a2))(a4.f_2);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
t_7 = (&*(a3))(a4.f_3);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.json.tuple4", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_8)) };
}

fn k_strata_kernel_json_tuple4_ec23b125_u_ke3018a9a__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_tuple4_ec23b125_u_ke3018a9a() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(14316121512622056206u64, "k_strata_kernel_json_tuple4_ec23b125_u_ke3018a9a", k_strata_kernel_json_tuple4_ec23b125_u_ke3018a9a__nm_init) }

pub fn k_strata_kernel_json_tuple5_781b5de1_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>, mut a2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>, mut a3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>, mut a4: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a5: Tstd_Tuple5_5f6c2af9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_json_tuple5_781b5de1_u_k6eb8f6ec();
t_1 = (&*(a0))(a5.f_0);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_3 = (&*(a1))(a5.f_1);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_5 = (&*(a2))(a5.f_2);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_7 = (&*(a3))(a5.f_3);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
t_9 = (&*(a4))(a5.f_4);
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.json.tuple5", &mut __t, __v); __t };
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_10)) };
}

fn k_strata_kernel_json_tuple5_781b5de1_u_k6eb8f6ec__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_tuple5_781b5de1_u_k6eb8f6ec() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(9719979830049499278u64, "k_strata_kernel_json_tuple5_781b5de1_u_k6eb8f6ec", k_strata_kernel_json_tuple5_781b5de1_u_k6eb8f6ec__nm_init) }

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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_strata_types_Action_eq_8bce0108_u(mut a0: Tstrata_types_Action, mut a1: Tstrata_types_Action) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_Action::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_Action::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_types_Action::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_types_Action::C4 => {
r_0 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Action::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Action::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Action::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Action::C4 => {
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

pub fn k_strata_types_AggregateDef_eq_0a62e4e8(mut a0: Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_types_AggregateDef_eq_0a62e4e8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
}

pub fn k_strata_types_AggregateDef_eq_0a62e4e8_l_0(mut cp_1: Tstrata_types_AggregateDef, mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>> = (Arc::new(|_p0: Tstrata_types_TimeBucket| -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>>);
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
t_2 = k_strata_types_AggregateId_eq_ff20ac64_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_strata_types_AggregateKind_eq_34acd6cf_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_5 = k_std_Option_eq_b3ca4b85_u(t_4, cp_1.f_2, a0.f_2);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_7 = k_std_Option_eq_b3ca4b85_u(t_6, cp_1.f_3, a0.f_3);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_9 = k_std_Option_eq_b3ca4b85_u(t_8, cp_1.f_4, a0.f_4);
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_11 = k_std_Option_eq_b86af179_u(t_10, cp_1.f_5, a0.f_5);
if (t_11) != 0 {
t_12 = k_std_eq_bool_1051e979_u(cp_1.f_6, a0.f_6);
if (t_12) != 0 {
t_13 = k_std_eq_u32_707facfb_u(cp_1.f_7, a0.f_7);
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_TimeBucket| -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8> { k_strata_types_TimeBucket_eq_a5bcab24(_a0) }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<dyn Fn(Tstrata_types_TimeBucket) -> u8>>) };
t_15 = k_std_Option_eq_0134de23_u(t_14, cp_1.f_8, a0.f_8);
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> { k_strata_types_SummaryDecl_eq_3a8cb45e(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>>) };
r_17 = k_std_Option_eq_c758743c_u(t_16, cp_1.f_9, a0.f_9);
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
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
r_25 = r_24;
} else {
r_25 = 0u8;
}
return r_25;
}

pub fn k_strata_types_AggregateId_eq_ff20ac64(mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> u8 { k_strata_types_AggregateId_eq_ff20ac64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>) };
}

pub fn k_strata_types_AggregateId_eq_ff20ac64_l_0(mut cp_1: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_ArgSource_eq_ec30aabd(mut a0: Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_types_ArgSource_eq_ec30aabd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
}

pub fn k_strata_types_ArgSource_eq_ec30aabd_l_0(mut cp_1: Tstrata_types_ArgSource, mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_16: Big = Big::default();
let mut x_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_26: u8 = 0u8;
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Arc<String> = Arc::new(String::new());
let mut v_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_42: u8 = 0u8;
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: Arc<String> = Arc::new(String::new());
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Arc<String> = Arc::new(String::new());
let mut t_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut v_52: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_53: u8 = 0u8;
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Arc<String> = Arc::new(String::new());
let mut v_56: Arc<String> = Arc::new(String::new());
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_58: Arc<String> = Arc::new(String::new());
let mut v_59: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_19 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_20 = __f0;
r_26 = k_std_eq_str_3d2bf7a2_u(v_19, v_20);
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_21 = __f0;
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_22 = __f0;
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_26 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_25 = __f0;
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
v_27 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_28 = __f0;
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_29 = __f0;
r_34 = k_std_eq_str_3d2bf7a2_u(v_27, v_29);
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_30 = __f0;
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
r_34 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_33 = __f0;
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
v_35 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_36 = __f0;
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_37 = __f0;
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_38 = __f0;
r_42 = k_strata_types_Value_eq_f48447d0_u(v_35, v_38);
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_42 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_41 = __f0;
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
v_43 = __f0;
v_44 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_45 = __f0;
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_46 = __f0;
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_47 = __f0;
r_53 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
t_50 = k_std_eq_str_3d2bf7a2_u(v_43, v_48);
if (t_50) != 0 {
r_51 = k_std_eq_str_3d2bf7a2_u(v_44, v_49);
} else {
r_51 = 0u8;
}
r_53 = r_51;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_52 = __f0;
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
v_54 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_55 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_56 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_57 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
r_61 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_60 = __f0;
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
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>);
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>> = (Arc::new(|_p0: Tstrata_types_AutomationState| -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>>);
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_0 = k_strata_types_WorkflowId_eq_48098d37_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
t_2 = k_strata_types_RunAs_eq_5535ee60_u(a0.f_2, a1.f_2);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_4 = k_std_Option_eq_bcc6a724_u(t_3, a0.f_3, a1.f_3);
if (t_4) != 0 {
t_5 = k_strata_types_StepName_eq_64bf1a56_u(a0.f_4, a1.f_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8> { k_strata_types_AutomationStepDef_eq_e06e9c99(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> u8>>) };
t_8 = k_std_Map_eq_d74e52a4_u(t_6, t_7, a0.f_5, a1.f_5);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_10 = k_std_Option_eq_07407058_u(t_9, a0.f_6, a1.f_6);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_12 = k_std_Option_eq_39d8a494_u(t_11, a0.f_7, a1.f_7);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
t_14 = k_std_Option_eq_b8b18255_u(t_13, a0.f_8, a1.f_8);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_AutomationState| -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8> { k_strata_types_AutomationState_eq_8be894b7(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<dyn Fn(Tstrata_types_AutomationState) -> u8>>) };
r_16 = k_std_Option_eq_146fa005_u(t_15, a0.f_9, a1.f_9);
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
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
return r_24;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepRetry| -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>>);
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_2 = k_strata_types_AutomationStep_eq_1d554c95_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
t_4 = k_std_Option_eq_2f0e1cb7_u(t_3, cp_1.f_1, a0.f_1);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_StepRetry| -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> { k_strata_types_StepRetry_eq_6ab365c4(_a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>>) };
t_6 = k_std_Option_eq_9a91f262_u(t_5, cp_1.f_2, a0.f_2);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
t_8 = k_std_Option_eq_f3259359_u(t_7, cp_1.f_3, a0.f_3);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> { k_strata_types_StepName_eq_64bf1a56(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8>>) };
r_10 = k_std_Option_eq_2f0e1cb7_u(t_9, cp_1.f_4, a0.f_4);
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
r_13 = r_12;
} else {
r_13 = 0u8;
}
return r_13;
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
let mut v_10: Arc<String> = Arc::new(String::new());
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
let mut v_57: Arc<String> = Arc::new(String::new());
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
let mut v_111: Arc<String> = Arc::new(String::new());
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
let mut v_166: Arc<String> = Arc::new(String::new());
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
let mut v_216: Arc<String> = Arc::new(String::new());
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
let mut v_255: Arc<String> = Arc::new(String::new());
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
let mut v_266: Arc<String> = Arc::new(String::new());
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
let mut v_323: Arc<String> = Arc::new(String::new());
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
let mut t_336: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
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
let mut v_385: Arc<String> = Arc::new(String::new());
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
let mut v_447: Arc<String> = Arc::new(String::new());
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
let mut t_472: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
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
let mut v_510: Arc<String> = Arc::new(String::new());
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
let mut t_530: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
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
let mut v_561: Arc<String> = Arc::new(String::new());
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
let mut v_608: Arc<String> = Arc::new(String::new());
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
let mut v_659: Arc<String> = Arc::new(String::new());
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
let mut v_718: Arc<String> = Arc::new(String::new());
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
let mut v_772: Arc<String> = Arc::new(String::new());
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
let mut v_826: Arc<String> = Arc::new(String::new());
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
let mut t_862: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_95 = __f0;
v_96 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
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
v_103 = __f0;
v_104 = __f1;
v_105 = __f2;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
v_111 = __f3;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_112 = __f0;
v_113 = __f1;
v_114 = __f2;
v_115 = __f3;
v_116 = __f4;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_117 = __f0;
v_118 = __f1;
v_119 = __f2;
v_120 = __f3;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_121 = __f0;
v_122 = __f1;
v_123 = __f2;
v_124 = __f3;
v_125 = __f4;
v_126 = __f5;
v_127 = __f6;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_128 = __f0;
v_129 = __f1;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_130 = __f0;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_131 = __f0;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_132 = __f0;
v_133 = __f1;
v_134 = __f2;
v_135 = __f3;
v_136 = __f4;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_137 = __f0;
v_138 = __f1;
v_139 = __f2;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_140 = __f0;
v_141 = __f1;
v_142 = __f2;
v_143 = __f3;
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_146 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_144 = __f0;
v_145 = __f1;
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
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_150 = __f0;
v_151 = __f1;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_152 = __f0;
v_153 = __f1;
v_154 = __f2;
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
v_161 = __f0;
v_162 = __f1;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_163 = __f0;
v_164 = __f1;
v_165 = __f2;
v_166 = __f3;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
v_170 = __f3;
v_171 = __f4;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_172 = __f0;
v_173 = __f1;
v_174 = __f2;
v_175 = __f3;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
v_179 = __f3;
v_180 = __f4;
v_181 = __f5;
v_182 = __f6;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_183 = __f0;
v_184 = __f1;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_185 = __f0;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_186 = __f0;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_187 = __f0;
v_188 = __f1;
v_189 = __f2;
v_190 = __f3;
v_191 = __f4;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_192 = __f0;
v_193 = __f1;
v_194 = __f2;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_195 = __f0;
v_196 = __f1;
v_197 = __f2;
v_198 = __f3;
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_199 = __f0;
v_200 = __f1;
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
v_202 = __f0;
v_203 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_204 = __f0;
v_205 = __f1;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_206 = __f0;
v_207 = __f1;
v_208 = __f2;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_209 = __f0;
v_210 = __f1;
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_202, v_209);
if (t_211) != 0 {
r_212 = k_strata_types_Expr_eq_d8adcf0d_u(v_203, v_210);
} else {
r_212 = 0u8;
}
r_251 = r_212;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_213 = __f0;
v_214 = __f1;
v_215 = __f2;
v_216 = __f3;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_217 = __f0;
v_218 = __f1;
v_219 = __f2;
v_220 = __f3;
v_221 = __f4;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_222 = __f0;
v_223 = __f1;
v_224 = __f2;
v_225 = __f3;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_226 = __f0;
v_227 = __f1;
v_228 = __f2;
v_229 = __f3;
v_230 = __f4;
v_231 = __f5;
v_232 = __f6;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_233 = __f0;
v_234 = __f1;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_235 = __f0;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_236 = __f0;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_237 = __f0;
v_238 = __f1;
v_239 = __f2;
v_240 = __f3;
v_241 = __f4;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_242 = __f0;
v_243 = __f1;
v_244 = __f2;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_245 = __f0;
v_246 = __f1;
v_247 = __f2;
v_248 = __f3;
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_251 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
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
v_252 = __f0;
v_253 = __f1;
v_254 = __f2;
v_255 = __f3;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_256 = __f0;
v_257 = __f1;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_258 = __f0;
v_259 = __f1;
v_260 = __f2;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_261 = __f0;
v_262 = __f1;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_263 = __f0;
v_264 = __f1;
v_265 = __f2;
v_266 = __f3;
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
v_273 = __f0;
v_274 = __f1;
v_275 = __f2;
v_276 = __f3;
v_277 = __f4;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_278 = __f0;
v_279 = __f1;
v_280 = __f2;
v_281 = __f3;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_282 = __f0;
v_283 = __f1;
v_284 = __f2;
v_285 = __f3;
v_286 = __f4;
v_287 = __f5;
v_288 = __f6;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_289 = __f0;
v_290 = __f1;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_291 = __f0;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_292 = __f0;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_293 = __f0;
v_294 = __f1;
v_295 = __f2;
v_296 = __f3;
v_297 = __f4;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_298 = __f0;
v_299 = __f1;
v_300 = __f2;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_301 = __f0;
v_302 = __f1;
v_303 = __f2;
v_304 = __f3;
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_307 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_305 = __f0;
v_306 = __f1;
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
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
v_312 = __f4;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_313 = __f0;
v_314 = __f1;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_315 = __f0;
v_316 = __f1;
v_317 = __f2;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_318 = __f0;
v_319 = __f1;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_320 = __f0;
v_321 = __f1;
v_322 = __f2;
v_323 = __f3;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_324 = __f0;
v_325 = __f1;
v_326 = __f2;
v_327 = __f3;
v_328 = __f4;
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
t_336 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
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
v_341 = __f0;
v_342 = __f1;
v_343 = __f2;
v_344 = __f3;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_345 = __f0;
v_346 = __f1;
v_347 = __f2;
v_348 = __f3;
v_349 = __f4;
v_350 = __f5;
v_351 = __f6;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_352 = __f0;
v_353 = __f1;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_354 = __f0;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_355 = __f0;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_356 = __f0;
v_357 = __f1;
v_358 = __f2;
v_359 = __f3;
v_360 = __f4;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_361 = __f0;
v_362 = __f1;
v_363 = __f2;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_364 = __f0;
v_365 = __f1;
v_366 = __f2;
v_367 = __f3;
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_370 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_368 = __f0;
v_369 = __f1;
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
v_371 = __f0;
v_372 = __f1;
v_373 = __f2;
v_374 = __f3;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_375 = __f0;
v_376 = __f1;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_377 = __f0;
v_378 = __f1;
v_379 = __f2;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_380 = __f0;
v_381 = __f1;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_382 = __f0;
v_383 = __f1;
v_384 = __f2;
v_385 = __f3;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_386 = __f0;
v_387 = __f1;
v_388 = __f2;
v_389 = __f3;
v_390 = __f4;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_391 = __f0;
v_392 = __f1;
v_393 = __f2;
v_394 = __f3;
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
v_404 = __f0;
v_405 = __f1;
v_406 = __f2;
v_407 = __f3;
v_408 = __f4;
v_409 = __f5;
v_410 = __f6;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_411 = __f0;
v_412 = __f1;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_413 = __f0;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_414 = __f0;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_415 = __f0;
v_416 = __f1;
v_417 = __f2;
v_418 = __f3;
v_419 = __f4;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_420 = __f0;
v_421 = __f1;
v_422 = __f2;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_423 = __f0;
v_424 = __f1;
v_425 = __f2;
v_426 = __f3;
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_429 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_427 = __f0;
v_428 = __f1;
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
v_430 = __f0;
v_431 = __f1;
v_432 = __f2;
v_433 = __f3;
v_434 = __f4;
v_435 = __f5;
v_436 = __f6;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_437 = __f0;
v_438 = __f1;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_439 = __f0;
v_440 = __f1;
v_441 = __f2;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_442 = __f0;
v_443 = __f1;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_444 = __f0;
v_445 = __f1;
v_446 = __f2;
v_447 = __f3;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_448 = __f0;
v_449 = __f1;
v_450 = __f2;
v_451 = __f3;
v_452 = __f4;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_453 = __f0;
v_454 = __f1;
v_455 = __f2;
v_456 = __f3;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_457 = __f0;
v_458 = __f1;
v_459 = __f2;
v_460 = __f3;
v_461 = __f4;
v_462 = __f5;
v_463 = __f6;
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
t_472 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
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
v_479 = __f0;
v_480 = __f1;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_481 = __f0;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_482 = __f0;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_483 = __f0;
v_484 = __f1;
v_485 = __f2;
v_486 = __f3;
v_487 = __f4;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_488 = __f0;
v_489 = __f1;
v_490 = __f2;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_491 = __f0;
v_492 = __f1;
v_493 = __f2;
v_494 = __f3;
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_497 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_495 = __f0;
v_496 = __f1;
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
v_498 = __f0;
v_499 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_500 = __f0;
v_501 = __f1;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_502 = __f0;
v_503 = __f1;
v_504 = __f2;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_505 = __f0;
v_506 = __f1;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_507 = __f0;
v_508 = __f1;
v_509 = __f2;
v_510 = __f3;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_511 = __f0;
v_512 = __f1;
v_513 = __f2;
v_514 = __f3;
v_515 = __f4;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_516 = __f0;
v_517 = __f1;
v_518 = __f2;
v_519 = __f3;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_520 = __f0;
v_521 = __f1;
v_522 = __f2;
v_523 = __f3;
v_524 = __f4;
v_525 = __f5;
v_526 = __f6;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_527 = __f0;
v_528 = __f1;
t_529 = k_strata_types_Identifier_eq_9359d15f_u(v_498, v_527);
if (t_529) != 0 {
t_530 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_531 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_532 = k_std_Map_eq_05ba824a_u(t_530, t_531, v_499, v_528);
} else {
r_532 = 0u8;
}
r_549 = r_532;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_533 = __f0;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_534 = __f0;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_535 = __f0;
v_536 = __f1;
v_537 = __f2;
v_538 = __f3;
v_539 = __f4;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_540 = __f0;
v_541 = __f1;
v_542 = __f2;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_543 = __f0;
v_544 = __f1;
v_545 = __f2;
v_546 = __f3;
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_549 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_547 = __f0;
v_548 = __f1;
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
v_550 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_551 = __f0;
v_552 = __f1;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_553 = __f0;
v_554 = __f1;
v_555 = __f2;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_556 = __f0;
v_557 = __f1;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_558 = __f0;
v_559 = __f1;
v_560 = __f2;
v_561 = __f3;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_562 = __f0;
v_563 = __f1;
v_564 = __f2;
v_565 = __f3;
v_566 = __f4;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_567 = __f0;
v_568 = __f1;
v_569 = __f2;
v_570 = __f3;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_571 = __f0;
v_572 = __f1;
v_573 = __f2;
v_574 = __f3;
v_575 = __f4;
v_576 = __f5;
v_577 = __f6;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_578 = __f0;
v_579 = __f1;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_580 = __f0;
r_596 = k_strata_types_DurationMs_eq_136da20b_u(v_550, v_580);
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_581 = __f0;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_582 = __f0;
v_583 = __f1;
v_584 = __f2;
v_585 = __f3;
v_586 = __f4;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_587 = __f0;
v_588 = __f1;
v_589 = __f2;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_590 = __f0;
v_591 = __f1;
v_592 = __f2;
v_593 = __f3;
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_596 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_594 = __f0;
v_595 = __f1;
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
v_597 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_598 = __f0;
v_599 = __f1;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_600 = __f0;
v_601 = __f1;
v_602 = __f2;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_603 = __f0;
v_604 = __f1;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_605 = __f0;
v_606 = __f1;
v_607 = __f2;
v_608 = __f3;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_609 = __f0;
v_610 = __f1;
v_611 = __f2;
v_612 = __f3;
v_613 = __f4;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_614 = __f0;
v_615 = __f1;
v_616 = __f2;
v_617 = __f3;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_618 = __f0;
v_619 = __f1;
v_620 = __f2;
v_621 = __f3;
v_622 = __f4;
v_623 = __f5;
v_624 = __f6;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_625 = __f0;
v_626 = __f1;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_627 = __f0;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_628 = __f0;
r_643 = k_strata_types_Expr_eq_d8adcf0d_u(v_597, v_628);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_629 = __f0;
v_630 = __f1;
v_631 = __f2;
v_632 = __f3;
v_633 = __f4;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_634 = __f0;
v_635 = __f1;
v_636 = __f2;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_637 = __f0;
v_638 = __f1;
v_639 = __f2;
v_640 = __f3;
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_643 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_641 = __f0;
v_642 = __f1;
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
v_644 = __f0;
v_645 = __f1;
v_646 = __f2;
v_647 = __f3;
v_648 = __f4;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_649 = __f0;
v_650 = __f1;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_651 = __f0;
v_652 = __f1;
v_653 = __f2;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_654 = __f0;
v_655 = __f1;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_656 = __f0;
v_657 = __f1;
v_658 = __f2;
v_659 = __f3;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_660 = __f0;
v_661 = __f1;
v_662 = __f2;
v_663 = __f3;
v_664 = __f4;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_665 = __f0;
v_666 = __f1;
v_667 = __f2;
v_668 = __f3;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_669 = __f0;
v_670 = __f1;
v_671 = __f2;
v_672 = __f3;
v_673 = __f4;
v_674 = __f5;
v_675 = __f6;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_676 = __f0;
v_677 = __f1;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_678 = __f0;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_679 = __f0;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_680 = __f0;
v_681 = __f1;
v_682 = __f2;
v_683 = __f3;
v_684 = __f4;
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
v_695 = __f0;
v_696 = __f1;
v_697 = __f2;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_698 = __f0;
v_699 = __f1;
v_700 = __f2;
v_701 = __f3;
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_704 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_702 = __f0;
v_703 = __f1;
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
v_705 = __f0;
v_706 = __f1;
v_707 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_708 = __f0;
v_709 = __f1;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_710 = __f0;
v_711 = __f1;
v_712 = __f2;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_713 = __f0;
v_714 = __f1;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_715 = __f0;
v_716 = __f1;
v_717 = __f2;
v_718 = __f3;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_719 = __f0;
v_720 = __f1;
v_721 = __f2;
v_722 = __f3;
v_723 = __f4;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_724 = __f0;
v_725 = __f1;
v_726 = __f2;
v_727 = __f3;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_728 = __f0;
v_729 = __f1;
v_730 = __f2;
v_731 = __f3;
v_732 = __f4;
v_733 = __f5;
v_734 = __f6;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_735 = __f0;
v_736 = __f1;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_737 = __f0;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_738 = __f0;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_739 = __f0;
v_740 = __f1;
v_741 = __f2;
v_742 = __f3;
v_743 = __f4;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_744 = __f0;
v_745 = __f1;
v_746 = __f2;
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
v_751 = __f0;
v_752 = __f1;
v_753 = __f2;
v_754 = __f3;
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_757 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_755 = __f0;
v_756 = __f1;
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
v_758 = __f0;
v_759 = __f1;
v_760 = __f2;
v_761 = __f3;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_762 = __f0;
v_763 = __f1;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_764 = __f0;
v_765 = __f1;
v_766 = __f2;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_767 = __f0;
v_768 = __f1;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_769 = __f0;
v_770 = __f1;
v_771 = __f2;
v_772 = __f3;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_773 = __f0;
v_774 = __f1;
v_775 = __f2;
v_776 = __f3;
v_777 = __f4;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_778 = __f0;
v_779 = __f1;
v_780 = __f2;
v_781 = __f3;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_782 = __f0;
v_783 = __f1;
v_784 = __f2;
v_785 = __f3;
v_786 = __f4;
v_787 = __f5;
v_788 = __f6;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_789 = __f0;
v_790 = __f1;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_791 = __f0;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_792 = __f0;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_793 = __f0;
v_794 = __f1;
v_795 = __f2;
v_796 = __f3;
v_797 = __f4;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_798 = __f0;
v_799 = __f1;
v_800 = __f2;
r_813 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_801 = __f0;
v_802 = __f1;
v_803 = __f2;
v_804 = __f3;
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
v_811 = __f0;
v_812 = __f1;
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
v_814 = __f0;
v_815 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_816 = __f0;
v_817 = __f1;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_818 = __f0;
v_819 = __f1;
v_820 = __f2;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_821 = __f0;
v_822 = __f1;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_823 = __f0;
v_824 = __f1;
v_825 = __f2;
v_826 = __f3;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_827 = __f0;
v_828 = __f1;
v_829 = __f2;
v_830 = __f3;
v_831 = __f4;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_832 = __f0;
v_833 = __f1;
v_834 = __f2;
v_835 = __f3;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_836 = __f0;
v_837 = __f1;
v_838 = __f2;
v_839 = __f3;
v_840 = __f4;
v_841 = __f5;
v_842 = __f6;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_843 = __f0;
v_844 = __f1;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_845 = __f0;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_846 = __f0;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_847 = __f0;
v_848 = __f1;
v_849 = __f2;
v_850 = __f3;
v_851 = __f4;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_852 = __f0;
v_853 = __f1;
v_854 = __f2;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_855 = __f0;
v_856 = __f1;
v_857 = __f2;
v_858 = __f3;
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_865 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_859 = __f0;
v_860 = __f1;
t_861 = k_strata_types_TenantOperationId_eq_14ff8681_u(v_814, v_859);
if (t_861) != 0 {
t_862 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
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

fn k_strata_types_CapabilityName_cmp_66e8d360_k8e15e781__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_CapabilityName_cmp_66e8d360_k8e15e781() -> Tstd_Ordering { __nm_konst(9553314366666822030u64, "k_strata_types_CapabilityName_cmp_66e8d360_k8e15e781", k_strata_types_CapabilityName_cmp_66e8d360_k8e15e781__nm_init) }

fn k_strata_types_CapabilityName_cmp_66e8d360_k925ba644__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_CapabilityName_cmp_66e8d360_k925ba644() -> Tstd_Ordering { __nm_konst(6133758280174574461u64, "k_strata_types_CapabilityName_cmp_66e8d360_k925ba644", k_strata_types_CapabilityName_cmp_66e8d360_k925ba644__nm_init) }

fn k_strata_types_CapabilityName_cmp_66e8d360_k9534f73f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_CapabilityName_cmp_66e8d360_k9534f73f() -> Tstd_Ordering { __nm_konst(14089603631545627880u64, "k_strata_types_CapabilityName_cmp_66e8d360_k9534f73f", k_strata_types_CapabilityName_cmp_66e8d360_k9534f73f__nm_init) }

pub fn k_strata_types_CapabilityName_cmp_66e8d360_l_0(mut cp_1: Tstrata_types_CapabilityName, mut a0: Tstrata_types_CapabilityName) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_CapabilityName_cmp_66e8d360_k9534f73f();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_CapabilityName_cmp_66e8d360_k8e15e781();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_CapabilityName_cmp_66e8d360_k925ba644();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_ConstraintId_cmp_19766963(mut a0: Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Tstd_Ordering { k_strata_types_ConstraintId_cmp_19766963_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>) };
}

fn k_strata_types_ConstraintId_cmp_19766963_k541e1cdc__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_k541e1cdc() -> Tstd_Ordering { __nm_konst(9131077876221051543u64, "k_strata_types_ConstraintId_cmp_19766963_k541e1cdc", k_strata_types_ConstraintId_cmp_19766963_k541e1cdc__nm_init) }

fn k_strata_types_ConstraintId_cmp_19766963_k7f605e32__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_k7f605e32() -> Tstd_Ordering { __nm_konst(18380986940854333540u64, "k_strata_types_ConstraintId_cmp_19766963_k7f605e32", k_strata_types_ConstraintId_cmp_19766963_k7f605e32__nm_init) }

fn k_strata_types_ConstraintId_cmp_19766963_kc1f9a094__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_kc1f9a094() -> Tstd_Ordering { __nm_konst(1856123074856701786u64, "k_strata_types_ConstraintId_cmp_19766963_kc1f9a094", k_strata_types_ConstraintId_cmp_19766963_kc1f9a094__nm_init) }

pub fn k_strata_types_ConstraintId_cmp_19766963_l_0(mut cp_1: Tstrata_types_ConstraintId, mut a0: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_ConstraintId_cmp_19766963_k7f605e32();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_ConstraintId_cmp_19766963_kc1f9a094();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_ConstraintId_cmp_19766963_k541e1cdc();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_ConstraintId_cmp_19766963_u(mut a0: Tstrata_types_ConstraintId, mut a1: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_ConstraintId_cmp_19766963_u_k5b156c20();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_ConstraintId_cmp_19766963_u_k6ccbd2a9();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_ConstraintId_cmp_19766963_u_k37120ad2();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_ConstraintId_cmp_19766963_u_k37120ad2__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_u_k37120ad2() -> Tstd_Ordering { __nm_konst(479298513114399264u64, "k_strata_types_ConstraintId_cmp_19766963_u_k37120ad2", k_strata_types_ConstraintId_cmp_19766963_u_k37120ad2__nm_init) }

fn k_strata_types_ConstraintId_cmp_19766963_u_k5b156c20__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_u_k5b156c20() -> Tstd_Ordering { __nm_konst(3390262182189410717u64, "k_strata_types_ConstraintId_cmp_19766963_u_k5b156c20", k_strata_types_ConstraintId_cmp_19766963_u_k5b156c20__nm_init) }

fn k_strata_types_ConstraintId_cmp_19766963_u_k6ccbd2a9__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_ConstraintId_cmp_19766963_u_k6ccbd2a9() -> Tstd_Ordering { __nm_konst(5404546395046576450u64, "k_strata_types_ConstraintId_cmp_19766963_u_k6ccbd2a9", k_strata_types_ConstraintId_cmp_19766963_u_k6ccbd2a9__nm_init) }

pub fn k_strata_types_ConstraintId_eq_b198476f_u(mut a0: Tstrata_types_ConstraintId, mut a1: Tstrata_types_ConstraintId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_10 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_8 = __f0;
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
return k_std_eq_u64_3c6fe15f_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_DurationMs_eq_136da20b_u(mut a0: Tstrata_types_DurationMs, mut a1: Tstrata_types_DurationMs) -> u8 {
return k_std_eq_u64_3c6fe15f_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_EmailAddress_eq_61d43e25_u(mut a0: Tstrata_types_EmailAddress, mut a1: Tstrata_types_EmailAddress) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_EntityKind_eq_74ebbaa8_u(mut a0: Tstrata_types_EntityKind, mut a1: Tstrata_types_EntityKind) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = Big::S(4i64);
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = Big::S(5i64);
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = Big::S(6i64);
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = Big::S(7i64);
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = Big::S(8i64);
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = Big::S(9i64);
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = Big::S(10i64);
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = Big::S(11i64);
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = Big::S(12i64);
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = Big::S(13i64);
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = Big::S(14i64);
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = Big::S(15i64);
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = Big::S(16i64);
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = Big::S(17i64);
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = Big::S(18i64);
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = Big::S(19i64);
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = Big::S(20i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_EntityKind::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_EntityKind::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_types_EntityKind::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_types_EntityKind::C4 => {
r_2 = Big::S(4i64);
}
__nm_Tstrata_types_EntityKind::C5 => {
r_2 = Big::S(5i64);
}
__nm_Tstrata_types_EntityKind::C6 => {
r_2 = Big::S(6i64);
}
__nm_Tstrata_types_EntityKind::C7 => {
r_2 = Big::S(7i64);
}
__nm_Tstrata_types_EntityKind::C8 => {
r_2 = Big::S(8i64);
}
__nm_Tstrata_types_EntityKind::C9 => {
r_2 = Big::S(9i64);
}
__nm_Tstrata_types_EntityKind::C10 => {
r_2 = Big::S(10i64);
}
__nm_Tstrata_types_EntityKind::C11 => {
r_2 = Big::S(11i64);
}
__nm_Tstrata_types_EntityKind::C12 => {
r_2 = Big::S(12i64);
}
__nm_Tstrata_types_EntityKind::C13 => {
r_2 = Big::S(13i64);
}
__nm_Tstrata_types_EntityKind::C14 => {
r_2 = Big::S(14i64);
}
__nm_Tstrata_types_EntityKind::C15 => {
r_2 = Big::S(15i64);
}
__nm_Tstrata_types_EntityKind::C16 => {
r_2 = Big::S(16i64);
}
__nm_Tstrata_types_EntityKind::C17 => {
r_2 = Big::S(17i64);
}
__nm_Tstrata_types_EntityKind::C18 => {
r_2 = Big::S(18i64);
}
__nm_Tstrata_types_EntityKind::C19 => {
r_2 = Big::S(19i64);
}
__nm_Tstrata_types_EntityKind::C20 => {
r_2 = Big::S(20i64);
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C4 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C5 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C6 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C7 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C8 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C9 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C10 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C11 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C12 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C13 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C14 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C15 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C16 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C17 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C18 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C19 => {
r_5 = 1u8;
}
__nm_Tstrata_types_EntityKind::C20 => {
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

pub fn k_strata_types_FieldDef_eq_2d64e660_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>> = (Arc::new(|_p0: Tstrata_types_PersonalDeclaration| -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>>);
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>> = (Arc::new(|_p0: Tstrata_types_Normalisation| -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>>);
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
t_0 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
t_2 = k_strata_types_FieldType_eq_ed28b960_u(a0.f_2, a1.f_2);
if (t_2) != 0 {
t_3 = k_std_eq_bool_1051e979_u(a0.f_3, a1.f_3);
if (t_3) != 0 {
t_4 = k_std_eq_bool_1051e979_u(a0.f_4, a1.f_4);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_6 = k_std_Option_eq_bcc6a724_u(t_5, a0.f_5, a1.f_5);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_8 = k_std_Option_eq_bcc6a724_u(t_7, a0.f_6, a1.f_6);
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> { k_strata_types_PersonalDeclaration_eq_b6b4913a(_a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>>) };
t_10 = k_std_Option_eq_abd4fb13_u(t_9, a0.f_7, a1.f_7);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_Normalisation| -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8> { k_strata_types_Normalisation_eq_2499cd6a(_a0) }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<dyn Fn(Tstrata_types_Normalisation) -> u8>>) };
t_12 = k_std_Option_eq_904ec054_u(t_11, a0.f_8, a1.f_8);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_14 = k_std_Option_eq_bcc6a724_u(t_13, a0.f_9, a1.f_9);
} else {
r_14 = 0u8;
}
r_15 = r_14;
} else {
r_15 = 0u8;
}
r_16 = r_15;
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

pub fn k_strata_types_FieldType_eq_ed28b960_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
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
let mut v_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_33: u64 = 0u64;
let mut v_34: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_35: u8 = 0u8;
let mut v_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_37: u64 = 0u64;
let mut v_38: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_41: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_43: u64 = 0u64;
let mut v_44: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_17 = __f0;
v_18 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_19 = __f0;
v_20 = __f1;
t_21 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_17, v_19);
if (t_21) != 0 {
r_22 = k_strata_types_OnDelete_eq_aa966df6_u(v_18, v_20);
} else {
r_22 = 0u8;
}
r_27 = r_22;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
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
v_28 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_29 = __f0;
v_30 = __f1;
r_35 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_31 = __f0;
tcp_a0 = v_28;
tcp_a1 = v_31;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_32 = __f0;
v_33 = __f1;
v_34 = __f2;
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
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_39 = __f0;
v_40 = __f1;
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_41 = __f0;
r_51 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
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

fn k_strata_types_HeldOperationId_cmp_996c561b_k0806bc29__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_HeldOperationId_cmp_996c561b_k0806bc29() -> Tstd_Ordering { __nm_konst(9438716480768315668u64, "k_strata_types_HeldOperationId_cmp_996c561b_k0806bc29", k_strata_types_HeldOperationId_cmp_996c561b_k0806bc29__nm_init) }

fn k_strata_types_HeldOperationId_cmp_996c561b_k7ecdccd3__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_HeldOperationId_cmp_996c561b_k7ecdccd3() -> Tstd_Ordering { __nm_konst(15099191482602326456u64, "k_strata_types_HeldOperationId_cmp_996c561b_k7ecdccd3", k_strata_types_HeldOperationId_cmp_996c561b_k7ecdccd3__nm_init) }

fn k_strata_types_HeldOperationId_cmp_996c561b_k9bef127c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_HeldOperationId_cmp_996c561b_k9bef127c() -> Tstd_Ordering { __nm_konst(3728361681678288614u64, "k_strata_types_HeldOperationId_cmp_996c561b_k9bef127c", k_strata_types_HeldOperationId_cmp_996c561b_k9bef127c__nm_init) }

pub fn k_strata_types_HeldOperationId_cmp_996c561b_l_0(mut cp_1: Tstrata_types_HeldOperationId, mut a0: Tstrata_types_HeldOperationId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_HeldOperationId_cmp_996c561b_k7ecdccd3();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_HeldOperationId_cmp_996c561b_k0806bc29();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_HeldOperationId_cmp_996c561b_k9bef127c();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded(mut a0: Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Tstd_Ordering { k_strata_types_HoldRuleId_cmp_8eca5ded_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>) };
}

fn k_strata_types_HoldRuleId_cmp_8eca5ded_k1956c16c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded_k1956c16c() -> Tstd_Ordering { __nm_konst(12299419267924899285u64, "k_strata_types_HoldRuleId_cmp_8eca5ded_k1956c16c", k_strata_types_HoldRuleId_cmp_8eca5ded_k1956c16c__nm_init) }

fn k_strata_types_HoldRuleId_cmp_8eca5ded_k5c36fa5d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded_k5c36fa5d() -> Tstd_Ordering { __nm_konst(13258589207132489720u64, "k_strata_types_HoldRuleId_cmp_8eca5ded_k5c36fa5d", k_strata_types_HoldRuleId_cmp_8eca5ded_k5c36fa5d__nm_init) }

fn k_strata_types_HoldRuleId_cmp_8eca5ded_kf5a970ee__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded_kf5a970ee() -> Tstd_Ordering { __nm_konst(10257709722242781837u64, "k_strata_types_HoldRuleId_cmp_8eca5ded_kf5a970ee", k_strata_types_HoldRuleId_cmp_8eca5ded_kf5a970ee__nm_init) }

pub fn k_strata_types_HoldRuleId_cmp_8eca5ded_l_0(mut cp_1: Tstrata_types_HoldRuleId, mut a0: Tstrata_types_HoldRuleId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_HoldRuleId_cmp_8eca5ded_k5c36fa5d();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_HoldRuleId_cmp_8eca5ded_kf5a970ee();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_HoldRuleId_cmp_8eca5ded_k1956c16c();
}
_ => {
__nm_trap();
}
}
}
return r_3;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
return k_strata_types_Uuid_eq_808983e9_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_InvitationId_cmp_faf3d958(mut a0: Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Tstd_Ordering { k_strata_types_InvitationId_cmp_faf3d958_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>) };
}

fn k_strata_types_InvitationId_cmp_faf3d958_k719f5311__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_InvitationId_cmp_faf3d958_k719f5311() -> Tstd_Ordering { __nm_konst(9686532968656947076u64, "k_strata_types_InvitationId_cmp_faf3d958_k719f5311", k_strata_types_InvitationId_cmp_faf3d958_k719f5311__nm_init) }

fn k_strata_types_InvitationId_cmp_faf3d958_ka19014cb__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_InvitationId_cmp_faf3d958_ka19014cb() -> Tstd_Ordering { __nm_konst(16356851705863869479u64, "k_strata_types_InvitationId_cmp_faf3d958_ka19014cb", k_strata_types_InvitationId_cmp_faf3d958_ka19014cb__nm_init) }

fn k_strata_types_InvitationId_cmp_faf3d958_kf8b26a78__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_InvitationId_cmp_faf3d958_kf8b26a78() -> Tstd_Ordering { __nm_konst(2490798809640943845u64, "k_strata_types_InvitationId_cmp_faf3d958_kf8b26a78", k_strata_types_InvitationId_cmp_faf3d958_kf8b26a78__nm_init) }

pub fn k_strata_types_InvitationId_cmp_faf3d958_l_0(mut cp_1: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_InvitationId_cmp_faf3d958_k719f5311();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_InvitationId_cmp_faf3d958_ka19014cb();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_InvitationId_cmp_faf3d958_kf8b26a78();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9(mut a0: Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Tstd_Ordering { k_strata_types_LedgerAmount_cmp_526942f9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerAmount_cmp_526942f9_k4aa471a5__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9_k4aa471a5() -> Tstd_Ordering { __nm_konst(331305153092295196u64, "k_strata_types_LedgerAmount_cmp_526942f9_k4aa471a5", k_strata_types_LedgerAmount_cmp_526942f9_k4aa471a5__nm_init) }

fn k_strata_types_LedgerAmount_cmp_526942f9_k7b1d7d76__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9_k7b1d7d76() -> Tstd_Ordering { __nm_konst(1724727153540877143u64, "k_strata_types_LedgerAmount_cmp_526942f9_k7b1d7d76", k_strata_types_LedgerAmount_cmp_526942f9_k7b1d7d76__nm_init) }

fn k_strata_types_LedgerAmount_cmp_526942f9_ka6791174__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerAmount_cmp_526942f9_ka6791174() -> Tstd_Ordering { __nm_konst(17021746770007506800u64, "k_strata_types_LedgerAmount_cmp_526942f9_ka6791174", k_strata_types_LedgerAmount_cmp_526942f9_ka6791174__nm_init) }

pub fn k_strata_types_LedgerAmount_cmp_526942f9_l_0(mut cp_1: Tstrata_types_LedgerAmount, mut a0: Tstrata_types_LedgerAmount) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_i64_bee64939_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_LedgerAmount_cmp_526942f9_k7b1d7d76();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_LedgerAmount_cmp_526942f9_ka6791174();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_LedgerAmount_cmp_526942f9_k4aa471a5();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c(mut a0: Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstd_Ordering { k_strata_types_LedgerLimit_cmp_9a85570c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b() -> Tstd_Ordering { __nm_konst(97876722565460004u64, "k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b", k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b__nm_init) }

fn k_strata_types_LedgerLimit_cmp_9a85570c_k348db229__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c_k348db229() -> Tstd_Ordering { __nm_konst(9911445945295568488u64, "k_strata_types_LedgerLimit_cmp_9a85570c_k348db229", k_strata_types_LedgerLimit_cmp_9a85570c_k348db229__nm_init) }

fn k_strata_types_LedgerLimit_cmp_9a85570c_kd1d5a010__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerLimit_cmp_9a85570c_kd1d5a010() -> Tstd_Ordering { __nm_konst(18120399650665977444u64, "k_strata_types_LedgerLimit_cmp_9a85570c_kd1d5a010", k_strata_types_LedgerLimit_cmp_9a85570c_kd1d5a010__nm_init) }

pub fn k_strata_types_LedgerLimit_cmp_9a85570c_l_0(mut cp_1: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>);
let mut t_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>);
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>>);
let mut t_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>>);
let mut t_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_15: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_17: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_18: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_19: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_20: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_21: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_22: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_23: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_24: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_strata_types_LedgerUnit_cmp_4ddc6f6a_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_24 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_4 = k_std_Option_cmp_cacbf1ff_u(t_3, cp_1.f_1, a0.f_1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_23 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { k_strata_types_LedgerAmount_cmp_526942f9(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>) };
t_6 = k_std_Option_cmp_fa44039e_u(t_5, cp_1.f_2, a0.f_2);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_22 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_7 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering> { k_strata_types_LedgerAmount_cmp_526942f9(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Tstd_Ordering>>) };
t_8 = k_std_Option_cmp_fa44039e_u(t_7, cp_1.f_3, a0.f_3);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_21 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_9 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_10 = k_std_Option_cmp_b4c06439_u(t_9, cp_1.f_4, a0.f_4);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_20 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_11 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> { k_strata_types_LedgerPeriod_cmp_08efea63(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>>) };
t_12 = k_std_Option_cmp_28b4aa03_u(t_11, cp_1.f_5, a0.f_5);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_19 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> { k_strata_types_LedgerScope_cmp_c542dab1(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>>) };
t_14 = k_std_Option_cmp_8319e5e9_u(t_13, cp_1.f_6, a0.f_6);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_18 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
t_15 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_bool_a94df41e(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_16 = k_std_Option_cmp_4f70d97c_u(t_15, cp_1.f_7, a0.f_7);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_17 = k_strata_types_LedgerLimit_cmp_9a85570c_k348db229();
}
__nm_Tstd_Ordering::C1 => {
r_17 = k_strata_types_LedgerLimit_cmp_9a85570c_kd1d5a010();
}
__nm_Tstd_Ordering::C2 => {
r_17 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
__nm_Tstd_Ordering::C2 => {
r_18 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
__nm_Tstd_Ordering::C2 => {
r_19 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
__nm_Tstd_Ordering::C2 => {
r_20 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
__nm_Tstd_Ordering::C2 => {
r_21 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
__nm_Tstd_Ordering::C2 => {
r_22 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
__nm_Tstd_Ordering::C2 => {
r_23 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
__nm_Tstd_Ordering::C2 => {
r_24 = k_strata_types_LedgerLimit_cmp_9a85570c_k0aed404b();
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8(mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstd_Ordering { k_strata_types_LedgerOwner_cmp_5f87f7d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0() -> Tstd_Ordering { __nm_konst(1723779093919216746u64, "k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0", k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0__nm_init) }

fn k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5() -> Tstd_Ordering { __nm_konst(942515174749578209u64, "k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5", k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5__nm_init) }

fn k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e() -> Tstd_Ordering { __nm_konst(83019871479276947u64, "k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e", k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e__nm_init) }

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
r_26 = k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e();
} else {
t_11 = __nm_blt(x_9, x_5);
if (t_11) != 0 {
r_25 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0();
} else {
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_12 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_13 = __f0;
t_14 = k_strata_types_PrincipalId_cmp_9022100c_u(v_12, v_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_15 = k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e();
}
__nm_Tstd_Ordering::C1 => {
r_15 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5();
}
__nm_Tstd_Ordering::C2 => {
r_15 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0();
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_16 = __f0;
r_17 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5();
}
_ => {
__nm_trap();
}
}
}
r_24 = r_17;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_18 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_19 = __f0;
r_23 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_types_LedgerPoolName_cmp_98c5684b_u(v_18, v_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_22 = k_strata_types_LedgerOwner_cmp_5f87f7d8_kee01bf2e();
}
__nm_Tstd_Ordering::C1 => {
r_22 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k2beef0d5();
}
__nm_Tstd_Ordering::C2 => {
r_22 = k_strata_types_LedgerOwner_cmp_5f87f7d8_k0ae71ee0();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_11 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_12 = __f0;
r_14 = k_strata_types_PrincipalId_eq_f32e258b_u(v_11, v_12);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_13 = __f0;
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
v_15 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_16 = __f0;
r_18 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_17 = __f0;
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

pub fn k_strata_types_LedgerOwner_eq_b29c5b6e_u(mut a0: Tstrata_types_LedgerOwner, mut a1: Tstrata_types_LedgerOwner) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_12: u8 = 0u8;
let mut v_13: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0.clone();
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_1 = __f0.clone();
r_2 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_4 = __f0.clone();
r_6 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = __nm_beq(x_3, x_7);
if (t_8) != 0 {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_9 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_10 = __f0;
r_12 = k_strata_types_PrincipalId_eq_f32e258b_u(v_9, v_10);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_11 = __f0;
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_12;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_14 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_15 = __f0;
r_16 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_13, v_15);
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
return r_18;
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63(mut a0: Tstrata_types_LedgerPeriod) -> Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Tstd_Ordering { k_strata_types_LedgerPeriod_cmp_08efea63_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a() -> Tstd_Ordering { __nm_konst(15840477324813529959u64, "k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a", k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a__nm_init) }

fn k_strata_types_LedgerPeriod_cmp_08efea63_k2ccb5ec2__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63_k2ccb5ec2() -> Tstd_Ordering { __nm_konst(11043824515708403088u64, "k_strata_types_LedgerPeriod_cmp_08efea63_k2ccb5ec2", k_strata_types_LedgerPeriod_cmp_08efea63_k2ccb5ec2__nm_init) }

fn k_strata_types_LedgerPeriod_cmp_08efea63_k536e9f95__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerPeriod_cmp_08efea63_k536e9f95() -> Tstd_Ordering { __nm_konst(8383989276349855501u64, "k_strata_types_LedgerPeriod_cmp_08efea63_k536e9f95", k_strata_types_LedgerPeriod_cmp_08efea63_k536e9f95__nm_init) }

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
match Arc::unwrap_or_clone(__nm_s.v) {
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
r_10 = k_strata_types_LedgerPeriod_cmp_08efea63_k536e9f95();
} else {
t_7 = __nm_blt(x_5, x_3);
if (t_7) != 0 {
r_9 = k_strata_types_LedgerPeriod_cmp_08efea63_k2ccb5ec2();
} else {
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_8 = k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a();
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_8 = k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a();
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_8 = k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a();
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_8 = k_strata_types_LedgerPeriod_cmp_08efea63_k282b988a();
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

fn k_strata_types_LedgerPoolName_cmp_98c5684b_k4b8307c4__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b_k4b8307c4() -> Tstd_Ordering { __nm_konst(12716621013418831300u64, "k_strata_types_LedgerPoolName_cmp_98c5684b_k4b8307c4", k_strata_types_LedgerPoolName_cmp_98c5684b_k4b8307c4__nm_init) }

fn k_strata_types_LedgerPoolName_cmp_98c5684b_kbaec85bb__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b_kbaec85bb() -> Tstd_Ordering { __nm_konst(3775896439848133716u64, "k_strata_types_LedgerPoolName_cmp_98c5684b_kbaec85bb", k_strata_types_LedgerPoolName_cmp_98c5684b_kbaec85bb__nm_init) }

fn k_strata_types_LedgerPoolName_cmp_98c5684b_kc0a4af65__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b_kc0a4af65() -> Tstd_Ordering { __nm_konst(18267144733951665993u64, "k_strata_types_LedgerPoolName_cmp_98c5684b_kc0a4af65", k_strata_types_LedgerPoolName_cmp_98c5684b_kc0a4af65__nm_init) }

pub fn k_strata_types_LedgerPoolName_cmp_98c5684b_l_0(mut cp_1: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_LedgerPoolName_cmp_98c5684b_kbaec85bb();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_LedgerPoolName_cmp_98c5684b_kc0a4af65();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_LedgerPoolName_cmp_98c5684b_k4b8307c4();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_LedgerPoolName_eq_c1f66e0f_u(mut a0: Tstrata_types_LedgerPoolName, mut a1: Tstrata_types_LedgerPoolName) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1(mut a0: Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Tstd_Ordering { k_strata_types_LedgerScope_cmp_c542dab1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerScope_cmp_c542dab1_k54bfcbad__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1_k54bfcbad() -> Tstd_Ordering { __nm_konst(14943318243569947078u64, "k_strata_types_LedgerScope_cmp_c542dab1_k54bfcbad", k_strata_types_LedgerScope_cmp_c542dab1_k54bfcbad__nm_init) }

fn k_strata_types_LedgerScope_cmp_c542dab1_kc269a355__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1_kc269a355() -> Tstd_Ordering { __nm_konst(16736743556193211629u64, "k_strata_types_LedgerScope_cmp_c542dab1_kc269a355", k_strata_types_LedgerScope_cmp_c542dab1_kc269a355__nm_init) }

fn k_strata_types_LedgerScope_cmp_c542dab1_kf3a827e7__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerScope_cmp_c542dab1_kf3a827e7() -> Tstd_Ordering { __nm_konst(9194750991663966426u64, "k_strata_types_LedgerScope_cmp_c542dab1_kf3a827e7", k_strata_types_LedgerScope_cmp_c542dab1_kf3a827e7__nm_init) }

pub fn k_strata_types_LedgerScope_cmp_c542dab1_l_0(mut cp_1: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerScope) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_LedgerScope_cmp_c542dab1_k54bfcbad();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_LedgerScope_cmp_c542dab1_kf3a827e7();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_LedgerScope_cmp_c542dab1_kc269a355();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstd_Ordering { k_strata_types_LedgerUnit_cmp_4ddc6f6a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>) };
}

fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_k4c3e1c51__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_k4c3e1c51() -> Tstd_Ordering { __nm_konst(1357085491132131533u64, "k_strata_types_LedgerUnit_cmp_4ddc6f6a_k4c3e1c51", k_strata_types_LedgerUnit_cmp_4ddc6f6a_k4c3e1c51__nm_init) }

fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_k9045a9ae__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_k9045a9ae() -> Tstd_Ordering { __nm_konst(2937077292095046026u64, "k_strata_types_LedgerUnit_cmp_4ddc6f6a_k9045a9ae", k_strata_types_LedgerUnit_cmp_4ddc6f6a_k9045a9ae__nm_init) }

fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_kbc5da670__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_kbc5da670() -> Tstd_Ordering { __nm_konst(15131897715374152807u64, "k_strata_types_LedgerUnit_cmp_4ddc6f6a_kbc5da670", k_strata_types_LedgerUnit_cmp_4ddc6f6a_kbc5da670__nm_init) }

pub fn k_strata_types_LedgerUnit_cmp_4ddc6f6a_l_0(mut cp_1: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerUnit) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_LedgerUnit_cmp_4ddc6f6a_kbc5da670();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_LedgerUnit_cmp_4ddc6f6a_k4c3e1c51();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_LedgerUnit_cmp_4ddc6f6a_k9045a9ae();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_LedgerUnit_eq_f08e7539_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstrata_types_LedgerUnit) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_MessageCategoryId_eq_93a07191_u(mut a0: Tstrata_types_MessageCategoryId, mut a1: Tstrata_types_MessageCategoryId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_2 = k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
r_3 = k_std_eq_bool_1051e979_u(cp_1.f_1, a0.f_1);
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_strata_types_PersonalDeclaration_eq_b6b4913a(mut a0: Tstrata_types_PersonalDeclaration) -> Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> u8 { k_strata_types_PersonalDeclaration_eq_b6b4913a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> u8>) };
}

pub fn k_strata_types_PersonalDeclaration_eq_b6b4913a_l_0(mut cp_1: Tstrata_types_PersonalDeclaration, mut a0: Tstrata_types_PersonalDeclaration) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_2 = k_strata_types_PersonalKind_eq_db907383_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_strata_types_DataSubject_eq_e764c435_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
r_4 = k_std_eq_bool_1051e979_u(cp_1.f_2, a0.f_2);
} else {
r_4 = 0u8;
}
r_5 = r_4;
} else {
r_5 = 0u8;
}
return r_5;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_PolicyId_cmp_5090e73e_u_k858b7f41();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_PolicyId_cmp_5090e73e_u_ka34ce523();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_PolicyId_cmp_5090e73e_u_kb9048d8a();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_PolicyId_cmp_5090e73e_u_k858b7f41__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_PolicyId_cmp_5090e73e_u_k858b7f41() -> Tstd_Ordering { __nm_konst(7040655701065221867u64, "k_strata_types_PolicyId_cmp_5090e73e_u_k858b7f41", k_strata_types_PolicyId_cmp_5090e73e_u_k858b7f41__nm_init) }

fn k_strata_types_PolicyId_cmp_5090e73e_u_ka34ce523__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_PolicyId_cmp_5090e73e_u_ka34ce523() -> Tstd_Ordering { __nm_konst(4476740447810548200u64, "k_strata_types_PolicyId_cmp_5090e73e_u_ka34ce523", k_strata_types_PolicyId_cmp_5090e73e_u_ka34ce523__nm_init) }

fn k_strata_types_PolicyId_cmp_5090e73e_u_kb9048d8a__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_PolicyId_cmp_5090e73e_u_kb9048d8a() -> Tstd_Ordering { __nm_konst(15721987325557412355u64, "k_strata_types_PolicyId_cmp_5090e73e_u_kb9048d8a", k_strata_types_PolicyId_cmp_5090e73e_u_kb9048d8a__nm_init) }

pub fn k_strata_types_PolicyId_eq_5f0816e1_u(mut a0: Tstrata_types_PolicyId, mut a1: Tstrata_types_PolicyId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_PrincipalId_eq_f32e258b(mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> u8 { k_strata_types_PrincipalId_eq_f32e258b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>) };
}

pub fn k_strata_types_PrincipalId_eq_f32e258b_l_0(mut cp_1: Tstrata_types_PrincipalId, mut a0: Tstrata_types_PrincipalId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e(mut a0: Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ProductId| -> Tstd_Ordering { k_strata_types_ProductId_cmp_4ebbee3e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>) };
}

fn k_strata_types_ProductId_cmp_4ebbee3e_k1b608ec5__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e_k1b608ec5() -> Tstd_Ordering { __nm_konst(16416659676552198576u64, "k_strata_types_ProductId_cmp_4ebbee3e_k1b608ec5", k_strata_types_ProductId_cmp_4ebbee3e_k1b608ec5__nm_init) }

fn k_strata_types_ProductId_cmp_4ebbee3e_k542fef7f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e_k542fef7f() -> Tstd_Ordering { __nm_konst(9141029415333051605u64, "k_strata_types_ProductId_cmp_4ebbee3e_k542fef7f", k_strata_types_ProductId_cmp_4ebbee3e_k542fef7f__nm_init) }

fn k_strata_types_ProductId_cmp_4ebbee3e_ke291ce89__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_ProductId_cmp_4ebbee3e_ke291ce89() -> Tstd_Ordering { __nm_konst(8613616212191613360u64, "k_strata_types_ProductId_cmp_4ebbee3e_ke291ce89", k_strata_types_ProductId_cmp_4ebbee3e_ke291ce89__nm_init) }

pub fn k_strata_types_ProductId_cmp_4ebbee3e_l_0(mut cp_1: Tstrata_types_ProductId, mut a0: Tstrata_types_ProductId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_ProductId_cmp_4ebbee3e_ke291ce89();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_ProductId_cmp_4ebbee3e_k1b608ec5();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_ProductId_cmp_4ebbee3e_k542fef7f();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_PublicationDef_eq_026cc2e1(mut a0: Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PublicationDef| -> u8 { k_strata_types_PublicationDef_eq_026cc2e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>) };
}

pub fn k_strata_types_PublicationDef_eq_026cc2e1_l_0(mut cp_1: Tstrata_types_PublicationDef, mut a0: Tstrata_types_PublicationDef) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>>);
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
t_2 = k_strata_types_FieldId_eq_929a38f5_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_std_eq_str_3d2bf7a2_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = k_std_eq_str_3d2bf7a2_u(cp_1.f_2, a0.f_2);
if (t_4) != 0 {
t_5 = k_std_eq_str_3d2bf7a2_u(cp_1.f_3, a0.f_3);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_7 = k_std_Option_eq_63c8ca36_u(t_6, cp_1.f_4, a0.f_4);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_9 = k_std_Option_eq_63c8ca36_u(t_8, cp_1.f_5, a0.f_5);
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_11 = k_std_Option_eq_b3ca4b85_u(t_10, cp_1.f_6, a0.f_6);
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> { k_strata_types_WorkflowId_eq_48098d37(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>>) };
t_13 = k_std_Option_eq_a5fb75a9_u(t_12, cp_1.f_7, a0.f_7);
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
r_15 = k_std_Option_eq_b3ca4b85_u(t_14, cp_1.f_8, a0.f_8);
} else {
r_15 = 0u8;
}
r_16 = r_15;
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

pub fn k_strata_types_QueryDef_eq_7e1e37d1_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_QueryDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>>);
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>);
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> u8>>);
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_14: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>);
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_TreeDef| -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_0 = k_strata_types_QueryId_eq_87ddd27b_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
t_1 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_3 = k_std_Option_eq_bcc6a724_u(t_2, a0.f_2, a1.f_2);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_5 = k_std_Set_eq_22a2ff86_u(t_4, a0.f_3, a1.f_3);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_OrderKey| -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8> { k_strata_types_OrderKey_eq_4f722fea(_a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<dyn Fn(Tstrata_types_OrderKey) -> u8>>) };
t_7 = k_std_eq_array_39107ebe_u(t_6, a0.f_4, a1.f_4);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
t_9 = k_std_Option_eq_b86af179_u(t_8, a0.f_5, a1.f_5);
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> { k_strata_types_AggregateDef_eq_0a62e4e8(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>>) };
t_11 = k_std_eq_array_911c454d(t_10);
t_12 = k_std_Option_eq_08d00887_u(t_11, a0.f_6, a1.f_6);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_14 = k_std_eq_array_2a1b7027(t_13);
t_15 = k_std_Option_eq_58e64cba_u(t_14, a0.f_7, a1.f_7);
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_types_TreeDef| -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> { k_strata_types_TreeDef_eq_71a376d0(_a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>>) };
r_17 = k_std_Option_eq_50ec1115_u(t_16, a0.f_8, a1.f_8);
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
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
return r_24;
}

pub fn k_strata_types_QueryId_cmp_af888ddf_u(mut a0: Tstrata_types_QueryId, mut a1: Tstrata_types_QueryId) -> Tstd_Ordering {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_QueryId_cmp_af888ddf_u_k241b5520();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_QueryId_cmp_af888ddf_u_kdc91a4e8();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_QueryId_cmp_af888ddf_u_k341a2a1c();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_QueryId_cmp_af888ddf_u_k241b5520__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_QueryId_cmp_af888ddf_u_k241b5520() -> Tstd_Ordering { __nm_konst(4414085580032715246u64, "k_strata_types_QueryId_cmp_af888ddf_u_k241b5520", k_strata_types_QueryId_cmp_af888ddf_u_k241b5520__nm_init) }

fn k_strata_types_QueryId_cmp_af888ddf_u_k341a2a1c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_QueryId_cmp_af888ddf_u_k341a2a1c() -> Tstd_Ordering { __nm_konst(7499597895849604052u64, "k_strata_types_QueryId_cmp_af888ddf_u_k341a2a1c", k_strata_types_QueryId_cmp_af888ddf_u_k341a2a1c__nm_init) }

fn k_strata_types_QueryId_cmp_af888ddf_u_kdc91a4e8__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_QueryId_cmp_af888ddf_u_kdc91a4e8() -> Tstd_Ordering { __nm_konst(15286296557744644589u64, "k_strata_types_QueryId_cmp_af888ddf_u_kdc91a4e8", k_strata_types_QueryId_cmp_af888ddf_u_kdc91a4e8__nm_init) }

pub fn k_strata_types_QueryId_eq_87ddd27b_u(mut a0: Tstrata_types_QueryId, mut a1: Tstrata_types_QueryId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_RenditionDef_eq_dec804a0(mut a0: Tstrata_types_RenditionDef) -> Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> u8 { k_strata_types_RenditionDef_eq_dec804a0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> u8>) };
}

pub fn k_strata_types_RenditionDef_eq_dec804a0_l_0(mut cp_1: Tstrata_types_RenditionDef, mut a0: Tstrata_types_RenditionDef) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_2 = k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_std_eq_u32_707facfb_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = k_std_eq_u32_707facfb_u(cp_1.f_2, a0.f_2);
if (t_4) != 0 {
r_5 = k_std_eq_str_3d2bf7a2_u(cp_1.f_3, a0.f_3);
} else {
r_5 = 0u8;
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
r_7 = r_6;
} else {
r_7 = 0u8;
}
return r_7;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_11 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_12 = __f0;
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
v_13 = __f0;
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
v_15 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_16 = __f0;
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
v_17 = __f0;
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
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_2 = k_std_eq_u32_707facfb_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
r_3 = k_strata_types_RetentionStart_eq_ee5b88d1_u(cp_1.f_1, a0.f_1);
} else {
r_3 = 0u8;
}
return r_3;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_10 = 1u8;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_10 = 1u8;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_7 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_8 = __f0;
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
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_RowJoin_eq_85f7a29a(mut a0: Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RowJoin| -> u8 { k_strata_types_RowJoin_eq_85f7a29a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>) };
}

pub fn k_strata_types_RowJoin_eq_85f7a29a_l_0(mut cp_1: Tstrata_types_RowJoin, mut a0: Tstrata_types_RowJoin) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_8: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>);
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_2 = k_strata_types_QueryId_eq_87ddd27b_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_strata_types_AggregateId_eq_ff20ac64_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = k_std_eq_str_3d2bf7a2_u(cp_1.f_2, a0.f_2);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_6 = k_std_Map_eq_839ff9e1(t_5);
t_7 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_8 = (&*(t_6))(t_7);
r_9 = k_std_Option_eq_264023c3_u(t_8, cp_1.f_3, a0.f_3);
} else {
r_9 = 0u8;
}
r_10 = r_9;
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_RowMark_eq_33f90301(mut a0: Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RowMark| -> u8 { k_strata_types_RowMark_eq_33f90301_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> u8>) };
}

pub fn k_strata_types_RowMark_eq_33f90301_l_0(mut cp_1: Tstrata_types_RowMark, mut a0: Tstrata_types_RowMark) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_8: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> u8>>);
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_2 = k_strata_types_QueryId_eq_87ddd27b_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_strata_types_AggregateId_eq_ff20ac64_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = k_std_eq_str_3d2bf7a2_u(cp_1.f_2, a0.f_2);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_6 = k_std_Map_eq_839ff9e1(t_5);
t_7 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_8 = (&*(t_6))(t_7);
r_9 = k_std_Option_eq_264023c3_u(t_8, cp_1.f_3, a0.f_3);
} else {
r_9 = 0u8;
}
r_10 = r_9;
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_types_RunAs_eq_5535ee60_u(mut a0: Tstrata_types_RunAs, mut a1: Tstrata_types_RunAs) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
return k_std_Set_eq_5f16b764_u(t_0, a0.f_0, a1.f_0);
}

pub fn k_strata_types_SchemaVersion_eq_e65f4111_u(mut a0: Tstrata_types_SchemaVersion, mut a1: Tstrata_types_SchemaVersion) -> u8 {
return k_std_eq_u64_3c6fe15f_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_SegmentId_eq_70eafeff(mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_types_SegmentId_eq_70eafeff_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
}

pub fn k_strata_types_SegmentId_eq_70eafeff_l_0(mut cp_1: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_Uuid_eq_808983e9_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_SegmentId_eq_70eafeff_u(mut a0: Tstrata_types_SegmentId, mut a1: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_Uuid_eq_808983e9_u(a0.f_0, a1.f_0);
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_14 = __f0;
r_17 = k_strata_types_PrincipalId_eq_f32e258b_u(v_13, v_14);
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_15 = __f0;
r_17 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_16 = __f0;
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
v_18 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_19 = __f0;
r_22 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_20 = __f0;
r_22 = k_strata_types_EmailAddress_eq_61d43e25_u(v_18, v_20);
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_21 = __f0;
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
v_23 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_24 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_25 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_26 = __f0;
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
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b(mut a0: Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Tstd_Ordering { k_strata_types_SeparationId_cmp_674b3f4b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>) };
}

fn k_strata_types_SeparationId_cmp_674b3f4b_k15d2aca5__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b_k15d2aca5() -> Tstd_Ordering { __nm_konst(17026578169568268221u64, "k_strata_types_SeparationId_cmp_674b3f4b_k15d2aca5", k_strata_types_SeparationId_cmp_674b3f4b_k15d2aca5__nm_init) }

fn k_strata_types_SeparationId_cmp_674b3f4b_k6ed420d3__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b_k6ed420d3() -> Tstd_Ordering { __nm_konst(1180989899184485303u64, "k_strata_types_SeparationId_cmp_674b3f4b_k6ed420d3", k_strata_types_SeparationId_cmp_674b3f4b_k6ed420d3__nm_init) }

fn k_strata_types_SeparationId_cmp_674b3f4b_kf6ff2382__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_SeparationId_cmp_674b3f4b_kf6ff2382() -> Tstd_Ordering { __nm_konst(3850943284023961929u64, "k_strata_types_SeparationId_cmp_674b3f4b_kf6ff2382", k_strata_types_SeparationId_cmp_674b3f4b_kf6ff2382__nm_init) }

pub fn k_strata_types_SeparationId_cmp_674b3f4b_l_0(mut cp_1: Tstrata_types_SeparationId, mut a0: Tstrata_types_SeparationId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_SeparationId_cmp_674b3f4b_kf6ff2382();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_SeparationId_cmp_674b3f4b_k15d2aca5();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_SeparationId_cmp_674b3f4b_k6ed420d3();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_SettingId_cmp_3ef80148(mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstd_Ordering { k_strata_types_SettingId_cmp_3ef80148_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>) };
}

fn k_strata_types_SettingId_cmp_3ef80148_k1ed70973__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_SettingId_cmp_3ef80148_k1ed70973() -> Tstd_Ordering { __nm_konst(2377145713194466424u64, "k_strata_types_SettingId_cmp_3ef80148_k1ed70973", k_strata_types_SettingId_cmp_3ef80148_k1ed70973__nm_init) }

fn k_strata_types_SettingId_cmp_3ef80148_k9e3dfbfd__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_SettingId_cmp_3ef80148_k9e3dfbfd() -> Tstd_Ordering { __nm_konst(14596567921906371613u64, "k_strata_types_SettingId_cmp_3ef80148_k9e3dfbfd", k_strata_types_SettingId_cmp_3ef80148_k9e3dfbfd__nm_init) }

fn k_strata_types_SettingId_cmp_3ef80148_kd9fb22f2__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_SettingId_cmp_3ef80148_kd9fb22f2() -> Tstd_Ordering { __nm_konst(955918294308761248u64, "k_strata_types_SettingId_cmp_3ef80148_kd9fb22f2", k_strata_types_SettingId_cmp_3ef80148_kd9fb22f2__nm_init) }

pub fn k_strata_types_SettingId_cmp_3ef80148_l_0(mut cp_1: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_SettingId_cmp_3ef80148_k1ed70973();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_SettingId_cmp_3ef80148_kd9fb22f2();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_SettingId_cmp_3ef80148_k9e3dfbfd();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_SettingId_eq_2c123bba_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_Shape_eq_003b5d33_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_Shape) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_Shape::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_types_Shape::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_types_Shape::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_types_Shape::C4 => {
r_0 = Big::S(4i64);
}
__nm_Tstrata_types_Shape::C5 => {
r_0 = Big::S(5i64);
}
__nm_Tstrata_types_Shape::C6 => {
r_0 = Big::S(6i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_Shape::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_types_Shape::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_types_Shape::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_types_Shape::C4 => {
r_2 = Big::S(4i64);
}
__nm_Tstrata_types_Shape::C5 => {
r_2 = Big::S(5i64);
}
__nm_Tstrata_types_Shape::C6 => {
r_2 = Big::S(6i64);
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Shape::C6 => {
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

pub fn k_strata_types_StepName_cmp_44501c21(mut a0: Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepName| -> Tstd_Ordering { k_strata_types_StepName_cmp_44501c21_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>) };
}

fn k_strata_types_StepName_cmp_44501c21_k20fa4341__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_StepName_cmp_44501c21_k20fa4341() -> Tstd_Ordering { __nm_konst(11945452274725208484u64, "k_strata_types_StepName_cmp_44501c21_k20fa4341", k_strata_types_StepName_cmp_44501c21_k20fa4341__nm_init) }

fn k_strata_types_StepName_cmp_44501c21_k8458b3ac__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_StepName_cmp_44501c21_k8458b3ac() -> Tstd_Ordering { __nm_konst(10752574063022028855u64, "k_strata_types_StepName_cmp_44501c21_k8458b3ac", k_strata_types_StepName_cmp_44501c21_k8458b3ac__nm_init) }

fn k_strata_types_StepName_cmp_44501c21_kae796c8d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_StepName_cmp_44501c21_kae796c8d() -> Tstd_Ordering { __nm_konst(4687306163071845261u64, "k_strata_types_StepName_cmp_44501c21_kae796c8d", k_strata_types_StepName_cmp_44501c21_kae796c8d__nm_init) }

pub fn k_strata_types_StepName_cmp_44501c21_l_0(mut cp_1: Tstrata_types_StepName, mut a0: Tstrata_types_StepName) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_StepName_cmp_44501c21_kae796c8d();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_StepName_cmp_44501c21_k20fa4341();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_StepName_cmp_44501c21_k8458b3ac();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_StepName_eq_64bf1a56(mut a0: Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepName| -> u8 { k_strata_types_StepName_eq_64bf1a56_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> u8>) };
}

pub fn k_strata_types_StepName_eq_64bf1a56_l_0(mut cp_1: Tstrata_types_StepName, mut a0: Tstrata_types_StepName) -> u8 {
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_StepName_eq_64bf1a56_u(mut a0: Tstrata_types_StepName, mut a1: Tstrata_types_StepName) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_StepRetry_eq_6ab365c4(mut a0: Tstrata_types_StepRetry) -> Arc<dyn Fn(Tstrata_types_StepRetry) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StepRetry| -> u8 { k_strata_types_StepRetry_eq_6ab365c4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> u8>) };
}

pub fn k_strata_types_StepRetry_eq_6ab365c4_l_0(mut cp_1: Tstrata_types_StepRetry, mut a0: Tstrata_types_StepRetry) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>);
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_2 = k_std_eq_u32_707facfb_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
t_4 = k_std_Option_eq_f3259359_u(t_3, cp_1.f_1, a0.f_1);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8> { k_strata_types_DurationMs_eq_136da20b(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<dyn Fn(Tstrata_types_DurationMs) -> u8>>) };
r_6 = k_std_Option_eq_f3259359_u(t_5, cp_1.f_2, a0.f_2);
} else {
r_6 = 0u8;
}
r_7 = r_6;
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_types_SummaryDecl_eq_3a8cb45e(mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> u8 { k_strata_types_SummaryDecl_eq_3a8cb45e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> u8>) };
}

pub fn k_strata_types_SummaryDecl_eq_3a8cb45e_l_0(mut cp_1: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_SummaryDecl) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>);
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut r_5: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8> { k_strata_types_RoleId_eq_72a603d0(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> u8>>) };
t_3 = k_std_Set_eq_5f16b764_u(t_2, cp_1.f_0, a0.f_0);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
r_5 = k_std_Option_eq_b86af179_u(t_4, cp_1.f_1, a0.f_1);
} else {
r_5 = 0u8;
}
return r_5;
}

pub fn k_strata_types_TeamId_cmp_a2d988ce(mut a0: Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstd_Ordering { k_strata_types_TeamId_cmp_a2d988ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>) };
}

fn k_strata_types_TeamId_cmp_a2d988ce_k357f7a61__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TeamId_cmp_a2d988ce_k357f7a61() -> Tstd_Ordering { __nm_konst(16475484790182417689u64, "k_strata_types_TeamId_cmp_a2d988ce_k357f7a61", k_strata_types_TeamId_cmp_a2d988ce_k357f7a61__nm_init) }

fn k_strata_types_TeamId_cmp_a2d988ce_k7d2e8d75__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TeamId_cmp_a2d988ce_k7d2e8d75() -> Tstd_Ordering { __nm_konst(16535245950254443632u64, "k_strata_types_TeamId_cmp_a2d988ce_k7d2e8d75", k_strata_types_TeamId_cmp_a2d988ce_k7d2e8d75__nm_init) }

fn k_strata_types_TeamId_cmp_a2d988ce_kb684d61d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TeamId_cmp_a2d988ce_kb684d61d() -> Tstd_Ordering { __nm_konst(12513065023841758798u64, "k_strata_types_TeamId_cmp_a2d988ce_kb684d61d", k_strata_types_TeamId_cmp_a2d988ce_kb684d61d__nm_init) }

pub fn k_strata_types_TeamId_cmp_a2d988ce_l_0(mut cp_1: Tstrata_types_TeamId, mut a0: Tstrata_types_TeamId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_TeamId_cmp_a2d988ce_k357f7a61();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_TeamId_cmp_a2d988ce_k7d2e8d75();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_TeamId_cmp_a2d988ce_kb684d61d();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_TemplateId_cmp_c32069f7(mut a0: Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Tstd_Ordering { k_strata_types_TemplateId_cmp_c32069f7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>) };
}

fn k_strata_types_TemplateId_cmp_c32069f7_k5b2be8b6__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TemplateId_cmp_c32069f7_k5b2be8b6() -> Tstd_Ordering { __nm_konst(16081856939621703234u64, "k_strata_types_TemplateId_cmp_c32069f7_k5b2be8b6", k_strata_types_TemplateId_cmp_c32069f7_k5b2be8b6__nm_init) }

fn k_strata_types_TemplateId_cmp_c32069f7_k67aed56c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TemplateId_cmp_c32069f7_k67aed56c() -> Tstd_Ordering { __nm_konst(15565959193704442612u64, "k_strata_types_TemplateId_cmp_c32069f7_k67aed56c", k_strata_types_TemplateId_cmp_c32069f7_k67aed56c__nm_init) }

fn k_strata_types_TemplateId_cmp_c32069f7_ke1f43705__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TemplateId_cmp_c32069f7_ke1f43705() -> Tstd_Ordering { __nm_konst(9594433687480816065u64, "k_strata_types_TemplateId_cmp_c32069f7_ke1f43705", k_strata_types_TemplateId_cmp_c32069f7_ke1f43705__nm_init) }

pub fn k_strata_types_TemplateId_cmp_c32069f7_l_0(mut cp_1: Tstrata_types_TemplateId, mut a0: Tstrata_types_TemplateId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_TemplateId_cmp_c32069f7_k5b2be8b6();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_TemplateId_cmp_c32069f7_k67aed56c();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_TemplateId_cmp_c32069f7_ke1f43705();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_TemplateId_eq_670d6872_u(mut a0: Tstrata_types_TemplateId, mut a1: Tstrata_types_TemplateId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6(mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Tstd_Ordering { k_strata_types_TenantOperationId_cmp_177f04a6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>) };
}

fn k_strata_types_TenantOperationId_cmp_177f04a6_k404dedc5__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6_k404dedc5() -> Tstd_Ordering { __nm_konst(2597733314623360446u64, "k_strata_types_TenantOperationId_cmp_177f04a6_k404dedc5", k_strata_types_TenantOperationId_cmp_177f04a6_k404dedc5__nm_init) }

fn k_strata_types_TenantOperationId_cmp_177f04a6_k99eaf807__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6_k99eaf807() -> Tstd_Ordering { __nm_konst(2259408510591144109u64, "k_strata_types_TenantOperationId_cmp_177f04a6_k99eaf807", k_strata_types_TenantOperationId_cmp_177f04a6_k99eaf807__nm_init) }

fn k_strata_types_TenantOperationId_cmp_177f04a6_kd09628d6__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TenantOperationId_cmp_177f04a6_kd09628d6() -> Tstd_Ordering { __nm_konst(18406233968309463207u64, "k_strata_types_TenantOperationId_cmp_177f04a6_kd09628d6", k_strata_types_TenantOperationId_cmp_177f04a6_kd09628d6__nm_init) }

pub fn k_strata_types_TenantOperationId_cmp_177f04a6_l_0(mut cp_1: Tstrata_types_TenantOperationId, mut a0: Tstrata_types_TenantOperationId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_TenantOperationId_cmp_177f04a6_kd09628d6();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_TenantOperationId_cmp_177f04a6_k99eaf807();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_TenantOperationId_cmp_177f04a6_k404dedc5();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_TenantOperationId_eq_14ff8681_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_TenantOperationId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>> = (Arc::new(|_p0: i64| -> Arc<dyn Fn(i64) -> u8> { __nm_trap() }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>>);
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>> = (Arc::new(|_p0: u32| -> Arc<dyn Fn(u32) -> u8> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>);
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_2 = k_strata_types_TimeBucketUnit_eq_ddc7d5f8_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: i64| -> Arc<dyn Fn(i64) -> u8> { k_std_eq_i64_efb48aa2(_a0) }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(i64) -> u8>>) };
t_4 = k_std_Option_eq_9bb3911e_u(t_3, cp_1.f_1, a0.f_1);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: u32| -> Arc<dyn Fn(u32) -> u8> { k_std_eq_u32_707facfb(_a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(u32) -> u8>>) };
r_6 = k_std_Option_eq_b86af179_u(t_5, cp_1.f_2, a0.f_2);
} else {
r_6 = 0u8;
}
r_7 = r_6;
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_types_Timestamp_eq_9e38908b(mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> u8 { k_strata_types_Timestamp_eq_9e38908b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>) };
}

pub fn k_strata_types_Timestamp_eq_9e38908b_l_0(mut cp_1: Tstrata_types_Timestamp, mut a0: Tstrata_types_Timestamp) -> u8 {
return k_std_eq_i64_efb48aa2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_Timestamp_eq_9e38908b_u(mut a0: Tstrata_types_Timestamp, mut a1: Tstrata_types_Timestamp) -> u8 {
return k_std_eq_i64_efb48aa2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_TreeDef_eq_71a376d0(mut a0: Tstrata_types_TreeDef) -> Arc<dyn Fn(Tstrata_types_TreeDef) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TreeDef| -> u8 { k_strata_types_TreeDef_eq_71a376d0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> u8>) };
}

pub fn k_strata_types_TreeDef_eq_71a376d0_l_0(mut cp_1: Tstrata_types_TreeDef, mut a0: Tstrata_types_TreeDef) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_2 = k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_std_eq_str_3d2bf7a2_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
r_4 = k_std_eq_u32_707facfb_u(cp_1.f_2, a0.f_2);
} else {
r_4 = 0u8;
}
r_5 = r_4;
} else {
r_5 = 0u8;
}
return r_5;
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246(mut a0: Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Tstd_Ordering { k_strata_types_TriggerId_cmp_3c6b0246_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>) };
}

fn k_strata_types_TriggerId_cmp_3c6b0246_k7efd5518__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_k7efd5518() -> Tstd_Ordering { __nm_konst(17813353775977924646u64, "k_strata_types_TriggerId_cmp_3c6b0246_k7efd5518", k_strata_types_TriggerId_cmp_3c6b0246_k7efd5518__nm_init) }

fn k_strata_types_TriggerId_cmp_3c6b0246_kbca463c8__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_kbca463c8() -> Tstd_Ordering { __nm_konst(18254392252558585679u64, "k_strata_types_TriggerId_cmp_3c6b0246_kbca463c8", k_strata_types_TriggerId_cmp_3c6b0246_kbca463c8__nm_init) }

fn k_strata_types_TriggerId_cmp_3c6b0246_kca90b987__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_kca90b987() -> Tstd_Ordering { __nm_konst(4864584187756509726u64, "k_strata_types_TriggerId_cmp_3c6b0246_kca90b987", k_strata_types_TriggerId_cmp_3c6b0246_kca90b987__nm_init) }

pub fn k_strata_types_TriggerId_cmp_3c6b0246_l_0(mut cp_1: Tstrata_types_TriggerId, mut a0: Tstrata_types_TriggerId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_TriggerId_cmp_3c6b0246_kca90b987();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_TriggerId_cmp_3c6b0246_k7efd5518();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_TriggerId_cmp_3c6b0246_kbca463c8();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_u(mut a0: Tstrata_types_TriggerId, mut a1: Tstrata_types_TriggerId) -> Tstd_Ordering {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_TriggerId_cmp_3c6b0246_u_k0a98d52b();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_TriggerId_cmp_3c6b0246_u_k87fc00c2();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_TriggerId_cmp_3c6b0246_u_k0bbff28f();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_TriggerId_cmp_3c6b0246_u_k0a98d52b__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_u_k0a98d52b() -> Tstd_Ordering { __nm_konst(5420540021201577569u64, "k_strata_types_TriggerId_cmp_3c6b0246_u_k0a98d52b", k_strata_types_TriggerId_cmp_3c6b0246_u_k0a98d52b__nm_init) }

fn k_strata_types_TriggerId_cmp_3c6b0246_u_k0bbff28f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_u_k0bbff28f() -> Tstd_Ordering { __nm_konst(15251140826924041214u64, "k_strata_types_TriggerId_cmp_3c6b0246_u_k0bbff28f", k_strata_types_TriggerId_cmp_3c6b0246_u_k0bbff28f__nm_init) }

fn k_strata_types_TriggerId_cmp_3c6b0246_u_k87fc00c2__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TriggerId_cmp_3c6b0246_u_k87fc00c2() -> Tstd_Ordering { __nm_konst(11793025938150280895u64, "k_strata_types_TriggerId_cmp_3c6b0246_u_k87fc00c2", k_strata_types_TriggerId_cmp_3c6b0246_u_k87fc00c2__nm_init) }

pub fn k_strata_types_TriggerId_eq_bd3e3219_u(mut a0: Tstrata_types_TriggerId, mut a1: Tstrata_types_TriggerId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_Uuid_eq_808983e9_u(mut a0: Tstrata_types_Uuid, mut a1: Tstrata_types_Uuid) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_ViewDef_eq_a25380da_u(mut a0: Tstrata_types_ViewDef, mut a1: Tstrata_types_ViewDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_4: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>);
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_strata_types_ViewId_eq_65b841fe_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
t_2 = k_std_eq_str_3d2bf7a2_u(a0.f_2, a1.f_2);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> { k_strata_types_ViewSection_eq_bc1e26cb(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>>) };
r_5 = k_std_Map_eq_5e9d33d7_u(t_3, t_4, a0.f_3, a1.f_3);
} else {
r_5 = 0u8;
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
r_7 = r_6;
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_types_ViewId_cmp_1ee8baad(mut a0: Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewId| -> Tstd_Ordering { k_strata_types_ViewId_cmp_1ee8baad_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>) };
}

fn k_strata_types_ViewId_cmp_1ee8baad_k0734ae85__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_k0734ae85() -> Tstd_Ordering { __nm_konst(11498035192241921492u64, "k_strata_types_ViewId_cmp_1ee8baad_k0734ae85", k_strata_types_ViewId_cmp_1ee8baad_k0734ae85__nm_init) }

fn k_strata_types_ViewId_cmp_1ee8baad_k2723d872__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_k2723d872() -> Tstd_Ordering { __nm_konst(8854098619510701021u64, "k_strata_types_ViewId_cmp_1ee8baad_k2723d872", k_strata_types_ViewId_cmp_1ee8baad_k2723d872__nm_init) }

fn k_strata_types_ViewId_cmp_1ee8baad_kcba22035__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_kcba22035() -> Tstd_Ordering { __nm_konst(8940137273907117220u64, "k_strata_types_ViewId_cmp_1ee8baad_kcba22035", k_strata_types_ViewId_cmp_1ee8baad_kcba22035__nm_init) }

pub fn k_strata_types_ViewId_cmp_1ee8baad_l_0(mut cp_1: Tstrata_types_ViewId, mut a0: Tstrata_types_ViewId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_ViewId_cmp_1ee8baad_kcba22035();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_ViewId_cmp_1ee8baad_k2723d872();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_ViewId_cmp_1ee8baad_k0734ae85();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_u(mut a0: Tstrata_types_ViewId, mut a1: Tstrata_types_ViewId) -> Tstd_Ordering {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_ViewId_cmp_1ee8baad_u_k6dd23d36();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_ViewId_cmp_1ee8baad_u_kdbb48e2a();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_ViewId_cmp_1ee8baad_u_k02c36b97();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_ViewId_cmp_1ee8baad_u_k02c36b97__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_u_k02c36b97() -> Tstd_Ordering { __nm_konst(9819936423747779108u64, "k_strata_types_ViewId_cmp_1ee8baad_u_k02c36b97", k_strata_types_ViewId_cmp_1ee8baad_u_k02c36b97__nm_init) }

fn k_strata_types_ViewId_cmp_1ee8baad_u_k6dd23d36__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_u_k6dd23d36() -> Tstd_Ordering { __nm_konst(2898036437283300212u64, "k_strata_types_ViewId_cmp_1ee8baad_u_k6dd23d36", k_strata_types_ViewId_cmp_1ee8baad_u_k6dd23d36__nm_init) }

fn k_strata_types_ViewId_cmp_1ee8baad_u_kdbb48e2a__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_ViewId_cmp_1ee8baad_u_kdbb48e2a() -> Tstd_Ordering { __nm_konst(4934450262896254805u64, "k_strata_types_ViewId_cmp_1ee8baad_u_kdbb48e2a", k_strata_types_ViewId_cmp_1ee8baad_u_kdbb48e2a__nm_init) }

pub fn k_strata_types_ViewId_eq_65b841fe_u(mut a0: Tstrata_types_ViewId, mut a1: Tstrata_types_ViewId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_ViewSection_eq_bc1e26cb(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_types_ViewSection_eq_bc1e26cb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
}

pub fn k_strata_types_ViewSection_eq_bc1e26cb_l_0(mut cp_1: Tstrata_types_ViewSection, mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_4: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>);
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>>);
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>> = (Arc::new(|_p0: Tstrata_types_RowMark| -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>);
let mut t_16: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>> = (Arc::new(|_p0: Tstd_Map_cca7c101| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> u8>>);
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>);
let mut t_21: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>> = (Arc::new(|_p0: Tstd_Map_55f0dfeb| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> u8>>);
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
t_2 = k_strata_types_QueryId_eq_87ddd27b_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> { k_strata_types_ArgSource_eq_ec30aabd(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>>) };
t_5 = k_std_Map_eq_839ff9e1_u(t_3, t_4, cp_1.f_1, a0.f_1);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_7 = k_std_eq_array_2a1b7027_u(t_6, cp_1.f_2, a0.f_2);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_9 = k_std_eq_array_2a1b7027_u(t_8, cp_1.f_3, a0.f_3);
if (t_9) != 0 {
t_10 = k_std_eq_bool_1051e979_u(cp_1.f_4, a0.f_4);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8> { k_strata_types_AggregateId_eq_ff20ac64(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> u8>>) };
t_12 = k_std_Option_eq_682f0d11_u(t_11, cp_1.f_5, a0.f_5);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_14 = k_std_Map_eq_f462f580(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_RowMark| -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8> { k_strata_types_RowMark_eq_33f90301(_a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<dyn Fn(Tstrata_types_RowMark) -> u8>>) };
t_16 = (&*(t_14))(t_15);
t_17 = k_std_Option_eq_eab09e14_u(t_16, cp_1.f_6, a0.f_6);
if (t_17) != 0 {
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_19 = k_std_Map_eq_f8869516(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_RowJoin| -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8> { k_strata_types_RowJoin_eq_85f7a29a(_a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<dyn Fn(Tstrata_types_RowJoin) -> u8>>) };
t_21 = (&*(t_19))(t_20);
r_22 = k_std_Option_eq_977dbfea_u(t_21, cp_1.f_7, a0.f_7);
} else {
r_22 = 0u8;
}
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
r_25 = r_24;
} else {
r_25 = 0u8;
}
r_26 = r_25;
} else {
r_26 = 0u8;
}
r_27 = r_26;
} else {
r_27 = 0u8;
}
r_28 = r_27;
} else {
r_28 = 0u8;
}
return r_28;
}

pub fn k_strata_types_WorkflowDef_eq_55e65b68_u(mut a0: Tstrata_types_WorkflowDef, mut a1: Tstrata_types_WorkflowDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>>);
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_0 = k_strata_types_WorkflowId_eq_48098d37_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
t_1 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
t_2 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_2, a1.f_2);
if (t_2) != 0 {
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_4 = k_std_Set_eq_22a2ff86_u(t_3, a0.f_3, a1.f_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> { k_strata_types_WorkflowTransition_eq_915b5024(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>>) };
r_6 = k_std_eq_array_6fe8360a_u(t_5, a0.f_4, a1.f_4);
} else {
r_6 = 0u8;
}
r_7 = r_6;
} else {
r_7 = 0u8;
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
r_9 = r_8;
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_strata_types_WorkflowId_cmp_c259c6a7_u(mut a0: Tstrata_types_WorkflowId, mut a1: Tstrata_types_WorkflowId) -> Tstd_Ordering {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = k_std_cmp_str_ffdd67d4_u(a0.f_0, a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_types_WorkflowId_cmp_c259c6a7_u_k63b70bd6();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_types_WorkflowId_cmp_c259c6a7_u_kf64d6277();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_types_WorkflowId_cmp_c259c6a7_u_k2cd392ef();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_types_WorkflowId_cmp_c259c6a7_u_k2cd392ef__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_WorkflowId_cmp_c259c6a7_u_k2cd392ef() -> Tstd_Ordering { __nm_konst(8577579784302087764u64, "k_strata_types_WorkflowId_cmp_c259c6a7_u_k2cd392ef", k_strata_types_WorkflowId_cmp_c259c6a7_u_k2cd392ef__nm_init) }

fn k_strata_types_WorkflowId_cmp_c259c6a7_u_k63b70bd6__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_WorkflowId_cmp_c259c6a7_u_k63b70bd6() -> Tstd_Ordering { __nm_konst(1589113345864717569u64, "k_strata_types_WorkflowId_cmp_c259c6a7_u_k63b70bd6", k_strata_types_WorkflowId_cmp_c259c6a7_u_k63b70bd6__nm_init) }

fn k_strata_types_WorkflowId_cmp_c259c6a7_u_kf64d6277__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_WorkflowId_cmp_c259c6a7_u_kf64d6277() -> Tstd_Ordering { __nm_konst(5471776742969289118u64, "k_strata_types_WorkflowId_cmp_c259c6a7_u_kf64d6277", k_strata_types_WorkflowId_cmp_c259c6a7_u_kf64d6277__nm_init) }

pub fn k_strata_types_WorkflowId_eq_48098d37(mut a0: Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> u8 { k_strata_types_WorkflowId_eq_48098d37_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> u8>) };
}

pub fn k_strata_types_WorkflowId_eq_48098d37_l_0(mut cp_1: Tstrata_types_WorkflowId, mut a0: Tstrata_types_WorkflowId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_WorkflowId_eq_48098d37_u(mut a0: Tstrata_types_WorkflowId, mut a1: Tstrata_types_WorkflowId) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, a1.f_0);
}

pub fn k_strata_types_WorkflowTransition_eq_915b5024(mut a0: Tstrata_types_WorkflowTransition) -> Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_types_WorkflowTransition_eq_915b5024_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
}

pub fn k_strata_types_WorkflowTransition_eq_915b5024_l_0(mut cp_1: Tstrata_types_WorkflowTransition, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_2 = k_std_eq_str_3d2bf7a2_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
t_3 = k_std_eq_str_3d2bf7a2_u(cp_1.f_1, a0.f_1);
if (t_3) != 0 {
t_4 = k_std_eq_str_3d2bf7a2_u(cp_1.f_2, a0.f_2);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_6 = k_std_Option_eq_bcc6a724_u(t_5, cp_1.f_3, a0.f_3);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_9 = k_std_Map_eq_a4c56ef8_u(t_7, t_8, cp_1.f_4, a0.f_4);
} else {
r_9 = 0u8;
}
r_10 = r_9;
} else {
r_10 = 0u8;
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

