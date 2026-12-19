module strata.kernel.dependencies.

type $DependentId :: Query(adt(strata.types.QueryId, [])) | Policy(adt(strata.types.PolicyId, [])) | Workflow(adt(strata.types.WorkflowId, [])) | Trigger(adt(strata.types.TriggerId, [])) | Automation(adt(strata.types.WorkflowId, [])) | View(adt(strata.types.ViewId, [])) | Constraint(adt(strata.types.ObjectTypeId, []), adt(strata.types.ConstraintId, [])) | Unique(adt(strata.types.ObjectTypeId, []), adt(strata.types.ConstraintId, [])) | FieldRule(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | Computed(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | Reference(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | ObjectSetting(adt(strata.types.ObjectTypeId, [])).
derive $DependentId :: [eq, cmp].
note $DependentId :: doc("rust crates/kernel/src/dependencies.rs:42 dependencies::DependentId -- An entity of the schema that reads other entities: a node of the dependency graph.").
type $Reads :: Reads(objects: set(adt(strata.types.ObjectTypeId, [])), cells: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), uses: set(adt(strata.kernel.dependencies.DependentId, []))).
derive $Reads :: [eq].
note $Reads :: doc("rust crates/kernel/src/dependencies.rs:92 dependencies::Reads -- What a dependent reads.").
type $DependencyGraph :: DependencyGraph(reads: map(adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, []))).
derive $DependencyGraph :: [eq].
note $DependencyGraph :: doc("rust crates/kernel/src/dependencies.rs:180 dependencies::DependencyGraph -- The read set of every dependent of a schema, computed from the definitions (D-8210).").
type $ChangeClass :: Compatible() | Adaptable() | Breaking().
derive $ChangeClass :: [eq, cmp].
note $ChangeClass :: doc("rust crates/kernel/src/dependencies.rs:400 dependencies::ChangeClass -- The class of a schema change, computed from what it does to the entities it changes and never stated by its author (D-8212, MIG-589).").
type $Footprint :: Footprint(cells: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), objects: set(adt(strata.types.ObjectTypeId, [])), entities: set(adt(strata.kernel.dependencies.DependentId, [])), created: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))).
derive $Footprint :: [eq].
note $Footprint :: doc("rust crates/kernel/src/dependencies.rs:544 dependencies::Footprint -- What a change touches (D-8216): the cells, the object types and the dependents it changes or removes. The impact set is what reads these.").
type $Assessment :: Assessment(footprint: adt(strata.kernel.dependencies.Footprint, []), rewritten: array(adt(strata.kernel.dependencies.DependentId, [])), description: str, class: adt(strata.kernel.dependencies.ChangeClass, []), impact: set(adt(strata.kernel.dependencies.DependentId, []))).
derive $Assessment :: [eq].
note $Assessment :: doc("rust crates/kernel/src/dependencies.rs:708 dependencies::Assessment -- The class and impact of one change of a list, as it is applied.").

def $ChangeClass.name :: arrow(adt(strata.kernel.dependencies.ChangeClass, []), [], str).
$ChangeClass.name(Self) := hole(str, "crates/kernel/src/dependencies.rs:415").
note $ChangeClass.name :: doc("rust crates/kernel/src/dependencies.rs:415-421 dependencies::ChangeClass::name -- The word the evidence and the preview use.").

def $DependencyGraph.of :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.DependencyGraph, [])).
$DependencyGraph.of(Schema) := hole(adt(strata.kernel.dependencies.DependencyGraph, []), "crates/kernel/src/dependencies.rs:187").
note $DependencyGraph.of :: doc("rust crates/kernel/src/dependencies.rs:187-385 dependencies::DependencyGraph::of -- The graph of a schema.").

def $DependencyGraph.readers_of :: arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], set(adt(strata.kernel.dependencies.DependentId, [])))).
$DependencyGraph.readers_of(Self, Cell) := hole(set(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:388").
note $DependencyGraph.readers_of :: doc("rust crates/kernel/src/dependencies.rs:388-394 dependencies::DependencyGraph::readers_of [rules: alias-expanded] -- The dependents that read the cell directly.").

def $DependentId.display.fmt :: arrow(adt(strata.kernel.dependencies.DependentId, []), [], str).
$DependentId.display.fmt(Self_) := hole(str, "crates/kernel/src/dependencies.rs:72").
note $DependentId.display.fmt :: doc("rust crates/kernel/src/dependencies.rs:72-87 dependencies::DependentId::fmt [rules: display-as-str]").

def $Reads.cell :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(str, [], adt(strata.kernel.dependencies.Reads, [])))).
$Reads.cell(Self, Object, Field) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:106").
note $Reads.cell :: doc("rust crates/kernel/src/dependencies.rs:106-110 dependencies::Reads::cell [rules: mut-threading]").

