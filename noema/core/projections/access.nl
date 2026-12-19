module strata.projections.access.

type $Access :: Access(state: adt(strata.types.State, []), archived: map(adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), readers: array(adt(strata.types.Principal, [])), now: adt(strata.types.Timestamp, [])).
note $Access :: doc("rust crates/projections/src/access.rs:18 access::Access -- The readers a set of rows is cut to: a row is kept only when every one of them may read its record, and a field only when every one of them may read it.").

def $Access.may_filter :: arrow(adt(strata.projections.access.Access, []), [], arrow(adt(strata.projections.typed.Shape, []), [], arrow(str, [], bool))).
$Access.may_filter(Self, Shape, Column) := hole(bool, "crates/projections/src/access.rs:71").
note $Access.may_filter :: doc("rust crates/projections/src/access.rs:71-85 access::Access::may_filter -- A field a filter or an order may name: one without a read rule, since a rule is decided per record and a filter on a hidden value would tell the reader about it.").

