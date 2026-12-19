module strata.kernel.object_meta.

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:61").
note $apply :: doc("rust crates/kernel/src/object_meta.rs:61-140 object_meta::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it. Setting a declaration replaces the one there; clearing one that is not declared, and changing an object type that does not exist, is refused.").

def $deleted_records :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]))).
$deleted_records(Lookup, Changes) := hole(adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]), "crates/kernel/src/object_meta.rs:341").
note $deleted_records :: doc("rust crates/kernel/src/object_meta.rs:341-360 object_meta::deleted_records -- The records a list of changes deletes with the object types it removes. A type that has records and is removed without `delete_records` is refused with the count, which is the inner error; the outer error is the snapshot not covering the type.").

def $held_roles :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str))).
$held_roles(Tenant, Changes) := hole(option(str), "crates/kernel/src/object_meta.rs:323").
note $held_roles :: doc("rust crates/kernel/src/object_meta.rs:323-336 object_meta::held_roles -- The reason a list of changes removes a role that principals still hold, or `None`. A role is not taken from the people who hold it: the assignments are revoked first (the schema cannot see them, so this is decided with the members of the tenant).").

def $is_object_meta :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_object_meta(Change) := hole(bool, "crates/kernel/src/object_meta.rs:41").
note $is_object_meta :: doc("rust crates/kernel/src/object_meta.rs:41-56 object_meta::is_object_meta -- Whether `change` is one this module applies.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/object_meta.rs:155").
note $problems :: doc("rust crates/kernel/src/object_meta.rs:155-217 object_meta::problems [rules: mut-threading] -- The problems of the declarations of the object types of a schema, pushed to `problems`. - Retention: at least one day; counted from a field, that field exists and is a timestamp. (That a type with a personal field declares retention is checked with the fields, D-6584.) - A personal field whose subject is another field names a field of the type, and that field holds text or a list of text (a principal id), not a reference. - Publication (D-6592): the state field is a field of the type and the type has a workflow on it, and every state the declaration names (draft, published, withdrawn, and, for a type marked for review, in-review and approved) is a state of that workflow; in-review and approved are given together; the time field is a timestamp field; the review workflow is a workflow or an automation of the schema; the review-run field is a field of the type. - Language (D-6593): the language field is a field of the type with the language type; a translation group is a field of the type and needs a language field.").

def $publication_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.PublicationDef, []), [], arrow(array(str), [], array(str))))).
$publication_problems(Schema, Object, Publication, Problems) := hole(array(str), "crates/kernel/src/object_meta.rs:228").
note $publication_problems :: doc("rust crates/kernel/src/object_meta.rs:228-298 object_meta::publication_problems [rules: mut-threading]").

def $removal_needs :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, [])))).
$removal_needs(Changes, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/object_meta.rs:314").
note $removal_needs :: doc("rust crates/kernel/src/object_meta.rs:314-318 object_meta::removal_needs [rules: mut-threading] -- The state the decision of `changes` needs beyond the records of the types they touch: every record of each object type they remove.").

def $removals :: arrow(array(adt(strata.types.SchemaChange, [])), [], array(tuple(adt(strata.types.ObjectTypeId, []), bool))).
$removals(Changes) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), bool)), "crates/kernel/src/object_meta.rs:302").
note $removals :: doc("rust crates/kernel/src/object_meta.rs:302-310 object_meta::removals -- The object types a list of changes removes, each with whether the change says its records are deleted, in the order of the changes.").

def $subject_holds_text :: arrow(adt(strata.types.FieldType, []), [], bool).
$subject_holds_text(Ty) := hole(bool, "crates/kernel/src/object_meta.rs:220").
note $subject_holds_text :: doc("rust crates/kernel/src/object_meta.rs:220-226 object_meta::subject_holds_text -- A field that can hold the id of a principal: text, or a list of text.").

