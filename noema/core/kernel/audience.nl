module strata.kernel.audience.

type $AudienceClass :: System() | Roles(set(adt(strata.types.RoleId, []))) | Individual(adt(strata.types.Principal, [])).
derive $AudienceClass :: [eq, cmp].
note $AudienceClass :: doc("rust crates/kernel/src/audience.rs:64 audience::AudienceClass -- The reader's class for one result; see the module documentation.").
type $Reading :: Query(adt(strata.types.QueryId, [])) | View(adt(strata.types.ViewId, [])) | Aggregate(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, [])).
note $Reading :: doc("rust crates/kernel/src/audience.rs:97 audience::Reading -- What a reader reads.").
type $Fields :: All() | Named(array(adt(strata.types.FieldId, []))).
note $Fields :: doc("rust crates/kernel/src/audience.rs:110 audience::Fields -- Which fields of an object type a result can carry.").
type $Footprint :: Footprint(schema: adt(strata.types.TenantSchema, []), objects: set(adt(strata.types.ObjectTypeId, [])), policies: array(adt(strata.types.PolicyDef, [])), exprs: array(adt(strata.types.Expr, [])), unresolved: bool).
note $Footprint :: doc("rust crates/kernel/src/audience.rs:116 audience::Footprint -- Everything a result's content depends on, collected from the schema.").

def $AudienceClass.is_shareable :: arrow(adt(strata.kernel.audience.AudienceClass, []), [], bool).
$AudienceClass.is_shareable(Self) := case(Self, [[] => lit(bool(true)), [_] => lit(bool(true)), [_] => lit(bool(false))]).
note $AudienceClass.is_shareable :: doc("rust crates/kernel/src/audience.rs:76-78 audience::AudienceClass::is_shareable -- Whether a result may be shared between the readers of the class and stored for them.").

def $AudienceClass.key :: arrow(adt(strata.kernel.audience.AudienceClass, []), [], option(str)).
$AudienceClass.key(System()) := hole(option(str), "crates/kernel/src/audience.rs:85 System").
$AudienceClass.key(Roles(F1)) := hole(option(str), "crates/kernel/src/audience.rs:86 Roles").
$AudienceClass.key(Individual(F1)) := hole(option(str), "crates/kernel/src/audience.rs:90 Individual").
note $AudienceClass.key :: doc("rust crates/kernel/src/audience.rs:83-92 audience::AudienceClass::key -- The class as the part of a copy key that names it, or `None` for a class that is not shared: nothing is stored under it. Two classes have the same key exactly when they are equal.").

def $Footprint.add_aggregate :: arrow(adt(strata.kernel.audience.Footprint, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], adt(strata.kernel.audience.Footprint, [])))).
$Footprint.add_aggregate(Self, Query, Aggregate) := hole(adt(strata.kernel.audience.Footprint, []), "crates/kernel/src/audience.rs:182").
note $Footprint.add_aggregate :: doc("rust crates/kernel/src/audience.rs:182-197 audience::Footprint::add_aggregate [rules: mut-threading]").

def $Footprint.add_object :: arrow(adt(strata.kernel.audience.Footprint, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.kernel.audience.Fields, []), [], adt(strata.kernel.audience.Footprint, [])))).
$Footprint.add_object(Self, Object, Fields) := hole(adt(strata.kernel.audience.Footprint, []), "crates/kernel/src/audience.rs:139").
note $Footprint.add_object :: doc("rust crates/kernel/src/audience.rs:139-173 audience::Footprint::add_object [rules: loop-as-recursion, mut-threading] [loops: L146 for carries nothing; exits exhausted | L162 for carries nothing; exits exhausted]").

def $Footprint.add_query :: arrow(adt(strata.kernel.audience.Footprint, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.kernel.audience.Fields, []), [], adt(strata.kernel.audience.Footprint, [])))).
$Footprint.add_query(Self, Def, Fields) := hole(adt(strata.kernel.audience.Footprint, []), "crates/kernel/src/audience.rs:175").
note $Footprint.add_query :: doc("rust crates/kernel/src/audience.rs:175-180 audience::Footprint::add_query [rules: mut-threading]").

def $Footprint.add_view :: arrow(adt(strata.kernel.audience.Footprint, []), [], arrow(adt(strata.types.ViewId, []), [], adt(strata.kernel.audience.Footprint, []))).
$Footprint.add_view(Self, View) := hole(adt(strata.kernel.audience.Footprint, []), "crates/kernel/src/audience.rs:199").
note $Footprint.add_view :: doc("rust crates/kernel/src/audience.rs:199-226 audience::Footprint::add_view [rules: loop-as-recursion, mut-threading] [loops: L205 for carries nothing; exits exhausted, continue | L219 for (nested 1) carries nothing; exits exhausted]").

def $Footprint.new :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.audience.Footprint, [])).
$Footprint.new(Schema) := hole(adt(strata.kernel.audience.Footprint, []), "crates/kernel/src/audience.rs:129").
note $Footprint.new :: doc("rust crates/kernel/src/audience.rs:129-137 audience::Footprint::new").

def $audience_class :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.audience.Reading, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], adt(strata.kernel.audience.AudienceClass, []))))).
$audience_class(Schema, Reading, Principal, Roles) := hole(adt(strata.kernel.audience.AudienceClass, []), "crates/kernel/src/audience.rs:247").
note $audience_class :: doc("rust crates/kernel/src/audience.rs:247-314 audience::audience_class [rules: loop-as-recursion] [loops: L283 for carries nothing; exits exhausted, return | L288 for carries relevant: set(adt(strata.types.RoleId, [])); exits exhausted, return] -- The audience class of `principal`, who holds `roles`, for `reading` under `schema`. `roles` is what [`roles_of`] gives for the principal in the tenant; [`class_of`] takes it from the tenant.").

def $class_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.kernel.audience.Reading, []), [], arrow(adt(strata.types.Principal, []), [], adt(strata.kernel.audience.AudienceClass, [])))).
$class_of(Tenant, Reading, Principal) := hole(adt(strata.kernel.audience.AudienceClass, []), "crates/kernel/src/audience.rs:317").
note $class_of :: doc("rust crates/kernel/src/audience.rs:317-328 audience::class_of -- The audience class of `principal` in `tenant` for `reading`.").

def $scan :: arrow(adt(strata.types.Expr, []), [], arrow(set(adt(strata.types.RoleId, [])), [], tuple(bool, set(adt(strata.types.RoleId, []))))).
$scan(Expr, Roles) := hole(tuple(bool, set(adt(strata.types.RoleId, []))), "crates/kernel/src/audience.rs:231").
note $scan :: doc("rust crates/kernel/src/audience.rs:231-241 audience::scan [rules: mut-threading] -- What an expression asks of the reader: whether it mentions the principal or the clock, and the roles it tests.").

