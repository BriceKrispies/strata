#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_strata_verification_evidence::*;

#[derive(Clone)]
pub struct Tstrata_verification_obligations_Obligation {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Arc<Vec<Arc<str>>>,
pub f_4: Arc<Vec<Arc<str>>>,
pub f_5: Arc<str>,
pub f_6: Tstrata_verification_evidence_Class,
}

impl Tstrata_verification_obligations_Obligation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_obligations_Obligation { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::<str>::from(""), f_6: Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) } } }
}

pub fn k_strata_verification_obligations_all_c2fd3b5e(mut a0: u8) -> Arc<Vec<Tstrata_verification_obligations_Obligation>> {
let mut t_0: Arc<Vec<Tstrata_verification_obligations_Obligation>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_verification_obligations_Obligation = Tstrata_verification_obligations_Obligation::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_verification_obligations_Obligation>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Tstrata_verification_obligations_Obligation = Tstrata_verification_obligations_Obligation::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_verification_obligations_Obligation>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Tstrata_verification_obligations_Obligation = Tstrata_verification_obligations_Obligation::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_verification_obligations_Obligation>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Tstrata_verification_obligations_Obligation = Tstrata_verification_obligations_Obligation::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_verification_obligations_Obligation>::new());
t_1 = Arc::new(Vec::<Arc<str>>::new());
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("step_preserves_wf"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("stepTenant_preserves_wf"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("lax_change_can_break_wf"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("step_preserves_refs"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("stepTenant_preserves_refs"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("delete_refused_while_referenced"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("delete_leaves_no_reference"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("stepTenant_preserves_unique"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("step_preserves_unique"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("stepTenant_preserves_distinct"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("create_duplicate_refused"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("update_duplicate_refused"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("define_unique_refused_over_duplicates"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("set_unique_refused_over_duplicates"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = { let mut __t = t_16; let __v = Arc::<str>::from("strata-verification::state_machine::every_accepted_state_satisfies_every_invariant"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::<str>::from("strata-kernel::behaviour::a_strict_migration_is_rejected_when_existing_records_would_not_conform"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_19 = k_strata_verification_obligations_obligati_7f5f4401_u(Arc::<str>::from("invariant_preservation"), Arc::<str>::from("Accepted transitions preserve the state invariant"), Arc::<str>::from("If every record of every tenant conforms to its schema, has an id below the counter, refers only to existing records, and no two records agree on a unique field or a composite constraint, then after any accepted strict step the same is true. Referential integrity holds after every accepted step, strict or not, and a delete leaves no record naming the deleted one."), t_15, t_18, Arc::<str>::from("The model's invariant is conformance to field types and required fields, an id below the counter, and single references within the one object type. Constraints, lists of references, references between types and workflow states are part of the Rust invariant and are covered only by the Rust property test. Unique fields and composite constraints are in the model (slice 3): their invariant is proved for the model, and the refusals are compared with the kernel on the fixtures. A grandfathered schema change is excluded on purpose, and `lax_change_can_break_wf` shows the exclusion is necessary."));
t_20 = { let mut __t = t_0; let __v = t_19; __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_21 = Arc::new(Vec::<Arc<str>>::new());
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("unauthorized_cannot_mutate"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("unauthorized_cannot_update"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_24 = { let mut __t = t_23; let __v = Arc::<str>::from("unauthorized_cannot_delete"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_25 = { let mut __t = t_24; let __v = Arc::<str>::from("missing_record_hidden_on_update"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = Arc::<str>::from("missing_record_hidden_on_delete"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = Arc::<str>::from("step_ok_authorized"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("default_deny_create"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = Arc::<str>::from("create_ok_permitted"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("system_never_permitted"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = { let mut __t = t_31; let __v = Arc::<str>::from("strata-kernel::properties::what_no_policy_authorises_is_rejected"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = Arc::<str>::from("strata-kernel::behaviour::writers_edit_only_their_own_notes"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = Arc::<str>::from("strata-kernel::behaviour::an_unauthorised_caller_cannot_tell_a_missing_record_from_an_existing_one"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = Arc::<str>::from("strata-substrate::publication_template::an_author_cannot_touch_another_authors_post"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_36 = k_strata_verification_obligations_obligati_7f5f4401_u(Arc::<str>::from("authorization"), Arc::<str>::from("An unauthorized principal cannot mutate a protected record"), Arc::<str>::from("A step is accepted only if the acting principal is authorized for it; an update or delete by a principal who may not edit the record is refused with `unauthorized`, and so is one of a record that does not exist by a principal who could edit no record it did not create."), t_30, t_35, Arc::<str>::from("The model's authorization is roles and policies as data (slice 6): members, role grants and policies whose conditions are slice 5 expressions, with default deny. Teams, scopes and automation principals are not modelled. The theorem covers the shape, not every policy a tenant can write."));
t_37 = { let mut __t = t_20; let __v = t_36; __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_38 = Arc::new(Vec::<Arc<str>>::new());
t_39 = { let mut __t = t_38; let __v = Arc::<str>::from("step_isolated"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = Arc::<str>::from("step_local"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_41 = Arc::new(Vec::<Arc<str>>::new());
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("strata-kernel::properties::a_step_never_touches_another_tenant"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("strata-storage-api::conformance::tenants_are_isolated"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = Arc::<str>::from("strata-backend::service::a_session_of_one_tenant_is_nobody_on_another"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_45 = k_strata_verification_obligations_obligati_7f5f4401_u(Arc::<str>::from("tenant_isolation"), Arc::<str>::from("A tenant-scoped transition cannot modify another tenant's data"), Arc::<str>::from("An accepted step addressed to one tenant leaves every other tenant unchanged, and its result for the addressed tenant does not depend on any other tenant's state."), t_40, t_44, Arc::<str>::from("Proved for the kernel-level world. Isolation in storage, sessions and the WebSocket path is established by tests, not by proof."));
t_46 = { let mut __t = t_37; let __v = t_45; __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_47 = Arc::new(Vec::<Arc<str>>::new());
t_48 = { let mut __t = t_47; let __v = Arc::<str>::from("step_deterministic"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_49 = Arc::new(Vec::<Arc<str>>::new());
t_50 = { let mut __t = t_49; let __v = Arc::<str>::from("strata-kernel::properties::transitions_are_deterministic"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_51 = { let mut __t = t_50; let __v = Arc::<str>::from("strata-simulation::simulation::the_same_scenario_gives_the_same_trace"); __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
t_52 = k_strata_verification_obligations_obligati_7f5f4401_u(Arc::<str>::from("determinism"), Arc::<str>::from("The same state, intent and context produce the same result"), Arc::<str>::from("`step` is a function: two evaluations on equal arguments are equal."), t_48, t_51, Arc::<str>::from("In Lean this is true of any function and carries no weight of its own. The substance is on the Rust side: the kernel has no clock, randomness, I/O or unordered iteration, which the purity scan and the trace-hash tests check."));
return { let mut __t = t_46; let __v = t_52; __nm_push("strata.verification.obligations.all", &mut __t, __v); __t };
}

pub fn k_strata_verification_obligations_obligati_7f5f4401_u(mut a0: Arc<str>, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Arc<Vec<Arc<str>>>, mut a4: Arc<Vec<Arc<str>>>, mut a5: Arc<str>) -> Tstrata_verification_obligations_Obligation {
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_verification_evidence_Class = Tstrata_verification_evidence_Class::__nm_zero();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_obligations_obligati_7f5f4401_u_l_0(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = 0u64;
t_4 = (a3.len() as u64);
'l_L_5: loop {
__nm_tick("strata.verification.obligations.obligation");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(a3[__nm_ix(t_3)].clone()); __nm_push("strata.verification.obligations.obligation", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
t_6 = Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) };
return Tstrata_verification_obligations_Obligation { f_0: a0, f_1: a1, f_2: a2, f_3: t_2, f_4: a4, f_5: a5, f_6: t_6 };
}

pub fn k_strata_verification_obligations_obligati_7f5f4401_u_l_0(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("Strata.")), &*(a0));
}

