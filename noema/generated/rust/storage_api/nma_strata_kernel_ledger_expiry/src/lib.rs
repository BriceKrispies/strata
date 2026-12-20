#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_set::*;
use nma_strata_types::*;

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(mut a0: Arc<Vec<Tstrata_types_LedgerAccount>>, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_15: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_31: i64 = 0i64;
let mut t_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_33: i64 = 0i64;
let mut t_34: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_35: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_36: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut x_47: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut r_50: Big = Big::default();
let mut x_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut x_54: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount> = (Arc::new(|_p0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>);
let mut t_57: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = t_2.f_2.clone();
t_7 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_6, a1.clone());
if (t_7) != 0 {
t_8 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(t_2.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_15 = t_1;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = (((t_10) <= (t_11)) as u8);
if (t_12) != 0 {
t_13 = Tstd_Tuple2_4b7f28fd { f_0: t_2, f_1: v_9 };
r_14 = { let mut __t = t_1; let __v = t_13; __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut __t, __v); __t };
} else {
r_14 = t_1;
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = t_1;
}
t_1 = r_16;
t_3 = (t_3).wrapping_add(1u64);
}
x_17 = t_1;
t_18 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_19 = t_18;
t_21 = 0u64;
t_22 = (x_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = x_17[__nm_ix(t_21)].clone();
t_24 = Big::S(0i64);
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_19.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_19[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.clone();
x_31 = t_30.f_0.clone();
t_32 = t_20.f_1.clone();
x_33 = t_32.f_0.clone();
t_34 = t_26.f_0.clone();
x_35 = t_34.f_0.clone();
t_36 = t_20.f_0.clone();
x_37 = t_36.f_0.clone();
t_38 = (((x_31) < (x_33)) as u8);
if (t_38) != 0 {
r_43 = 1u8;
} else {
t_39 = (((x_33) < (x_31)) as u8);
if (t_39) != 0 {
r_42 = 0u8;
} else {
t_40 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(x_35, x_37);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
if (r_43) != 0 {
t_44 = Big::S(1i64);
r_45 = __nm_badd(t_25, t_44);
} else {
r_45 = t_25;
}
t_25 = r_45;
t_27 = (t_27).wrapping_add(1u64);
}
x_46 = t_25;
t_19 = k_std_array_insert_at_b818da3b_u(t_19, x_46, t_20);
t_21 = (t_21).wrapping_add(1u64);
}
x_47 = t_19;
t_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = __nm_blt(a3.clone(), t_48);
if (t_49) != 0 {
r_50 = a3;
} else {
r_50 = __nm_bofu((((x_47.len() as u64)) as u128));
}
x_51 = r_50;
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(x_51.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_52.clone()), x_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.due_accounts", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_54 = __nm_arr_slice("strata.kernel.ledger_expiry.due_accounts", x_47, ((__nm_btos(t_52)) as u64), ((__nm_btos(x_51)) as u64));
t_56 = { (Arc::new(move |_a0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>) };
t_57 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
{ let __v = (&*(t_56.clone()))(x_54[__nm_ix(t_58)].clone()); __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut t_57, __v); }
t_58 = (t_58).wrapping_add(1u64);
}
return t_57;
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(mut a0: Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount {
return a0.f_0.clone();
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_b2614e51 {
let mut t_0: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_9: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_10: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_10 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.oldest_bucket", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = v_1[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = t_7.f_0.clone();
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_8)) };
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