def $Reads.expr :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(adt(strata.types.Expr, []), [], adt(strata.kernel.dependencies.Reads, []))))).
$Reads.expr(Self, Schema, Base, Expr) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:118").
note $Reads.expr :: doc("rust crates/kernel/src/dependencies.rs:118-175 dependencies::Reads::expr [rules: mut-threading] -- The fields an expression reads, with `base` the object type of the record it is evaluated on (none where the site has no record: a default, an automation step outside a branch).").

def $Reads.field :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.kernel.dependencies.Reads, [])))).
$Reads.field(Self, Object, Field) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:112").
note $Reads.field :: doc("rust crates/kernel/src/dependencies.rs:112-114 dependencies::Reads::field [rules: mut-threading]").

def $Reads.object :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], adt(strata.kernel.dependencies.Reads, []))).
$Reads.object(Self, Object) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:102").
note $Reads.object :: doc("rust crates/kernel/src/dependencies.rs:102-104 dependencies::Reads::object [rules: mut-threading]").

def $classify :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.ChangeClass, []))).
$classify(Change, Schema) := hole(adt(strata.kernel.dependencies.ChangeClass, []), "crates/kernel/src/dependencies.rs:460").
note $classify :: doc("rust crates/kernel/src/dependencies.rs:460-539 dependencies::classify -- The class of a change against the schema it is applied to. A removal is breaking. Defining a field that exists is breaking when the type is not the same or wider (narrowing, another reference target, a single value into a list, any other type), and compatible otherwise; whether the field is required or unique, its label, default and read rule are not read by a dependent, and the records that no longer conform are the existing-data checks of the change, not a break of a dependent. Defining anything else, or a setting of an object type, is compatible: what the new definition reads is checked with the whole schema.").

def $entity_of :: arrow(adt(strata.types.SchemaChange, []), [], option(adt(strata.kernel.dependencies.DependentId, []))).
$entity_of(Change) := hole(option(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:558").
note $entity_of :: doc("rust crates/kernel/src/dependencies.rs:558-583 dependencies::entity_of -- The dependent a change defines, replaces or removes, if it is one of the graph.").

def $existing_field :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.FieldDef, []))))).
$existing_field(Schema, Object, Field) := hole(option(adt(strata.types.FieldDef, [])), "crates/kernel/src/dependencies.rs:444").
note $existing_field :: doc("rust crates/kernel/src/dependencies.rs:444-450 dependencies::existing_field").

def $field_class :: arrow(option(adt(strata.types.FieldDef, [])), [], arrow(adt(strata.types.FieldType, []), [], adt(strata.kernel.dependencies.ChangeClass, []))).
$field_class(Existing, Ty) := hole(adt(strata.kernel.dependencies.ChangeClass, []), "crates/kernel/src/dependencies.rs:437").
note $field_class :: doc("rust crates/kernel/src/dependencies.rs:437-442 dependencies::field_class -- The class of defining a field with type `ty` where `existing` is the field it replaces.").

def $footprint :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.Footprint, []))).
$footprint(Change, Schema) := hole(adt(strata.kernel.dependencies.Footprint, []), "crates/kernel/src/dependencies.rs:590").
note $footprint :: doc("rust crates/kernel/src/dependencies.rs:590-641 dependencies::footprint -- The footprint of a change against the schema it is applied to. Redefining or removing a field touches its cell, adding one touches none (a dependent cannot read a field that does not exist). Removing an object type touches the type and every cell of it. Defining again or removing a dependent touches that dependent.").

def $impact :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.kernel.dependencies.DependentId, [])))).
$impact(Change, Schema) := hole(set(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:701").
note $impact :: doc("rust crates/kernel/src/dependencies.rs:701-704 dependencies::impact -- The impact set of a change on a schema: the dependents of the schema that the change reaches.").

def $impact_between :: arrow(adt(strata.kernel.dependencies.Footprint, []), [], arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], set(adt(strata.kernel.dependencies.DependentId, []))))).
$impact_between(Footprint, Before, After) := hole(set(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:654").
note $impact_between :: doc("rust crates/kernel/src/dependencies.rs:654-698 dependencies::impact_between -- The dependents a footprint reaches, directly or through other dependents, as the change leaves them (D-8212, D-8217). A dependent is reached only if it is in both graphs and its binding survives the change: it reads a touched cell, or is evaluated over a removed object type, in the schema before and in the schema after. A dependent that reads a name in both is bound to it in both, so a field that is removed and defined again by one change reaches every dependent that reads its name: the new field is another entity, and the dependent was not validated against it. A dependent the change itself removes or rewrites away, or defines for the first time, is not reached; it is not bound to anything the change takes from it. Dependents that use a reached dependent, or a dependent the change touches, are reached in turn.").

def $same_or_wider :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.types.FieldType, []), [], bool)).
$same_or_wider(Old, New) := hole(bool, "crates/kernel/src/dependencies.rs:427").
note $same_or_wider :: doc("rust crates/kernel/src/dependencies.rs:427-434 dependencies::same_or_wider -- Whether a field type may become another with every stored value still meaning the same and every dependent still reading it as before: the same type (a reference keeps its target; its deletion rule is not read by a dependent), or a language tag read as text.").

