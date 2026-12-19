module strata.storage_api.conformance.scope.

type $Pending :: Pending(intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, []), state: adt(strata.types.State, []), scope: adt(strata.storage_api.scope.CommitScope, []), commit: adt(strata.storage_api.Commit, [])).
note $Pending :: doc("rust crates/storage-api/src/conformance/scope.rs:14 conformance::scope::Pending -- A decision made on the view the store holds now, to be committed later.").

def $new_person :: arrow(str, [], adt(strata.types.Intent, [])).
$new_person(Name) := hole(adt(strata.types.Intent, []), "crates/storage-api/src/conformance/scope.rs:67").
note $new_person :: doc("rust crates/storage-api/src/conformance/scope.rs:67-72 conformance::scope::new_person").

def $note_by :: arrow(str, [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Intent, [])))).
$note_by(Title, Slug, Author) := hole(adt(strata.types.Intent, []), "crates/storage-api/src/conformance/scope.rs:211").
note $note_by :: doc("rust crates/storage-api/src/conformance/scope.rs:211-220 conformance::scope::note_by").

def $person_id :: arrow(adt(strata.types.TransitionResult, []), [], adt(strata.types.RecordId, [])).
$person_id(Transition) := hole(adt(strata.types.RecordId, []), "crates/storage-api/src/conformance/scope.rs:204").
note $person_id :: doc("rust crates/storage-api/src/conformance/scope.rs:204-209 conformance::scope::person_id").

def $written_of :: arrow(adt(strata.storage_api.conformance.scope.Pending, []), [], set(str)).
$written_of(Pending) := hole(set(str), "crates/storage-api/src/conformance/scope.rs:259").
note $written_of :: doc("rust crates/storage-api/src/conformance/scope.rs:259-261 conformance::scope::written_of").

