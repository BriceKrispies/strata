module strata.kernel.rewrite.

type $Read :: Cell(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))) | Through(reference: tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), target: tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))).
derive $Read :: [eq].
note $Read :: doc("rust crates/kernel/src/rewrite.rs:39 rewrite::Read -- What a read of one cell becomes under a change (Lean `Read`).").
type $Sub :: Sub(change: adt(strata.types.SchemaChange, []), before: adt(strata.types.TenantSchema, [])).
note $Sub :: doc("rust crates/kernel/src/rewrite.rs:200 rewrite::Sub -- A substitution of the cell of one change over the sites of a schema.").

def $Sub.cell :: arrow(adt(strata.kernel.rewrite.Sub, []), [], tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))).
$Sub.cell(Self) := hole(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), "crates/kernel/src/rewrite.rs:207").
note $Sub.cell :: doc("rust crates/kernel/src/rewrite.rs:207-213 rewrite::Sub::cell -- The object type and field the change moves or renames.").

def $Sub.expr :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [adt(strata.types.Expr, []), str])))).
$Sub.expr(Self, Base, Expr) := hole(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), "crates/kernel/src/rewrite.rs:241").
note $Sub.expr :: doc("rust crates/kernel/src/rewrite.rs:241-328 rewrite::Sub::expr -- The substitution over an expression evaluated on a record of `base` (none where the site has no record, in which case a read is left as it is).").

def $Sub.exprs :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(array(adt(strata.types.Expr, [])), [], adt(strata.types.Result, [array(adt(strata.types.Expr, [])), str])))).
$Sub.exprs(Self, Base, Items) := hole(adt(strata.types.Result, [array(adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:330").
note $Sub.exprs :: doc("rust crates/kernel/src/rewrite.rs:330-332 rewrite::Sub::exprs").

def $Sub.keys :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), str]))))).
$Sub.keys(Self, Object, Base, Map) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:372").
note $Sub.keys :: doc("rust crates/kernel/src/rewrite.rs:372-381 rewrite::Sub::keys").

def $Sub.name :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.Result, [adt(strata.types.FieldId, []), str])))).
$Sub.name(Self, Object, Field) := hole(adt(strata.types.Result, [adt(strata.types.FieldId, []), str]), "crates/kernel/src/rewrite.rs:218").
note $Sub.name :: doc("rust crates/kernel/src/rewrite.rs:218-229 rewrite::Sub::name -- A site that names a field of `object` as a name and nothing else: a list of fields, an order key, a map key. A rename substitutes it; a move cannot follow the field out of the object type the site names it on, so it refuses.").

def $Sub.names :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(array(adt(strata.types.FieldId, [])), [], adt(strata.types.Result, [array(adt(strata.types.FieldId, [])), str])))).
$Sub.names(Self, Object, Fields) := hole(adt(strata.types.Result, [array(adt(strata.types.FieldId, [])), str]), "crates/kernel/src/rewrite.rs:368").
note $Sub.names :: doc("rust crates/kernel/src/rewrite.rs:368-370 rewrite::Sub::names").

def $Sub.optional :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(option(adt(strata.types.Expr, [])), [], adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str])))).
$Sub.optional(Self, Base, Expr) := hole(adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:360").
note $Sub.optional :: doc("rust crates/kernel/src/rewrite.rs:360-366 rewrite::Sub::optional").

def $Sub.text :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(str, [], adt(strata.types.Result, [str, str])))).
$Sub.text(Self, Object, Field) := hole(adt(strata.types.Result, [str, str]), "crates/kernel/src/rewrite.rs:232").
note $Sub.text :: doc("rust crates/kernel/src/rewrite.rs:232-237 rewrite::Sub::text -- The same for a field name held as text.").

def $Sub.var :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Expr, []), str])))).
$Sub.var(Self, Scope, Name) := hole(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), "crates/kernel/src/rewrite.rs:335").
note $Sub.var :: doc("rust crates/kernel/src/rewrite.rs:335-358 rewrite::Sub::var -- The read of the cell the change moves or renames, as an expression.").

def $automation_base :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.WorkflowId, []), [], option(adt(strata.types.ObjectTypeId, [])))).
$automation_base(Schema, Automation) := hole(option(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/rewrite.rs:386").
note $automation_base :: doc("rust crates/kernel/src/rewrite.rs:386-407 rewrite::automation_base -- The base an unbased expression of an automation is read on: the object type of the triggers that start it, when they agree.").

def $carry_fields :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str]))))).
$carry_fields(Changes, Object, Fields, Now) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str]), "crates/kernel/src/rewrite.rs:776").
note $carry_fields :: doc("rust crates/kernel/src/rewrite.rs:776-810 rewrite::carry_fields -- The records after a rename or a move, for the object type `object`, as far as one record can say: a renamed field is carried under its new name. The records of the object type a move takes the field to are filled by the migration, which reads the records that point at them.").

def $cell_sub :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.kernel.rewrite.Read, []))))).
$cell_sub(Change, Schema, Object, Field) := hole(adt(strata.kernel.rewrite.Read, []), "crates/kernel/src/rewrite.rs:79").
note $cell_sub :: doc("rust crates/kernel/src/rewrite.rs:79-105 rewrite::cell_sub -- Where a read of a cell goes under the change (Lean `cellSub`): a renamed field is read under its new name, a moved field through the reference it moved along, every other cell as before.").

def $check :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [unit, str]))).
$check(Change, Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:122").
note $check :: doc("rust crates/kernel/src/rewrite.rs:122-188 rewrite::check -- The checks that make a rewriting change meaningful on a schema (Lean `pre`), with the reason it is refused when they fail.").

def $in_dependency_order :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.kernel.dependencies.DependentId, [])), [], array(adt(strata.kernel.dependencies.DependentId, [])))).
$in_dependency_order(Before, Set) := hole(array(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/rewrite.rs:743").
note $in_dependency_order :: doc("rust crates/kernel/src/rewrite.rs:743-771 rewrite::in_dependency_order -- The rewritten dependents, each once, a dependent after those it uses (MIG-608): the order of the dependency graph, ties broken by the identity of the dependent.").

def $is_rewriting :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_rewriting(Change) := hole(bool, "crates/kernel/src/rewrite.rs:53").
note $is_rewriting :: doc("rust crates/kernel/src/rewrite.rs:53-58 rewrite::is_rewriting -- Whether the change is applied together with a rewrite of its dependents (Lean `isRewriting`).").

def $moved_def :: arrow(adt(strata.types.FieldDef, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.FieldDef, []))).
$moved_def(Def, Name) := hole(adt(strata.types.FieldDef, []), "crates/kernel/src/rewrite.rs:192").
note $moved_def :: doc("rust crates/kernel/src/rewrite.rs:192-197 rewrite::moved_def -- The field definition after the change, in its new place: renamed, or moved to the object type the reference points at.").

def $new_cells :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))))).
$new_cells(Change, Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:62").
note $new_cells :: doc("rust crates/kernel/src/rewrite.rs:62-75 rewrite::new_cells [rules: alias-expanded] -- The cells a rewriting change creates, which no dependent read before (Lean `newCells`). The target object type of a move is looked up in `schema`.").

def $plan_moves :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), adt(strata.types.DomainError, [])])))).
$plan_moves(Lookup, Changes, Base) := hole(adt(strata.types.Result, [map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/rewrite.rs:818").
note $plan_moves :: doc("rust crates/kernel/src/rewrite.rs:818-897 rewrite::plan_moves -- The values a move brings to the records of the object type it moves a field to, by record: the value each record holds in the field, put on the record its reference points at. Refused where that loses a value (MIG-560 keeps values): a record that holds a value but points at no record, or two records that point at the same record with different values. A move is decided on the records as they stand before the change list, so a field that an earlier change of the same list renames or moves belongs in a change of its own.").

def $reached :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.ObjectTypeId, []))))).
$reached(Schema, Object, Reference) := hole(option(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/rewrite.rs:108").
note $reached :: doc("rust crates/kernel/src/rewrite.rs:108-118 rewrite::reached -- The object type a single reference field of `object` points at.").

def $rewrite_schema :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], tuple(adt(strata.types.Result, [array(adt(strata.kernel.dependencies.DependentId, [])), str]), adt(strata.types.TenantSchema, [])))).
$rewrite_schema(Change, Schema) := hole(tuple(adt(strata.types.Result, [array(adt(strata.kernel.dependencies.DependentId, [])), str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/rewrite.rs:415").
note $rewrite_schema :: doc("rust crates/kernel/src/rewrite.rs:415-739 rewrite::rewrite_schema [rules: mut-threading] -- Rewrite every dependent of `schema` that reads the cell the change renames or moves, so that it reads the new cell (Lean `rewrite` over `deps`). `schema` is the schema before the change; the caller then applies the change to the object types. Returns the dependents it rewrote, each once, in the order of the dependency graph: a dependent after the dependents it uses (MIG-608). Fails, leaving `schema` as it was, naming the dependent that has a site the change cannot be followed through.").

