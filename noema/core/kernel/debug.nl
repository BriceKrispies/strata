module strata.kernel.debug.

def $str :: arrow(str, [], str).
$str(S) := prim(strAppend, [prim(strAppend, [lit(str("\"")), prim(arrFold(char, str), [app(ref(std.str.chars), S), lit(str("")), fn(S1, Acc, str, [], arrow(char, [], str), fn(S2, C, char, [], str, prim(strAppend, [Acc, app(fn(E1, K, int, [], str, ( prim(intEq, [K, lit(int(0))]) -> lit(str("\\0")) ; ( prim(intEq, [K, lit(int(9))]) -> lit(str("\\t")) ; ( prim(intEq, [K, lit(int(10))]) -> lit(str("\\n")) ; ( prim(intEq, [K, lit(int(13))]) -> lit(str("\\r")) ; ( prim(intEq, [K, lit(int(92))]) -> lit(str("\\\\")) ; ( prim(intEq, [K, lit(int(34))]) -> prim(strAppend, [lit(str("\\")), app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K]))]) ; ( prim(boolOr, [prim(intLt, [K, lit(int(32))]), prim(intEq, [K, lit(int(127))])]) -> prim(strAppend, [prim(strAppend, [lit(str("\\u{")), app(fn(Hex, N, int, [], str, ( prim(intLt, [N, lit(int(16))]) -> app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), ( prim(intLt, [N, lit(int(10))]) -> prim(intAdd, [N, lit(int(48))]) ; prim(intAdd, [N, lit(int(87))]) )])) ; prim(strAppend, [app(Hex, prim(intDiv, [N, lit(int(16))])), app(Hex, prim(intMod, [N, lit(int(16))]))]) )), K)]), lit(str("}"))]) ; app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K])) ) ) ) ) ) ) )), app(ref(std.char.code), C))])))])]), lit(str("\""))]).
def $char :: arrow(char, [], str).
$char(C) := prim(strAppend, [prim(strAppend, [lit(str("'")), app(fn(E1, K, int, [], str, ( prim(intEq, [K, lit(int(0))]) -> lit(str("\\0")) ; ( prim(intEq, [K, lit(int(9))]) -> lit(str("\\t")) ; ( prim(intEq, [K, lit(int(10))]) -> lit(str("\\n")) ; ( prim(intEq, [K, lit(int(13))]) -> lit(str("\\r")) ; ( prim(intEq, [K, lit(int(92))]) -> lit(str("\\\\")) ; ( prim(intEq, [K, lit(int(39))]) -> prim(strAppend, [lit(str("\\")), app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K]))]) ; ( prim(boolOr, [prim(intLt, [K, lit(int(32))]), prim(intEq, [K, lit(int(127))])]) -> prim(strAppend, [prim(strAppend, [lit(str("\\u{")), app(fn(Hex, N, int, [], str, ( prim(intLt, [N, lit(int(16))]) -> app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), ( prim(intLt, [N, lit(int(10))]) -> prim(intAdd, [N, lit(int(48))]) ; prim(intAdd, [N, lit(int(87))]) )])) ; prim(strAppend, [app(Hex, prim(intDiv, [N, lit(int(16))])), app(Hex, prim(intMod, [N, lit(int(16))]))]) )), K)]), lit(str("}"))]) ; app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K])) ) ) ) ) ) ) )), app(ref(std.char.code), C))]), lit(str("'"))]).
def $bool :: arrow(bool, [], str).
$bool(B) := ( B -> lit(str("true")) ; lit(str("false")) ).
def $unit :: arrow(unit, [], str).
$unit(U) := lit(str("()")).
def $int :: arrow(int, [], str).
$int(N) := prim(strOfInt, [N]).
def $u8 :: arrow(u8, [], str).
$u8(N) := prim(strOfInt, [prim(iToInt(u8), [N])]).
def $u16 :: arrow(u16, [], str).
$u16(N) := prim(strOfInt, [prim(iToInt(u16), [N])]).
def $u32 :: arrow(u32, [], str).
$u32(N) := prim(strOfInt, [prim(iToInt(u32), [N])]).
def $u64 :: arrow(u64, [], str).
$u64(N) := prim(strOfInt, [prim(iToInt(u64), [N])]).
def $u128 :: arrow(u128, [], str).
$u128(N) := prim(strOfInt, [prim(iToInt(u128), [N])]).
def $i8 :: arrow(i8, [], str).
$i8(N) := prim(strOfInt, [prim(iToInt(i8), [N])]).
def $i16 :: arrow(i16, [], str).
$i16(N) := prim(strOfInt, [prim(iToInt(i16), [N])]).
def $i32 :: arrow(i32, [], str).
$i32(N) := prim(strOfInt, [prim(iToInt(i32), [N])]).
def $i64 :: arrow(i64, [], str).
$i64(N) := prim(strOfInt, [prim(iToInt(i64), [N])]).
def $i128 :: arrow(i128, [], str).
$i128(N) := prim(strOfInt, [prim(iToInt(i128), [N])]).
def $ordering :: arrow(ordering, [], str).
$ordering(O) := case(O, [[] => lit(str("Less")), [] => lit(str("Equal")), [] => lit(str("Greater"))]).
def $array(A) :: arrow(arrow(A, [], str), [], arrow(array(A), [], str)).
$array(F, Xs) := prim(strAppend, [prim(strAppend, [lit(str("[")), case(prim(arrFold(A, option(str)), [Xs, con(std.Option, [str], 'None', []), fn(J1, Acc, option(str), [], arrow(A, [], option(str)), fn(J2, X, A, [], option(str), (Y is app(F, X), case(Acc, [[] => con(std.Option, [str], 'Some', [Y]), [A] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [A, lit(str(", "))]), Y])])]))))]), [[] => lit(str("")), [T] => T])]), lit(str("]"))]).
def $option(A) :: arrow(arrow(A, [], str), [], arrow(option(A), [], str)).
$option(F, O) := case(O, [[] => lit(str("None")), [X] => prim(strAppend, [prim(strAppend, [lit(str("Some(")), app(F, X)]), lit(str(")"))])]).
def $set(A) :: arrow(arrow(A, [], str), [], arrow(set(A), [], str)).
$set(F, S) := prim(strAppend, [prim(strAppend, [lit(str("{")), case(prim(arrFold(A, option(str)), [app(ref(std.set.elements, [A]), S), con(std.Option, [str], 'None', []), fn(J1, Acc, option(str), [], arrow(A, [], option(str)), fn(J2, X, A, [], option(str), (Y is app(F, X), case(Acc, [[] => con(std.Option, [str], 'Some', [Y]), [A] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [A, lit(str(", "))]), Y])])]))))]), [[] => lit(str("")), [T] => T])]), lit(str("}"))]).
def $map(K, V) :: arrow(arrow(K, [], str), [], arrow(arrow(V, [], str), [], arrow(map(K, V), [], str))).
$map(FK, FV, M) := prim(strAppend, [prim(strAppend, [lit(str("{")), case(prim(arrFold(tuple(K, V), option(str)), [app(ref(std.map.entries, [K, V]), M), con(std.Option, [str], 'None', []), fn(J1, Acc, option(str), [], arrow(tuple(K, V), [], option(str)), fn(J2, X, tuple(K, V), [], option(str), (Y is case(X, [[Q, W] => prim(strAppend, [prim(strAppend, [app(FK, Q), lit(str(": "))]), app(FV, W)])]), case(Acc, [[] => con(std.Option, [str], 'Some', [Y]), [A] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [A, lit(str(", "))]), Y])])]))))]), [[] => lit(str("")), [T] => T])]), lit(str("}"))]).
def $tuple2(T1, T2) :: arrow(arrow(T1, [], str), [], arrow(arrow(T2, [], str), [], arrow(tuple(T1, T2), [], str))).
$tuple2(G1, G2, P) := case(P, [[X1, X2] => prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("(")), app(G1, X1)]), lit(str(", "))]), app(G2, X2)]), lit(str(")"))])]).
def $tuple3(T1, T2, T3) :: arrow(arrow(T1, [], str), [], arrow(arrow(T2, [], str), [], arrow(arrow(T3, [], str), [], arrow(tuple(T1, T2, T3), [], str)))).
$tuple3(G1, G2, G3, P) := case(P, [[X1, X2, X3] => prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("(")), app(G1, X1)]), lit(str(", "))]), app(G2, X2)]), lit(str(", "))]), app(G3, X3)]), lit(str(")"))])]).
def $tuple4(T1, T2, T3, T4) :: arrow(arrow(T1, [], str), [], arrow(arrow(T2, [], str), [], arrow(arrow(T3, [], str), [], arrow(arrow(T4, [], str), [], arrow(tuple(T1, T2, T3, T4), [], str))))).
$tuple4(G1, G2, G3, G4, P) := case(P, [[X1, X2, X3, X4] => prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("(")), app(G1, X1)]), lit(str(", "))]), app(G2, X2)]), lit(str(", "))]), app(G3, X3)]), lit(str(", "))]), app(G4, X4)]), lit(str(")"))])]).

def $types.Uuid :: arrow(adt(strata.types.Uuid, []), [], str).
$types.Uuid(Uuid(V)) := V.

def $agents.Gate :: arrow(adt(strata.kernel.agents.Gate, []), [], str).
$agents.Gate(Pass()) := lit(str("Pass")).
$agents.Gate(Hold(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Hold { ")), lit(str("approver: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F1)]), lit(str(" }"))]).

def $approvals.Refusal :: arrow(adt(strata.kernel.approvals.Refusal, []), [], str).
$approvals.Refusal(NotAPerson()) := lit(str("NotAPerson")).
$approvals.Refusal(MissingCapability()) := lit(str("MissingCapability")).
$approvals.Refusal(NotNamedByPolicy(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("NotNamedByPolicy { ")), lit(str("roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F1)]), lit(str(" }"))]).
$approvals.Refusal(SeparationOfDuties()) := lit(str("SeparationOfDuties")).
$approvals.Refusal(PastDeadline()) := lit(str("PastDeadline")).

def $audience.AudienceClass :: arrow(adt(strata.kernel.audience.AudienceClass, []), [], str).
$audience.AudienceClass(System()) := lit(str("System")).
$audience.AudienceClass(Roles(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Roles(")), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F1)]), lit(str(")"))]).
$audience.AudienceClass(Individual(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Individual(")), app(ref(strata.kernel.debug.types.Principal), F1)]), lit(str(")"))]).

def $audience.Reading :: arrow(adt(strata.kernel.audience.Reading, []), [], str).
$audience.Reading(Query(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Query(")), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(")"))]).
$audience.Reading(View(F1)) := prim(strAppend, [prim(strAppend, [lit(str("View(")), app(ref(strata.kernel.debug.types.ViewId), F1)]), lit(str(")"))]).
$audience.Reading(Aggregate(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Aggregate { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", aggregate: "))]), app(ref(strata.kernel.debug.types.AggregateId), F2)]), lit(str(" }"))]).

def $blocks.Analysis :: arrow(adt(strata.kernel.blocks.Analysis, []), [], str).
$blocks.Analysis(Analysis(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Analysis { ")), lit(str("problems: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", tokens: "))]), app(app(ref(strata.kernel.debug.set, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", values: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.kernel.blocks.ValueType, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.blocks.ValueType)), F3)]), lit(str(" }"))]).

def $blocks.RenderError :: arrow(adt(strata.kernel.blocks.RenderError, []), [], str).
$blocks.RenderError(Invalid(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Invalid(")), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(")"))]).
$blocks.RenderError(MissingValue(F1)) := prim(strAppend, [prim(strAppend, [lit(str("MissingValue(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$blocks.RenderError(WrongType(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WrongType { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", declared: "))]), app(ref(strata.kernel.debug.blocks.ValueType), F2)]), lit(str(" }"))]).
$blocks.RenderError(UnresolvedToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("UnresolvedToken(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $blocks.ValueType :: arrow(adt(strata.kernel.blocks.ValueType, []), [], str).
$blocks.ValueType(Str()) := lit(str("Str")).
$blocks.ValueType(Int()) := lit(str("Int")).
$blocks.ValueType(Bool()) := lit(str("Bool")).
$blocks.ValueType(Time()) := lit(str("Time")).

def $bulk.BatchSpec :: arrow(adt(strata.kernel.bulk.BatchSpec, []), [], str).
$bulk.BatchSpec(BatchSpec(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("BatchSpec { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.bulk.BulkKind), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", bound: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $bulk.BulkKind :: arrow(adt(strata.kernel.bulk.BulkKind, []), [], str).
$bulk.BulkKind(Load()) := lit(str("Load")).
$bulk.BulkKind(Update()) := lit(str("Update")).
$bulk.BulkKind(Delete()) := lit(str("Delete")).

def $declared_types.TypeKind :: arrow(adt(strata.kernel.declared_types.TypeKind, []), [], str).
$declared_types.TypeKind(Enum()) := lit(str("Enum")).
$declared_types.TypeKind(Id()) := lit(str("Id")).
$declared_types.TypeKind(Scalar()) := lit(str("Scalar")).

def $definitions.ReferenceCheck :: arrow(adt(strata.kernel.definitions.ReferenceCheck, []), [], str).
$definitions.ReferenceCheck(Checked(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Checked(")), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(")"))]).
$definitions.ReferenceCheck(NotChecked()) := lit(str("NotChecked")).

def $dependencies.Assessment :: arrow(adt(strata.kernel.dependencies.Assessment, []), [], str).
$dependencies.Assessment(Assessment(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Assessment { ")), lit(str("footprint: "))]), app(ref(strata.kernel.debug.dependencies.Footprint), F1)]), lit(str(", rewritten: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.dependencies.DependentId, [])]), ref(strata.kernel.debug.dependencies.DependentId)), F2)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", class: "))]), app(ref(strata.kernel.debug.dependencies.ChangeClass), F4)]), lit(str(", impact: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.kernel.dependencies.DependentId, [])]), ref(strata.kernel.debug.dependencies.DependentId)), F5)]), lit(str(" }"))]).

def $dependencies.ChangeClass :: arrow(adt(strata.kernel.dependencies.ChangeClass, []), [], str).
$dependencies.ChangeClass(Compatible()) := lit(str("Compatible")).
$dependencies.ChangeClass(Adaptable()) := lit(str("Adaptable")).
$dependencies.ChangeClass(Breaking()) := lit(str("Breaking")).

def $dependencies.DependencyGraph :: arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], str).
$dependencies.DependencyGraph(DependencyGraph(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DependencyGraph { ")), lit(str("reads: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, [])]), ref(strata.kernel.debug.dependencies.DependentId)), ref(strata.kernel.debug.dependencies.Reads)), F1)]), lit(str(" }"))]).

def $dependencies.DependentId :: arrow(adt(strata.kernel.dependencies.DependentId, []), [], str).
$dependencies.DependentId(Query(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Query(")), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(")"))]).
$dependencies.DependentId(Policy(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Policy(")), app(ref(strata.kernel.debug.types.PolicyId), F1)]), lit(str(")"))]).
$dependencies.DependentId(Workflow(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Workflow(")), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(")"))]).
$dependencies.DependentId(Trigger(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Trigger(")), app(ref(strata.kernel.debug.types.TriggerId), F1)]), lit(str(")"))]).
$dependencies.DependentId(Automation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Automation(")), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(")"))]).
$dependencies.DependentId(View(F1)) := prim(strAppend, [prim(strAppend, [lit(str("View(")), app(ref(strata.kernel.debug.types.ViewId), F1)]), lit(str(")"))]).
$dependencies.DependentId(Constraint(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Constraint(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.ConstraintId), F2)]), lit(str(")"))]).
$dependencies.DependentId(Unique(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Unique(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.ConstraintId), F2)]), lit(str(")"))]).
$dependencies.DependentId(FieldRule(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FieldRule(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(")"))]).
$dependencies.DependentId(Computed(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Computed(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(")"))]).
$dependencies.DependentId(Reference(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reference(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(")"))]).
$dependencies.DependentId(ObjectSetting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ObjectSetting(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(")"))]).

def $dependencies.Footprint :: arrow(adt(strata.kernel.dependencies.Footprint, []), [], str).
$dependencies.Footprint(Footprint(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Footprint { ")), lit(str("cells: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), F1)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", entities: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.kernel.dependencies.DependentId, [])]), ref(strata.kernel.debug.dependencies.DependentId)), F3)]), lit(str(", created: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), F4)]), lit(str(" }"))]).

def $dependencies.Reads :: arrow(adt(strata.kernel.dependencies.Reads, []), [], str).
$dependencies.Reads(Reads(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reads { ")), lit(str("objects: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F1)]), lit(str(", cells: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), F2)]), lit(str(", uses: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.kernel.dependencies.DependentId, [])]), ref(strata.kernel.debug.dependencies.DependentId)), F3)]), lit(str(" }"))]).

def $evolution.PinBook :: arrow(adt(strata.kernel.evolution.PinBook, []), [], str).
$evolution.PinBook(PinBook(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PinBook { ")), lit(str("versions: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), ref(strata.kernel.debug.u64)), F1)]), lit(str(", pins: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.kernel.dependencies.DependentId, []), map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64)]), ref(strata.kernel.debug.dependencies.DependentId)), app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), ref(strata.kernel.debug.u64))), F2)]), lit(str(", projections: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64), adt(strata.kernel.evolution.Projection, [])]), app(app(ref(strata.kernel.debug.tuple2, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), ref(strata.kernel.debug.u64))), ref(strata.kernel.debug.evolution.Projection)), F3)]), lit(str(" }"))]).

def $evolution.Projection :: arrow(adt(strata.kernel.evolution.Projection, []), [], str).
$evolution.Projection(Projection(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Projection { ")), lit(str("encode: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", decode: "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", window_ends: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F3)]), lit(str(" }"))]).

def $evolution.Rebase :: arrow(adt(strata.kernel.evolution.Rebase, []), [], str).
$evolution.Rebase(Commutes(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Commutes { ")), lit(str("assessments: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.dependencies.Assessment, [])]), ref(strata.kernel.debug.dependencies.Assessment)), F1)]), lit(str(" }"))]).
$evolution.Rebase(Reclassified(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reclassified { ")), lit(str("at_base: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.dependencies.Assessment, [])]), ref(strata.kernel.debug.dependencies.Assessment)), F1)]), lit(str(", now: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.dependencies.Assessment, [])]), ref(strata.kernel.debug.dependencies.Assessment)), F2)]), lit(str(", refused: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $evolution.Touch :: arrow(adt(strata.kernel.evolution.Touch, []), [], str).
$evolution.Touch(Touch(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Touch { ")), lit(str("cells: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), F1)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", dependents: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.kernel.dependencies.DependentId, [])]), ref(strata.kernel.debug.dependencies.DependentId)), F3)]), lit(str(", reads: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId))), F4)]), lit(str(" }"))]).

def $evolution.Verdict :: arrow(adt(strata.kernel.evolution.Verdict, []), [], str).
$evolution.Verdict(Pinned()) := lit(str("Pinned")).
$evolution.Verdict(Refused(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Refused(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $ledger.Anonymised :: arrow(adt(strata.kernel.ledger.Anonymised, []), [], str).
$ledger.Anonymised(Anonymised(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Anonymised { ")), lit(str("accounts: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", entries: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $ledger.Limits :: arrow(adt(strata.kernel.ledger.Limits, []), [], str).
$ledger.Limits(Limits(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Limits { ")), lit(str("floor: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F1)]), lit(str(", cap: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F2)]), lit(str(", period_cap: "))]), app(app(ref(strata.kernel.debug.option, [tuple(u64, adt(strata.types.LedgerPeriod, []))]), app(app(ref(strata.kernel.debug.tuple2, [u64, adt(strata.types.LedgerPeriod, [])]), ref(strata.kernel.debug.u64)), ref(strata.kernel.debug.types.LedgerPeriod))), F3)]), lit(str(", period_additions_only: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $ledger.Posted :: arrow(adt(strata.kernel.ledger.Posted, []), [], str).
$ledger.Posted(Posted(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Posted { ")), lit(str("ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F2)]), lit(str(", result: "))]), app(ref(strata.kernel.debug.types.LedgerPostingResult), F3)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F4)]), lit(str(" }"))]).

def $ledger.Reach :: arrow(adt(strata.kernel.ledger.Reach, []), [], str).
$ledger.Reach(Everything()) := lit(str("Everything")).
$ledger.Reach(Policies()) := lit(str("Policies")).

def $ledger.Replay :: arrow(adt(strata.kernel.ledger.Replay, []), [], str).
$ledger.Replay(Replay(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Replay { ")), lit(str("sum: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", last: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", gap: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F3)]), lit(str(", overflow: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $ledger_chain.Break :: arrow(adt(strata.kernel.ledger_chain.Break, []), [], str).
$ledger_chain.Break(Break(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Break { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", sequence: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", code: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $ledger_chain.Refusal :: arrow(adt(strata.kernel.ledger_chain.Refusal, []), [], str).
$ledger_chain.Refusal(Refusal(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Refusal { ")), lit(str("code: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $model_core.tenant_rule_language.Token :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Token, []), [], str).
$model_core.tenant_rule_language.Token(Ident(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Ident(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$model_core.tenant_rule_language.Token(Int(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Int(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).
$model_core.tenant_rule_language.Token(Str(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Str(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$model_core.tenant_rule_language.Token(Sym(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Sym(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $operations.Preflight :: arrow(adt(strata.kernel.operations.Preflight, []), [], str).
$operations.Preflight(Allowed()) := lit(str("Allowed")).
$operations.Preflight(Refused(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Refused { ")), lit(str("code: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$operations.Preflight(Unknown(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Unknown(")), app(ref(strata.kernel.debug.operations.UnknownReason), F1)]), lit(str(")"))]).

def $operations.PreflightBudget :: arrow(adt(strata.kernel.operations.PreflightBudget, []), [], str).
$operations.PreflightBudget(PreflightBudget(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PreflightBudget { ")), lit(str("remaining: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(" }"))]).

def $operations.UnknownReason :: arrow(adt(strata.kernel.operations.UnknownReason, []), [], str).
$operations.UnknownReason(InputNotSupplied(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InputNotSupplied(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$operations.UnknownReason(WithheldRead()) := lit(str("WithheldRead")).
$operations.UnknownReason(NotLoaded()) := lit(str("NotLoaded")).
$operations.UnknownReason(Budget()) := lit(str("Budget")).

def $query_plan.Explain :: arrow(adt(strata.kernel.query_plan.Explain, []), [], str).
$query_plan.Explain(Explain(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Explain { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", chosen: "))]), app(ref(strata.kernel.debug.query_plan.ExplainedPlan), F2)]), lit(str(", default: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", sound: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.query_plan.ExplainedPlan, [])]), ref(strata.kernel.debug.query_plan.ExplainedPlan)), F4)]), lit(str(", scan_reason: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", hint: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", stats: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.kernel.query_plan.FieldStats, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.query_plan.FieldStats)), F7)]), lit(str(" }"))]).

def $query_plan.ExplainedPlan :: arrow(adt(strata.kernel.query_plan.ExplainedPlan, []), [], str).
$query_plan.ExplainedPlan(ExplainedPlan(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExplainedPlan { ")), lit(str("plan: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", estimate: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $query_plan.FieldStats :: arrow(adt(strata.kernel.query_plan.FieldStats, []), [], str).
$query_plan.FieldStats(FieldStats(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FieldStats { ")), lit(str("records: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", distinct: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", nulls: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", common: "))]), app(app(ref(strata.kernel.debug.array, [tuple(adt(strata.types.Value, []), u64)]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.Value, []), u64]), ref(strata.kernel.debug.types.Value)), ref(strata.kernel.debug.u64))), F4)]), lit(str(" }"))]).

def $query_plan.FilterAccess :: arrow(adt(strata.kernel.query_plan.FilterAccess, []), [], str).
$query_plan.FilterAccess(Scan()) := lit(str("Scan")).
$query_plan.FilterAccess(Unknown()) := lit(str("Unknown")).
$query_plan.FilterAccess(Values(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Values { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", values: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(" }"))]).

def $query_plan.IndexPair :: arrow(adt(strata.kernel.query_plan.IndexPair, []), [], str).
$query_plan.IndexPair(IndexPair(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexPair { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", order: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $query_plan.IndexPlan :: arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], str).
$query_plan.IndexPlan(IndexPlan(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexPlan { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", probe: "))]), app(ref(strata.kernel.debug.query_plan.Probe), F2)]), lit(str(", order: "))]), app(ref(strata.kernel.debug.query_plan.PlanOrder), F3)]), lit(str(" }"))]).

def $query_plan.Operand :: arrow(adt(strata.kernel.query_plan.Operand, []), [], str).
$query_plan.Operand(Lit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Lit(")), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(")"))]).
$query_plan.Operand(Param(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Param(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$query_plan.Operand(Principal()) := lit(str("Principal")).

def $query_plan.PlanOrder :: arrow(adt(strata.kernel.query_plan.PlanOrder, []), [], str).
$query_plan.PlanOrder(Id()) := lit(str("Id")).
$query_plan.PlanOrder(Field(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Field { ")), lit(str("descending: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(" }"))]).
$query_plan.PlanOrder(By(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("By { ")), lit(str("attribute: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", descending: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).

def $query_plan.Probe :: arrow(adt(strata.kernel.query_plan.Probe, []), [], str).
$query_plan.Probe(Eq(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Eq(")), app(ref(strata.kernel.debug.query_plan.Operand), F1)]), lit(str(")"))]).
$query_plan.Probe(InList(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InList(")), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(")"))]).
$query_plan.Probe(InParam(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InParam(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$query_plan.Probe(Range(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Range(")), app(app(ref(strata.kernel.debug.array, [tuple(adt(strata.types.CmpOp, []), adt(strata.kernel.query_plan.Operand, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.CmpOp, []), adt(strata.kernel.query_plan.Operand, [])]), ref(strata.kernel.debug.types.CmpOp)), ref(strata.kernel.debug.query_plan.Operand))), F1)]), lit(str(")"))]).

def $query_plan.QueryPlan :: arrow(adt(strata.kernel.query_plan.QueryPlan, []), [], str).
$query_plan.QueryPlan(Window()) := lit(str("Window")).
$query_plan.QueryPlan(Index(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Index(")), app(ref(strata.kernel.debug.query_plan.IndexPlan), F1)]), lit(str(")"))]).
$query_plan.QueryPlan(Scan(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Scan(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $query_plan.TypeStats :: arrow(adt(strata.kernel.query_plan.TypeStats, []), [], str).
$query_plan.TypeStats(TypeStats(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TypeStats { ")), lit(str("records: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.kernel.query_plan.FieldStats, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.query_plan.FieldStats)), F2)]), lit(str(" }"))]).

def $rewrite.Read :: arrow(adt(strata.kernel.rewrite.Read, []), [], str).
$rewrite.Read(Cell(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Cell(")), app(app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId)), F1)]), lit(str(")"))]).
$rewrite.Read(Through(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Through { ")), lit(str("reference: "))]), app(app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId)), F1)]), lit(str(", target: "))]), app(app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(" }"))]).

def $rules.Failure :: arrow(adt(strata.kernel.rules.Failure, []), [], str).
$rules.Failure(Failure(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Failure { ")), lit(str("check: "))]), app(ref(strata.kernel.debug.types.Check), F1)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F2)]), lit(str(" }"))]).

def $rules.Validation :: arrow(adt(strata.kernel.rules.Validation, []), [], str).
$rules.Validation(Validation(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Validation { ")), lit(str("passed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F1)]), lit(str(", failed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.rules.Failure, [])]), ref(strata.kernel.debug.rules.Failure)), F2)]), lit(str(" }"))]).

def $search.Candidate :: arrow(adt(strata.kernel.search.Candidate, []), [], str).
$search.Candidate(Candidate(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Candidate { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(" }"))]).

def $search.Decided :: arrow(adt(strata.kernel.search.Decided, []), [], str).
$search.Decided(Decided(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Decided { ")), lit(str("hits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.search.SearchHit, [])]), ref(strata.kernel.debug.search.SearchHit)), F1)]), lit(str(", consumed: "))]), app(ref(strata.kernel.debug.int), F2)]), lit(str(" }"))]).

def $search.Plan :: arrow(adt(strata.kernel.search.Plan, []), [], str).
$search.Plan(Plan(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Plan { ")), lit(str("tokens: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.array, [tuple(adt(strata.types.ObjectTypeId, []), array(adt(strata.types.FieldId, [])))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), array(adt(strata.types.FieldId, []))]), ref(strata.kernel.debug.types.ObjectTypeId)), app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)))), F2)]), lit(str(", page_size: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.search.SearchCursor, [])]), ref(strata.kernel.debug.search.SearchCursor)), F4)]), lit(str(" }"))]).

def $search.Probe :: arrow(adt(strata.kernel.search.Probe, []), [], str).
$search.Probe(Probe(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Probe { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(", tokens: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F5)]), lit(str(" }"))]).

def $search.SearchCursor :: arrow(adt(strata.kernel.search.SearchCursor, []), [], str).
$search.SearchCursor(SearchCursor(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchCursor { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).

def $search.SearchHit :: arrow(adt(strata.kernel.search.SearchHit, []), [], str).
$search.SearchHit(SearchHit(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchHit { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Record), F2)]), lit(str(", matched: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F3)]), lit(str(" }"))]).

def $search.SearchRequest :: arrow(adt(strata.kernel.search.SearchRequest, []), [], str).
$search.SearchRequest(SearchRequest(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchRequest { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", page_size: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F3)]), lit(str(", cursor: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.search.SearchCursor, [])]), ref(strata.kernel.debug.search.SearchCursor)), F4)]), lit(str(" }"))]).

def $search.SearchResult :: arrow(adt(strata.kernel.search.SearchResult, []), [], str).
$search.SearchResult(SearchResult(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchResult { ")), lit(str("hits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.search.SearchHit, [])]), ref(strata.kernel.debug.search.SearchHit)), F1)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.search.SearchCursor, [])]), ref(strata.kernel.debug.search.SearchCursor)), F2)]), lit(str(", examined: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F4)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F5)]), lit(str(" }"))]).

def $segments.Analysis :: arrow(adt(strata.kernel.segments.Analysis, []), [], str).
$segments.Analysis(Analysis(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Analysis { ")), lit(str("reads: "))]), app(ref(strata.kernel.debug.segments.Reads), F1)]), lit(str(", indexable: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).

def $segments.Batch :: arrow(adt(strata.kernel.segments.Batch, []), [], str).
$segments.Batch(Batch(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Batch { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.segments.BatchScope), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.types.SegmentReason), F5)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(" }"))]).

def $segments.BatchChange :: arrow(adt(strata.kernel.segments.BatchChange, []), [], str).
$segments.BatchChange(Put(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Put(")), app(ref(strata.kernel.debug.segments.Batch), F1)]), lit(str(")"))]).
$segments.BatchChange(Remove(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Remove { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", key: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $segments.BatchLoad :: arrow(adt(strata.kernel.segments.BatchLoad, []), [], str).
$segments.BatchLoad(Page(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Page { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).
$segments.BatchLoad(Referencing(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Referencing { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.RecordId), F3)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F5)]), lit(str(" }"))]).
$segments.BatchLoad(Due(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Due { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $segments.BatchScope :: arrow(adt(strata.kernel.segments.BatchScope, []), [], str).
$segments.BatchScope(All()) := lit(str("All")).
$segments.BatchScope(Referencing(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Referencing { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).
$segments.BatchScope(Due()) := lit(str("Due")).

def $segments.ChangePlan :: arrow(adt(strata.kernel.segments.ChangePlan, []), [], str).
$segments.ChangePlan(ChangePlan(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ChangePlan { ")), lit(str("direct: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.Target, [])]), ref(strata.kernel.debug.segments.Target)), F1)]), lit(str(", referencing: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.Referencing, [])]), ref(strata.kernel.debug.segments.Referencing)), F2)]), lit(str(" }"))]).

def $segments.CountPlan :: arrow(adt(strata.kernel.segments.CountPlan, []), [], str).
$segments.CountPlan(Kept()) := lit(str("Kept")).
$segments.CountPlan(Examine()) := lit(str("Examine")).

def $segments.Decided :: arrow(adt(strata.kernel.segments.Decided, []), [], str).
$segments.Decided(Decided(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Decided { ")), lit(str("write: "))]), app(ref(strata.kernel.debug.segments.SegmentWrite), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SegmentMembershipEvent, [])]), ref(strata.kernel.debug.types.SegmentMembershipEvent)), F2)]), lit(str(", failures: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F3)]), lit(str(" }"))]).

def $segments.Defined :: arrow(adt(strata.kernel.segments.Defined, []), [], str).
$segments.Defined(Defined(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Defined { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.segments.Segment), F1)]), lit(str(", write: "))]), app(ref(strata.kernel.debug.segments.SegmentWrite), F2)]), lit(str(", rebuild: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F4)]), lit(str(" }"))]).

def $segments.Definition :: arrow(adt(strata.kernel.segments.Definition, []), [], str).
$segments.Definition(Definition(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Definition { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F3)]), lit(str(", predicate: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(", refresh_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F5)]), lit(str(", principal_field: "))]), app(ref(strata.kernel.debug.types.FieldId), F6)]), lit(str(", visible_to_members: "))]), app(ref(strata.kernel.debug.bool), F7)]), lit(str(" }"))]).

def $segments.Evaluation :: arrow(adt(strata.kernel.segments.Evaluation, []), [], str).
$segments.Evaluation(Evaluation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Evaluation { ")), lit(str("member: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", wake: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F2)]), lit(str(", reads: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(" }"))]).

def $segments.Locate :: arrow(adt(strata.kernel.segments.Locate, []), [], str).
$segments.Locate(Id(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Id(")), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(")"))]).
$segments.Locate(Principal()) := lit(str("Principal")).
$segments.Locate(Gone()) := lit(str("Gone")).

def $segments.Membership :: arrow(adt(strata.kernel.segments.Membership, []), [], str).
$segments.Membership(Membership(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Membership { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", since: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(" }"))]).

def $segments.MembershipChange :: arrow(adt(strata.kernel.segments.MembershipChange, []), [], str).
$segments.MembershipChange(MembershipChange(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MembershipChange { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", before: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.segments.Membership, [])]), ref(strata.kernel.debug.segments.Membership)), F3)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.segments.Membership, [])]), ref(strata.kernel.debug.segments.Membership)), F4)]), lit(str(" }"))]).

def $segments.Occasion :: arrow(adt(strata.kernel.segments.Occasion, []), [], str).
$segments.Occasion(Occasion(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Occasion { ")), lit(str("reason: "))]), app(ref(strata.kernel.debug.types.SegmentReason), F1)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", now: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(" }"))]).

def $segments.Reads :: arrow(adt(strata.kernel.segments.Reads, []), [], str).
$segments.Reads(Reads(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reads { ")), lit(str("subject_fields: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F1)]), lit(str(", system_attributes: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", hops: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), tuple(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, [])))]), ref(strata.kernel.debug.types.FieldId)), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))]), ref(strata.kernel.debug.types.ObjectTypeId)), app(ref(strata.kernel.debug.set, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)))), F3)]), lit(str(", time: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(", roles: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", nodes: "))]), app(ref(strata.kernel.debug.int), F6)]), lit(str(" }"))]).

def $segments.Referencing :: arrow(adt(strata.kernel.segments.Referencing, []), [], str).
$segments.Referencing(Referencing(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Referencing { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F3)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.RecordId), F4)]), lit(str(" }"))]).

def $segments.Rows :: arrow(adt(strata.kernel.segments.Rows, []), [], str).
$segments.Rows(Rows(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Rows { ")), lit(str("covered: "))]), app(app(ref(strata.kernel.debug.set, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.PrincipalId))), F1)]), lit(str(", memberships: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.kernel.segments.Membership, [])]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.PrincipalId))), ref(strata.kernel.debug.segments.Membership)), F2)]), lit(str(", wakes: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.types.Timestamp, [])]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.PrincipalId))), ref(strata.kernel.debug.types.Timestamp)), F3)]), lit(str(", erased: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F4)]), lit(str(" }"))]).

def $segments.Seen :: arrow(adt(strata.kernel.segments.Seen, []), [], str).
$segments.Seen(Seen(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Seen { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", membership: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.segments.Membership, [])]), ref(strata.kernel.debug.segments.Membership)), F3)]), lit(str(", wake: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F4)]), lit(str(" }"))]).

def $segments.Segment :: arrow(adt(strata.kernel.segments.Segment, []), [], str).
$segments.Segment(Segment(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Segment { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F3)]), lit(str(", predicate: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", time_dependent: "))]), app(ref(strata.kernel.debug.bool), F6)]), lit(str(", indexable: "))]), app(ref(strata.kernel.debug.bool), F7)]), lit(str(", refresh_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F8)]), lit(str(", defined_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F9)]), lit(str(", principal_field: "))]), app(ref(strata.kernel.debug.types.FieldId), F10)]), lit(str(", visible_to_members: "))]), app(ref(strata.kernel.debug.bool), F11)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F12)]), lit(str(", member_count: "))]), app(ref(strata.kernel.debug.u64), F13)]), lit(str(", refresh_skipped_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F14)]), lit(str(" }"))]).

def $segments.SegmentEvent :: arrow(adt(strata.kernel.segments.SegmentEvent, []), [], str).
$segments.SegmentEvent(SegmentEvent(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentEvent { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.Principal), F3)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", event: "))]), app(ref(strata.kernel.debug.types.SegmentMembershipEvent), F5)]), lit(str(" }"))]).

def $segments.SegmentTables :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], str).
$segments.SegmentTables(SegmentTables(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentTables { ")), lit(str("segments: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.SegmentId, []), adt(strata.kernel.segments.Segment, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.segments.Segment)), F1)]), lit(str(", memberships: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.kernel.segments.Membership, [])]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.PrincipalId))), ref(strata.kernel.debug.segments.Membership)), F2)]), lit(str(", wakes: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.types.Timestamp, [])]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.PrincipalId))), ref(strata.kernel.debug.types.Timestamp)), F3)]), lit(str(", batches: "))]), app(app(app(ref(strata.kernel.debug.map, [tuple(adt(strata.types.SegmentId, []), str), adt(strata.kernel.segments.Batch, [])]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), str]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.str))), ref(strata.kernel.debug.segments.Batch)), F4)]), lit(str(", erased: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F5)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.SegmentEvent, [])]), ref(strata.kernel.debug.segments.SegmentEvent)), F6)]), lit(str(", published: "))]), app(ref(strata.kernel.debug.u64), F7)]), lit(str(" }"))]).

def $segments.SegmentWrite :: arrow(adt(strata.kernel.segments.SegmentWrite, []), [], str).
$segments.SegmentWrite(SegmentWrite(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentWrite { ")), lit(str("expect: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.SegmentId, []), option(u64)]), ref(strata.kernel.debug.types.SegmentId)), app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64))), F1)]), lit(str(", seen: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.Seen, [])]), ref(strata.kernel.debug.segments.Seen)), F2)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.SegmentEvent, [])]), ref(strata.kernel.debug.segments.SegmentEvent)), F3)]), lit(str(", put_segments: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.Segment, [])]), ref(strata.kernel.debug.segments.Segment)), F4)]), lit(str(", remove_segments: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SegmentId, [])]), ref(strata.kernel.debug.types.SegmentId)), F5)]), lit(str(", memberships: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.MembershipChange, [])]), ref(strata.kernel.debug.segments.MembershipChange)), F6)]), lit(str(", wakes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.WakeChange, [])]), ref(strata.kernel.debug.segments.WakeChange)), F7)]), lit(str(", clear_batches: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SegmentId, [])]), ref(strata.kernel.debug.types.SegmentId)), F8)]), lit(str(", batches: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.segments.BatchChange, [])]), ref(strata.kernel.debug.segments.BatchChange)), F9)]), lit(str(", erased: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F10)]), lit(str(", refresh_skipped: "))]), app(app(ref(strata.kernel.debug.array, [tuple(adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.SegmentId)), ref(strata.kernel.debug.types.Timestamp))), F11)]), lit(str(", published: "))]), app(app(ref(strata.kernel.debug.option, [tuple(u64, u64)]), app(app(ref(strata.kernel.debug.tuple2, [u64, u64]), ref(strata.kernel.debug.u64)), ref(strata.kernel.debug.u64))), F12)]), lit(str(" }"))]).

def $segments.Target :: arrow(adt(strata.kernel.segments.Target, []), [], str).
$segments.Target(Target(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Target { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", locate: "))]), app(ref(strata.kernel.debug.segments.Locate), F3)]), lit(str(" }"))]).

def $segments.Wake :: arrow(adt(strata.kernel.segments.Wake, []), [], str).
$segments.Wake(Wake(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Wake { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).

def $segments.WakeChange :: arrow(adt(strata.kernel.segments.WakeChange, []), [], str).
$segments.WakeChange(Put(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Put(")), app(ref(strata.kernel.debug.segments.Wake), F1)]), lit(str(")"))]).
$segments.WakeChange(Remove(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Remove { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).

def $segments.WriteConflict :: arrow(adt(strata.kernel.segments.WriteConflict, []), [], str).
$segments.WriteConflict(WriteConflict(F1)) := prim(strAppend, [prim(strAppend, [lit(str("WriteConflict(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $settings.CopyDependency :: arrow(adt(strata.kernel.settings.CopyDependency, []), [], str).
$settings.CopyDependency(CopyDependency(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CopyDependency { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", platform_revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", tenant_revision: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", refinement: "))]), app(ref(strata.kernel.debug.settings.Refinement), F4)]), lit(str(" }"))]).

def $settings.PlatformLevel :: arrow(adt(strata.kernel.settings.PlatformLevel, []), [], str).
$settings.PlatformLevel(PlatformLevel(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PlatformLevel { ")), lit(str("value: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $settings.Refinement :: arrow(adt(strata.kernel.settings.Refinement, []), [], str).
$settings.Refinement(Shared()) := lit(str("Shared")).
$settings.Refinement(Team(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Team(")), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(")"))]).
$settings.Refinement(Person(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Person(")), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(")"))]).

def $settings.SchemaEffects :: arrow(adt(strata.kernel.settings.SchemaEffects, []), [], str).
$settings.SchemaEffects(SchemaEffects(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SchemaEffects { ")), lit(str("ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F2)]), lit(str(" }"))]).

def $settings.SettingDecision :: arrow(adt(strata.kernel.settings.SettingDecision, []), [], str).
$settings.SettingDecision(SettingDecision(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingDecision { ")), lit(str("ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F2)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F3)]), lit(str(", output: "))]), app(ref(strata.kernel.debug.types.Output), F4)]), lit(str(" }"))]).

def $settings.SettingView :: arrow(adt(strata.kernel.settings.SettingView, []), [], str).
$settings.SettingView(SettingView(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingView { ")), lit(str("definition: "))]), app(ref(strata.kernel.debug.types.SettingDef), F1)]), lit(str(", resolution: "))]), app(ref(strata.kernel.debug.types.SettingResolution), F2)]), lit(str(", writable: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.SettingLevel, [])]), ref(strata.kernel.debug.types.SettingLevel)), F3)]), lit(str(", tenant_revision: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", person_revision: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(" }"))]).

def $subject_export.ExportCursor :: arrow(adt(strata.kernel.subject_export.ExportCursor, []), [], str).
$subject_export.ExportCursor(ExportCursor(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExportCursor { ")), lit(str("phase: "))]), app(ref(strata.kernel.debug.u8), F1)]), lit(str(", object: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(" }"))]).

def $subject_export.ExportPage :: arrow(adt(strata.kernel.subject_export.ExportPage, []), [], str).
$subject_export.ExportPage(ExportPage(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExportPage { ")), lit(str("records: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.subject_export.ExportedRecord, [])]), ref(strata.kernel.debug.subject_export.ExportedRecord)), F1)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.kernel.subject_export.ExportCursor, [])]), ref(strata.kernel.debug.subject_export.ExportCursor)), F2)]), lit(str(" }"))]).

def $subject_export.ExportedRecord :: arrow(adt(strata.kernel.subject_export.ExportedRecord, []), [], str).
$subject_export.ExportedRecord(ExportedRecord(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExportedRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", updated_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F5)]), lit(str(", created_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F6)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F7)]), lit(str(" }"))]).

def $summary.Acc :: arrow(adt(strata.kernel.summary.Acc, []), [], str).
$summary.Acc(Acc(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Acc { ")), lit(str("count: "))]), app(ref(strata.kernel.debug.i128), F1)]), lit(str(", valued: "))]), app(ref(strata.kernel.debug.i128), F2)]), lit(str(", sum: "))]), app(ref(strata.kernel.debug.i128), F3)]), lit(str(", values: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.Value, []), i128]), ref(strata.kernel.debug.types.Value)), ref(strata.kernel.debug.i128)), F4)]), lit(str(" }"))]).

def $summary_check.Mismatch :: arrow(adt(strata.kernel.summary_check.Mismatch, []), [], str).
$summary_check.Mismatch(Mismatch(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Mismatch { ")), lit(str("key: "))]), app(app(app(ref(strata.kernel.debug.tuple2, [option(adt(strata.types.Value, [])), option(adt(strata.types.Value, []))]), app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value))), app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value))), F1)]), lit(str(", served: "))]), app(app(ref(strata.kernel.debug.option, [option(adt(strata.types.Value, []))]), app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value))), F2)]), lit(str(", counted: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Result, [option(adt(strata.types.Value, [])), unit])]), app(app(ref(strata.kernel.debug.types.Result, [option(adt(strata.types.Value, [])), unit]), app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value))), ref(strata.kernel.debug.unit))), F3)]), lit(str(" }"))]).

def $templates.TemplateEntry :: arrow(adt(strata.kernel.templates.TemplateEntry, []), [], str).
$templates.TemplateEntry(TemplateEntry(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TemplateEntry { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.EntityKind), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.TemplateId), F2)]), lit(str(", head: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $transition.Migration :: arrow(adt(strata.kernel.transition.Migration, []), [], str).
$transition.Migration(Migration(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Migration { ")), lit(str("schema: "))]), app(ref(strata.kernel.debug.types.TenantSchema), F1)]), lit(str(", summary: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", rewritten: "))]), app(app(ref(strata.kernel.debug.array, [tuple(adt(strata.types.Record, []), adt(strata.types.Record, []))]), app(app(ref(strata.kernel.debug.tuple2, [adt(strata.types.Record, []), adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), ref(strata.kernel.debug.types.Record))), F3)]), lit(str(", violations: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.kernel.transition.Violation, [])]), ref(strata.kernel.debug.transition.Violation)), F4)]), lit(str(" }"))]).

def $transition.Violation :: arrow(adt(strata.kernel.transition.Violation, []), [], str).
$transition.Violation(Violation(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Violation { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", check: "))]), app(ref(strata.kernel.debug.types.Check), F3)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F4)]), lit(str(" }"))]).

def $triggers.LostAuthority :: arrow(adt(strata.kernel.triggers.LostAuthority, []), [], str).
$triggers.LostAuthority(LostAuthority(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LostAuthority { ")), lit(str("automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(", definer: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F3)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $world.World :: arrow(adt(strata.kernel.world.World, []), [], str).
$world.World(World(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("World { ")), lit(str("tenants: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.TenantId, []), adt(strata.types.TenantState, [])]), ref(strata.kernel.debug.types.TenantId)), ref(strata.kernel.debug.types.TenantState)), F1)]), lit(str(" }"))]).

def $types.AcceptedIntent :: arrow(adt(strata.types.AcceptedIntent, []), [], str).
$types.AcceptedIntent(AcceptedIntent(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AcceptedIntent { ")), lit(str("intent: "))]), app(ref(strata.kernel.debug.types.Intent), F1)]), lit(str(", transition: "))]), app(ref(strata.kernel.debug.types.TransitionResult), F2)]), lit(str(", reply: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.MutationReply, [])]), ref(strata.kernel.debug.types.MutationReply)), F3)]), lit(str(" }"))]).

def $types.AccessReport :: arrow(adt(strata.types.AccessReport, []), [], str).
$types.AccessReport(AccessReport(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AccessReport { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", grants: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.GrantId, [])]), ref(strata.kernel.debug.types.GrantId)), F2)]), lit(str(", generated_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).

def $types.Account :: arrow(adt(strata.types.Account, []), [], str).
$types.Account(Account(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Account { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", login: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F3)]), lit(str(", display_name: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", password_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F5)]), lit(str(" }"))]).

def $types.Action :: arrow(adt(strata.types.Action, []), [], str).
$types.Action(Read()) := lit(str("Read")).
$types.Action(Create()) := lit(str("Create")).
$types.Action(Update()) := lit(str("Update")).
$types.Action(Delete()) := lit(str("Delete")).
$types.Action(Manage()) := lit(str("Manage")).

def $types.ActionPreview :: arrow(adt(strata.types.ActionPreview, []), [], str).
$types.ActionPreview(ActionPreview(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ActionPreview { ")), lit(str("pending: "))]), app(ref(strata.kernel.debug.types.PendingId), F1)]), lit(str(", creates: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", changes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(", removes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", views: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", preview_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F6)]), lit(str(", valid_until: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(" }"))]).

def $types.AdapterCapabilities :: arrow(adt(strata.types.AdapterCapabilities, []), [], str).
$types.AdapterCapabilities(AdapterCapabilities(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AdapterCapabilities { ")), lit(str("adapter: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", durable: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", isolation: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", read_consistency: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", notes: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).

def $types.AdapterHealth :: arrow(adt(strata.types.AdapterHealth, []), [], str).
$types.AdapterHealth(AdapterHealth(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AdapterHealth { ")), lit(str("ok: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", tenants: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", outbox_pending: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(" }"))]).

def $types.AddressText :: arrow(adt(strata.types.AddressText, []), [], str).
$types.AddressText(AddressText(F1)) := prim(strAppend, [prim(strAppend, [lit(str("AddressText(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.AgentCall :: arrow(adt(strata.types.AgentCall, []), [], str).
$types.AgentCall(AgentCall(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AgentCall { ")), lit(str("agent: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", scopes: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.AgentEntry :: arrow(adt(strata.types.AgentEntry, []), [], str).
$types.AgentEntry(AgentEntry(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AgentEntry { ")), lit(str("agent: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", owner: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", purpose: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", scopes: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", tier: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(" }"))]).

def $types.AgentPolicy :: arrow(adt(strata.types.AgentPolicy, []), [], str).
$types.AgentPolicy(Direct()) := lit(str("Direct")).
$types.AgentPolicy(Preview()) := lit(str("Preview")).
$types.AgentPolicy(Approval()) := lit(str("Approval")).
$types.AgentPolicy(Deny()) := lit(str("Deny")).

def $types.AggregateDef :: arrow(adt(strata.types.AggregateDef, []), [], str).
$types.AggregateDef(AggregateDef(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AggregateDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.AggregateId), F1)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.AggregateKind), F2)]), lit(str(", field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F3)]), lit(str(", group_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F4)]), lit(str(", group_by_second: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F5)]), lit(str(", n: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F6)]), lit(str(", descending: "))]), app(ref(strata.kernel.debug.bool), F7)]), lit(str(", scan_bound: "))]), app(ref(strata.kernel.debug.u32), F8)]), lit(str(", bucket: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TimeBucket, [])]), ref(strata.kernel.debug.types.TimeBucket)), F9)]), lit(str(", maintained: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SummaryDecl, [])]), ref(strata.kernel.debug.types.SummaryDecl)), F10)]), lit(str(" }"))]).

def $types.AggregateGroup :: arrow(adt(strata.types.AggregateGroup, []), [], str).
$types.AggregateGroup(AggregateGroup(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AggregateGroup { ")), lit(str("key: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(", key_second: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(", value: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F3)]), lit(str(", rows: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ValueMap, [])]), ref(strata.kernel.debug.types.ValueMap)), F4)]), lit(str(" }"))]).

def $types.AggregateId :: arrow(adt(strata.types.AggregateId, []), [], str).
$types.AggregateId(AggregateId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("AggregateId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.AggregateKind :: arrow(adt(strata.types.AggregateKind, []), [], str).
$types.AggregateKind(Count()) := lit(str("Count")).
$types.AggregateKind(Sum()) := lit(str("Sum")).
$types.AggregateKind(Average()) := lit(str("Average")).
$types.AggregateKind(Minimum()) := lit(str("Minimum")).
$types.AggregateKind(Maximum()) := lit(str("Maximum")).
$types.AggregateKind(Top()) := lit(str("Top")).

def $types.AggregateRequest :: arrow(adt(strata.types.AggregateRequest, []), [], str).
$types.AggregateRequest(AggregateRequest(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AggregateRequest { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", aggregate: "))]), app(ref(strata.kernel.debug.types.AggregateId), F2)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F3)]), lit(str(", filter: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F4)]), lit(str(" }"))]).

def $types.AggregateResult :: arrow(adt(strata.types.AggregateResult, []), [], str).
$types.AggregateResult(AggregateResult(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AggregateResult { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", aggregate: "))]), app(ref(strata.kernel.debug.types.AggregateId), F2)]), lit(str(", groups: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.AggregateGroup, [])]), ref(strata.kernel.debug.types.AggregateGroup)), F3)]), lit(str(", scanned: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(", depends_on: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F5)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F6)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F7)]), lit(str(", maintained: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F8)]), lit(str(" }"))]).

def $types.AllowanceClass :: arrow(adt(strata.types.AllowanceClass, []), [], str).
$types.AllowanceClass(SignIn()) := lit(str("SignIn")).
$types.AllowanceClass(Transactional()) := lit(str("Transactional")).
$types.AllowanceClass(Bulk()) := lit(str("Bulk")).

def $types.AncestryExample :: arrow(adt(strata.types.AncestryExample, []), [], str).
$types.AncestryExample(AncestryExample(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AncestryExample { ")), lit(str("records: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.AncestryExampleNode, [])]), ref(strata.kernel.debug.types.AncestryExampleNode)), F1)]), lit(str(", managers: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.AncestryExampleManager, [])]), ref(strata.kernel.debug.types.AncestryExampleManager)), F2)]), lit(str(" }"))]).

def $types.AncestryExampleManager :: arrow(adt(strata.types.AncestryExampleManager, []), [], str).
$types.AncestryExampleManager(AncestryExampleManager(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AncestryExampleManager { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", root: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).

def $types.AncestryExampleNode :: arrow(adt(strata.types.AncestryExampleNode, []), [], str).
$types.AncestryExampleNode(AncestryExampleNode(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AncestryExampleNode { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", parent: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(" }"))]).

def $types.ApiError :: arrow(adt(strata.types.ApiError, []), [], str).
$types.ApiError(ApiError(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ApiError { ")), lit(str("code: "))]), app(ref(strata.kernel.debug.types.ErrorCode), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", kind: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", failed: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.Check, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check))), F4)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(" }"))]).

def $types.ApiFailure :: arrow(adt(strata.types.ApiFailure, []), [], str).
$types.ApiFailure(Refused(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Refused(")), app(ref(strata.kernel.debug.types.ApiError), F1)]), lit(str(")"))]).
$types.ApiFailure(InsufficientState(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InsufficientState(")), app(ref(strata.kernel.debug.types.StateNeed), F1)]), lit(str(")"))]).

def $types.ArchiveManifest :: arrow(adt(strata.types.ArchiveManifest, []), [], str).
$types.ArchiveManifest(ArchiveManifest(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ArchiveManifest { ")), lit(str("files: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", hashes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Hash, [])]), ref(strata.kernel.debug.types.Hash)), F2)]), lit(str(", not_carried: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.ArchiveRef :: arrow(adt(strata.types.ArchiveRef, []), [], str).
$types.ArchiveRef(ArchiveRef(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ArchiveRef(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ArgSource :: arrow(adt(strata.types.ArgSource, []), [], str).
$types.ArgSource(Route(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Route(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.ArgSource(Request(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Request(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.ArgSource(Const(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Const(")), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(")"))]).
$types.ArgSource(Section(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Section { ")), lit(str("section: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", attribute: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$types.ArgSource(Setting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Setting(")), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(")"))]).
$types.ArgSource(Principal()) := lit(str("Principal")).

def $types.ArithOp :: arrow(adt(strata.types.ArithOp, []), [], str).
$types.ArithOp(Add()) := lit(str("Add")).
$types.ArithOp(Sub()) := lit(str("Sub")).
$types.ArithOp(Mul()) := lit(str("Mul")).

def $types.AuditEntry :: arrow(adt(strata.types.AuditEntry, []), [], str).
$types.AuditEntry(AuditEntry(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AuditEntry { ")), lit(str("seq: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", actor: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(", action: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", outcome: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.types.CorrelationId), F6)]), lit(str(", previous_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F7)]), lit(str(" }"))]).

def $types.AuthorFields :: arrow(adt(strata.types.AuthorFields, []), [], str).
$types.AuthorFields(AuthorFields(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AuthorFields { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", slug: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", title: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", bio: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", principal: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).

def $types.AuthorRecord :: arrow(adt(strata.types.AuthorRecord, []), [], str).
$types.AuthorRecord(AuthorRecord(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AuthorRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", updated_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F5)]), lit(str(", created_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PersonRef, [])]), ref(strata.kernel.debug.types.PersonRef)), F6)]), lit(str(", fields: "))]), app(ref(strata.kernel.debug.types.AuthorFields), F7)]), lit(str(" }"))]).

def $types.AutomationApproval :: arrow(adt(strata.types.AutomationApproval, []), [], str).
$types.AutomationApproval(AutomationApproval(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationApproval { ")), lit(str("policy: "))]), app(ref(strata.kernel.debug.types.PolicyId), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F2)]), lit(str(", requested_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", deadline: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", started_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F5)]), lit(str(", decision: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AutomationApprovalDecision, [])]), ref(strata.kernel.debug.types.AutomationApprovalDecision)), F6)]), lit(str(" }"))]).

def $types.AutomationApprovalDecision :: arrow(adt(strata.types.AutomationApprovalDecision, []), [], str).
$types.AutomationApprovalDecision(AutomationApprovalDecision(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationApprovalDecision { ")), lit(str("approved: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F2)]), lit(str(", comment: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", timed_out: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(" }"))]).

def $types.AutomationDecline :: arrow(adt(strata.types.AutomationDecline, []), [], str).
$types.AutomationDecline(AutomationDecline(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationDecline { ")), lit(str("trigger: "))]), app(ref(strata.kernel.debug.types.TriggerId), F1)]), lit(str(", automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F2)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.types.AutomationExceptionReason), F5)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(" }"))]).

def $types.AutomationDef :: arrow(adt(strata.types.AutomationDef, []), [], str).
$types.AutomationDef(AutomationDef(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", run_as: "))]), app(ref(strata.kernel.debug.types.RunAs), F3)]), lit(str(", run_key: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(", start: "))]), app(ref(strata.kernel.debug.types.StepName), F5)]), lit(str(", steps: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])]), ref(strata.kernel.debug.types.StepName)), ref(strata.kernel.debug.types.AutomationStepDef)), F6)]), lit(str(", defined_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F7)]), lit(str(", defined_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F8)]), lit(str(", suspended_for: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F9)]), lit(str(", state: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AutomationState, [])]), ref(strata.kernel.debug.types.AutomationState)), F10)]), lit(str(" }"))]).

def $types.AutomationExceptionKind :: arrow(adt(strata.types.AutomationExceptionKind, []), [], str).
$types.AutomationExceptionKind(Declined()) := lit(str("Declined")).
$types.AutomationExceptionKind(Held()) := lit(str("Held")).
$types.AutomationExceptionKind(Parked()) := lit(str("Parked")).
$types.AutomationExceptionKind(DeadLettered()) := lit(str("DeadLettered")).

def $types.AutomationExceptionReason :: arrow(adt(strata.types.AutomationExceptionReason, []), [], str).
$types.AutomationExceptionReason(HopLimit()) := lit(str("HopLimit")).
$types.AutomationExceptionReason(JobQuota()) := lit(str("JobQuota")).
$types.AutomationExceptionReason(RunAsSuspended()) := lit(str("RunAsSuspended")).
$types.AutomationExceptionReason(AutomationInactive()) := lit(str("AutomationInactive")).
$types.AutomationExceptionReason(AutomationRemoved()) := lit(str("AutomationRemoved")).
$types.AutomationExceptionReason(RunKeyRepeated()) := lit(str("RunKeyRepeated")).
$types.AutomationExceptionReason(ConditionFailed()) := lit(str("ConditionFailed")).
$types.AutomationExceptionReason(EventParked()) := lit(str("EventParked")).
$types.AutomationExceptionReason(AttemptsExhausted()) := lit(str("AttemptsExhausted")).
$types.AutomationExceptionReason(DefinitionChanged()) := lit(str("DefinitionChanged")).

def $types.AutomationExceptionSummary :: arrow(adt(strata.types.AutomationExceptionSummary, []), [], str).
$types.AutomationExceptionSummary(AutomationExceptionSummary(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationExceptionSummary { ")), lit(str("exception: "))]), app(ref(strata.kernel.debug.types.Identifier), F1)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.AutomationExceptionKind), F2)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.types.AutomationExceptionReason), F3)]), lit(str(", trigger: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TriggerId, [])]), ref(strata.kernel.debug.types.TriggerId)), F4)]), lit(str(", automation: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.WorkflowId, [])]), ref(strata.kernel.debug.types.WorkflowId)), F5)]), lit(str(", run: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RunId, [])]), ref(strata.kernel.debug.types.RunId)), F6)]), lit(str(", step: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StepName, [])]), ref(strata.kernel.debug.types.StepName)), F7)]), lit(str(", event_seq: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F8)]), lit(str(", hop: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F9)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F10)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F11)]), lit(str(", settled: "))]), app(ref(strata.kernel.debug.bool), F12)]), lit(str(" }"))]).

def $types.AutomationRunSummary :: arrow(adt(strata.types.AutomationRunSummary, []), [], str).
$types.AutomationRunSummary(AutomationRunSummary(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationRunSummary { ")), lit(str("run: "))]), app(ref(strata.kernel.debug.types.RunId), F1)]), lit(str(", automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F2)]), lit(str(", trigger: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TriggerId, [])]), ref(strata.kernel.debug.types.TriggerId)), F3)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.RunState), F4)]), lit(str(", step: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StepName, [])]), ref(strata.kernel.debug.types.StepName)), F5)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(", caused_by: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F7)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F8)]), lit(str(", started_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F9)]), lit(str(", ended_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F10)]), lit(str(", error: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F11)]), lit(str(", started_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F12)]), lit(str(" }"))]).

def $types.AutomationStart :: arrow(adt(strata.types.AutomationStart, []), [], str).
$types.AutomationStart(AutomationStart(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationStart { ")), lit(str("trigger: "))]), app(ref(strata.kernel.debug.types.TriggerId), F1)]), lit(str(", automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F2)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(", caused_by: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F5)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F6)]), lit(str(", definition_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F7)]), lit(str(", run_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F8)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F9)]), lit(str(" }"))]).

def $types.AutomationState :: arrow(adt(strata.types.AutomationState, []), [], str).
$types.AutomationState(Draft()) := lit(str("Draft")).
$types.AutomationState(Active()) := lit(str("Active")).
$types.AutomationState(Suspended()) := lit(str("Suspended")).

def $types.AutomationStep :: arrow(adt(strata.types.AutomationStep, []), [], str).
$types.AutomationStep(CreateRecord(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Expr)), F2)]), lit(str(" }"))]).
$types.AutomationStep(UpdateRecord(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UpdateRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(" }"))]).
$types.AutomationStep(DeleteRecord(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(" }"))]).
$types.AutomationStep(PostLedger(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedger { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).
$types.AutomationStep(SendMail(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendMail { ")), lit(str("template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(", to: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F2)]), lit(str(", address: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(", segment: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SegmentId, [])]), ref(strata.kernel.debug.types.SegmentId)), F4)]), lit(str(", category: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).
$types.AutomationStep(CreateNotice(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateNotice { ")), lit(str("template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(", to: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F2)]), lit(str(", segment: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SegmentId, [])]), ref(strata.kernel.debug.types.SegmentId)), F3)]), lit(str(", record: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(" }"))]).
$types.AutomationStep(SendDigest(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendDigest { ")), lit(str("category: "))]), app(ref(strata.kernel.debug.types.MessageCategoryId), F1)]), lit(str(", template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F2)]), lit(str(", since: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", until: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", recipient: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendRecipient, [])]), ref(strata.kernel.debug.types.SendRecipient)), F5)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendReference, [])]), ref(strata.kernel.debug.types.SendReference)), F6)]), lit(str(", idempotency_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(" }"))]).
$types.AutomationStep(CallWebhook(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CallWebhook { ")), lit(str("subscription: "))]), app(ref(strata.kernel.debug.types.Identifier), F1)]), lit(str(", body: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Expr, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Expr)), F2)]), lit(str(" }"))]).
$types.AutomationStep(WaitFor(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WaitFor { ")), lit(str("duration: "))]), app(ref(strata.kernel.debug.types.DurationMs), F1)]), lit(str(" }"))]).
$types.AutomationStep(WaitUntil(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WaitUntil { ")), lit(str("at: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(" }"))]).
$types.AutomationStep(Branch(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Branch { ")), lit(str("condition: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", object: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", record: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(", then: "))]), app(ref(strata.kernel.debug.types.StepName), F4)]), lit(str(", r#else: "))]), app(ref(strata.kernel.debug.types.StepName), F5)]), lit(str(" }"))]).
$types.AutomationStep(FanOut(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FanOut { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", batch: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(", each: "))]), app(ref(strata.kernel.debug.types.StepName), F3)]), lit(str(" }"))]).
$types.AutomationStep(RequestApproval(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RequestApproval { ")), lit(str("policy: "))]), app(ref(strata.kernel.debug.types.PolicyId), F1)]), lit(str(", timeout: "))]), app(ref(strata.kernel.debug.types.DurationMs), F2)]), lit(str(", approved: "))]), app(ref(strata.kernel.debug.types.StepName), F3)]), lit(str(", refused: "))]), app(ref(strata.kernel.debug.types.StepName), F4)]), lit(str(" }"))]).
$types.AutomationStep(End()) := lit(str("End")).
$types.AutomationStep(InvokeOperation(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InvokeOperation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", inputs: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Expr, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Expr)), F2)]), lit(str(" }"))]).

def $types.AutomationStepDef :: arrow(adt(strata.types.AutomationStepDef, []), [], str).
$types.AutomationStepDef(AutomationStepDef(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationStepDef { ")), lit(str("action: "))]), app(ref(strata.kernel.debug.types.AutomationStep), F1)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StepName, [])]), ref(strata.kernel.debug.types.StepName)), F2)]), lit(str(", retry: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StepRetry, [])]), ref(strata.kernel.debug.types.StepRetry)), F3)]), lit(str(", timeout: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.DurationMs, [])]), ref(strata.kernel.debug.types.DurationMs)), F4)]), lit(str(", compensate: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StepName, [])]), ref(strata.kernel.debug.types.StepName)), F5)]), lit(str(" }"))]).

def $types.AutomationStepResult :: arrow(adt(strata.types.AutomationStepResult, []), [], str).
$types.AutomationStepResult(CreateRecord(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateRecord { ")), lit(str("record: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$types.AutomationStepResult(UpdateRecord(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UpdateRecord { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(" }"))]).
$types.AutomationStepResult(DeleteRecord()) := lit(str("DeleteRecord")).
$types.AutomationStepResult(PostLedger(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedger { ")), lit(str("entry_sequence: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F2)]), lit(str(" }"))]).
$types.AutomationStepResult(SendMail(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendMail { ")), lit(str("message: "))]), app(ref(strata.kernel.debug.types.Identifier), F1)]), lit(str(" }"))]).
$types.AutomationStepResult(CreateNotice(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateNotice { ")), lit(str("item: "))]), app(ref(strata.kernel.debug.types.Identifier), F1)]), lit(str(" }"))]).
$types.AutomationStepResult(SendDigest(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendDigest { ")), lit(str("messages: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(" }"))]).
$types.AutomationStepResult(CallWebhook(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CallWebhook { ")), lit(str("delivery: "))]), app(ref(strata.kernel.debug.types.Identifier), F1)]), lit(str(", status: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(" }"))]).
$types.AutomationStepResult(WaitFor()) := lit(str("WaitFor")).
$types.AutomationStepResult(WaitUntil()) := lit(str("WaitUntil")).
$types.AutomationStepResult(Branch(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Branch { ")), lit(str("taken: "))]), app(ref(strata.kernel.debug.types.StepName), F1)]), lit(str(" }"))]).
$types.AutomationStepResult(FanOut(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FanOut { ")), lit(str("members: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", batches: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(" }"))]).
$types.AutomationStepResult(RequestApproval(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RequestApproval { ")), lit(str("approved: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F2)]), lit(str(" }"))]).
$types.AutomationStepResult(End()) := lit(str("End")).
$types.AutomationStepResult(InvokeOperation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InvokeOperation { ")), lit(str("created: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F1)]), lit(str(", changed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", deleted: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(" }"))]).

def $types.AutomationStepSummary :: arrow(adt(strata.types.AutomationStepSummary, []), [], str).
$types.AutomationStepSummary(AutomationStepSummary(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationStepSummary { ")), lit(str("sequence: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", step: "))]), app(ref(strata.kernel.debug.types.StepName), F2)]), lit(str(", member: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.StepRunState), F4)]), lit(str(", attempts: "))]), app(ref(strata.kernel.debug.u32), F5)]), lit(str(", result: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AutomationStepResult, [])]), ref(strata.kernel.debug.types.AutomationStepResult)), F6)]), lit(str(", errors: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", started_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F8)]), lit(str(", ended_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F9)]), lit(str(", approval: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AutomationApproval, [])]), ref(strata.kernel.debug.types.AutomationApproval)), F10)]), lit(str(" }"))]).

def $types.BranchTest :: arrow(adt(strata.types.BranchTest, []), [], str).
$types.BranchTest(Found(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Found { ")), lit(str("binding: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.BranchTest(Condition(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Condition { ")), lit(str("expr: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(" }"))]).

def $types.BundleSections :: arrow(adt(strata.types.BundleSections, []), [], str).
$types.BundleSections(BundleSections(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("BundleSections { ")), lit(str("objects: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.ObjectTypeDef))), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), ref(strata.kernel.debug.types.RoleId)), ref(strata.kernel.debug.types.RoleDef))), F2)]), lit(str(", role_permissions: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), ref(strata.kernel.debug.types.RoleId)), app(ref(strata.kernel.debug.array, [adt(strata.types.Permission, [])]), ref(strata.kernel.debug.types.Permission)))), F3)]), lit(str(", capabilities: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.CapabilityDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.CapabilityDef, [])]), ref(strata.kernel.debug.types.CapabilityDef))), F4)]), lit(str(", policies: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])]), ref(strata.kernel.debug.types.PolicyId)), ref(strata.kernel.debug.types.PolicyDef))), F5)]), lit(str(", queries: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]), ref(strata.kernel.debug.types.QueryId)), ref(strata.kernel.debug.types.QueryDef))), F6)]), lit(str(", views: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])]), ref(strata.kernel.debug.types.ViewId)), ref(strata.kernel.debug.types.ViewDef))), F7)]), lit(str(", workflows: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), ref(strata.kernel.debug.types.WorkflowId)), ref(strata.kernel.debug.types.WorkflowDef))), F8)]), lit(str(", segments: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, [])]), ref(strata.kernel.debug.types.SegmentKey)), ref(strata.kernel.debug.types.SegmentDecl))), F9)]), lit(str(", settings: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.SettingDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.SettingDef, [])]), ref(strata.kernel.debug.types.SettingDef))), F10)]), lit(str(", ledger_units: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerUnitDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerUnitDecl, [])]), ref(strata.kernel.debug.types.LedgerUnitDecl))), F11)]), lit(str(", ledger_pools: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerPoolDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerPoolDecl, [])]), ref(strata.kernel.debug.types.LedgerPoolDecl))), F12)]), lit(str(", ledger_limits: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerLimit, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit))), F13)]), lit(str(", mail_templates: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.MailTemplateDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.MailTemplateDecl, [])]), ref(strata.kernel.debug.types.MailTemplateDecl))), F14)]), lit(str(", notice_templates: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.NoticeTemplateDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.NoticeTemplateDecl, [])]), ref(strata.kernel.debug.types.NoticeTemplateDecl))), F15)]), lit(str(", tokens: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.TokenDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.TokenDecl, [])]), ref(strata.kernel.debug.types.TokenDecl))), F16)]), lit(str(", triggers: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.TriggerDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.TriggerDef, [])]), ref(strata.kernel.debug.types.TriggerDef))), F17)]), lit(str(", automations: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.AutomationDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.AutomationDef, [])]), ref(strata.kernel.debug.types.AutomationDef))), F18)]), lit(str(", operations: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.TenantOperationDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationDef, [])]), ref(strata.kernel.debug.types.TenantOperationDef))), F19)]), lit(str(", holds: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.HoldRule, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.HoldRule, [])]), ref(strata.kernel.debug.types.HoldRule))), F20)]), lit(str(", event_kinds: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.EventKindDecl, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.EventKindDecl, [])]), ref(strata.kernel.debug.types.EventKindDecl))), F21)]), lit(str(", ui: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.UiElement, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.UiElement, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.UiElement))), F22)]), lit(str(", separations: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.SeparationDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.SeparationDef, [])]), ref(strata.kernel.debug.types.SeparationDef))), F23)]), lit(str(" }"))]).

def $types.CapabilityDef :: arrow(adt(strata.types.CapabilityDef, []), [], str).
$types.CapabilityDef(CapabilityDef(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CapabilityDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.CapabilityName :: arrow(adt(strata.types.CapabilityName, []), [], str).
$types.CapabilityName(CapabilityName(F1)) := prim(strAppend, [prim(strAppend, [lit(str("CapabilityName(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.CapabilitySplit :: arrow(adt(strata.types.CapabilitySplit, []), [], str).
$types.CapabilitySplit(CapabilitySplit(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CapabilitySplit { ")), lit(str("namespace: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.CategoryFields :: arrow(adt(strata.types.CategoryFields, []), [], str).
$types.CategoryFields(CategoryFields(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CategoryFields { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", slug: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", description: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.CategoryRecord :: arrow(adt(strata.types.CategoryRecord, []), [], str).
$types.CategoryRecord(CategoryRecord(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CategoryRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", updated_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F5)]), lit(str(", created_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PersonRef, [])]), ref(strata.kernel.debug.types.PersonRef)), F6)]), lit(str(", fields: "))]), app(ref(strata.kernel.debug.types.CategoryFields), F7)]), lit(str(" }"))]).

def $types.CellId :: arrow(adt(strata.types.CellId, []), [], str).
$types.CellId(CellId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("CellId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.CellState :: arrow(adt(strata.types.CellState, []), [], str).
$types.CellState(Open()) := lit(str("Open")).
$types.CellState(Draining()) := lit(str("Draining")).
$types.CellState(Closed()) := lit(str("Closed")).

def $types.CertificateState :: arrow(adt(strata.types.CertificateState, []), [], str).
$types.CertificateState(Pending()) := lit(str("Pending")).
$types.CertificateState(Valid()) := lit(str("Valid")).
$types.CertificateState(Renewing()) := lit(str("Renewing")).
$types.CertificateState(Expired()) := lit(str("Expired")).
$types.CertificateState(Failed()) := lit(str("Failed")).

def $types.ChallengeId :: arrow(adt(strata.types.ChallengeId, []), [], str).
$types.ChallengeId(ChallengeId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ChallengeId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ChallengeKind :: arrow(adt(strata.types.ChallengeKind, []), [], str).
$types.ChallengeKind(Link()) := lit(str("Link")).
$types.ChallengeKind(Oidc()) := lit(str("Oidc")).
$types.ChallengeKind(Saml()) := lit(str("Saml")).

def $types.ChangeSetText :: arrow(adt(strata.types.ChangeSetText, []), [], str).
$types.ChangeSetText(ChangeSetText(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ChangeSetText(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ChangelogEntry :: arrow(adt(strata.types.ChangelogEntry, []), [], str).
$types.ChangelogEntry(ChangelogEntry(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ChangelogEntry { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).

def $types.Check :: arrow(adt(strata.types.Check, []), [], str).
$types.Check(Check(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Check { ")), lit(str("rule: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", passed: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.CivilMonth :: arrow(adt(strata.types.CivilMonth, []), [], str).
$types.CivilMonth(CivilMonth(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CivilMonth { ")), lit(str("year: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", month: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(" }"))]).

def $types.ClientSecretJwt :: arrow(adt(strata.types.ClientSecretJwt, []), [], str).
$types.ClientSecretJwt(ClientSecretJwt(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClientSecretJwt { ")), lit(str("team_id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", key_id: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", signing_key_env: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.ClusterId :: arrow(adt(strata.types.ClusterId, []), [], str).
$types.ClusterId(ClusterId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ClusterId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.CmpOp :: arrow(adt(strata.types.CmpOp, []), [], str).
$types.CmpOp(Eq()) := lit(str("Eq")).
$types.CmpOp(Ne()) := lit(str("Ne")).
$types.CmpOp(Lt()) := lit(str("Lt")).
$types.CmpOp(Le()) := lit(str("Le")).
$types.CmpOp(Gt()) := lit(str("Gt")).
$types.CmpOp(Ge()) := lit(str("Ge")).

def $types.ColourId :: arrow(adt(strata.types.ColourId, []), [], str).
$types.ColourId(ColourId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ColourId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Commit :: arrow(adt(strata.types.Commit, []), [], str).
$types.Commit(Commit(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Commit { ")), lit(str("delta: "))]), app(ref(strata.kernel.debug.types.StateDelta), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DomainEvent, [])]), ref(strata.kernel.debug.types.DomainEvent)), F2)]), lit(str(", journal: "))]), app(ref(strata.kernel.debug.types.JournalEntry), F3)]), lit(str(", revoke_sessions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F4)]), lit(str(" }"))]).

def $types.ConfigBound :: arrow(adt(strata.types.ConfigBound, []), [], str).
$types.ConfigBound(PlatformFixed()) := lit(str("PlatformFixed")).
$types.ConfigBound(Tightenable()) := lit(str("Tightenable")).

def $types.ConsentDecision :: arrow(adt(strata.types.ConsentDecision, []), [], str).
$types.ConsentDecision(Granted()) := lit(str("Granted")).
$types.ConsentDecision(Refused()) := lit(str("Refused")).
$types.ConsentDecision(Withdrawn()) := lit(str("Withdrawn")).

def $types.ConsentId :: arrow(adt(strata.types.ConsentId, []), [], str).
$types.ConsentId(ConsentId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ConsentId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ConstraintDef :: arrow(adt(strata.types.ConstraintDef, []), [], str).
$types.ConstraintDef(ConstraintDef(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ConstraintDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ConstraintId), F1)]), lit(str(", expr: "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.ConstraintId :: arrow(adt(strata.types.ConstraintId, []), [], str).
$types.ConstraintId(ConstraintId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ConstraintId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Context :: arrow(adt(strata.types.Context, []), [], str).
$types.Context(Context(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Context { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.Principal), F2)]), lit(str(", session: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SessionId, [])]), ref(strata.kernel.debug.types.SessionId)), F3)]), lit(str(", now: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", verified_address: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", idempotency_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", language: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LanguageTag, [])]), ref(strata.kernel.debug.types.LanguageTag)), F8)]), lit(str(", hop: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F9)]), lit(str(", agent: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AgentCall, [])]), ref(strata.kernel.debug.types.AgentCall)), F10)]), lit(str(" }"))]).

def $types.ConversationId :: arrow(adt(strata.types.ConversationId, []), [], str).
$types.ConversationId(ConversationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ConversationId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ConversationState :: arrow(adt(strata.types.ConversationState, []), [], str).
$types.ConversationState(Open()) := lit(str("Open")).
$types.ConversationState(Closed()) := lit(str("Closed")).

def $types.CopyKey :: arrow(adt(strata.types.CopyKey, []), [], str).
$types.CopyKey(CopyKey(F1)) := prim(strAppend, [prim(strAppend, [lit(str("CopyKey(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.CorrelationId :: arrow(adt(strata.types.CorrelationId, []), [], str).
$types.CorrelationId(CorrelationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("CorrelationId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.Coverage :: arrow(adt(strata.types.Coverage, []), [], str).
$types.Coverage(Complete()) := lit(str("Complete")).
$types.Coverage(Partial(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Partial(")), app(app(ref(strata.kernel.debug.set, [adt(strata.types.StateNeed, [])]), ref(strata.kernel.debug.types.StateNeed)), F1)]), lit(str(")"))]).

def $types.CredentialId :: arrow(adt(strata.types.CredentialId, []), [], str).
$types.CredentialId(CredentialId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("CredentialId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.CredentialKind :: arrow(adt(strata.types.CredentialKind, []), [], str).
$types.CredentialKind(Password()) := lit(str("Password")).
$types.CredentialKind(Passkey()) := lit(str("Passkey")).
$types.CredentialKind(Totp()) := lit(str("Totp")).

def $types.DataSubject :: arrow(adt(strata.types.DataSubject, []), [], str).
$types.DataSubject(Creator()) := lit(str("Creator")).
$types.DataSubject(Field(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Field { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(" }"))]).

def $types.DatabaseId :: arrow(adt(strata.types.DatabaseId, []), [], str).
$types.DatabaseId(DatabaseId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DatabaseId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Decided :: arrow(adt(strata.types.Decided, []), [], str).
$types.Decided(Decided(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Decided { ")), lit(str("draft: "))]), app(ref(strata.kernel.debug.types.Draft), F1)]), lit(str(", output: "))]), app(ref(strata.kernel.debug.types.Output), F2)]), lit(str(" }"))]).

def $types.DefaultsOutcome :: arrow(adt(strata.types.DefaultsOutcome, []), [], str).
$types.DefaultsOutcome(DefaultsOutcome(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefaultsOutcome { ")), lit(str("values: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F2)]), lit(str(" }"))]).

def $types.DeleteScan :: arrow(adt(strata.types.DeleteScan, []), [], str).
$types.DeleteScan(DeleteScan(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteScan { ")), lit(str("draft: "))]), app(ref(strata.kernel.debug.types.Draft), F1)]), lit(str(", hits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ReferrerHit, [])]), ref(strata.kernel.debug.types.ReferrerHit)), F2)]), lit(str(" }"))]).

def $types.DeletionCertificate :: arrow(adt(strata.types.DeletionCertificate, []), [], str).
$types.DeletionCertificate(DeletionCertificate(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeletionCertificate { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", key_destroyed_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", images_removed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F3)]), lit(str(", exports_removed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F4)]), lit(str(", source_database_removed_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F5)]), lit(str(", forks_removed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantId, [])]), ref(strata.kernel.debug.types.TenantId)), F6)]), lit(str(", key_service_state_removed_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(" }"))]).

def $types.DeltaOp :: arrow(adt(strata.types.DeltaOp, []), [], str).
$types.DeltaOp(CreateTenant(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateTenant { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.DeltaOp(PutSchema(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PutSchema(")), app(ref(strata.kernel.debug.types.TenantSchema), F1)]), lit(str(")"))]).
$types.DeltaOp(PutMember(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PutMember { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F2)]), lit(str(" }"))]).
$types.DeltaOp(PutRecord(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PutRecord(")), app(ref(strata.kernel.debug.types.Record), F1)]), lit(str(")"))]).
$types.DeltaOp(DeleteRecord(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).
$types.DeltaOp(PutSettingOverride(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PutSettingOverride(")), app(ref(strata.kernel.debug.types.SettingOverride), F1)]), lit(str(")"))]).
$types.DeltaOp(DeleteSettingOverride(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteSettingOverride { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.SettingLevel), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).
$types.DeltaOp(PutSettingRevision(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PutSettingRevision { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$types.DeltaOp(Ledger(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Ledger(")), app(ref(strata.kernel.debug.types.LedgerDelta), F1)]), lit(str(")"))]).
$types.DeltaOp(Summary(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Summary(")), app(ref(strata.kernel.debug.types.SummaryDelta), F1)]), lit(str(")"))]).

def $types.DeskArticle :: arrow(adt(strata.types.DeskArticle, []), [], str).
$types.DeskArticle(DeskArticle(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeskArticle { ")), lit(str("article_id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", slug: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", status: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(" }"))]).

def $types.DigestPeriod :: arrow(adt(strata.types.DigestPeriod, []), [], str).
$types.DigestPeriod(Daily()) := lit(str("Daily")).
$types.DigestPeriod(Weekly()) := lit(str("Weekly")).

def $types.DisplayName :: arrow(adt(strata.types.DisplayName, []), [], str).
$types.DisplayName(DisplayName(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DisplayName(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Domain :: arrow(adt(strata.types.Domain, []), [], str).
$types.Domain(Domain(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Domain(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.DomainBinding :: arrow(adt(strata.types.DomainBinding, []), [], str).
$types.DomainBinding(DomainBinding(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DomainBinding { ")), lit(str("host: "))]), app(ref(strata.kernel.debug.types.Host), F1)]), lit(str(", tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F2)]), lit(str(", certificate_state: "))]), app(ref(strata.kernel.debug.types.CertificateState), F3)]), lit(str(", binding_state: "))]), app(ref(strata.kernel.debug.types.DomainBindingState), F4)]), lit(str(", proof_method: "))]), app(ref(strata.kernel.debug.types.DomainProofMethod), F5)]), lit(str(", proof_label: "))]), app(ref(strata.kernel.debug.types.Text), F6)]), lit(str(", proof_token: "))]), app(ref(strata.kernel.debug.types.Text), F7)]), lit(str(", edge_target: "))]), app(ref(strata.kernel.debug.types.Text), F8)]), lit(str(", primary: "))]), app(ref(strata.kernel.debug.bool), F9)]), lit(str(" }"))]).

def $types.DomainBindingState :: arrow(adt(strata.types.DomainBindingState, []), [], str).
$types.DomainBindingState(Requested()) := lit(str("Requested")).
$types.DomainBindingState(AwaitingApproval()) := lit(str("AwaitingApproval")).
$types.DomainBindingState(ProofPending()) := lit(str("ProofPending")).
$types.DomainBindingState(ProofFailed()) := lit(str("ProofFailed")).
$types.DomainBindingState(Verified()) := lit(str("Verified")).
$types.DomainBindingState(CaaBlocked()) := lit(str("CaaBlocked")).
$types.DomainBindingState(Issuing()) := lit(str("Issuing")).
$types.DomainBindingState(IssueBackoff()) := lit(str("IssueBackoff")).
$types.DomainBindingState(Activating()) := lit(str("Activating")).
$types.DomainBindingState(Active()) := lit(str("Active")).
$types.DomainBindingState(Renewing()) := lit(str("Renewing")).
$types.DomainBindingState(Expired()) := lit(str("Expired")).
$types.DomainBindingState(Removing()) := lit(str("Removing")).
$types.DomainBindingState(Removed()) := lit(str("Removed")).

def $types.DomainError :: arrow(adt(strata.types.DomainError, []), [], str).
$types.DomainError(DomainError(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DomainError { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F3)]), lit(str(", missing: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateNeed, [])]), ref(strata.kernel.debug.types.StateNeed)), F4)]), lit(str(" }"))]).

def $types.DomainEvent :: arrow(adt(strata.types.DomainEvent, []), [], str).
$types.DomainEvent(DomainEvent(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DomainEvent { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", seq: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.Principal), F5)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.types.EventBody), F7)]), lit(str(" }"))]).

def $types.DomainProofMethod :: arrow(adt(strata.types.DomainProofMethod, []), [], str).
$types.DomainProofMethod(Txt()) := lit(str("Txt")).
$types.DomainProofMethod(Cname()) := lit(str("Cname")).

def $types.DomainState :: arrow(adt(strata.types.DomainState, []), [], str).
$types.DomainState(Pending()) := lit(str("Pending")).
$types.DomainState(Proved()) := lit(str("Proved")).

def $types.Draft :: arrow(adt(strata.types.Draft, []), [], str).
$types.Draft(Draft(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Draft { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantState), F1)]), lit(str(", ctx: "))]), app(ref(strata.kernel.debug.types.Context), F2)]), lit(str(", coverage: "))]), app(ref(strata.kernel.debug.types.Coverage), F3)]), lit(str(", ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F4)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F5)]), lit(str(", effects: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Effect, [])]), ref(strata.kernel.debug.types.Effect)), F6)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F7)]), lit(str(", next_record: "))]), app(ref(strata.kernel.debug.u64), F8)]), lit(str(" }"))]).

def $types.DurationMs :: arrow(adt(strata.types.DurationMs, []), [], str).
$types.DurationMs(DurationMs(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DurationMs(")), app(ref(strata.kernel.debug.u64), F1)]), lit(str(")"))]).

def $types.DurationUnit :: arrow(adt(strata.types.DurationUnit, []), [], str).
$types.DurationUnit(Days()) := lit(str("Days")).
$types.DurationUnit(Hours()) := lit(str("Hours")).
$types.DurationUnit(Minutes()) := lit(str("Minutes")).

def $types.DutyPair :: arrow(adt(strata.types.DutyPair, []), [], str).
$types.DutyPair(DutyPair(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DutyPair { ")), lit(str("key: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.EditorConstraint :: arrow(adt(strata.types.EditorConstraint, []), [], str).
$types.EditorConstraint(EditorConstraint(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorConstraint { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", rule: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.EditorFieldRule :: arrow(adt(strata.types.EditorFieldRule, []), [], str).
$types.EditorFieldRule(EditorFieldRule(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorFieldRule { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", r#type: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", type_name: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", required: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", unique: "))]), app(ref(strata.kernel.debug.bool), F6)]), lit(str(", default: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", default_server_decides: "))]), app(ref(strata.kernel.debug.bool), F8)]), lit(str(", normalise: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F9)]), lit(str(" }"))]).

def $types.EditorLimits :: arrow(adt(strata.types.EditorLimits, []), [], str).
$types.EditorLimits(EditorLimits(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorLimits { ")), lit(str("string_bytes: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", list_items: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", unique_bytes: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", record_bytes: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(" }"))]).

def $types.EditorRecordRules :: arrow(adt(strata.types.EditorRecordRules, []), [], str).
$types.EditorRecordRules(EditorRecordRules(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorRecordRules { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EditorFieldRule, [])]), ref(strata.kernel.debug.types.EditorFieldRule)), F2)]), lit(str(", limits: "))]), app(ref(strata.kernel.debug.types.EditorLimits), F3)]), lit(str(", constraints: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EditorConstraint, [])]), ref(strata.kernel.debug.types.EditorConstraint)), F4)]), lit(str(", workflows: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EditorWorkflow, [])]), ref(strata.kernel.debug.types.EditorWorkflow)), F5)]), lit(str(" }"))]).

def $types.EditorTransition :: arrow(adt(strata.types.EditorTransition, []), [], str).
$types.EditorTransition(EditorTransition(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorTransition { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", from: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", to: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", guard: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", server_decides: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", sets: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(" }"))]).

def $types.EditorWorkflow :: arrow(adt(strata.types.EditorWorkflow, []), [], str).
$types.EditorWorkflow(EditorWorkflow(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EditorWorkflow { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", initial: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", state: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", transitions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EditorTransition, [])]), ref(strata.kernel.debug.types.EditorTransition)), F5)]), lit(str(" }"))]).

def $types.Effect :: arrow(adt(strata.types.Effect, []), [], str).
$types.Effect(Publish(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Publish { ")), lit(str("seq: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(" }"))]).
$types.Effect(RevokeSessions(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeSessions { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(" }"))]).
$types.Effect(StartAutomation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("StartAutomation(")), app(ref(strata.kernel.debug.types.AutomationStart), F1)]), lit(str(")"))]).
$types.Effect(DeclineAutomation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DeclineAutomation(")), app(ref(strata.kernel.debug.types.AutomationDecline), F1)]), lit(str(")"))]).

def $types.EmailAddress :: arrow(adt(strata.types.EmailAddress, []), [], str).
$types.EmailAddress(EmailAddress(F1)) := prim(strAppend, [prim(strAppend, [lit(str("EmailAddress(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.EmailVerification :: arrow(adt(strata.types.EmailVerification, []), [], str).
$types.EmailVerification(Claim()) := lit(str("Claim")).
$types.EmailVerification(Never()) := lit(str("Never")).

def $types.EmitEventStep :: arrow(adt(strata.types.EmitEventStep, []), [], str).
$types.EmitEventStep(EmitEventStep(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EmitEventStep { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.EventKind), F1)]), lit(str(", payload: "))]), app(ref(strata.kernel.debug.types.ValueMap), F2)]), lit(str(", idempotency_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.EntityKind :: arrow(adt(strata.types.EntityKind, []), [], str).
$types.EntityKind(Object()) := lit(str("Object")).
$types.EntityKind(Role()) := lit(str("Role")).
$types.EntityKind(Capability()) := lit(str("Capability")).
$types.EntityKind(Policy()) := lit(str("Policy")).
$types.EntityKind(Workflow()) := lit(str("Workflow")).
$types.EntityKind(Query()) := lit(str("Query")).
$types.EntityKind(View()) := lit(str("View")).
$types.EntityKind(Segment()) := lit(str("Segment")).
$types.EntityKind(Setting()) := lit(str("Setting")).
$types.EntityKind(LedgerUnit()) := lit(str("LedgerUnit")).
$types.EntityKind(LedgerPool()) := lit(str("LedgerPool")).
$types.EntityKind(LedgerLimit()) := lit(str("LedgerLimit")).
$types.EntityKind(MailTemplate()) := lit(str("MailTemplate")).
$types.EntityKind(NoticeTemplate()) := lit(str("NoticeTemplate")).
$types.EntityKind(Token()) := lit(str("Token")).
$types.EntityKind(Trigger()) := lit(str("Trigger")).
$types.EntityKind(Automation()) := lit(str("Automation")).
$types.EntityKind(Operation()) := lit(str("Operation")).
$types.EntityKind(UiElement()) := lit(str("UiElement")).
$types.EntityKind(HoldRule()) := lit(str("HoldRule")).
$types.EntityKind(Separation()) := lit(str("Separation")).

def $types.EntityRef :: arrow(adt(strata.types.EntityRef, []), [], str).
$types.EntityRef(EntityRef(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EntityRef { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.EntityKind), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.EnvironmentId :: arrow(adt(strata.types.EnvironmentId, []), [], str).
$types.EnvironmentId(EnvironmentId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("EnvironmentId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.EnvironmentKind :: arrow(adt(strata.types.EnvironmentKind, []), [], str).
$types.EnvironmentKind(Stage()) := lit(str("Stage")).
$types.EnvironmentKind(Production()) := lit(str("Production")).

def $types.ErasedRecord :: arrow(adt(strata.types.ErasedRecord, []), [], str).
$types.ErasedRecord(ErasedRecord(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ErasedRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F3)]), lit(str(" }"))]).

def $types.ErasureReceipt :: arrow(adt(strata.types.ErasureReceipt, []), [], str).
$types.ErasureReceipt(ErasureReceipt(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ErasureReceipt { ")), lit(str("request: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", records: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", changed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ErasedRecord, [])]), ref(strata.kernel.debug.types.ErasedRecord)), F5)]), lit(str(", reached: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", not_reached: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", complete: "))]), app(ref(strata.kernel.debug.bool), F8)]), lit(str(", batches: "))]), app(ref(strata.kernel.debug.u32), F9)]), lit(str(", batch_bound: "))]), app(ref(strata.kernel.debug.u64), F10)]), lit(str(" }"))]).

def $types.ErrorCode :: arrow(adt(strata.types.ErrorCode, []), [], str).
$types.ErrorCode(Unauthenticated()) := lit(str("Unauthenticated")).
$types.ErrorCode(Forbidden()) := lit(str("Forbidden")).
$types.ErrorCode(Not_found()) := lit(str("NotFound")).
$types.ErrorCode(Conflict()) := lit(str("Conflict")).
$types.ErrorCode(Invalid()) := lit(str("Invalid")).
$types.ErrorCode(Throttled()) := lit(str("Throttled")).
$types.ErrorCode(Unavailable()) := lit(str("Unavailable")).
$types.ErrorCode(Internal()) := lit(str("Internal")).

def $types.ErrorKind :: arrow(adt(strata.types.ErrorKind, []), [], str).
$types.ErrorKind(TenantMismatch()) := lit(str("TenantMismatch")).
$types.ErrorKind(TenantExists()) := lit(str("TenantExists")).
$types.ErrorKind(TenantNotFound()) := lit(str("TenantNotFound")).
$types.ErrorKind(Unauthorized()) := lit(str("Unauthorized")).
$types.ErrorKind(UnknownObject()) := lit(str("UnknownObject")).
$types.ErrorKind(UnknownField()) := lit(str("UnknownField")).
$types.ErrorKind(UnknownRecord()) := lit(str("UnknownRecord")).
$types.ErrorKind(UnknownRole()) := lit(str("UnknownRole")).
$types.ErrorKind(UnknownQuery()) := lit(str("UnknownQuery")).
$types.ErrorKind(TypeMismatch()) := lit(str("TypeMismatch")).
$types.ErrorKind(MissingRequired()) := lit(str("MissingRequired")).
$types.ErrorKind(ConstraintViolated()) := lit(str("ConstraintViolated")).
$types.ErrorKind(UniqueViolated()) := lit(str("UniqueViolated")).
$types.ErrorKind(DanglingReference()) := lit(str("DanglingReference")).
$types.ErrorKind(StillReferenced()) := lit(str("StillReferenced")).
$types.ErrorKind(WorkflowViolation()) := lit(str("WorkflowViolation")).
$types.ErrorKind(VersionConflict()) := lit(str("VersionConflict")).
$types.ErrorKind(SchemaConflict()) := lit(str("SchemaConflict")).
$types.ErrorKind(InvalidSchema()) := lit(str("InvalidSchema")).
$types.ErrorKind(MigrationRejected()) := lit(str("MigrationRejected")).
$types.ErrorKind(InsufficientState()) := lit(str("InsufficientState")).
$types.ErrorKind(Evaluation()) := lit(str("Evaluation")).
$types.ErrorKind(InvalidIntent()) := lit(str("InvalidIntent")).
$types.ErrorKind(LimitExceeded()) := lit(str("LimitExceeded")).
$types.ErrorKind(IdempotencyMismatch()) := lit(str("IdempotencyMismatch")).
$types.ErrorKind(SelfAction()) := lit(str("SelfAction")).
$types.ErrorKind(LastOwner()) := lit(str("LastOwner")).
$types.ErrorKind(ConflictingRoles()) := lit(str("ConflictingRoles")).
$types.ErrorKind(ScopeUnknownField()) := lit(str("ScopeUnknownField")).
$types.ErrorKind(ViewReadOnly()) := lit(str("ViewReadOnly")).
$types.ErrorKind(AudienceNotPermitted()) := lit(str("AudienceNotPermitted")).
$types.ErrorKind(ApproverPermission()) := lit(str("ApproverPermission")).
$types.ErrorKind(HoldExpired()) := lit(str("HoldExpired")).
$types.ErrorKind(StaleHold()) := lit(str("StaleHold")).
$types.ErrorKind(AgentCeilingDenies()) := lit(str("AgentCeilingDenies")).
$types.ErrorKind(AgentDenied()) := lit(str("AgentDenied")).
$types.ErrorKind(AgentAdminPower()) := lit(str("AgentAdminPower")).
$types.ErrorKind(AppendOnly()) := lit(str("AppendOnly")).

def $types.EvalError :: arrow(adt(strata.types.EvalError, []), [], str).
$types.EvalError(EvalError(F1)) := prim(strAppend, [prim(strAppend, [lit(str("EvalError(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.EventBody :: arrow(adt(strata.types.EventBody, []), [], str).
$types.EventBody(TenantCreated(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantCreated { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.EventBody(SchemaChanged(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SchemaChanged { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F1)]), lit(str(", summary: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", grandfathered: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).
$types.EventBody(MemberChanged(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MemberChanged { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F2)]), lit(str(" }"))]).
$types.EventBody(RecordCreated(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordCreated { ")), lit(str("record: "))]), app(ref(strata.kernel.debug.types.Record), F1)]), lit(str(" }"))]).
$types.EventBody(RecordUpdated(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordUpdated { ")), lit(str("before: "))]), app(ref(strata.kernel.debug.types.Record), F1)]), lit(str(", after: "))]), app(ref(strata.kernel.debug.types.Record), F2)]), lit(str(", transitions: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.WorkflowId, []), str)]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.WorkflowId, []), str]), ref(strata.kernel.debug.types.WorkflowId)), ref(strata.kernel.debug.str))), F3)]), lit(str(" }"))]).
$types.EventBody(RecordDeleted(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordDeleted { ")), lit(str("before: "))]), app(ref(strata.kernel.debug.types.Record), F1)]), lit(str(" }"))]).
$types.EventBody(AutomationSuspended(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AutomationSuspended { ")), lit(str("automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(", definer: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F3)]), lit(str(" }"))]).
$types.EventBody(SettingChanged(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingChanged { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.SettingLevel), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).
$types.EventBody(LedgerEntryPosted(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerEntryPosted { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F2)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F3)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F4)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F5)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F6)]), lit(str(", balance_before: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F7)]), lit(str(", entry_sequence: "))]), app(ref(strata.kernel.debug.u64), F8)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F9)]), lit(str(" }"))]).

def $types.EventFieldDef :: arrow(adt(strata.types.EventFieldDef, []), [], str).
$types.EventFieldDef(EventFieldDef(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EventFieldDef { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", r#type: "))]), app(ref(strata.kernel.debug.types.EventFieldType), F2)]), lit(str(", personal: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F3)]), lit(str(" }"))]).

def $types.EventFieldType :: arrow(adt(strata.types.EventFieldType, []), [], str).
$types.EventFieldType(String()) := lit(str("String")).
$types.EventFieldType(Number()) := lit(str("Number")).
$types.EventFieldType(Bool()) := lit(str("Bool")).
$types.EventFieldType(Timestamp()) := lit(str("Timestamp")).
$types.EventFieldType(PrincipalId()) := lit(str("PrincipalId")).
$types.EventFieldType(RecordId()) := lit(str("RecordId")).

def $types.EventKind :: arrow(adt(strata.types.EventKind, []), [], str).
$types.EventKind(EventKind(F1)) := prim(strAppend, [prim(strAppend, [lit(str("EventKind(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.EventKindDecl :: arrow(adt(strata.types.EventKindDecl, []), [], str).
$types.EventKindDecl(EventKindDecl(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EventKindDecl { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.EventKind), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventFieldDef, [])]), ref(strata.kernel.debug.types.EventFieldDef)), F2)]), lit(str(", readers: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F3)]), lit(str(" }"))]).

def $types.EventNumbering :: arrow(adt(strata.types.EventNumbering, []), [], str).
$types.EventNumbering(EventNumbering(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EventNumbering { ")), lit(str("events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DomainEvent, [])]), ref(strata.kernel.debug.types.DomainEvent)), F1)]), lit(str(", next: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $types.EventStream :: arrow(adt(strata.types.EventStream, []), [], str).
$types.EventStream(EventStream(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EventStream { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", position: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $types.ExceptionAction :: arrow(adt(strata.types.ExceptionAction, []), [], str).
$types.ExceptionAction(Release()) := lit(str("Release")).
$types.ExceptionAction(Drop()) := lit(str("Drop")).

def $types.ExecuteFailure :: arrow(adt(strata.types.ExecuteFailure, []), [], str).
$types.ExecuteFailure(Domain(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Domain(")), app(ref(strata.kernel.debug.types.DomainError), F1)]), lit(str(")"))]).
$types.ExecuteFailure(InsufficientState(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InsufficientState(")), app(ref(strata.kernel.debug.types.StateNeed), F1)]), lit(str(")"))]).

def $types.ExecutedIntent :: arrow(adt(strata.types.ExecutedIntent, []), [], str).
$types.ExecutedIntent(ExecutedIntent(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExecutedIntent { ")), lit(str("transition: "))]), app(ref(strata.kernel.debug.types.TransitionResult), F1)]), lit(str(", receipt: "))]), app(ref(strata.kernel.debug.types.Receipt), F2)]), lit(str(", conflicts: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $types.ExistingData :: arrow(adt(strata.types.ExistingData, []), [], str).
$types.ExistingData(Reject()) := lit(str("Reject")).
$types.ExistingData(Grandfather()) := lit(str("Grandfather")).

def $types.ExportProfile :: arrow(adt(strata.types.ExportProfile, []), [], str).
$types.ExportProfile(Owner()) := lit(str("Owner")).
$types.ExportProfile(Transfer()) := lit(str("Transfer")).

def $types.Expr :: arrow(adt(strata.types.Expr, []), [], str).
$types.Expr(Lit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Lit(")), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(")"))]).
$types.Expr(Var(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Var(")), app(ref(strata.kernel.debug.types.Scope), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(")"))]).
$types.Expr(Through(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Through(")), app(ref(strata.kernel.debug.types.Scope), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(")"))]).
$types.Expr(Param(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Param(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.Expr(Now()) := lit(str("Now")).
$types.Expr(Principal()) := lit(str("Principal")).
$types.Expr(HasRole(F1)) := prim(strAppend, [prim(strAppend, [lit(str("HasRole(")), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(")"))]).
$types.Expr(Not(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Not(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(And(F1)) := prim(strAppend, [prim(strAppend, [lit(str("And(")), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F1)]), lit(str(")"))]).
$types.Expr(Or(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Or(")), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F1)]), lit(str(")"))]).
$types.Expr(Cmp(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Cmp(")), app(ref(strata.kernel.debug.types.CmpOp), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(")"))]).
$types.Expr(In(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("In(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(IsNull(F1)) := prim(strAppend, [prim(strAppend, [lit(str("IsNull(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(Len(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Len(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(Lower(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Lower(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(Contains(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Contains(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(StartsWith(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("StartsWith(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(IsSlug(F1)) := prim(strAppend, [prim(strAppend, [lit(str("IsSlug(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(Graphemes(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Graphemes(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(IsEmoji(F1)) := prim(strAppend, [prim(strAppend, [lit(str("IsEmoji(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).
$types.Expr(AncestorOf(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AncestorOf(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(")"))]).
$types.Expr(If(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("If(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(")"))]).
$types.Expr(Arith(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Arith(")), app(ref(strata.kernel.debug.types.ArithOp), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(")"))]).
$types.Expr(MsBetween(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MsBetween(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(Duration(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Duration(")), app(ref(strata.kernel.debug.types.DurationUnit), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(Concat(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Concat(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(")"))]).
$types.Expr(Text(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Text(")), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(")"))]).

def $types.ExprCheckEnv :: arrow(adt(strata.types.ExprCheckEnv, []), [], str).
$types.ExprCheckEnv(ExprCheckEnv(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExprCheckEnv { ")), lit(str("fields: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F1)]), lit(str(", params: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.ExprEnv :: arrow(adt(strata.types.ExprEnv, []), [], str).
$types.ExprEnv(ExprEnv(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExprEnv { ")), lit(str("record: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.Value, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value))), F1)]), lit(str(", old: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.Value, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value))), F2)]), lit(str(", new: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.Value, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value))), F3)]), lit(str(", param: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F4)]), lit(str(", now: "))]), app(ref(strata.kernel.debug.types.Value), F5)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.Value), F6)]), lit(str(", has_role: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(" }"))]).

def $types.Expression :: arrow(adt(strata.types.Expression, []), [], str).
$types.Expression(Expression(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Expression(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ExternalSubject :: arrow(adt(strata.types.ExternalSubject, []), [], str).
$types.ExternalSubject(ExternalSubject(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ExternalSubject(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.FieldDef :: arrow(adt(strata.types.FieldDef, []), [], str).
$types.FieldDef(FieldDef(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FieldDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", ty: "))]), app(ref(strata.kernel.debug.types.FieldType), F3)]), lit(str(", required: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(", unique: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", default: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F6)]), lit(str(", read: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F7)]), lit(str(", personal: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PersonalDeclaration, [])]), ref(strata.kernel.debug.types.PersonalDeclaration)), F8)]), lit(str(", normalise: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Normalisation, [])]), ref(strata.kernel.debug.types.Normalisation)), F9)]), lit(str(", computed: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F10)]), lit(str(" }"))]).

def $types.FieldDifference :: arrow(adt(strata.types.FieldDifference, []), [], str).
$types.FieldDifference(FieldDifference(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FieldDifference { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", draft: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", published: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.FieldId :: arrow(adt(strata.types.FieldId, []), [], str).
$types.FieldId(FieldId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("FieldId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.FieldType :: arrow(adt(strata.types.FieldType, []), [], str).
$types.FieldType(Str()) := lit(str("Str")).
$types.FieldType(Int()) := lit(str("Int")).
$types.FieldType(Bool()) := lit(str("Bool")).
$types.FieldType(Time()) := lit(str("Time")).
$types.FieldType(Ref(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ref { ")), lit(str("target: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", on_delete: "))]), app(ref(strata.kernel.debug.types.OnDelete), F2)]), lit(str(" }"))]).
$types.FieldType(List(F1)) := prim(strAppend, [prim(strAppend, [lit(str("List(")), app(ref(strata.kernel.debug.types.FieldType), F1)]), lit(str(")"))]).
$types.FieldType(File(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("File { ")), lit(str("media_types: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", max_bytes: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", renditions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RenditionDef, [])]), ref(strata.kernel.debug.types.RenditionDef)), F3)]), lit(str(" }"))]).
$types.FieldType(Language()) := lit(str("Language")).

def $types.FileLimits :: arrow(adt(strata.types.FileLimits, []), [], str).
$types.FileLimits(FileLimits(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FileLimits { ")), lit(str("max_bytes: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F1)]), lit(str(", max_decompressed_bytes: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F2)]), lit(str(", address_max_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F3)]), lit(str(" }"))]).

def $types.FormId :: arrow(adt(strata.types.FormId, []), [], str).
$types.FormId(FormId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("FormId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Grant :: arrow(adt(strata.types.Grant, []), [], str).
$types.Grant(Capability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Capability(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.Grant(Object(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Object(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", "))]), app(ref(strata.kernel.debug.types.ObjectAction), F2)]), lit(str(")"))]).

def $types.GrantId :: arrow(adt(strata.types.GrantId, []), [], str).
$types.GrantId(GrantId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("GrantId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.Hash :: arrow(adt(strata.types.Hash, []), [], str).
$types.Hash(Hash(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Hash(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.HeldChange :: arrow(adt(strata.types.HeldChange, []), [], str).
$types.HeldChange(InvokeOperation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InvokeOperation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", inputs: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(", idempotency_key: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).
$types.HeldChange(AssignRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AssignRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.HeldChange(RevokeRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.HeldChange(AssignTeamRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AssignTeamRole { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.HeldChange(RevokeTeamRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeTeamRole { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.HeldChange(AddTeamMember(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AddTeamMember { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).
$types.HeldChange(RemoveTeamMember(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveTeamMember { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).
$types.HeldChange(CreateInvitation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateInvitation { ")), lit(str("invitation: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(", address: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F3)]), lit(str(" }"))]).
$types.HeldChange(WriteSetting(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WriteSetting { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.SettingLevel), F2)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F3)]), lit(str(", value: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F4)]), lit(str(", expected_revision: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(" }"))]).

def $types.HeldOperation :: arrow(adt(strata.types.HeldOperation, []), [], str).
$types.HeldOperation(HeldOperation(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("HeldOperation { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.HeldOperationId), F1)]), lit(str(", rule: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.HoldRuleId, [])]), ref(strata.kernel.debug.types.HoldRuleId)), F2)]), lit(str(", approver: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F3)]), lit(str(", change: "))]), app(ref(strata.kernel.debug.types.HeldChange), F4)]), lit(str(", requester: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F5)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F6)]), lit(str(", filed_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(", expires_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F8)]), lit(str(", input_hash: "))]), app(ref(strata.kernel.debug.str), F9)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F10)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.HoldState), F11)]), lit(str(", decided_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F12)]), lit(str(", decided_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F13)]), lit(str(", reason: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F14)]), lit(str(", agent: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F15)]), lit(str(" }"))]).

def $types.HeldOperationId :: arrow(adt(strata.types.HeldOperationId, []), [], str).
$types.HeldOperationId(HeldOperationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("HeldOperationId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.HoldDecision :: arrow(adt(strata.types.HoldDecision, []), [], str).
$types.HoldDecision(Approve()) := lit(str("Approve")).
$types.HoldDecision(Reject()) := lit(str("Reject")).

def $types.HoldId :: arrow(adt(strata.types.HoldId, []), [], str).
$types.HoldId(HoldId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("HoldId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.HoldRule :: arrow(adt(strata.types.HoldRule, []), [], str).
$types.HoldRule(HoldRule(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("HoldRule { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.HoldRuleId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", target: "))]), app(ref(strata.kernel.debug.types.HoldTarget), F3)]), lit(str(", when: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(", approver: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F5)]), lit(str(" }"))]).

def $types.HoldRuleId :: arrow(adt(strata.types.HoldRuleId, []), [], str).
$types.HoldRuleId(HoldRuleId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("HoldRuleId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.HoldState :: arrow(adt(strata.types.HoldState, []), [], str).
$types.HoldState(Pending()) := lit(str("Pending")).
$types.HoldState(Applied()) := lit(str("Applied")).
$types.HoldState(Rejected()) := lit(str("Rejected")).

def $types.HoldTarget :: arrow(adt(strata.types.HoldTarget, []), [], str).
$types.HoldTarget(Operation(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Operation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(" }"))]).
$types.HoldTarget(Role(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Role { ")), lit(str("role: "))]), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(" }"))]).
$types.HoldTarget(Setting(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Setting { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(" }"))]).

def $types.Host :: arrow(adt(strata.types.Host, []), [], str).
$types.Host(Host(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Host(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.HtmlPage :: arrow(adt(strata.types.HtmlPage, []), [], str).
$types.HtmlPage(HtmlPage(F1)) := prim(strAppend, [prim(strAppend, [lit(str("HtmlPage(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Identifier :: arrow(adt(strata.types.Identifier, []), [], str).
$types.Identifier(Identifier(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Identifier(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.IdentityProviderKind :: arrow(adt(strata.types.IdentityProviderKind, []), [], str).
$types.IdentityProviderKind(Oidc(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Oidc { ")), lit(str("issuer: "))]), app(ref(strata.kernel.debug.types.Url), F1)]), lit(str(", algorithms: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F2)]), lit(str(", subject_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", email_verification: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.EmailVerification, [])]), ref(strata.kernel.debug.types.EmailVerification)), F4)]), lit(str(", domain_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", response_mode: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.OidcResponseMode, [])]), ref(strata.kernel.debug.types.OidcResponseMode)), F6)]), lit(str(", client_secret_jwt: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ClientSecretJwt, [])]), ref(strata.kernel.debug.types.ClientSecretJwt)), F7)]), lit(str(", name_from_form_post: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F8)]), lit(str(" }"))]).
$types.IdentityProviderKind(OidcIssuerTemplate(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OidcIssuerTemplate { ")), lit(str("issuer_template: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", metadata_url: "))]), app(ref(strata.kernel.debug.types.Url), F2)]), lit(str(", allowed_directories: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", directory_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", subject_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", algorithms: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F6)]), lit(str(", email_verification: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.EmailVerification, [])]), ref(strata.kernel.debug.types.EmailVerification)), F7)]), lit(str(" }"))]).
$types.IdentityProviderKind(Oauth2Userinfo(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Oauth2Userinfo { ")), lit(str("authorization_url: "))]), app(ref(strata.kernel.debug.types.Url), F1)]), lit(str(", token_url: "))]), app(ref(strata.kernel.debug.types.Url), F2)]), lit(str(", userinfo_url: "))]), app(ref(strata.kernel.debug.types.Url), F3)]), lit(str(", subject_claim: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", emails_url: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Url, [])]), ref(strata.kernel.debug.types.Url)), F5)]), lit(str(", email_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", name_claim: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(" }"))]).
$types.IdentityProviderKind(Saml(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Saml { ")), lit(str("idp_entity_id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", sso_url: "))]), app(ref(strata.kernel.debug.types.Url), F2)]), lit(str(", certificates: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F3)]), lit(str(", certificate_files: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F4)]), lit(str(", sp_entity_id: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", email_attribute: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", name_attribute: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", email_verified: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F8)]), lit(str(", skew_secs: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F9)]), lit(str(" }"))]).

def $types.InboxNotice :: arrow(adt(strata.types.InboxNotice, []), [], str).
$types.InboxNotice(InboxNotice(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InboxNotice { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.types.ValueMap), F3)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", read: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", topic: "))]), app(ref(strata.kernel.debug.types.InboxTopic), F6)]), lit(str(", category: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.MessageCategoryId, [])]), ref(strata.kernel.debug.types.MessageCategoryId)), F7)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendReference, [])]), ref(strata.kernel.debug.types.SendReference)), F8)]), lit(str(", read_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F9)]), lit(str(" }"))]).

def $types.InboxTopic :: arrow(adt(strata.types.InboxTopic, []), [], str).
$types.InboxTopic(InboxTopic(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InboxTopic(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.IncludedTarget :: arrow(adt(strata.types.IncludedTarget, []), [], str).
$types.IncludedTarget(IncludedTarget(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IncludedTarget { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", ids: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(" }"))]).

def $types.IndexBound :: arrow(adt(strata.types.IndexBound, []), [], str).
$types.IndexBound(IndexBound(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexBound { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(", inclusive: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).

def $types.IndexPosition :: arrow(adt(strata.types.IndexPosition, []), [], str).
$types.IndexPosition(IndexPosition(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexPosition { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).

def $types.InstalledProduct :: arrow(adt(strata.types.InstalledProduct, []), [], str).
$types.InstalledProduct(InstalledProduct(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InstalledProduct { ")), lit(str("product: "))]), app(ref(strata.kernel.debug.types.ProductId), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", platform: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PlatformCompat, [])]), ref(strata.kernel.debug.types.PlatformCompat)), F3)]), lit(str(", owns: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EntityRef, [])]), ref(strata.kernel.debug.types.EntityRef)), F4)]), lit(str(", schema_version: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SchemaVersion, [])]), ref(strata.kernel.debug.types.SchemaVersion)), F5)]), lit(str(" }"))]).

def $types.Intent :: arrow(adt(strata.types.Intent, []), [], str).
$types.Intent(CreateTenant(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateTenant { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", owner: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).
$types.Intent(ChangeSchema(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ChangeSchema { ")), lit(str("changes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SchemaChange, [])]), ref(strata.kernel.debug.types.SchemaChange)), F1)]), lit(str(", expected_version: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SchemaVersion, [])]), ref(strata.kernel.debug.types.SchemaVersion)), F2)]), lit(str(", existing: "))]), app(ref(strata.kernel.debug.types.ExistingData), F3)]), lit(str(" }"))]).
$types.Intent(AssignRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AssignRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.Intent(AssignScopedRole(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AssignScopedRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F3)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(" }"))]).
$types.Intent(RevokeRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.Intent(DefineTeam(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineTeam { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$types.Intent(AssignTeamRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AssignTeamRole { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.Intent(RevokeTeamRole(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeTeamRole { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(" }"))]).
$types.Intent(AddTeamMember(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("AddTeamMember { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).
$types.Intent(RemoveTeamMember(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveTeamMember { ")), lit(str("team: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(" }"))]).
$types.Intent(CreateInvitation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateInvitation { ")), lit(str("invitation: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(", address: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F3)]), lit(str(" }"))]).
$types.Intent(RedeemInvitation(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RedeemInvitation { ")), lit(str("invitation: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(" }"))]).
$types.Intent(RevokeInvitation(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeInvitation { ")), lit(str("invitation: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(" }"))]).
$types.Intent(CreateRecord(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(" }"))]).
$types.Intent(UpdateRecord(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UpdateRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F3)]), lit(str(", expected_version: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F4)]), lit(str(" }"))]).
$types.Intent(DeleteRecord(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteRecord { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", expected_version: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F3)]), lit(str(" }"))]).
$types.Intent(EraseSubject(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EraseSubject { ")), lit(str("subject: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", resume_object: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", resume_after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(", held_objects: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F4)]), lit(str(", addressed_invitations: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.InvitationId, [])]), ref(strata.kernel.debug.types.InvitationId)), F5)]), lit(str(" }"))]).
$types.Intent(WriteSetting(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WriteSetting { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.SettingLevel), F2)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F3)]), lit(str(", value: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F4)]), lit(str(", expected_revision: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(" }"))]).
$types.Intent(InvokeOperation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InvokeOperation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", inputs: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(", idempotency_key: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).
$types.Intent(PostLedger(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedger { ")), lit(str("postings: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerPostingRequest, [])]), ref(strata.kernel.debug.types.LedgerPostingRequest)), F1)]), lit(str(" }"))]).
$types.Intent(PostLedgerTransaction(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedgerTransaction { ")), lit(str("transaction: "))]), app(ref(strata.kernel.debug.types.LedgerTransaction), F1)]), lit(str(" }"))]).
$types.Intent(ExpireLedger(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExpireLedger { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", cutoff: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(" }"))]).
$types.Intent(ExpireRecords(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ExpireRecords { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", ids: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(" }"))]).
$types.Intent(RefreshComputed(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RefreshComputed { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(" }"))]).
$types.Intent(FileHold(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FileHold { ")), lit(str("change: "))]), app(ref(strata.kernel.debug.types.HeldChange), F1)]), lit(str(", approver: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F2)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(" }"))]).
$types.Intent(DecideHold(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DecideHold { ")), lit(str("hold: "))]), app(ref(strata.kernel.debug.types.HeldOperationId), F1)]), lit(str(", decision: "))]), app(ref(strata.kernel.debug.types.HoldDecision), F2)]), lit(str(", read_revision: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", reason: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(" }"))]).
$types.Intent(RevokeScopedRole(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RevokeScopedRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F3)]), lit(str(" }"))]).

def $types.InvitationDef :: arrow(adt(strata.types.InvitationDef, []), [], str).
$types.InvitationDef(InvitationDef(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InvitationDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(", address: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F3)]), lit(str(", created_by: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F4)]), lit(str(", redeemed_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F5)]), lit(str(", expires_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F6)]), lit(str(", revoked_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F7)]), lit(str(" }"))]).

def $types.InvitationId :: arrow(adt(strata.types.InvitationId, []), [], str).
$types.InvitationId(InvitationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("InvitationId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.IpAddress :: arrow(adt(strata.types.IpAddress, []), [], str).
$types.IpAddress(IpAddress(F1)) := prim(strAppend, [prim(strAppend, [lit(str("IpAddress(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.JobAttemptOutcome :: arrow(adt(strata.types.JobAttemptOutcome, []), [], str).
$types.JobAttemptOutcome(Completed()) := lit(str("Completed")).
$types.JobAttemptOutcome(Failed()) := lit(str("Failed")).
$types.JobAttemptOutcome(Cancelled()) := lit(str("Cancelled")).

def $types.JobId :: arrow(adt(strata.types.JobId, []), [], str).
$types.JobId(JobId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("JobId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.JobOutcome :: arrow(adt(strata.types.JobOutcome, []), [], str).
$types.JobOutcome(Succeeded()) := lit(str("Succeeded")).
$types.JobOutcome(Failed()) := lit(str("Failed")).

def $types.JobState :: arrow(adt(strata.types.JobState, []), [], str).
$types.JobState(Waiting()) := lit(str("Waiting")).
$types.JobState(Leased()) := lit(str("Leased")).
$types.JobState(Completed()) := lit(str("Completed")).
$types.JobState(Failed()) := lit(str("Failed")).
$types.JobState(Cancelled()) := lit(str("Cancelled")).
$types.JobState(Unscheduled()) := lit(str("Unscheduled")).

def $types.JobSummary :: arrow(adt(strata.types.JobSummary, []), [], str).
$types.JobSummary(JobSummary(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("JobSummary { ")), lit(str("job: "))]), app(ref(strata.kernel.debug.types.JobId), F1)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.JobState), F2)]), lit(str(", due_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", attempts: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(", errors: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).

def $types.JournalEntry :: arrow(adt(strata.types.JournalEntry, []), [], str).
$types.JournalEntry(JournalEntry(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("JournalEntry { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", base_revision: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateRevision, [])]), ref(strata.kernel.debug.types.StateRevision)), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", kernel_version: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", intent: "))]), app(ref(strata.kernel.debug.types.Intent), F5)]), lit(str(", context: "))]), app(ref(strata.kernel.debug.types.Context), F6)]), lit(str(", delta_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F7)]), lit(str(", events_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F8)]), lit(str(" }"))]).

def $types.JournalReplay :: arrow(adt(strata.types.JournalReplay, []), [], str).
$types.JournalReplay(JournalReplay(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("JournalReplay { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", entries: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", agreed: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", first_mismatch: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", replayed_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F5)]), lit(str(", live_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F6)]), lit(str(", matches_live: "))]), app(ref(strata.kernel.debug.bool), F7)]), lit(str(", other_kernel_versions: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F8)]), lit(str(" }"))]).

def $types.KeyId :: arrow(adt(strata.types.KeyId, []), [], str).
$types.KeyId(KeyId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("KeyId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.LanguageTag :: arrow(adt(strata.types.LanguageTag, []), [], str).
$types.LanguageTag(LanguageTag(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LanguageTag(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.LayoutOutcome :: arrow(adt(strata.types.LayoutOutcome, []), [], str).
$types.LayoutOutcome(LayoutOutcome(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LayoutOutcome { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", applied: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", error: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.LayoutPhase :: arrow(adt(strata.types.LayoutPhase, []), [], str).
$types.LayoutPhase(Expanding()) := lit(str("Expanding")).
$types.LayoutPhase(Contracting()) := lit(str("Contracting")).

def $types.LeadEffects :: arrow(adt(strata.types.LeadEffects, []), [], str).
$types.LeadEffects(LeadEffects(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LeadEffects { ")), lit(str("lead: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Effect, [])]), ref(strata.kernel.debug.types.Effect)), F1)]), lit(str(", rest: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Effect, [])]), ref(strata.kernel.debug.types.Effect)), F2)]), lit(str(", open: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(" }"))]).

def $types.LedgerAccount :: arrow(adt(strata.types.LedgerAccount, []), [], str).
$types.LedgerAccount(LedgerAccount(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerAccount { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", owner: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerOwner, [])]), ref(strata.kernel.debug.types.LedgerOwner)), F2)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F3)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F4)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F5)]), lit(str(", last_sequence: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(", opened_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(", periods: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerPeriodTotal, [])]), ref(strata.kernel.debug.types.LedgerPeriodTotal)), F8)]), lit(str(", buckets: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerBucket, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerBucket, [])]), ref(strata.kernel.debug.types.LedgerBucket))), F9)]), lit(str(", head_hash: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F10)]), lit(str(" }"))]).

def $types.LedgerAccountId :: arrow(adt(strata.types.LedgerAccountId, []), [], str).
$types.LedgerAccountId(LedgerAccountId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LedgerAccountId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.LedgerAccountRank :: arrow(adt(strata.types.LedgerAccountRank, []), [], str).
$types.LedgerAccountRank(LedgerAccountRank(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerAccountRank { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F1)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F2)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F3)]), lit(str(", last_sequence: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(" }"))]).

def $types.LedgerAmount :: arrow(adt(strata.types.LedgerAmount, []), [], str).
$types.LedgerAmount(LedgerAmount(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LedgerAmount(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).

def $types.LedgerBalance :: arrow(adt(strata.types.LedgerBalance, []), [], str).
$types.LedgerBalance(LedgerBalance(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerBalance { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F3)]), lit(str(", last_sequence: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerScope, [])]), ref(strata.kernel.debug.types.LedgerScope)), F5)]), lit(str(" }"))]).

def $types.LedgerBucket :: arrow(adt(strata.types.LedgerBucket, []), [], str).
$types.LedgerBucket(LedgerBucket(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerBucket { ")), lit(str("period_start: "))]), app(ref(strata.kernel.debug.types.Timestamp), F1)]), lit(str(", remaining: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $types.LedgerDeclarations :: arrow(adt(strata.types.LedgerDeclarations, []), [], str).
$types.LedgerDeclarations(LedgerDeclarations(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerDeclarations { ")), lit(str("units: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), ref(strata.kernel.debug.types.LedgerUnit)), ref(strata.kernel.debug.types.LedgerUnitDecl)), F1)]), lit(str(", pools: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), ref(strata.kernel.debug.types.LedgerPoolName)), ref(strata.kernel.debug.types.LedgerPoolDecl)), F2)]), lit(str(", limits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit)), F3)]), lit(str(" }"))]).

def $types.LedgerDefinitionRef :: arrow(adt(strata.types.LedgerDefinitionRef, []), [], str).
$types.LedgerDefinitionRef(Unit(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Unit { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(" }"))]).
$types.LedgerDefinitionRef(Pool(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Pool { ")), lit(str("pool: "))]), app(ref(strata.kernel.debug.types.LedgerPoolName), F1)]), lit(str(" }"))]).
$types.LedgerDefinitionRef(Limit(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Limit { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", owner: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerOwner, [])]), ref(strata.kernel.debug.types.LedgerOwner)), F2)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerScope, [])]), ref(strata.kernel.debug.types.LedgerScope)), F3)]), lit(str(" }"))]).

def $types.LedgerDefinitions :: arrow(adt(strata.types.LedgerDefinitions, []), [], str).
$types.LedgerDefinitions(LedgerDefinitions(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerDefinitions { ")), lit(str("units: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerUnit, [])]), ref(strata.kernel.debug.types.LedgerUnit)), F1)]), lit(str(", pools: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerPoolName, [])]), ref(strata.kernel.debug.types.LedgerPoolName)), F2)]), lit(str(", limits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit)), F3)]), lit(str(" }"))]).

def $types.LedgerDelta :: arrow(adt(strata.types.LedgerDelta, []), [], str).
$types.LedgerDelta(PutAccount(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PutAccount(")), app(ref(strata.kernel.debug.types.LedgerAccount), F1)]), lit(str(")"))]).
$types.LedgerDelta(AppendEntry(F1)) := prim(strAppend, [prim(strAppend, [lit(str("AppendEntry(")), app(ref(strata.kernel.debug.types.LedgerEntry), F1)]), lit(str(")"))]).
$types.LedgerDelta(PutLimit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PutLimit(")), app(ref(strata.kernel.debug.types.LedgerLimit), F1)]), lit(str(")"))]).
$types.LedgerDelta(RemoveLimit(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveLimit { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F3)]), lit(str(" }"))]).

def $types.LedgerEntry :: arrow(adt(strata.types.LedgerEntry, []), [], str).
$types.LedgerEntry(LedgerEntry(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerEntry { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", sequence: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F3)]), lit(str(", idempotency_key: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", caused_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F6)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(", corrects: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F8)]), lit(str(", transaction: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F9)]), lit(str(", previous_hash: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F10)]), lit(str(", hash: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F11)]), lit(str(" }"))]).

def $types.LedgerExpiry :: arrow(adt(strata.types.LedgerExpiry, []), [], str).
$types.LedgerExpiry(LedgerExpiry(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerExpiry { ")), lit(str("period: "))]), app(ref(strata.kernel.debug.types.LedgerPeriod), F1)]), lit(str(", periods: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(" }"))]).

def $types.LedgerJournalBreak :: arrow(adt(strata.types.LedgerJournalBreak, []), [], str).
$types.LedgerJournalBreak(LedgerJournalBreak(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerJournalBreak { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", sequence: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", code: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.LedgerJournalCheck :: arrow(adt(strata.types.LedgerJournalCheck, []), [], str).
$types.LedgerJournalCheck(LedgerJournalCheck(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerJournalCheck { ")), lit(str("accounts: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", entries: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", ok: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(", first_break: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerJournalBreak, [])]), ref(strata.kernel.debug.types.LedgerJournalBreak)), F4)]), lit(str(" }"))]).

def $types.LedgerLeg :: arrow(adt(strata.types.LedgerLeg, []), [], str).
$types.LedgerLeg(LedgerLeg(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerLeg { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F3)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerScope, [])]), ref(strata.kernel.debug.types.LedgerScope)), F4)]), lit(str(" }"))]).

def $types.LedgerLimit :: arrow(adt(strata.types.LedgerLimit, []), [], str).
$types.LedgerLimit(LedgerLimit(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerLimit { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", owner: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerOwner, [])]), ref(strata.kernel.debug.types.LedgerOwner)), F2)]), lit(str(", floor: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F3)]), lit(str(", cap: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F4)]), lit(str(", period_cap: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F5)]), lit(str(", period: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerPeriod, [])]), ref(strata.kernel.debug.types.LedgerPeriod)), F6)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerScope, [])]), ref(strata.kernel.debug.types.LedgerScope)), F7)]), lit(str(", additions_only: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F8)]), lit(str(" }"))]).

def $types.LedgerLimitWalk :: arrow(adt(strata.types.LedgerLimitWalk, []), [], str).
$types.LedgerLimitWalk(LedgerLimitWalk(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerLimitWalk { ")), lit(str("evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F1)]), lit(str(", held: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerLimit, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit))), F2)]), lit(str(" }"))]).

def $types.LedgerLimitsApplying :: arrow(adt(strata.types.LedgerLimitsApplying, []), [], str).
$types.LedgerLimitsApplying(LedgerLimitsApplying(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerLimitsApplying { ")), lit(str("floor: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F1)]), lit(str(", cap: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F2)]), lit(str(", period_cap: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerPeriodCap, [])]), ref(strata.kernel.debug.types.LedgerPeriodCap)), F3)]), lit(str(" }"))]).

def $types.LedgerNeed :: arrow(adt(strata.types.LedgerNeed, []), [], str).
$types.LedgerNeed(Account(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Account { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(" }"))]).
$types.LedgerNeed(EntryByKey(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("EntryByKey { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", key: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$types.LedgerNeed(Entries(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Entries { ")), lit(str("account: "))]), app(ref(strata.kernel.debug.types.LedgerAccountId), F1)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F2)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).
$types.LedgerNeed(Ranked(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ranked { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F2)]), lit(str(", order: "))]), app(ref(strata.kernel.debug.types.LedgerOrder), F3)]), lit(str(", offset: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F5)]), lit(str(" }"))]).
$types.LedgerNeed(UnitUsed(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UnitUsed { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(" }"))]).
$types.LedgerNeed(PoolUsed(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PoolUsed { ")), lit(str("pool: "))]), app(ref(strata.kernel.debug.types.LedgerPoolName), F1)]), lit(str(" }"))]).
$types.LedgerNeed(Limit(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Limit { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.LedgerScope), F3)]), lit(str(" }"))]).
$types.LedgerNeed(Limits()) := lit(str("Limits")).
$types.LedgerNeed(Expiring(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Expiring { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", cutoff: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $types.LedgerOrder :: arrow(adt(strata.types.LedgerOrder, []), [], str).
$types.LedgerOrder(GreatestFirst()) := lit(str("GreatestFirst")).
$types.LedgerOrder(LeastFirst()) := lit(str("LeastFirst")).

def $types.LedgerOwner :: arrow(adt(strata.types.LedgerOwner, []), [], str).
$types.LedgerOwner(Principal(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Principal { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(" }"))]).
$types.LedgerOwner(Pool(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Pool { ")), lit(str("pool: "))]), app(ref(strata.kernel.debug.types.LedgerPoolName), F1)]), lit(str(" }"))]).

def $types.LedgerPeriod :: arrow(adt(strata.types.LedgerPeriod, []), [], str).
$types.LedgerPeriod(Hour()) := lit(str("Hour")).
$types.LedgerPeriod(Day()) := lit(str("Day")).
$types.LedgerPeriod(Week()) := lit(str("Week")).
$types.LedgerPeriod(Month()) := lit(str("Month")).

def $types.LedgerPeriodCap :: arrow(adt(strata.types.LedgerPeriodCap, []), [], str).
$types.LedgerPeriodCap(LedgerPeriodCap(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPeriodCap { ")), lit(str("cap: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", period: "))]), app(ref(strata.kernel.debug.types.LedgerPeriod), F2)]), lit(str(" }"))]).

def $types.LedgerPeriodTotal :: arrow(adt(strata.types.LedgerPeriodTotal, []), [], str).
$types.LedgerPeriodTotal(LedgerPeriodTotal(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPeriodTotal { ")), lit(str("period: "))]), app(ref(strata.kernel.debug.types.LedgerPeriod), F1)]), lit(str(", start: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", credits: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).

def $types.LedgerPoolDecl :: arrow(adt(strata.types.LedgerPoolDecl, []), [], str).
$types.LedgerPoolDecl(LedgerPoolDecl(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPoolDecl { ")), lit(str("pool: "))]), app(ref(strata.kernel.debug.types.LedgerPoolName), F1)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", parent: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerPoolName, [])]), ref(strata.kernel.debug.types.LedgerPoolName)), F3)]), lit(str(" }"))]).

def $types.LedgerPoolName :: arrow(adt(strata.types.LedgerPoolName, []), [], str).
$types.LedgerPoolName(LedgerPoolName(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LedgerPoolName(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.LedgerPostingRequest :: arrow(adt(strata.types.LedgerPostingRequest, []), [], str).
$types.LedgerPostingRequest(LedgerPostingRequest(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPostingRequest { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.LedgerOwner), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.LedgerAmount), F3)]), lit(str(", idempotency_key: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", corrects: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F6)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerScope, [])]), ref(strata.kernel.debug.types.LedgerScope)), F7)]), lit(str(" }"))]).

def $types.LedgerPostingResult :: arrow(adt(strata.types.LedgerPostingResult, []), [], str).
$types.LedgerPostingResult(LedgerPostingResult(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPostingResult { ")), lit(str("entry: "))]), app(ref(strata.kernel.debug.types.LedgerEntry), F1)]), lit(str(", balance: "))]), app(ref(strata.kernel.debug.types.LedgerBalance), F2)]), lit(str(", replayed: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(" }"))]).

def $types.LedgerScope :: arrow(adt(strata.types.LedgerScope, []), [], str).
$types.LedgerScope(LedgerScope(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LedgerScope(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.LedgerState :: arrow(adt(strata.types.LedgerState, []), [], str).
$types.LedgerState(LedgerState(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerState { ")), lit(str("accounts: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.LedgerAccount, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.LedgerAccount)), F1)]), lit(str(", entries: "))]), app(app(app(ref(strata.kernel.debug.map, [str, array(adt(strata.types.LedgerEntry, []))]), ref(strata.kernel.debug.str)), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerEntry, [])]), ref(strata.kernel.debug.types.LedgerEntry))), F2)]), lit(str(", limits: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerLimit, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit))), F3)]), lit(str(" }"))]).

def $types.LedgerTransaction :: arrow(adt(strata.types.LedgerTransaction, []), [], str).
$types.LedgerTransaction(LedgerTransaction(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerTransaction { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", idempotency_key: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F4)]), lit(str(", legs: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLeg, [])]), ref(strata.kernel.debug.types.LedgerLeg)), F5)]), lit(str(" }"))]).

def $types.LedgerTransferLimits :: arrow(adt(strata.types.LedgerTransferLimits, []), [], str).
$types.LedgerTransferLimits(LedgerTransferLimits(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerTransferLimits { ")), lit(str("min: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F1)]), lit(str(", max: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerAmount, [])]), ref(strata.kernel.debug.types.LedgerAmount)), F2)]), lit(str(" }"))]).

def $types.LedgerUnit :: arrow(adt(strata.types.LedgerUnit, []), [], str).
$types.LedgerUnit(LedgerUnit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LedgerUnit(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.LedgerUnitDecl :: arrow(adt(strata.types.LedgerUnitDecl, []), [], str).
$types.LedgerUnitDecl(LedgerUnitDecl(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerUnitDecl { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", expiry: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerExpiry, [])]), ref(strata.kernel.debug.types.LedgerExpiry)), F3)]), lit(str(", transfer: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerTransferLimits, [])]), ref(strata.kernel.debug.types.LedgerTransferLimits)), F4)]), lit(str(" }"))]).

def $types.LinkId :: arrow(adt(strata.types.LinkId, []), [], str).
$types.LinkId(LinkId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LinkId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.LocalTime :: arrow(adt(strata.types.LocalTime, []), [], str).
$types.LocalTime(LocalTime(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LocalTime(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.LogId :: arrow(adt(strata.types.LogId, []), [], str).
$types.LogId(LogId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LogId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.LostAuthority :: arrow(adt(strata.types.LostAuthority, []), [], str).
$types.LostAuthority(LostAuthority(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LostAuthority { ")), lit(str("automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(", definer: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F3)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $types.MailCount :: arrow(adt(strata.types.MailCount, []), [], str).
$types.MailCount(MailCount(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MailCount { ")), lit(str("group: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.MessageState), F2)]), lit(str(", count: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).

def $types.MailCountBy :: arrow(adt(strata.types.MailCountBy, []), [], str).
$types.MailCountBy(Reference()) := lit(str("Reference")).
$types.MailCountBy(Category()) := lit(str("Category")).
$types.MailCountBy(Template()) := lit(str("Template")).

def $types.MailLogEntry :: arrow(adt(strata.types.MailLogEntry, []), [], str).
$types.MailLogEntry(MailLogEntry(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MailLogEntry { ")), lit(str("message: "))]), app(ref(strata.kernel.debug.types.MessageId), F1)]), lit(str(", recipient: "))]), app(ref(strata.kernel.debug.types.EmailAddress), F2)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.MessageState), F3)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", category: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.MessageCategoryId, [])]), ref(strata.kernel.debug.types.MessageCategoryId)), F5)]), lit(str(", template: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TemplateId, [])]), ref(strata.kernel.debug.types.TemplateId)), F6)]), lit(str(", send: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendId, [])]), ref(strata.kernel.debug.types.SendId)), F7)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendReference, [])]), ref(strata.kernel.debug.types.SendReference)), F8)]), lit(str(", allowance_class: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AllowanceClass, [])]), ref(strata.kernel.debug.types.AllowanceClass)), F9)]), lit(str(" }"))]).

def $types.MailTemplateDecl :: arrow(adt(strata.types.MailTemplateDecl, []), [], str).
$types.MailTemplateDecl(MailTemplateDecl(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MailTemplateDecl { ")), lit(str("template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.types.StructuredBlocks), F3)]), lit(str(" }"))]).

def $types.MappingReport :: arrow(adt(strata.types.MappingReport, []), [], str).
$types.MappingReport(MappingReport(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MappingReport { ")), lit(str("mappings: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", unmapped: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.MessageCategoryId :: arrow(adt(strata.types.MessageCategoryId, []), [], str).
$types.MessageCategoryId(MessageCategoryId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("MessageCategoryId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.MessageCategoryPurpose :: arrow(adt(strata.types.MessageCategoryPurpose, []), [], str).
$types.MessageCategoryPurpose(Required()) := lit(str("Required")).
$types.MessageCategoryPurpose(Transactional()) := lit(str("Transactional")).
$types.MessageCategoryPurpose(Promotional()) := lit(str("Promotional")).

def $types.MessageId :: arrow(adt(strata.types.MessageId, []), [], str).
$types.MessageId(MessageId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("MessageId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.MessageState :: arrow(adt(strata.types.MessageState, []), [], str).
$types.MessageState(Queued()) := lit(str("Queued")).
$types.MessageState(Submitted()) := lit(str("Submitted")).
$types.MessageState(Sent()) := lit(str("Sent")).
$types.MessageState(Failed()) := lit(str("Failed")).
$types.MessageState(Discarded()) := lit(str("Discarded")).
$types.MessageState(Held()) := lit(str("Held")).
$types.MessageState(Suppressed()) := lit(str("Suppressed")).
$types.MessageState(Delivered()) := lit(str("Delivered")).
$types.MessageState(Bounced()) := lit(str("Bounced")).
$types.MessageState(Complained()) := lit(str("Complained")).

def $types.MigrationId :: arrow(adt(strata.types.MigrationId, []), [], str).
$types.MigrationId(MigrationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("MigrationId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.MigrationPlan :: arrow(adt(strata.types.MigrationPlan, []), [], str).
$types.MigrationPlan(MigrationPlan(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MigrationPlan { ")), lit(str("schema: "))]), app(ref(strata.kernel.debug.types.TenantSchema), F1)]), lit(str(", summary: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", rewritten: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F3)]), lit(str(", violations: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Violation, [])]), ref(strata.kernel.debug.types.Violation)), F4)]), lit(str(" }"))]).

def $types.MigrationProgress :: arrow(adt(strata.types.MigrationProgress, []), [], str).
$types.MigrationProgress(MigrationProgress(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MigrationProgress { ")), lit(str("schema: "))]), app(ref(strata.kernel.debug.types.TenantSchema), F1)]), lit(str(", summary: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F3)]), lit(str(" }"))]).

def $types.MigrationState :: arrow(adt(strata.types.MigrationState, []), [], str).
$types.MigrationState(NotStarted()) := lit(str("NotStarted")).
$types.MigrationState(Running()) := lit(str("Running")).
$types.MigrationState(Stopped()) := lit(str("Stopped")).
$types.MigrationState(Complete()) := lit(str("Complete")).

def $types.ModelUsage :: arrow(adt(strata.types.ModelUsage, []), [], str).
$types.ModelUsage(ModelUsage(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ModelUsage { ")), lit(str("input_tokens: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", output_tokens: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $types.MoveId :: arrow(adt(strata.types.MoveId, []), [], str).
$types.MoveId(MoveId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("MoveId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.MoveState :: arrow(adt(strata.types.MoveState, []), [], str).
$types.MoveState(SourceServes()) := lit(str("SourceServes")).
$types.MoveState(Copying()) := lit(str("Copying")).
$types.MoveState(Frozen()) := lit(str("Frozen")).
$types.MoveState(Verified()) := lit(str("Verified")).
$types.MoveState(TargetServes()) := lit(str("TargetServes")).

def $types.MutationReply :: arrow(adt(strata.types.MutationReply, []), [], str).
$types.MutationReply(MutationReply(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MutationReply { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", version: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F3)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", checks_passed: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(" }"))]).

def $types.Normalisation :: arrow(adt(strata.types.Normalisation, []), [], str).
$types.Normalisation(Nfc()) := lit(str("Nfc")).
$types.Normalisation(Emoji()) := lit(str("Emoji")).

def $types.Notice :: arrow(adt(strata.types.Notice, []), [], str).
$types.Notice(Notice(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Notice { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", seq: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F4)]), lit(str(" }"))]).

def $types.NoticeState :: arrow(adt(strata.types.NoticeState, []), [], str).
$types.NoticeState(Unread()) := lit(str("Unread")).
$types.NoticeState(Read()) := lit(str("Read")).

def $types.NoticeTemplateDecl :: arrow(adt(strata.types.NoticeTemplateDecl, []), [], str).
$types.NoticeTemplateDecl(NoticeTemplateDecl(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("NoticeTemplateDecl { ")), lit(str("template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.types.StructuredBlocks), F3)]), lit(str(" }"))]).

def $types.NotificationChannel :: arrow(adt(strata.types.NotificationChannel, []), [], str).
$types.NotificationChannel(Mail()) := lit(str("Mail")).
$types.NotificationChannel(Inbox()) := lit(str("Inbox")).

def $types.NotificationMode :: arrow(adt(strata.types.NotificationMode, []), [], str).
$types.NotificationMode(On()) := lit(str("On")).
$types.NotificationMode(Off()) := lit(str("Off")).
$types.NotificationMode(Digest()) := lit(str("Digest")).

def $types.ObjectAction :: arrow(adt(strata.types.ObjectAction, []), [], str).
$types.ObjectAction(Read()) := lit(str("Read")).
$types.ObjectAction(Create()) := lit(str("Create")).
$types.ObjectAction(Update()) := lit(str("Update")).
$types.ObjectAction(Delete()) := lit(str("Delete")).

def $types.ObjectTypeDef :: arrow(adt(strata.types.ObjectTypeDef, []), [], str).
$types.ObjectTypeDef(ObjectTypeDef(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ObjectTypeDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.FieldDef)), F3)]), lit(str(", constraints: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.ConstraintId, []), adt(strata.types.ConstraintDef, [])]), ref(strata.kernel.debug.types.ConstraintId)), ref(strata.kernel.debug.types.ConstraintDef)), F4)]), lit(str(", retention: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RetentionRule, [])]), ref(strata.kernel.debug.types.RetentionRule)), F5)]), lit(str(", publication: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PublicationDef, [])]), ref(strata.kernel.debug.types.PublicationDef)), F6)]), lit(str(", language_field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F7)]), lit(str(", translation_group: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F8)]), lit(str(", unique: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.ConstraintId, []), adt(strata.types.UniqueDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.ConstraintId, []), adt(strata.types.UniqueDef, [])]), ref(strata.kernel.debug.types.ConstraintId)), ref(strata.kernel.debug.types.UniqueDef))), F9)]), lit(str(", searchable: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.FieldId, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId))), F10)]), lit(str(", append_only: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F11)]), lit(str(" }"))]).

def $types.ObjectTypeId :: arrow(adt(strata.types.ObjectTypeId, []), [], str).
$types.ObjectTypeId(ObjectTypeId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ObjectTypeId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.OidcResponseMode :: arrow(adt(strata.types.OidcResponseMode, []), [], str).
$types.OidcResponseMode(Query()) := lit(str("Query")).
$types.OidcResponseMode(Form_post()) := lit(str("FormPost")).

def $types.OnDelete :: arrow(adt(strata.types.OnDelete, []), [], str).
$types.OnDelete(Restrict()) := lit(str("Restrict")).
$types.OnDelete(SetNull()) := lit(str("SetNull")).

def $types.OperationEntry :: arrow(adt(strata.types.OperationEntry, []), [], str).
$types.OperationEntry(OperationEntry(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OperationEntry { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", deprecation: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", requirements: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", permitted: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", description: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(" }"))]).

def $types.OperationResult :: arrow(adt(strata.types.OperationResult, []), [], str).
$types.OperationResult(OperationResult(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OperationResult { ")), lit(str("state: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", output: "))]), app(ref(strata.kernel.debug.types.ValueMap), F2)]), lit(str(", changes: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", inverse: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", checks: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F5)]), lit(str(", handle: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(" }"))]).

def $types.OperationScan :: arrow(adt(strata.types.OperationScan, []), [], str).
$types.OperationScan(OperationScan(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OperationScan { ")), lit(str("problems: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", params: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.OperationSettingLevel :: arrow(adt(strata.types.OperationSettingLevel, []), [], str).
$types.OperationSettingLevel(Person()) := lit(str("Person")).
$types.OperationSettingLevel(Tenant()) := lit(str("Tenant")).

def $types.OptionChoice :: arrow(adt(strata.types.OptionChoice, []), [], str).
$types.OptionChoice(OptionChoice(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OptionChoice { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.OrderKey :: arrow(adt(strata.types.OrderKey, []), [], str).
$types.OrderKey(OrderKey(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OrderKey { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", descending: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).

def $types.OrgExample :: arrow(adt(strata.types.OrgExample, []), [], str).
$types.OrgExample(OrgExample(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OrgExample { ")), lit(str("roles: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.RoleId, []), set(adt(strata.types.RoleId, []))]), ref(strata.kernel.debug.types.RoleId)), app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId))), F1)]), lit(str(", teams: "))]), app(app(app(ref(strata.kernel.debug.map, [str, set(adt(strata.types.RoleId, []))]), ref(strata.kernel.debug.str)), app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId))), F2)]), lit(str(", memberships: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.OrgExampleMembership, [])]), ref(strata.kernel.debug.types.OrgExampleMembership)), F3)]), lit(str(", group_mappings: "))]), app(app(app(ref(strata.kernel.debug.map, [str, set(adt(strata.types.RoleId, []))]), ref(strata.kernel.debug.str)), app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId))), F4)]), lit(str(", group_grants: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.OrgExampleGroupGrant, [])]), ref(strata.kernel.debug.types.OrgExampleGroupGrant)), F5)]), lit(str(", members: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), ref(strata.kernel.debug.types.PrincipalId)), app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId))), F6)]), lit(str(", conflicts: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.OrgExampleConflict, [])]), ref(strata.kernel.debug.types.OrgExampleConflict)), F7)]), lit(str(" }"))]).

def $types.OrgExampleConflict :: arrow(adt(strata.types.OrgExampleConflict, []), [], str).
$types.OrgExampleConflict(OrgExampleConflict(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OrgExampleConflict { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F2)]), lit(str(" }"))]).

def $types.OrgExampleGroupGrant :: arrow(adt(strata.types.OrgExampleGroupGrant, []), [], str).
$types.OrgExampleGroupGrant(OrgExampleGroupGrant(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OrgExampleGroupGrant { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", group: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.OrgExampleMembership :: arrow(adt(strata.types.OrgExampleMembership, []), [], str).
$types.OrgExampleMembership(OrgExampleMembership(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OrgExampleMembership { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", team: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.OutboxEntry :: arrow(adt(strata.types.OutboxEntry, []), [], str).
$types.OutboxEntry(OutboxEntry(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OutboxEntry { ")), lit(str("position: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", event: "))]), app(ref(strata.kernel.debug.types.DomainEvent), F2)]), lit(str(" }"))]).

def $types.Output :: arrow(adt(strata.types.Output, []), [], str).
$types.Output(Tenant()) := lit(str("Tenant")).
$types.Output(Schema(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Schema { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F1)]), lit(str(" }"))]).
$types.Output(Member()) := lit(str("Member")).
$types.Output(Record(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Record { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).
$types.Output(Deleted(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Deleted { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).
$types.Output(Erased(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Erased { ")), lit(str("changed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ErasedRecord, [])]), ref(strata.kernel.debug.types.ErasedRecord)), F1)]), lit(str(", member_removed: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", teams: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F3)]), lit(str(", invitations: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.InvitationId, [])]), ref(strata.kernel.debug.types.InvitationId)), F4)]), lit(str(", not_erased: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", more: "))]), app(ref(strata.kernel.debug.bool), F6)]), lit(str(", next_object: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F7)]), lit(str(", next_after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F8)]), lit(str(" }"))]).
$types.Output(Refreshed(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Refreshed { ")), lit(str("changed: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", more: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", next_after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(" }"))]).
$types.Output(Setting(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Setting { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$types.Output(Operation(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Operation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", created: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", changed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(", deleted: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", entries: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerEntry, [])]), ref(strata.kernel.debug.types.LedgerEntry)), F5)]), lit(str(" }"))]).
$types.Output(LedgerPosted(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPosted { ")), lit(str("results: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerPostingResult, [])]), ref(strata.kernel.debug.types.LedgerPostingResult)), F1)]), lit(str(" }"))]).
$types.Output(Expired(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Expired { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", deleted: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", kept: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).
$types.Output(Held(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Held { ")), lit(str("hold: "))]), app(ref(strata.kernel.debug.types.HeldOperationId), F1)]), lit(str(", approver: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F2)]), lit(str(", expires_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).
$types.Output(HoldDecided(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("HoldDecided { ")), lit(str("hold: "))]), app(ref(strata.kernel.debug.types.HeldOperationId), F1)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.HoldState), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).

def $types.PageCursor :: arrow(adt(strata.types.PageCursor, []), [], str).
$types.PageCursor(After(F1)) := prim(strAppend, [prim(strAppend, [lit(str("After(")), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(")"))]).
$types.PageCursor(Offset(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Offset(")), app(ref(strata.kernel.debug.u32), F1)]), lit(str(")"))]).
$types.PageCursor(At(F1)) := prim(strAppend, [prim(strAppend, [lit(str("At(")), app(ref(strata.kernel.debug.types.IndexPosition), F1)]), lit(str(")"))]).

def $types.PasswordPolicy :: arrow(adt(strata.types.PasswordPolicy, []), [], str).
$types.PasswordPolicy(PasswordPolicy(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PasswordPolicy { ")), lit(str("min_length: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F1)]), lit(str(", breached_list: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F2)]), lit(str(" }"))]).

def $types.PendingActionState :: arrow(adt(strata.types.PendingActionState, []), [], str).
$types.PendingActionState(Previewed()) := lit(str("Previewed")).
$types.PendingActionState(Confirmed()) := lit(str("Confirmed")).
$types.PendingActionState(Applied()) := lit(str("Applied")).
$types.PendingActionState(Cancelled()) := lit(str("Cancelled")).
$types.PendingActionState(Refused()) := lit(str("Refused")).

def $types.PendingId :: arrow(adt(strata.types.PendingId, []), [], str).
$types.PendingId(PendingId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PendingId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.Permission :: arrow(adt(strata.types.Permission, []), [], str).
$types.Permission(Capability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Capability(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.Permission(Object(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Object { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", actions: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectAction, [])]), ref(strata.kernel.debug.types.ObjectAction)), F2)]), lit(str(" }"))]).

def $types.PersonEntry :: arrow(adt(strata.types.PersonEntry, []), [], str).
$types.PersonEntry(PersonEntry(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PersonEntry { ")), lit(str("name: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", avatar: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", self_: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F3)]), lit(str(" }"))]).

def $types.PersonRef :: arrow(adt(strata.types.PersonRef, []), [], str).
$types.PersonRef(PersonRef(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PersonRef { ")), lit(str("person: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).

def $types.PersonalDeclaration :: arrow(adt(strata.types.PersonalDeclaration, []), [], str).
$types.PersonalDeclaration(PersonalDeclaration(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PersonalDeclaration { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.PersonalKind), F1)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.types.DataSubject), F2)]), lit(str(", searchable: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(" }"))]).

def $types.PersonalKind :: arrow(adt(strata.types.PersonalKind, []), [], str).
$types.PersonalKind(Name()) := lit(str("Name")).
$types.PersonalKind(EmailAddress()) := lit(str("EmailAddress")).
$types.PersonalKind(PhoneNumber()) := lit(str("PhoneNumber")).
$types.PersonalKind(PostalAddress()) := lit(str("PostalAddress")).
$types.PersonalKind(Identifier()) := lit(str("Identifier")).
$types.PersonalKind(DateOfBirth()) := lit(str("DateOfBirth")).
$types.PersonalKind(Location()) := lit(str("Location")).
$types.PersonalKind(Financial()) := lit(str("Financial")).
$types.PersonalKind(SpecialCategory()) := lit(str("SpecialCategory")).
$types.PersonalKind(FreeText()) := lit(str("FreeText")).
$types.PersonalKind(File()) := lit(str("File")).
$types.PersonalKind(Other()) := lit(str("Other")).

def $types.PlacementId :: arrow(adt(strata.types.PlacementId, []), [], str).
$types.PlacementId(PlacementId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PlacementId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.PlainError :: arrow(adt(strata.types.PlainError, []), [], str).
$types.PlainError(Message(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Message(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.PlanId :: arrow(adt(strata.types.PlanId, []), [], str).
$types.PlanId(PlanId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PlanId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.PlatformCompat :: arrow(adt(strata.types.PlatformCompat, []), [], str).
$types.PlatformCompat(PlatformCompat(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PlatformCompat { ")), lit(str("min: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", below: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.PlatformDescription :: arrow(adt(strata.types.PlatformDescription, []), [], str).
$types.PlatformDescription(PlatformDescription(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PlatformDescription { ")), lit(str("components: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", health: "))]), app(ref(strata.kernel.debug.types.ValueMap), F2)]), lit(str(", configuration: "))]), app(ref(strata.kernel.debug.types.ValueMap), F3)]), lit(str(" }"))]).

def $types.PolicyCheck :: arrow(adt(strata.types.PolicyCheck, []), [], str).
$types.PolicyCheck(PolicyCheck(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PolicyCheck { ")), lit(str("rule: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", passed: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", what: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", outcome: "))]), app(ref(strata.kernel.debug.types.PolicyOutcome), F4)]), lit(str(", condition: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F5)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F6)]), lit(str(" }"))]).

def $types.PolicyDecision :: arrow(adt(strata.types.PolicyDecision, []), [], str).
$types.PolicyDecision(PolicyDecision(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PolicyDecision { ")), lit(str("allowed: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", checks: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.PolicyCheck, [])]), ref(strata.kernel.debug.types.PolicyCheck)), F2)]), lit(str(", needed: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateNeed, [])]), ref(strata.kernel.debug.types.StateNeed)), F3)]), lit(str(" }"))]).

def $types.PolicyDef :: arrow(adt(strata.types.PolicyDef, []), [], str).
$types.PolicyDef(PolicyDef(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PolicyDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.PolicyId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(", resource: "))]), app(ref(strata.kernel.debug.types.Resource), F3)]), lit(str(", actions: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.Action, [])]), ref(strata.kernel.debug.types.Action)), F4)]), lit(str(", condition: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F5)]), lit(str(" }"))]).

def $types.PolicyId :: arrow(adt(strata.types.PolicyId, []), [], str).
$types.PolicyId(PolicyId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PolicyId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.PolicyOutcome :: arrow(adt(strata.types.PolicyOutcome, []), [], str).
$types.PolicyOutcome(Owner()) := lit(str("Owner")).
$types.PolicyOutcome(Unconditional()) := lit(str("Unconditional")).
$types.PolicyOutcome(Held()) := lit(str("Held")).
$types.PolicyOutcome(IsFalse()) := lit(str("IsFalse")).
$types.PolicyOutcome(IsNull()) := lit(str("IsNull")).
$types.PolicyOutcome(Failed()) := lit(str("Failed")).
$types.PolicyOutcome(NoPolicy()) := lit(str("NoPolicy")).
$types.PolicyOutcome(HeldWithScope()) := lit(str("HeldWithScope")).

def $types.PolicyProgress :: arrow(adt(strata.types.PolicyProgress, []), [], str).
$types.PolicyProgress(PolicyProgress(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PolicyProgress { ")), lit(str("granted: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PolicyCheck, [])]), ref(strata.kernel.debug.types.PolicyCheck)), F1)]), lit(str(", checks: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.PolicyCheck, [])]), ref(strata.kernel.debug.types.PolicyCheck)), F2)]), lit(str(", needed: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateNeed, [])]), ref(strata.kernel.debug.types.StateNeed)), F3)]), lit(str(" }"))]).

def $types.PostFields :: arrow(adt(strata.types.PostFields, []), [], str).
$types.PostFields(PostFields(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostFields { ")), lit(str("title: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", slug: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", excerpt: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", body: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", author: "))]), app(ref(strata.kernel.debug.types.RecordRef), F5)]), lit(str(", category: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordRef, [])]), ref(strata.kernel.debug.types.RecordRef)), F6)]), lit(str(", tags: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F7)]), lit(str(", status: "))]), app(ref(strata.kernel.debug.str), F8)]), lit(str(", featured: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F9)]), lit(str(", published_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F10)]), lit(str(", cover: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F11)]), lit(str(", cover_alt: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F12)]), lit(str(" }"))]).

def $types.PostRefs :: arrow(adt(strata.types.PostRefs, []), [], str).
$types.PostRefs(PostRefs(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostRefs { ")), lit(str("author: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AuthorRecord, [])]), ref(strata.kernel.debug.types.AuthorRecord)), F1)]), lit(str(", category: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.CategoryRecord, [])]), ref(strata.kernel.debug.types.CategoryRecord)), F2)]), lit(str(" }"))]).

def $types.Principal :: arrow(adt(strata.types.Principal, []), [], str).
$types.Principal(System()) := lit(str("System")).
$types.Principal(Anonymous()) := lit(str("Anonymous")).
$types.Principal(User(F1)) := prim(strAppend, [prim(strAppend, [lit(str("User(")), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(")"))]).

def $types.PrincipalId :: arrow(adt(strata.types.PrincipalId, []), [], str).
$types.PrincipalId(PrincipalId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("PrincipalId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.PrincipalKind :: arrow(adt(strata.types.PrincipalKind, []), [], str).
$types.PrincipalKind(Person()) := lit(str("Person")).
$types.PrincipalKind(Service()) := lit(str("Service")).
$types.PrincipalKind(Agent()) := lit(str("Agent")).

def $types.PrincipalState :: arrow(adt(strata.types.PrincipalState, []), [], str).
$types.PrincipalState(Active()) := lit(str("Active")).
$types.PrincipalState(Suspended()) := lit(str("Suspended")).
$types.PrincipalState(Erased()) := lit(str("Erased")).

def $types.ProductChange :: arrow(adt(strata.types.ProductChange, []), [], str).
$types.ProductChange(Install(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Install { ")), lit(str("product: "))]), app(ref(strata.kernel.debug.types.ProductId), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", platform: "))]), app(ref(strata.kernel.debug.types.PlatformCompat), F3)]), lit(str(", schema: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SchemaChange, [])]), ref(strata.kernel.debug.types.SchemaChange)), F4)]), lit(str(", config: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantConfigChange, [])]), ref(strata.kernel.debug.types.TenantConfigChange)), F5)]), lit(str(" }"))]).
$types.ProductChange(Upgrade(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Upgrade { ")), lit(str("product: "))]), app(ref(strata.kernel.debug.types.ProductId), F1)]), lit(str(", from: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", to: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", platform: "))]), app(ref(strata.kernel.debug.types.PlatformCompat), F4)]), lit(str(", schema: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SchemaChange, [])]), ref(strata.kernel.debug.types.SchemaChange)), F5)]), lit(str(", config: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantConfigChange, [])]), ref(strata.kernel.debug.types.TenantConfigChange)), F6)]), lit(str(", removes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EntityRef, [])]), ref(strata.kernel.debug.types.EntityRef)), F7)]), lit(str(" }"))]).
$types.ProductChange(Remove(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Remove { ")), lit(str("product: "))]), app(ref(strata.kernel.debug.types.ProductId), F1)]), lit(str(", delete_records: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).

def $types.ProductId :: arrow(adt(strata.types.ProductId, []), [], str).
$types.ProductId(ProductId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ProductId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Projection :: arrow(adt(strata.types.Projection, []), [], str).
$types.Projection(Projection(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Projection { ")), lit(str("proposal: "))]), app(ref(strata.kernel.debug.types.ProjectionProposal), F1)]), lit(str(", baseline_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F2)]), lit(str(", branch_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F3)]), lit(str(", diverged: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(", counterexample: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", findings: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", unmodelled: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(" }"))]).

def $types.ProjectionProposal :: arrow(adt(strata.types.ProjectionProposal, []), [], str).
$types.ProjectionProposal(ProjectionProposal(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ProjectionProposal { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.types.Principal), F2)]), lit(str(", changes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SchemaChange, [])]), ref(strata.kernel.debug.types.SchemaChange)), F3)]), lit(str(", existing_data: "))]), app(ref(strata.kernel.debug.types.ExistingData), F4)]), lit(str(", before_step: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(" }"))]).

def $types.ProjectionSummary :: arrow(adt(strata.types.ProjectionSummary, []), [], str).
$types.ProjectionSummary(ProjectionSummary(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ProjectionSummary { ")), lit(str("diverged: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", summary: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", first_difference: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.ProposalId :: arrow(adt(strata.types.ProposalId, []), [], str).
$types.ProposalId(ProposalId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ProposalId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ProposalState :: arrow(adt(strata.types.ProposalState, []), [], str).
$types.ProposalState(Projecting()) := lit(str("Projecting")).
$types.ProposalState(AwaitingApproval()) := lit(str("AwaitingApproval")).
$types.ProposalState(Cleared()) := lit(str("Cleared")).
$types.ProposalState(Rejected()) := lit(str("Rejected")).
$types.ProposalState(Applied()) := lit(str("Applied")).

def $types.ProviderId :: arrow(adt(strata.types.ProviderId, []), [], str).
$types.ProviderId(ProviderId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ProviderId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ProviderProtocol :: arrow(adt(strata.types.ProviderProtocol, []), [], str).
$types.ProviderProtocol(Oidc()) := lit(str("Oidc")).
$types.ProviderProtocol(Saml()) := lit(str("Saml")).

def $types.PublicKey :: arrow(adt(strata.types.PublicKey, []), [], str).
$types.PublicKey(PublicKey(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PublicKey { ")), lit(str("kid: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", kty: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", crv: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", alg: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", r#use: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(", x: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(", y: "))]), app(ref(strata.kernel.debug.str), F7)]), lit(str(" }"))]).

def $types.PublicationDef :: arrow(adt(strata.types.PublicationDef, []), [], str).
$types.PublicationDef(PublicationDef(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PublicationDef { ")), lit(str("state_field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", draft: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", published: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", withdrawn: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", in_review: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", approved: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", time_field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F7)]), lit(str(", review_workflow: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.WorkflowId, [])]), ref(strata.kernel.debug.types.WorkflowId)), F8)]), lit(str(", review_run_field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F9)]), lit(str(" }"))]).

def $types.PublicationFields :: arrow(adt(strata.types.PublicationFields, []), [], str).
$types.PublicationFields(PublicationFields(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PublicationFields { ")), lit(str("key: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", tagline: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", about: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", colophon: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", accent: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(", paper: "))]), app(ref(strata.kernel.debug.str), F7)]), lit(str(" }"))]).

def $types.QueryDef :: arrow(adt(strata.types.QueryDef, []), [], str).
$types.QueryDef(QueryDef(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("QueryDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", filter: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(", params: "))]), app(app(ref(strata.kernel.debug.set, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", order: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.OrderKey, [])]), ref(strata.kernel.debug.types.OrderKey)), F5)]), lit(str(", limit: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F6)]), lit(str(", aggregates: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.AggregateDef, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.AggregateDef, [])]), ref(strata.kernel.debug.types.AggregateDef))), F7)]), lit(str(", declared_fields: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.FieldId, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId))), F8)]), lit(str(", tree: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TreeDef, [])]), ref(strata.kernel.debug.types.TreeDef)), F9)]), lit(str(" }"))]).

def $types.QueryId :: arrow(adt(strata.types.QueryId, []), [], str).
$types.QueryId(QueryId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("QueryId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ReadRequest :: arrow(adt(strata.types.ReadRequest, []), [], str).
$types.ReadRequest(Named(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Named { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(", page_size: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F3)]), lit(str(", cursor: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PageCursor, [])]), ref(strata.kernel.debug.types.PageCursor)), F4)]), lit(str(" }"))]).
$types.ReadRequest(Records(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Records { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", ids: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(" }"))]).

def $types.ReadResult :: arrow(adt(strata.types.ReadResult, []), [], str).
$types.ReadResult(ReadResult(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReadResult { ")), lit(str("rows: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F2)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F3)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PageCursor, [])]), ref(strata.kernel.debug.types.PageCursor)), F4)]), lit(str(", depths: "))]), app(app(ref(strata.kernel.debug.option, [array(u32)]), app(ref(strata.kernel.debug.array, [u32]), ref(strata.kernel.debug.u32))), F5)]), lit(str(" }"))]).

def $types.RealmPolicy :: arrow(adt(strata.types.RealmPolicy, []), [], str).
$types.RealmPolicy(RealmPolicy(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RealmPolicy { ")), lit(str("second_factor_required: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", password_sign_in: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", bound_domains: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Domain, [])]), ref(strata.kernel.debug.types.Domain)), F3)]), lit(str(", create_on_first_sign_in: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(", default_role: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", forbid_platform_access: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F6)]), lit(str(", settings: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RealmSettings, [])]), ref(strata.kernel.debug.types.RealmSettings)), F7)]), lit(str(" }"))]).

def $types.RealmSettings :: arrow(adt(strata.types.RealmSettings, []), [], str).
$types.RealmSettings(RealmSettings(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RealmSettings { ")), lit(str("lockout_failures: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F1)]), lit(str(", lockout_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F2)]), lit(str(", source_failures: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F3)]), lit(str(", source_window_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F4)]), lit(str(", realm_slowdown_failures: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F5)]), lit(str(", session_idle_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F6)]), lit(str(", session_absolute_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F7)]), lit(str(", allowed_second_factors: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.CredentialKind, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.CredentialKind, [])]), ref(strata.kernel.debug.types.CredentialKind))), F8)]), lit(str(", second_factor_prompts_per_hour: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F9)]), lit(str(", links_per_address_per_hour: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F10)]), lit(str(", recovery_delay_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F11)]), lit(str(", network_context_recheck: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F12)]), lit(str(", password: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PasswordPolicy, [])]), ref(strata.kernel.debug.types.PasswordPolicy)), F13)]), lit(str(", registration: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RegistrationMode, [])]), ref(strata.kernel.debug.types.RegistrationMode)), F14)]), lit(str(" }"))]).

def $types.Receipt :: arrow(adt(strata.types.Receipt, []), [], str).
$types.Receipt(Receipt(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Receipt { ")), lit(str("revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F1)]), lit(str(", last_position: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F2)]), lit(str(" }"))]).

def $types.Record :: arrow(adt(strata.types.Record, []), [], str).
$types.Record(Record(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Record { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", created_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F4)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F5)]), lit(str(", updated_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F6)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F7)]), lit(str(" }"))]).

def $types.RecordId :: arrow(adt(strata.types.RecordId, []), [], str).
$types.RecordId(RecordId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RecordId(")), app(ref(strata.kernel.debug.u64), F1)]), lit(str(")"))]).

def $types.RecordRef :: arrow(adt(strata.types.RecordRef, []), [], str).
$types.RecordRef(RecordRef(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordRef { ")), lit(str("r#ref: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordRefTarget, [])]), ref(strata.kernel.debug.types.RecordRefTarget)), F1)]), lit(str(" }"))]).

def $types.RecordRefTarget :: arrow(adt(strata.types.RecordRefTarget, []), [], str).
$types.RecordRefTarget(RecordRefTarget(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordRefTarget { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", title: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.RecordVersion :: arrow(adt(strata.types.RecordVersion, []), [], str).
$types.RecordVersion(RecordVersion(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordVersion { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", author: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F3)]), lit(str(" }"))]).

def $types.Recurrence :: arrow(adt(strata.types.Recurrence, []), [], str).
$types.Recurrence(Recurrence(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Recurrence(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Reference :: arrow(adt(strata.types.Reference, []), [], str).
$types.Reference(Reference(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Reference(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Referrer :: arrow(adt(strata.types.Referrer, []), [], str).
$types.Referrer(Referrer(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Referrer { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeDef), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldDef), F2)]), lit(str(", is_list: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(", on_delete: "))]), app(ref(strata.kernel.debug.types.OnDelete), F4)]), lit(str(" }"))]).

def $types.ReferrerHit :: arrow(adt(strata.types.ReferrerHit, []), [], str).
$types.ReferrerHit(ReferrerHit(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReferrerHit { ")), lit(str("referrer: "))]), app(ref(strata.kernel.debug.types.Referrer), F1)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Record), F2)]), lit(str(" }"))]).

def $types.RegionId :: arrow(adt(strata.types.RegionId, []), [], str).
$types.RegionId(RegionId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RegionId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.RegistrationMode :: arrow(adt(strata.types.RegistrationMode, []), [], str).
$types.RegistrationMode(Open()) := lit(str("Open")).
$types.RegistrationMode(Closed()) := lit(str("Closed")).

def $types.Rejection :: arrow(adt(strata.types.Rejection, []), [], str).
$types.Rejection(Rejected(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Rejected(")), app(ref(strata.kernel.debug.types.DomainError), F1)]), lit(str(")"))]).

def $types.ReleaseId :: arrow(adt(strata.types.ReleaseId, []), [], str).
$types.ReleaseId(ReleaseId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ReleaseId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ReleaseState :: arrow(adt(strata.types.ReleaseState, []), [], str).
$types.ReleaseState(Candidate()) := lit(str("Candidate")).
$types.ReleaseState(Staged()) := lit(str("Staged")).
$types.ReleaseState(Live()) := lit(str("Live")).
$types.ReleaseState(RolledBack()) := lit(str("RolledBack")).

def $types.RenditionDef :: arrow(adt(strata.types.RenditionDef, []), [], str).
$types.RenditionDef(RenditionDef(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RenditionDef { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", width: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(", height: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(", format: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $types.RequestId :: arrow(adt(strata.types.RequestId, []), [], str).
$types.RequestId(RequestId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RequestId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.RequirementStatus :: arrow(adt(strata.types.RequirementStatus, []), [], str).
$types.RequirementStatus(RequirementStatus(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RequirementStatus { ")), lit(str("r#ref: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", status: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.Resource :: arrow(adt(strata.types.Resource, []), [], str).
$types.Resource(Object(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Object(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(")"))]).
$types.Resource(AnyObject()) := lit(str("AnyObject")).
$types.Resource(Schema()) := lit(str("Schema")).
$types.Resource(Members()) := lit(str("Members")).
$types.Resource(Ledger(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ledger { ")), lit(str("unit: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerUnit, [])]), ref(strata.kernel.debug.types.LedgerUnit)), F1)]), lit(str(" }"))]).

def $types.Result(A, E) :: arrow(arrow(A, [], str), [], arrow(arrow(E, [], str), [], arrow(adt(strata.types.Result, [A, E]), [], str))).
$types.Result(DA, DE, Ok(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Ok(")), app(DA, F1)]), lit(str(")"))]).
$types.Result(DA, DE, Err(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Err(")), app(DE, F1)]), lit(str(")"))]).

def $types.RetentionRule :: arrow(adt(strata.types.RetentionRule, []), [], str).
$types.RetentionRule(RetentionRule(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RetentionRule { ")), lit(str("days: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(", from: "))]), app(ref(strata.kernel.debug.types.RetentionStart), F2)]), lit(str(" }"))]).

def $types.RetentionStart :: arrow(adt(strata.types.RetentionStart, []), [], str).
$types.RetentionStart(Created()) := lit(str("Created")).
$types.RetentionStart(LastChanged()) := lit(str("LastChanged")).
$types.RetentionStart(Field(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Field { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(" }"))]).

def $types.RoleAssignment :: arrow(adt(strata.types.RoleAssignment, []), [], str).
$types.RoleAssignment(RoleAssignment(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RoleAssignment { ")), lit(str("role: "))]), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(", principal: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F2)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F3)]), lit(str(" }"))]).

def $types.RoleDef :: arrow(adt(strata.types.RoleDef, []), [], str).
$types.RoleDef(RoleDef(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RoleDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.RoleId :: arrow(adt(strata.types.RoleId, []), [], str).
$types.RoleId(RoleId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RoleId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.RollbackClass :: arrow(adt(strata.types.RollbackClass, []), [], str).
$types.RollbackClass(RollbackSafe()) := lit(str("RollbackSafe")).
$types.RollbackClass(RollForwardOnly()) := lit(str("RollForwardOnly")).

def $types.RouteMatch :: arrow(adt(strata.types.RouteMatch, []), [], str).
$types.RouteMatch(RouteMatch(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RouteMatch { ")), lit(str("view: "))]), app(ref(strata.kernel.debug.types.ViewDef), F1)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.RoutePick :: arrow(adt(strata.types.RoutePick, []), [], str).
$types.RoutePick(RoutePick(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RoutePick { ")), lit(str("literal: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", found: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RouteMatch, [])]), ref(strata.kernel.debug.types.RouteMatch)), F2)]), lit(str(" }"))]).

def $types.RouteScan :: arrow(adt(strata.types.RouteScan, []), [], str).
$types.RouteScan(RouteScan(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RouteScan { ")), lit(str("problems: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", routes: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.RouteSegment :: arrow(adt(strata.types.RouteSegment, []), [], str).
$types.RouteSegment(Literal(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Literal(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.RouteSegment(Param(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Param(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.RouteTry :: arrow(adt(strata.types.RouteTry, []), [], str).
$types.RouteTry(RouteTry(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RouteTry { ")), lit(str("at: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", ok: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", literal: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F4)]), lit(str(" }"))]).

def $types.RowJoin :: arrow(adt(strata.types.RowJoin, []), [], str).
$types.RowJoin(RowJoin(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RowJoin { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", aggregate: "))]), app(ref(strata.kernel.debug.types.AggregateId), F2)]), lit(str(", key: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", args: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.ArgSource, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.ArgSource, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.ArgSource))), F4)]), lit(str(" }"))]).

def $types.RowMark :: arrow(adt(strata.types.RowMark, []), [], str).
$types.RowMark(RowMark(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RowMark { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", aggregate: "))]), app(ref(strata.kernel.debug.types.AggregateId), F2)]), lit(str(", key: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", args: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.ArgSource, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.ArgSource, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.ArgSource))), F4)]), lit(str(" }"))]).

def $types.RuleReach :: arrow(adt(strata.types.RuleReach, []), [], str).
$types.RuleReach(RuleReach(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RuleReach { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantState), F1)]), lit(str(", coverage: "))]), app(ref(strata.kernel.debug.types.Coverage), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.types.Subject), F3)]), lit(str(" }"))]).

def $types.RunAs :: arrow(adt(strata.types.RunAs, []), [], str).
$types.RunAs(RunAs(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RunAs { ")), lit(str("roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F1)]), lit(str(" }"))]).

def $types.RunId :: arrow(adt(strata.types.RunId, []), [], str).
$types.RunId(RunId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RunId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.RunState :: arrow(adt(strata.types.RunState, []), [], str).
$types.RunState(Running()) := lit(str("Running")).
$types.RunState(Completed()) := lit(str("Completed")).
$types.RunState(Failed()) := lit(str("Failed")).
$types.RunState(Cancelled()) := lit(str("Cancelled")).
$types.RunState(Compensating()) := lit(str("Compensating")).
$types.RunState(AwaitingApproval()) := lit(str("AwaitingApproval")).
$types.RunState(Waiting()) := lit(str("Waiting")).
$types.RunState(Suspended()) := lit(str("Suspended")).

def $types.RunTrace :: arrow(adt(strata.types.RunTrace, []), [], str).
$types.RunTrace(RunTrace(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RunTrace { ")), lit(str("run: "))]), app(ref(strata.kernel.debug.types.RequestId), F1)]), lit(str(", agent: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", on_behalf_of: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(", inputs: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", operations: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).

def $types.Scenario :: arrow(adt(strata.types.Scenario, []), [], str).
$types.Scenario(Scenario(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Scenario { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", seed: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", initial: "))]), app(ref(strata.kernel.debug.types.ValueMap), F3)]), lit(str(", schedule: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ValueMap, [])]), ref(strata.kernel.debug.types.ValueMap)), F4)]), lit(str(", faults: "))]), app(ref(strata.kernel.debug.types.ValueMap), F5)]), lit(str(" }"))]).

def $types.ScheduleId :: arrow(adt(strata.types.ScheduleId, []), [], str).
$types.ScheduleId(ScheduleId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ScheduleId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.ScheduleSummary :: arrow(adt(strata.types.ScheduleSummary, []), [], str).
$types.ScheduleSummary(ScheduleSummary(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ScheduleSummary { ")), lit(str("schedule: "))]), app(ref(strata.kernel.debug.types.ScheduleId), F1)]), lit(str(", rule: "))]), app(ref(strata.kernel.debug.types.Recurrence), F2)]), lit(str(", paused: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(", next_due: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(" }"))]).

def $types.SchemaChange :: arrow(adt(strata.types.SchemaChange, []), [], str).
$types.SchemaChange(DefineObject(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineObject { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefineField(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldDef), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefineRelationship(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineRelationship { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", target: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F4)]), lit(str(", on_delete: "))]), app(ref(strata.kernel.debug.types.OnDelete), F5)]), lit(str(", required: "))]), app(ref(strata.kernel.debug.bool), F6)]), lit(str(" }"))]).
$types.SchemaChange(RemoveField(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefineConstraint(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineConstraint { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", constraint: "))]), app(ref(strata.kernel.debug.types.ConstraintDef), F2)]), lit(str(" }"))]).
$types.SchemaChange(RemoveConstraint(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveConstraint { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", constraint: "))]), app(ref(strata.kernel.debug.types.ConstraintId), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefineRole(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineRole(")), app(ref(strata.kernel.debug.types.RoleDef), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineRolePermissions(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineRolePermissions { ")), lit(str("role: "))]), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(", permissions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Permission, [])]), ref(strata.kernel.debug.types.Permission)), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefinePolicy(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefinePolicy(")), app(ref(strata.kernel.debug.types.PolicyDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemovePolicy(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemovePolicy(")), app(ref(strata.kernel.debug.types.PolicyId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineWorkflow(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineWorkflow(")), app(ref(strata.kernel.debug.types.WorkflowDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveWorkflow(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveWorkflow(")), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineQuery(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineQuery(")), app(ref(strata.kernel.debug.types.QueryDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveQuery(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveQuery(")), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineView(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineView(")), app(ref(strata.kernel.debug.types.ViewDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveView(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveView(")), app(ref(strata.kernel.debug.types.ViewId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineTrigger(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineTrigger(")), app(ref(strata.kernel.debug.types.TriggerDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveTrigger(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveTrigger(")), app(ref(strata.kernel.debug.types.TriggerId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineAutomation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineAutomation(")), app(ref(strata.kernel.debug.types.AutomationDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveAutomation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveAutomation(")), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineOperation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineOperation(")), app(ref(strata.kernel.debug.types.TenantOperationDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveOperation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveOperation(")), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineUnique(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineUnique { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", unique: "))]), app(ref(strata.kernel.debug.types.UniqueDef), F2)]), lit(str(" }"))]).
$types.SchemaChange(RemoveUnique(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveUnique { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", unique: "))]), app(ref(strata.kernel.debug.types.ConstraintId), F2)]), lit(str(" }"))]).
$types.SchemaChange(DefineSetting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineSetting(")), app(ref(strata.kernel.debug.types.SettingDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveSetting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveSetting(")), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineCapability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineCapability(")), app(ref(strata.kernel.debug.types.CapabilityDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveCapability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveCapability(")), app(ref(strata.kernel.debug.types.CapabilityName), F1)]), lit(str(")"))]).
$types.SchemaChange(DeclareLedgerUnit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DeclareLedgerUnit(")), app(ref(strata.kernel.debug.types.LedgerUnitDecl), F1)]), lit(str(")"))]).
$types.SchemaChange(DeclareLedgerPool(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DeclareLedgerPool(")), app(ref(strata.kernel.debug.types.LedgerPoolDecl), F1)]), lit(str(")"))]).
$types.SchemaChange(SetLedgerLimit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SetLedgerLimit(")), app(ref(strata.kernel.debug.types.LedgerLimit), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveLedgerDefinition(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveLedgerDefinition(")), app(ref(strata.kernel.debug.types.LedgerDefinitionRef), F1)]), lit(str(")"))]).
$types.SchemaChange(SetRetention(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetRetention { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", retention: "))]), app(ref(strata.kernel.debug.types.RetentionRule), F2)]), lit(str(" }"))]).
$types.SchemaChange(ClearRetention(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClearRetention { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(SetPublication(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetPublication { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", publication: "))]), app(ref(strata.kernel.debug.types.PublicationDef), F2)]), lit(str(" }"))]).
$types.SchemaChange(ClearPublication(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClearPublication { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(SetLanguageField(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetLanguageField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(" }"))]).
$types.SchemaChange(ClearLanguageField(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClearLanguageField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(SetTranslationGroup(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetTranslationGroup { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(" }"))]).
$types.SchemaChange(ClearTranslationGroup(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClearTranslationGroup { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(RemoveObject(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RemoveObject { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", delete_records: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(" }"))]).
$types.SchemaChange(RemoveRole(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveRole(")), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineMailTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineMailTemplate(")), app(ref(strata.kernel.debug.types.MailTemplateDecl), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveMailTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveMailTemplate(")), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineNoticeTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineNoticeTemplate(")), app(ref(strata.kernel.debug.types.NoticeTemplateDecl), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveNoticeTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveNoticeTemplate(")), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineToken(")), app(ref(strata.kernel.debug.types.TokenDecl), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveToken(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.SchemaChange(RecordProduct(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RecordProduct(")), app(ref(strata.kernel.debug.types.InstalledProduct), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveProduct(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveProduct(")), app(ref(strata.kernel.debug.types.ProductId), F1)]), lit(str(")"))]).
$types.SchemaChange(SetSearchable(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetSearchable { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(" }"))]).
$types.SchemaChange(ClearSearchable(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ClearSearchable { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(SetAppendOnly(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SetAppendOnly { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.SchemaChange(RenameField(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RenameField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", from: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", to: "))]), app(ref(strata.kernel.debug.types.FieldId), F3)]), lit(str(" }"))]).
$types.SchemaChange(MoveField(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MoveField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", via: "))]), app(ref(strata.kernel.debug.types.FieldId), F3)]), lit(str(", to_field: "))]), app(ref(strata.kernel.debug.types.FieldId), F4)]), lit(str(" }"))]).
$types.SchemaChange(RetypeField(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RetypeField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", ty: "))]), app(ref(strata.kernel.debug.types.FieldType), F3)]), lit(str(", encode: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(", decode: "))]), app(ref(strata.kernel.debug.types.Expr), F5)]), lit(str(", deprecation_ends: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F6)]), lit(str(" }"))]).
$types.SchemaChange(DefineUiElement(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineUiElement { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", element: "))]), app(ref(strata.kernel.debug.types.UiElement), F2)]), lit(str(" }"))]).
$types.SchemaChange(RemoveUiElement(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveUiElement(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineHoldRule(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineHoldRule(")), app(ref(strata.kernel.debug.types.HoldRule), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveHoldRule(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveHoldRule(")), app(ref(strata.kernel.debug.types.HoldRuleId), F1)]), lit(str(")"))]).
$types.SchemaChange(DefineSeparation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineSeparation(")), app(ref(strata.kernel.debug.types.SeparationDef), F1)]), lit(str(")"))]).
$types.SchemaChange(RemoveSeparation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveSeparation(")), app(ref(strata.kernel.debug.types.SeparationId), F1)]), lit(str(")"))]).

def $types.SchemaProblem :: arrow(adt(strata.types.SchemaProblem, []), [], str).
$types.SchemaProblem(Problem(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Problem(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SchemaStep :: arrow(adt(strata.types.SchemaStep, []), [], str).
$types.SchemaStep(SchemaStep(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SchemaStep { ")), lit(str("schema: "))]), app(ref(strata.kernel.debug.types.TenantSchema), F1)]), lit(str(", line: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.SchemaVersion :: arrow(adt(strata.types.SchemaVersion, []), [], str).
$types.SchemaVersion(SchemaVersion(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SchemaVersion(")), app(ref(strata.kernel.debug.u64), F1)]), lit(str(")"))]).

def $types.ScimUser :: arrow(adt(strata.types.ScimUser, []), [], str).
$types.ScimUser(ScimUser(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ScimUser { ")), lit(str("external_id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", email: "))]), app(ref(strata.kernel.debug.types.EmailAddress), F2)]), lit(str(", display_name: "))]), app(ref(strata.kernel.debug.types.DisplayName), F3)]), lit(str(", active: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $types.Scope :: arrow(adt(strata.types.Scope, []), [], str).
$types.Scope(Record()) := lit(str("Record")).
$types.Scope(Old()) := lit(str("Old")).
$types.Scope(New()) := lit(str("New")).

def $types.ScopeProblem :: arrow(adt(strata.types.ScopeProblem, []), [], str).
$types.ScopeProblem(ScopeProblem(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ScopeProblem { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.ScopedRole :: arrow(adt(strata.types.ScopedRole, []), [], str).
$types.ScopedRole(ScopedRole(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ScopedRole { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", role: "))]), app(ref(strata.kernel.debug.types.RoleId), F2)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F3)]), lit(str(", scope: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(" }"))]).

def $types.SearchFound :: arrow(adt(strata.types.SearchFound, []), [], str).
$types.SearchFound(SearchFound(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchFound { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", status: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", matched: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F4)]), lit(str(", fields: "))]), app(ref(strata.kernel.debug.types.ValueMap), F5)]), lit(str(" }"))]).

def $types.SearchHit :: arrow(adt(strata.types.SearchHit, []), [], str).
$types.SearchHit(SearchHit(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchHit { ")), lit(str("record: "))]), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", status: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(" }"))]).

def $types.SearchPage :: arrow(adt(strata.types.SearchPage, []), [], str).
$types.SearchPage(SearchPage(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchPage { ")), lit(str("hits: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SearchFound, [])]), ref(strata.kernel.debug.types.SearchFound)), F1)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", examined: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F4)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F5)]), lit(str(" }"))]).

def $types.SectionData :: arrow(adt(strata.types.SectionData, []), [], str).
$types.SectionData(SectionData(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SectionData { ")), lit(str("single: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", rows: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F2)]), lit(str(", included: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), ref(strata.kernel.debug.types.FieldId)), app(app(ref(strata.kernel.debug.map, [adt(strata.types.RecordId, []), adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.RecordId)), ref(strata.kernel.debug.types.Record))), F3)]), lit(str(", markdown: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F4)]), lit(str(", aggregate: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AggregateResult, [])]), ref(strata.kernel.debug.types.AggregateResult)), F5)]), lit(str(" }"))]).

def $types.SegmentCount :: arrow(adt(strata.types.SegmentCount, []), [], str).
$types.SegmentCount(SegmentCount(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentCount { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", count: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", examined: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $types.SegmentDecl :: arrow(adt(strata.types.SegmentDecl, []), [], str).
$types.SegmentDecl(SegmentDecl(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentDecl { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", subject_type: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", predicate: "))]), app(ref(strata.kernel.debug.types.Expression), F3)]), lit(str(", refresh_seconds: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F4)]), lit(str(", principal_field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F5)]), lit(str(", visible_to_members: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F6)]), lit(str(" }"))]).

def $types.SegmentDirection :: arrow(adt(strata.types.SegmentDirection, []), [], str).
$types.SegmentDirection(Entered()) := lit(str("Entered")).
$types.SegmentDirection(Exited()) := lit(str("Exited")).

def $types.SegmentId :: arrow(adt(strata.types.SegmentId, []), [], str).
$types.SegmentId(SegmentId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SegmentId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.SegmentKey :: arrow(adt(strata.types.SegmentKey, []), [], str).
$types.SegmentKey(SegmentKey(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SegmentKey(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SegmentMember :: arrow(adt(strata.types.SegmentMember, []), [], str).
$types.SegmentMember(SegmentMember(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentMember { ")), lit(str("person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(", since: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).

def $types.SegmentMembershipEvent :: arrow(adt(strata.types.SegmentMembershipEvent, []), [], str).
$types.SegmentMembershipEvent(SegmentMembershipEvent(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentMembershipEvent { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", person: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F2)]), lit(str(", direction: "))]), app(ref(strata.kernel.debug.types.SegmentDirection), F3)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.types.SegmentReason), F4)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F6)]), lit(str(", hop: "))]), app(ref(strata.kernel.debug.u64), F7)]), lit(str(" }"))]).

def $types.SegmentPreview :: arrow(adt(strata.types.SegmentPreview, []), [], str).
$types.SegmentPreview(SegmentPreview(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentPreview { ")), lit(str("matched: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(", examined: "))]), app(ref(strata.kernel.debug.u32), F2)]), lit(str(" }"))]).

def $types.SegmentReason :: arrow(adt(strata.types.SegmentReason, []), [], str).
$types.SegmentReason(Change()) := lit(str("Change")).
$types.SegmentReason(PredicateChange()) := lit(str("PredicateChange")).
$types.SegmentReason(Refresh()) := lit(str("Refresh")).
$types.SegmentReason(Erasure()) := lit(str("Erasure")).

def $types.SegmentSummary :: arrow(adt(strata.types.SegmentSummary, []), [], str).
$types.SegmentSummary(SegmentSummary(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentSummary { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", since: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).

def $types.SegmentTestResult :: arrow(adt(strata.types.SegmentTestResult, []), [], str).
$types.SegmentTestResult(SegmentTestResult(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentTestResult { ")), lit(str("member: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", reads: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.Selector :: arrow(adt(strata.types.Selector, []), [], str).
$types.Selector(Selector(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Selector { ")), lit(str("objects: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.ObjectTypeId, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId))), F1)]), lit(str(", kinds: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.EventKind, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.EventKind, [])]), ref(strata.kernel.debug.types.EventKind))), F2)]), lit(str(", segments: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.SegmentId, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.SegmentId, [])]), ref(strata.kernel.debug.types.SegmentId))), F3)]), lit(str(", units: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerUnit, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerUnit, [])]), ref(strata.kernel.debug.types.LedgerUnit))), F4)]), lit(str(", transitions: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F5)]), lit(str(" }"))]).

def $types.SendChannel :: arrow(adt(strata.types.SendChannel, []), [], str).
$types.SendChannel(Mail()) := lit(str("Mail")).
$types.SendChannel(Inbox()) := lit(str("Inbox")).
$types.SendChannel(Both()) := lit(str("Both")).

def $types.SendDigestStep :: arrow(adt(strata.types.SendDigestStep, []), [], str).
$types.SendDigestStep(SendDigestStep(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendDigestStep { ")), lit(str("category: "))]), app(ref(strata.kernel.debug.types.MessageCategoryId), F1)]), lit(str(", template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F2)]), lit(str(", since: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", until: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", recipient: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendRecipient, [])]), ref(strata.kernel.debug.types.SendRecipient)), F5)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendReference, [])]), ref(strata.kernel.debug.types.SendReference)), F6)]), lit(str(", idempotency_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(" }"))]).

def $types.SendId :: arrow(adt(strata.types.SendId, []), [], str).
$types.SendId(SendId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SendId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.SendMessageStep :: arrow(adt(strata.types.SendMessageStep, []), [], str).
$types.SendMessageStep(SendMessageStep(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendMessageStep { ")), lit(str("channel: "))]), app(ref(strata.kernel.debug.types.SendChannel), F1)]), lit(str(", template: "))]), app(ref(strata.kernel.debug.types.TemplateId), F2)]), lit(str(", recipient: "))]), app(ref(strata.kernel.debug.types.SendRecipient), F3)]), lit(str(", category: "))]), app(ref(strata.kernel.debug.types.MessageCategoryId), F4)]), lit(str(", allowance_class: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AllowanceClass, [])]), ref(strata.kernel.debug.types.AllowanceClass)), F5)]), lit(str(", topic: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.InboxTopic, [])]), ref(strata.kernel.debug.types.InboxTopic)), F6)]), lit(str(", values: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ValueMap, [])]), ref(strata.kernel.debug.types.ValueMap)), F7)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendReference, [])]), ref(strata.kernel.debug.types.SendReference)), F8)]), lit(str(", deliver: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendTime, [])]), ref(strata.kernel.debug.types.SendTime)), F9)]), lit(str(", idempotency_key: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F10)]), lit(str(" }"))]).

def $types.SendProgress :: arrow(adt(strata.types.SendProgress, []), [], str).
$types.SendProgress(SendProgress(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendProgress { ")), lit(str("send: "))]), app(ref(strata.kernel.debug.types.SendId), F1)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.SendState), F2)]), lit(str(", batches: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $types.SendRecipient :: arrow(adt(strata.types.SendRecipient, []), [], str).
$types.SendRecipient(Principal(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Principal { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F1)]), lit(str(" }"))]).
$types.SendRecipient(Address(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Address { ")), lit(str("address: "))]), app(ref(strata.kernel.debug.types.EmailAddress), F1)]), lit(str(" }"))]).
$types.SendRecipient(Segment(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Segment { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(" }"))]).

def $types.SendReference :: arrow(adt(strata.types.SendReference, []), [], str).
$types.SendReference(SendReference(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SendReference(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SendState :: arrow(adt(strata.types.SendState, []), [], str).
$types.SendState(Accepted()) := lit(str("Accepted")).
$types.SendState(Sending()) := lit(str("Sending")).
$types.SendState(Complete()) := lit(str("Complete")).

def $types.SendTime :: arrow(adt(strata.types.SendTime, []), [], str).
$types.SendTime(SendTime(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SendTime { ")), lit(str("at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F1)]), lit(str(", local_time: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LocalTime, [])]), ref(strata.kernel.debug.types.LocalTime)), F2)]), lit(str(", zone: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SendZone, [])]), ref(strata.kernel.debug.types.SendZone)), F3)]), lit(str(" }"))]).

def $types.SendZone :: arrow(adt(strata.types.SendZone, []), [], str).
$types.SendZone(Recipient()) := lit(str("Recipient")).
$types.SendZone(Tenant()) := lit(str("Tenant")).

def $types.SeparationDef :: arrow(adt(strata.types.SeparationDef, []), [], str).
$types.SeparationDef(SeparationDef(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SeparationDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SeparationId), F1)]), lit(str(", left: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F2)]), lit(str(", left_duty: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", right: "))]), app(ref(strata.kernel.debug.types.CapabilityName), F4)]), lit(str(", right_duty: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(" }"))]).

def $types.SeparationId :: arrow(adt(strata.types.SeparationId, []), [], str).
$types.SeparationId(SeparationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SeparationId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SessionId :: arrow(adt(strata.types.SessionId, []), [], str).
$types.SessionId(SessionId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SessionId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SessionState :: arrow(adt(strata.types.SessionState, []), [], str).
$types.SessionState(Anonymous()) := lit(str("Anonymous")).
$types.SessionState(Active()) := lit(str("Active")).
$types.SessionState(Expired()) := lit(str("Expired")).
$types.SessionState(Revoked()) := lit(str("Revoked")).

def $types.SessionSummary :: arrow(adt(strata.types.SessionSummary, []), [], str).
$types.SessionSummary(SessionSummary(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SessionSummary { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SessionId), F1)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(", last_seen_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(", expires_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F4)]), lit(str(", current: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(" }"))]).

def $types.SessionToken :: arrow(adt(strata.types.SessionToken, []), [], str).
$types.SessionToken(SessionToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SessionToken(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SettingAllowed :: arrow(adt(strata.types.SettingAllowed, []), [], str).
$types.SettingAllowed(Closed(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Closed { ")), lit(str("values: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(" }"))]).
$types.SettingAllowed(Range(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Range { ")), lit(str("min: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", max: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(" }"))]).
$types.SettingAllowed(Reference(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reference { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).

def $types.SettingDef :: arrow(adt(strata.types.SettingDef, []), [], str).
$types.SettingDef(SettingDef(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", r#type: "))]), app(ref(strata.kernel.debug.types.SettingType), F3)]), lit(str(", default: "))]), app(ref(strata.kernel.debug.types.Value), F4)]), lit(str(", levels: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.SettingLevel, [])]), ref(strata.kernel.debug.types.SettingLevel)), F5)]), lit(str(", locked_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SettingLevel, [])]), ref(strata.kernel.debug.types.SettingLevel)), F6)]), lit(str(", area: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ProductId, [])]), ref(strata.kernel.debug.types.ProductId)), F7)]), lit(str(", description: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F8)]), lit(str(", allowed: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SettingAllowed, [])]), ref(strata.kernel.debug.types.SettingAllowed)), F9)]), lit(str(" }"))]).

def $types.SettingEffects :: arrow(adt(strata.types.SettingEffects, []), [], str).
$types.SettingEffects(SettingEffects(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingEffects { ")), lit(str("ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F2)]), lit(str(" }"))]).

def $types.SettingEffectsAcc :: arrow(adt(strata.types.SettingEffectsAcc, []), [], str).
$types.SettingEffectsAcc(SettingEffectsAcc(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingEffectsAcc { ")), lit(str("ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.EventBody, [])]), ref(strata.kernel.debug.types.EventBody)), F2)]), lit(str(", revisions: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.SettingId, []), u64]), ref(strata.kernel.debug.types.SettingId)), ref(strata.kernel.debug.u64)), F3)]), lit(str(", types: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.SettingId, []), str]), ref(strata.kernel.debug.types.SettingId)), ref(strata.kernel.debug.str)), F4)]), lit(str(", emptied: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SettingId, [])]), ref(strata.kernel.debug.types.SettingId)), F5)]), lit(str(", problem: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(" }"))]).

def $types.SettingEntry :: arrow(adt(strata.types.SettingEntry, []), [], str).
$types.SettingEntry(SettingEntry(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingEntry { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", description: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", area: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ProductId, [])]), ref(strata.kernel.debug.types.ProductId)), F4)]), lit(str(", r#type: "))]), app(ref(strata.kernel.debug.types.SettingType), F5)]), lit(str(", allowed: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SettingAllowed, [])]), ref(strata.kernel.debug.types.SettingAllowed)), F6)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F7)]), lit(str(", source: "))]), app(ref(strata.kernel.debug.types.SettingSource), F8)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F9)]), lit(str(", locked: "))]), app(ref(strata.kernel.debug.bool), F10)]), lit(str(", writable_levels: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SettingLevel, [])]), ref(strata.kernel.debug.types.SettingLevel)), F11)]), lit(str(", tenant_revision: "))]), app(ref(strata.kernel.debug.u64), F12)]), lit(str(", person_revision: "))]), app(ref(strata.kernel.debug.u64), F13)]), lit(str(" }"))]).

def $types.SettingFound :: arrow(adt(strata.types.SettingFound, []), [], str).
$types.SettingFound(SettingFound(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingFound { ")), lit(str("source: "))]), app(ref(strata.kernel.debug.types.SettingSource), F1)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F2)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F3)]), lit(str(" }"))]).

def $types.SettingId :: arrow(adt(strata.types.SettingId, []), [], str).
$types.SettingId(SettingId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SettingId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SettingLevel :: arrow(adt(strata.types.SettingLevel, []), [], str).
$types.SettingLevel(Platform()) := lit(str("Platform")).
$types.SettingLevel(Tenant()) := lit(str("Tenant")).
$types.SettingLevel(Team()) := lit(str("Team")).
$types.SettingLevel(Person()) := lit(str("Person")).

def $types.SettingOverride :: arrow(adt(strata.types.SettingOverride, []), [], str).
$types.SettingOverride(SettingOverride(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingOverride { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.SettingLevel), F2)]), lit(str(", subject: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F4)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", set_by: "))]), app(ref(strata.kernel.debug.types.PrincipalId), F6)]), lit(str(", set_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F7)]), lit(str(" }"))]).

def $types.SettingProblem :: arrow(adt(strata.types.SettingProblem, []), [], str).
$types.SettingProblem(SettingProblem(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingProblem { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.SettingResolution :: arrow(adt(strata.types.SettingResolution, []), [], str).
$types.SettingResolution(SettingResolution(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingResolution { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F2)]), lit(str(", source: "))]), app(ref(strata.kernel.debug.types.SettingSource), F3)]), lit(str(", team: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TeamId, [])]), ref(strata.kernel.debug.types.TeamId)), F4)]), lit(str(", platform_revision: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", tenant_revision: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(" }"))]).

def $types.SettingSource :: arrow(adt(strata.types.SettingSource, []), [], str).
$types.SettingSource(Default()) := lit(str("Default")).
$types.SettingSource(Platform()) := lit(str("Platform")).
$types.SettingSource(Tenant()) := lit(str("Tenant")).
$types.SettingSource(Team()) := lit(str("Team")).
$types.SettingSource(Person()) := lit(str("Person")).

def $types.SettingType :: arrow(adt(strata.types.SettingType, []), [], str).
$types.SettingType(SettingType(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SettingType(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.SettingValues :: arrow(adt(strata.types.SettingValues, []), [], str).
$types.SettingValues(SettingValues(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingValues { ")), lit(str("overrides: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.SettingOverride, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.SettingOverride)), F1)]), lit(str(", revisions: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.SettingId, []), u64]), ref(strata.kernel.debug.types.SettingId)), ref(strata.kernel.debug.u64)), F2)]), lit(str(" }"))]).

def $types.Shape :: arrow(adt(strata.types.Shape, []), [], str).
$types.Shape(Bool()) := lit(str("Bool")).
$types.Shape(Int()) := lit(str("Int")).
$types.Shape(Str()) := lit(str("Str")).
$types.Shape(Time()) := lit(str("Time")).
$types.Shape(Ref()) := lit(str("Ref")).
$types.Shape(List()) := lit(str("List")).
$types.Shape(Any()) := lit(str("Any")).

def $types.SignalKind :: arrow(adt(strata.types.SignalKind, []), [], str).
$types.SignalKind(Log()) := lit(str("Log")).
$types.SignalKind(Span()) := lit(str("Span")).
$types.SignalKind(Metric()) := lit(str("Metric")).

def $types.SigninMode :: arrow(adt(strata.types.SigninMode, []), [], str).
$types.SigninMode(TenantHost()) := lit(str("TenantHost")).
$types.SigninMode(PlatformDomain()) := lit(str("PlatformDomain")).

def $types.SnapshotInfo :: arrow(adt(strata.types.SnapshotInfo, []), [], str).
$types.SnapshotInfo(SnapshotInfo(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SnapshotInfo { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F4)]), lit(str(", hash: "))]), app(ref(strata.kernel.debug.types.Hash), F5)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F6)]), lit(str(" }"))]).

def $types.SplitScan :: arrow(adt(strata.types.SplitScan, []), [], str).
$types.SplitScan(SplitScan(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SplitScan { ")), lit(str("before: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", after: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", held: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", seen: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $types.State :: arrow(adt(strata.types.State, []), [], str).
$types.State(State(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("State { ")), lit(str("tenant_id: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", tenant: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TenantState, [])]), ref(strata.kernel.debug.types.TenantState)), F2)]), lit(str(", coverage: "))]), app(ref(strata.kernel.debug.types.Coverage), F3)]), lit(str(" }"))]).

def $types.StateDelta :: arrow(adt(strata.types.StateDelta, []), [], str).
$types.StateDelta(StateDelta(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("StateDelta { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", base_revision: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateRevision, [])]), ref(strata.kernel.debug.types.StateRevision)), F2)]), lit(str(", new_revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", next_record: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", ops: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DeltaOp, [])]), ref(strata.kernel.debug.types.DeltaOp)), F6)]), lit(str(" }"))]).

def $types.StateNeed :: arrow(adt(strata.types.StateNeed, []), [], str).
$types.StateNeed(Record(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Record { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(" }"))]).
$types.StateNeed(ByField(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ByField { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F3)]), lit(str(" }"))]).
$types.StateNeed(AllOf(F1)) := prim(strAppend, [prim(strAppend, [lit(str("AllOf(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(")"))]).
$types.StateNeed(PageOf(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PageOf { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F2)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).
$types.StateNeed(ByFields(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ByFields { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(" }"))]).
$types.StateNeed(Ledger(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Ledger(")), app(ref(strata.kernel.debug.types.LedgerNeed), F1)]), lit(str(")"))]).
$types.StateNeed(IndexPage(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexPage { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", lower: "))]), app(ref(strata.kernel.debug.types.IndexBound), F3)]), lit(str(", upper: "))]), app(ref(strata.kernel.debug.types.IndexBound), F4)]), lit(str(", descending: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.IndexPosition, [])]), ref(strata.kernel.debug.types.IndexPosition)), F6)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F7)]), lit(str(" }"))]).
$types.StateNeed(PairPage(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PairPage { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F2)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Value), F3)]), lit(str(", order: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", descending: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.IndexPosition, [])]), ref(strata.kernel.debug.types.IndexPosition)), F6)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F7)]), lit(str(" }"))]).
$types.StateNeed(Summary(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Summary(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.StateRevision :: arrow(adt(strata.types.StateRevision, []), [], str).
$types.StateRevision(StateRevision(F1)) := prim(strAppend, [prim(strAppend, [lit(str("StateRevision(")), app(ref(strata.kernel.debug.u64), F1)]), lit(str(")"))]).

def $types.StepName :: arrow(adt(strata.types.StepName, []), [], str).
$types.StepName(StepName(F1)) := prim(strAppend, [prim(strAppend, [lit(str("StepName(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.StepRetry :: arrow(adt(strata.types.StepRetry, []), [], str).
$types.StepRetry(StepRetry(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("StepRetry { ")), lit(str("attempts: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(", first_delay: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.DurationMs, [])]), ref(strata.kernel.debug.types.DurationMs)), F2)]), lit(str(", max_delay: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.DurationMs, [])]), ref(strata.kernel.debug.types.DurationMs)), F3)]), lit(str(" }"))]).

def $types.StepRunState :: arrow(adt(strata.types.StepRunState, []), [], str).
$types.StepRunState(Due()) := lit(str("Due")).
$types.StepRunState(Leased()) := lit(str("Leased")).
$types.StepRunState(Waiting()) := lit(str("Waiting")).
$types.StepRunState(Completed()) := lit(str("Completed")).
$types.StepRunState(Failed()) := lit(str("Failed")).
$types.StepRunState(Compensated()) := lit(str("Compensated")).
$types.StepRunState(Cancelled()) := lit(str("Cancelled")).

def $types.StorageBackend :: arrow(adt(strata.types.StorageBackend, []), [], str).
$types.StorageBackend(Sqlite()) := lit(str("Sqlite")).
$types.StorageBackend(Postgresql()) := lit(str("Postgresql")).

def $types.StorageMigration :: arrow(adt(strata.types.StorageMigration, []), [], str).
$types.StorageMigration(StorageMigration(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("StorageMigration { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", applied_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F3)]), lit(str(" }"))]).

def $types.StoreError :: arrow(adt(strata.types.StoreError, []), [], str).
$types.StoreError(StoreError(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("StoreError { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.StoreErrorKind), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", expected: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateRevision, [])]), ref(strata.kernel.debug.types.StateRevision)), F3)]), lit(str(", found: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.StateRevision, [])]), ref(strata.kernel.debug.types.StateRevision)), F4)]), lit(str(" }"))]).

def $types.StoreErrorKind :: arrow(adt(strata.types.StoreErrorKind, []), [], str).
$types.StoreErrorKind(Conflict()) := lit(str("Conflict")).
$types.StoreErrorKind(NotFound()) := lit(str("NotFound")).
$types.StoreErrorKind(Invalid()) := lit(str("Invalid")).
$types.StoreErrorKind(Unavailable()) := lit(str("Unavailable")).
$types.StoreErrorKind(Corrupt()) := lit(str("Corrupt")).

def $types.StoreHandle :: arrow(adt(strata.types.StoreHandle, []), [], str).
$types.StoreHandle(StoreHandle(F1)) := prim(strAppend, [prim(strAppend, [lit(str("StoreHandle(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.StructuredBlocks :: arrow(adt(strata.types.StructuredBlocks, []), [], str).
$types.StructuredBlocks(StructuredBlocks(F1)) := prim(strAppend, [prim(strAppend, [lit(str("StructuredBlocks(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Subject :: arrow(adt(strata.types.Subject, []), [], str).
$types.Subject(Subject(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Subject { ")), lit(str("old: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F1)]), lit(str(", new: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F2)]), lit(str(" }"))]).

def $types.SubjectKeyState :: arrow(adt(strata.types.SubjectKeyState, []), [], str).
$types.SubjectKeyState(Live()) := lit(str("Live")).
$types.SubjectKeyState(Destroyed()) := lit(str("Destroyed")).

def $types.SubmissionId :: arrow(adt(strata.types.SubmissionId, []), [], str).
$types.SubmissionId(SubmissionId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SubmissionId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.SubprocessorId :: arrow(adt(strata.types.SubprocessorId, []), [], str).
$types.SubprocessorId(SubprocessorId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SubprocessorId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.SummaryChange :: arrow(adt(strata.types.SummaryChange, []), [], str).
$types.SummaryChange(Groups(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Groups(")), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SummaryGroup, [])]), ref(strata.kernel.debug.types.SummaryGroup)), F1)]), lit(str(")"))]).
$types.SummaryChange(Reset(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Reset { ")), lit(str("ready: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(" }"))]).
$types.SummaryChange(Drop()) := lit(str("Drop")).
$types.SummaryChange(Replace(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Replace(")), app(ref(strata.kernel.debug.types.SummaryState), F1)]), lit(str(")"))]).

def $types.SummaryCount :: arrow(adt(strata.types.SummaryCount, []), [], str).
$types.SummaryCount(SummaryCount(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SummaryCount { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(", count: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(" }"))]).

def $types.SummaryDecl :: arrow(adt(strata.types.SummaryDecl, []), [], str).
$types.SummaryDecl(SummaryDecl(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SummaryDecl { ")), lit(str("audience: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F1)]), lit(str(", fan_out: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F2)]), lit(str(" }"))]).

def $types.SummaryDelta :: arrow(adt(strata.types.SummaryDelta, []), [], str).
$types.SummaryDelta(SummaryDelta(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SummaryDelta { ")), lit(str("summary: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F2)]), lit(str(", change: "))]), app(ref(strata.kernel.debug.types.SummaryChange), F3)]), lit(str(" }"))]).

def $types.SummaryGroup :: arrow(adt(strata.types.SummaryGroup, []), [], str).
$types.SummaryGroup(SummaryGroup(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SummaryGroup { ")), lit(str("key: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(", count: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(", valued: "))]), app(ref(strata.kernel.debug.i64), F3)]), lit(str(", sum: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", values: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.SummaryCount, [])]), ref(strata.kernel.debug.types.SummaryCount)), F5)]), lit(str(" }"))]).

def $types.SummaryState :: arrow(adt(strata.types.SummaryState, []), [], str).
$types.SummaryState(SummaryState(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SummaryState { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F1)]), lit(str(", ready: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", groups: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.SummaryGroup, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.SummaryGroup)), F3)]), lit(str(" }"))]).

def $types.SuppressionReason :: arrow(adt(strata.types.SuppressionReason, []), [], str).
$types.SuppressionReason(Bounce()) := lit(str("Bounce")).
$types.SuppressionReason(Complaint()) := lit(str("Complaint")).
$types.SuppressionReason(Unsubscribe()) := lit(str("Unsubscribe")).

def $types.TeamDef :: arrow(adt(strata.types.TeamDef, []), [], str).
$types.TeamDef(TeamDef(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TeamDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", members: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F4)]), lit(str(" }"))]).

def $types.TeamId :: arrow(adt(strata.types.TeamId, []), [], str).
$types.TeamId(TeamId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TeamId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TemplateBlock :: arrow(adt(strata.types.TemplateBlock, []), [], str).
$types.TemplateBlock(Heading(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Heading { ")), lit(str("level: "))]), app(ref(strata.kernel.debug.u8), F1)]), lit(str(", inlines: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline)), F2)]), lit(str(" }"))]).
$types.TemplateBlock(Paragraph(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Paragraph { ")), lit(str("inlines: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline)), F1)]), lit(str(" }"))]).
$types.TemplateBlock(Quote(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Quote { ")), lit(str("blocks: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateBlock, [])]), ref(strata.kernel.debug.types.TemplateBlock)), F1)]), lit(str(" }"))]).
$types.TemplateBlock(List(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("List { ")), lit(str("ordered: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", items: "))]), app(app(ref(strata.kernel.debug.array, [array(adt(strata.types.TemplateInline, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline))), F2)]), lit(str(" }"))]).
$types.TemplateBlock(Code(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Code { ")), lit(str("lang: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", text: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$types.TemplateBlock(Figure(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Figure { ")), lit(str("src: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", alt: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", caption: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).
$types.TemplateBlock(Rule()) := lit(str("Rule")).

def $types.TemplateId :: arrow(adt(strata.types.TemplateId, []), [], str).
$types.TemplateId(TemplateId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TemplateId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TemplateInline :: arrow(adt(strata.types.TemplateInline, []), [], str).
$types.TemplateInline(Text(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Text { ")), lit(str("text: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.TemplateInline(Em(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Em { ")), lit(str("children: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline)), F1)]), lit(str(" }"))]).
$types.TemplateInline(Strong(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Strong { ")), lit(str("children: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline)), F1)]), lit(str(" }"))]).
$types.TemplateInline(Code(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Code { ")), lit(str("text: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.TemplateInline(Link(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Link { ")), lit(str("href: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", children: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TemplateInline, [])]), ref(strata.kernel.debug.types.TemplateInline)), F2)]), lit(str(" }"))]).
$types.TemplateInline(Token(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Token { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.TemplateInline(Value(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Value { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", value_type: "))]), app(ref(strata.kernel.debug.types.TemplateValueType), F2)]), lit(str(" }"))]).

def $types.TemplateValueType :: arrow(adt(strata.types.TemplateValueType, []), [], str).
$types.TemplateValueType(Str()) := lit(str("Str")).
$types.TemplateValueType(Int()) := lit(str("Int")).
$types.TemplateValueType(Bool()) := lit(str("Bool")).
$types.TemplateValueType(Time()) := lit(str("Time")).

def $types.TenantBundle :: arrow(adt(strata.types.TenantBundle, []), [], str).
$types.TenantBundle(TenantBundle(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantBundle { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", product: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ProductId, [])]), ref(strata.kernel.debug.types.ProductId)), F3)]), lit(str(", platform: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PlatformCompat, [])]), ref(strata.kernel.debug.types.PlatformCompat)), F4)]), lit(str(", content: "))]), app(ref(strata.kernel.debug.types.BundleSections), F5)]), lit(str(" }"))]).

def $types.TenantCatalogue :: arrow(adt(strata.types.TenantCatalogue, []), [], str).
$types.TenantCatalogue(TenantCatalogue(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantCatalogue { ")), lit(str("products: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, [])]), ref(strata.kernel.debug.types.ProductId)), ref(strata.kernel.debug.types.InstalledProduct))), F1)]), lit(str(", capabilities: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])]), ref(strata.kernel.debug.types.CapabilityName)), ref(strata.kernel.debug.types.CapabilityDef))), F2)]), lit(str(", segments: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, [])]), ref(strata.kernel.debug.types.SegmentKey)), ref(strata.kernel.debug.types.SegmentDecl))), F3)]), lit(str(", settings: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), ref(strata.kernel.debug.types.SettingId)), ref(strata.kernel.debug.types.SettingDef))), F4)]), lit(str(", ledger_units: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), ref(strata.kernel.debug.types.LedgerUnit)), ref(strata.kernel.debug.types.LedgerUnitDecl))), F5)]), lit(str(", ledger_pools: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), ref(strata.kernel.debug.types.LedgerPoolName)), ref(strata.kernel.debug.types.LedgerPoolDecl))), F6)]), lit(str(", ledger_limits: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LedgerLimit, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerLimit, [])]), ref(strata.kernel.debug.types.LedgerLimit))), F7)]), lit(str(", mail_templates: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), ref(strata.kernel.debug.types.TemplateId)), ref(strata.kernel.debug.types.MailTemplateDecl))), F8)]), lit(str(", notice_templates: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), ref(strata.kernel.debug.types.TemplateId)), ref(strata.kernel.debug.types.NoticeTemplateDecl))), F9)]), lit(str(", tokens: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.TokenDecl, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.TokenDecl, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.TokenDecl))), F10)]), lit(str(" }"))]).

def $types.TenantConfigChange :: arrow(adt(strata.types.TenantConfigChange, []), [], str).
$types.TenantConfigChange(DefineCapability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineCapability(")), app(ref(strata.kernel.debug.types.CapabilityDef), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveCapability(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveCapability(")), app(ref(strata.kernel.debug.types.CapabilityName), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DefineSegment(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DefineSegment { ")), lit(str("key: "))]), app(ref(strata.kernel.debug.types.SegmentKey), F1)]), lit(str(", segment: "))]), app(ref(strata.kernel.debug.types.SegmentDecl), F2)]), lit(str(" }"))]).
$types.TenantConfigChange(RemoveSegment(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveSegment(")), app(ref(strata.kernel.debug.types.SegmentKey), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DefineSetting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineSetting(")), app(ref(strata.kernel.debug.types.SettingDef), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveSetting(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveSetting(")), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DeclareLedgerUnit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DeclareLedgerUnit(")), app(ref(strata.kernel.debug.types.LedgerUnitDecl), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DeclareLedgerPool(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DeclareLedgerPool(")), app(ref(strata.kernel.debug.types.LedgerPoolDecl), F1)]), lit(str(")"))]).
$types.TenantConfigChange(SetLedgerLimit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("SetLedgerLimit(")), app(ref(strata.kernel.debug.types.LedgerLimit), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveLedgerLimit(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveLedgerLimit(")), app(ref(strata.kernel.debug.types.LedgerLimit), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DefineMailTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineMailTemplate(")), app(ref(strata.kernel.debug.types.MailTemplateDecl), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveMailTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveMailTemplate(")), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DefineNoticeTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineNoticeTemplate(")), app(ref(strata.kernel.debug.types.NoticeTemplateDecl), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveNoticeTemplate(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveNoticeTemplate(")), app(ref(strata.kernel.debug.types.TemplateId), F1)]), lit(str(")"))]).
$types.TenantConfigChange(DefineToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("DefineToken(")), app(ref(strata.kernel.debug.types.TokenDecl), F1)]), lit(str(")"))]).
$types.TenantConfigChange(RemoveToken(F1)) := prim(strAppend, [prim(strAppend, [lit(str("RemoveToken(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TenantDirectoryEntry :: arrow(adt(strata.types.TenantDirectoryEntry, []), [], str).
$types.TenantDirectoryEntry(TenantDirectoryEntry(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantDirectoryEntry { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.types.TenantLifecycle), F2)]), lit(str(", suspension_reason: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TenantSuspensionReason, [])]), ref(strata.kernel.debug.types.TenantSuspensionReason)), F3)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.TenantKind), F4)]), lit(str(", plan: "))]), app(ref(strata.kernel.debug.types.PlanId), F5)]), lit(str(", placement: "))]), app(ref(strata.kernel.debug.types.PlacementId), F6)]), lit(str(", region: "))]), app(ref(strata.kernel.debug.types.RegionId), F7)]), lit(str(", fetched_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F8)]), lit(str(" }"))]).

def $types.TenantFileState :: arrow(adt(strata.types.TenantFileState, []), [], str).
$types.TenantFileState(Active()) := lit(str("Active")).
$types.TenantFileState(Provisioning()) := lit(str("Provisioning")).
$types.TenantFileState(Deleting()) := lit(str("Deleting")).

def $types.TenantId :: arrow(adt(strata.types.TenantId, []), [], str).
$types.TenantId(TenantId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TenantId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TenantInvitation :: arrow(adt(strata.types.TenantInvitation, []), [], str).
$types.TenantInvitation(TenantInvitation(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantInvitation { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.InvitationId), F1)]), lit(str(", address: "))]), app(ref(strata.kernel.debug.types.EmailAddress), F2)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F3)]), lit(str(", redeemed_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F4)]), lit(str(" }"))]).

def $types.TenantKind :: arrow(adt(strata.types.TenantKind, []), [], str).
$types.TenantKind(Production()) := lit(str("Production")).
$types.TenantKind(Staging()) := lit(str("Staging")).
$types.TenantKind(Sandbox()) := lit(str("Sandbox")).
$types.TenantKind(Fork()) := lit(str("Fork")).

def $types.TenantLifecycle :: arrow(adt(strata.types.TenantLifecycle, []), [], str).
$types.TenantLifecycle(Provisioning()) := lit(str("Provisioning")).
$types.TenantLifecycle(Active()) := lit(str("Active")).
$types.TenantLifecycle(Suspended()) := lit(str("Suspended")).
$types.TenantLifecycle(Moving()) := lit(str("Moving")).
$types.TenantLifecycle(Restoring()) := lit(str("Restoring")).
$types.TenantLifecycle(Deleting()) := lit(str("Deleting")).

def $types.TenantOperationCondition :: arrow(adt(strata.types.TenantOperationCondition, []), [], str).
$types.TenantOperationCondition(TenantOperationCondition(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationCondition { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", expr: "))]), app(ref(strata.kernel.debug.types.Expr), F2)]), lit(str(", error: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $types.TenantOperationDef :: arrow(adt(strata.types.TenantOperationDef, []), [], str).
$types.TenantOperationDef(TenantOperationDef(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", inputs: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationInput, [])]), ref(strata.kernel.debug.types.TenantOperationInput)), F3)]), lit(str(", invokers: "))]), app(ref(strata.kernel.debug.types.TenantOperationInvokers), F4)]), lit(str(", subject: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.TenantOperationSubject, [])]), ref(strata.kernel.debug.types.TenantOperationSubject)), F5)]), lit(str(", conditions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationCondition, [])]), ref(strata.kernel.debug.types.TenantOperationCondition)), F6)]), lit(str(", steps: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationStep, [])]), ref(strata.kernel.debug.types.TenantOperationStep)), F7)]), lit(str(", agent_policy: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AgentPolicy, [])]), ref(strata.kernel.debug.types.AgentPolicy)), F8)]), lit(str(" }"))]).

def $types.TenantOperationId :: arrow(adt(strata.types.TenantOperationId, []), [], str).
$types.TenantOperationId(TenantOperationId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TenantOperationId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TenantOperationInput :: arrow(adt(strata.types.TenantOperationInput, []), [], str).
$types.TenantOperationInput(TenantOperationInput(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationInput { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", ty: "))]), app(ref(strata.kernel.debug.types.FieldType), F2)]), lit(str(", required: "))]), app(ref(strata.kernel.debug.bool), F3)]), lit(str(", label: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(" }"))]).

def $types.TenantOperationInvocation :: arrow(adt(strata.types.TenantOperationInvocation, []), [], str).
$types.TenantOperationInvocation(TenantOperationInvocation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationInvocation { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", inputs: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.Value, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.Value)), F2)]), lit(str(", dry_run: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F3)]), lit(str(" }"))]).

def $types.TenantOperationInvokers :: arrow(adt(strata.types.TenantOperationInvokers, []), [], str).
$types.TenantOperationInvokers(TenantOperationInvokers(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationInvokers { ")), lit(str("signed_in: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F2)]), lit(str(" }"))]).

def $types.TenantOperationLeg :: arrow(adt(strata.types.TenantOperationLeg, []), [], str).
$types.TenantOperationLeg(TenantOperationLeg(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationLeg { ")), lit(str("owner: "))]), app(ref(strata.kernel.debug.types.TenantOperationPostingOwner), F1)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F2)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(" }"))]).

def $types.TenantOperationPostingOwner :: arrow(adt(strata.types.TenantOperationPostingOwner, []), [], str).
$types.TenantOperationPostingOwner(Invoker()) := lit(str("Invoker")).
$types.TenantOperationPostingOwner(Pool(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Pool { ")), lit(str("pool: "))]), app(ref(strata.kernel.debug.types.LedgerPoolName), F1)]), lit(str(" }"))]).
$types.TenantOperationPostingOwner(Principal(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Principal { ")), lit(str("principal: "))]), app(ref(strata.kernel.debug.types.Expr), F1)]), lit(str(" }"))]).

def $types.TenantOperationResult :: arrow(adt(strata.types.TenantOperationResult, []), [], str).
$types.TenantOperationResult(TenantOperationResult(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationResult { ")), lit(str("operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F1)]), lit(str(", replayed: "))]), app(ref(strata.kernel.debug.bool), F2)]), lit(str(", created: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F3)]), lit(str(", changed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F4)]), lit(str(", deleted: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RecordId, [])]), ref(strata.kernel.debug.types.RecordId)), F5)]), lit(str(", entries: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.LedgerEntry, [])]), ref(strata.kernel.debug.types.LedgerEntry)), F6)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F7)]), lit(str(" }"))]).

def $types.TenantOperationStep :: arrow(adt(strata.types.TenantOperationStep, []), [], str).
$types.TenantOperationStep(CreateRecord(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CreateRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(" }"))]).
$types.TenantOperationStep(UpdateRecord(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UpdateRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(DeleteRecord(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeleteRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", record: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(" }"))]).
$types.TenantOperationStep(PostLedger(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedger { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", owner: "))]), app(ref(strata.kernel.debug.types.TenantOperationPostingOwner), F2)]), lit(str(", unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F3)]), lit(str(", scope: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(", amount: "))]), app(ref(strata.kernel.debug.types.Expr), F5)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F6)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F7)]), lit(str(" }"))]).
$types.TenantOperationStep(ReverseLedger(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReverseLedger { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", posting: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", reference: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(PostLedgerTransaction(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("PostLedgerTransaction { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", legs: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationLeg, [])]), ref(strata.kernel.debug.types.TenantOperationLeg)), F2)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", reference: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(ReverseLedgerTransaction(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReverseLedgerTransaction { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", transaction: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", reference: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", reason: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(FindRecord(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FindRecord { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", predicate: "))]), app(ref(strata.kernel.debug.types.Expr), F3)]), lit(str(", error: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(Branch(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Branch { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", test: "))]), app(ref(strata.kernel.debug.types.BranchTest), F2)]), lit(str(", matched: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationStep, [])]), ref(strata.kernel.debug.types.TenantOperationStep)), F3)]), lit(str(", unmatched: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantOperationStep, [])]), ref(strata.kernel.debug.types.TenantOperationStep)), F4)]), lit(str(" }"))]).
$types.TenantOperationStep(WriteSetting(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WriteSetting { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F2)]), lit(str(", level: "))]), app(ref(strata.kernel.debug.types.OperationSettingLevel), F3)]), lit(str(", value: "))]), app(ref(strata.kernel.debug.types.Expr), F4)]), lit(str(" }"))]).

def $types.TenantOperationSubject :: arrow(adt(strata.types.TenantOperationSubject, []), [], str).
$types.TenantOperationSubject(TenantOperationSubject(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantOperationSubject { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", input: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", self_action: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F3)]), lit(str(" }"))]).

def $types.TenantPermission :: arrow(adt(strata.types.TenantPermission, []), [], str).
$types.TenantPermission(TenantPermission(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantPermission { ")), lit(str("capability: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.CapabilityName, [])]), ref(strata.kernel.debug.types.CapabilityName)), F1)]), lit(str(", object: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F2)]), lit(str(", actions: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.ObjectAction, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.ObjectAction, [])]), ref(strata.kernel.debug.types.ObjectAction))), F3)]), lit(str(" }"))]).

def $types.TenantRole :: arrow(adt(strata.types.TenantRole, []), [], str).
$types.TenantRole(TenantRole(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantRole { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.RoleId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", permissions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.TenantPermission, [])]), ref(strata.kernel.debug.types.TenantPermission)), F3)]), lit(str(" }"))]).

def $types.TenantSchema :: arrow(adt(strata.types.TenantSchema, []), [], str).
$types.TenantSchema(TenantSchema(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, F25)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantSchema { ")), lit(str("version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F1)]), lit(str(", objects: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), ref(strata.kernel.debug.types.ObjectTypeDef)), F2)]), lit(str(", roles: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), ref(strata.kernel.debug.types.RoleId)), ref(strata.kernel.debug.types.RoleDef)), F3)]), lit(str(", role_permissions: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), ref(strata.kernel.debug.types.RoleId)), app(ref(strata.kernel.debug.array, [adt(strata.types.Permission, [])]), ref(strata.kernel.debug.types.Permission)))), F4)]), lit(str(", teams: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), ref(strata.kernel.debug.types.TeamId)), ref(strata.kernel.debug.types.TeamDef))), F5)]), lit(str(", invitations: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), ref(strata.kernel.debug.types.InvitationId)), ref(strata.kernel.debug.types.InvitationDef))), F6)]), lit(str(", policies: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])]), ref(strata.kernel.debug.types.PolicyId)), ref(strata.kernel.debug.types.PolicyDef)), F7)]), lit(str(", workflows: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), ref(strata.kernel.debug.types.WorkflowId)), ref(strata.kernel.debug.types.WorkflowDef)), F8)]), lit(str(", queries: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]), ref(strata.kernel.debug.types.QueryId)), ref(strata.kernel.debug.types.QueryDef)), F9)]), lit(str(", views: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])]), ref(strata.kernel.debug.types.ViewId)), ref(strata.kernel.debug.types.ViewDef)), F10)]), lit(str(", triggers: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, [])]), ref(strata.kernel.debug.types.TriggerId)), ref(strata.kernel.debug.types.TriggerDef))), F11)]), lit(str(", automations: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])]), ref(strata.kernel.debug.types.WorkflowId)), ref(strata.kernel.debug.types.AutomationDef))), F12)]), lit(str(", operations: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), ref(strata.kernel.debug.types.TenantOperationId)), ref(strata.kernel.debug.types.TenantOperationDef))), F13)]), lit(str(", settings: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), ref(strata.kernel.debug.types.SettingId)), ref(strata.kernel.debug.types.SettingDef))), F14)]), lit(str(", capabilities: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])]), ref(strata.kernel.debug.types.CapabilityName)), ref(strata.kernel.debug.types.CapabilityDef))), F15)]), lit(str(", ledger: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerDeclarations, [])]), ref(strata.kernel.debug.types.LedgerDeclarations)), F16)]), lit(str(", mail_templates: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), ref(strata.kernel.debug.types.TemplateId)), ref(strata.kernel.debug.types.MailTemplateDecl))), F17)]), lit(str(", notice_templates: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), ref(strata.kernel.debug.types.TemplateId)), ref(strata.kernel.debug.types.NoticeTemplateDecl))), F18)]), lit(str(", tokens: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.TokenDecl, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.TokenDecl, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.TokenDecl))), F19)]), lit(str(", products: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, [])]), ref(strata.kernel.debug.types.ProductId)), ref(strata.kernel.debug.types.InstalledProduct))), F20)]), lit(str(", ui: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.UiElement, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.UiElement, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.UiElement))), F21)]), lit(str(", scoped_roles: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.ScopedRole, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.ScopedRole, [])]), ref(strata.kernel.debug.types.ScopedRole))), F22)]), lit(str(", hold_rules: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), ref(strata.kernel.debug.types.HoldRuleId)), ref(strata.kernel.debug.types.HoldRule))), F23)]), lit(str(", holds: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, [])]), ref(strata.kernel.debug.types.HeldOperationId)), ref(strata.kernel.debug.types.HeldOperation))), F24)]), lit(str(", separations: "))]), app(app(ref(strata.kernel.debug.option, [map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, []))]), app(app(ref(strata.kernel.debug.map, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), ref(strata.kernel.debug.types.SeparationId)), ref(strata.kernel.debug.types.SeparationDef))), F25)]), lit(str(" }"))]).

def $types.TenantSettings :: arrow(adt(strata.types.TenantSettings, []), [], str).
$types.TenantSettings(TenantSettings(F1, F2, F3, F4, F5, F6, F7, F8, F9)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantSettings { ")), lit(str("audit_retention_days: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F1)]), lit(str(", outbound_allow_list: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.Domain, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.Domain, [])]), ref(strata.kernel.debug.types.Domain))), F2)]), lit(str(", webhook_max_body_bytes: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F3)]), lit(str(", files: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FileLimits, [])]), ref(strata.kernel.debug.types.FileLimits)), F4)]), lit(str(", default_language: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LanguageTag, [])]), ref(strata.kernel.debug.types.LanguageTag)), F5)]), lit(str(", fallback_languages: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.LanguageTag, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.LanguageTag, [])]), ref(strata.kernel.debug.types.LanguageTag))), F6)]), lit(str(", forbid_platform_access: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F7)]), lit(str(", breach_notice_hours: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F8)]), lit(str(", retention_default_days: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F9)]), lit(str(" }"))]).

def $types.TenantState :: arrow(adt(strata.types.TenantState, []), [], str).
$types.TenantState(TenantState(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantState { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", next_record: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", schema: "))]), app(ref(strata.kernel.debug.types.TenantSchema), F6)]), lit(str(", members: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), ref(strata.kernel.debug.types.PrincipalId)), app(ref(strata.kernel.debug.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId))), F7)]), lit(str(", records: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), ref(strata.kernel.debug.types.ObjectTypeId)), app(app(ref(strata.kernel.debug.map, [adt(strata.types.RecordId, []), adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.RecordId)), ref(strata.kernel.debug.types.Record))), F8)]), lit(str(", setting_values: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.SettingValues, [])]), ref(strata.kernel.debug.types.SettingValues)), F9)]), lit(str(", ledger: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.LedgerState, [])]), ref(strata.kernel.debug.types.LedgerState)), F10)]), lit(str(", summaries: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.SummaryState, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.SummaryState, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.SummaryState))), F11)]), lit(str(" }"))]).

def $types.TenantSummary :: arrow(adt(strata.types.TenantSummary, []), [], str).
$types.TenantSummary(TenantSummary(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantSummary { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", records: "))]), app(ref(strata.kernel.debug.u64), F6)]), lit(str(" }"))]).

def $types.TenantSuspensionReason :: arrow(adt(strata.types.TenantSuspensionReason, []), [], str).
$types.TenantSuspensionReason(PaymentOverdue()) := lit(str("PaymentOverdue")).
$types.TenantSuspensionReason(TrialEnded()) := lit(str("TrialEnded")).
$types.TenantSuspensionReason(OwnerRequest()) := lit(str("OwnerRequest")).
$types.TenantSuspensionReason(Abuse()) := lit(str("Abuse")).
$types.TenantSuspensionReason(LegalOrder()) := lit(str("LegalOrder")).
$types.TenantSuspensionReason(SecurityIncident()) := lit(str("SecurityIncident")).

def $types.TenantTeam :: arrow(adt(strata.types.TenantTeam, []), [], str).
$types.TenantTeam(TenantTeam(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TenantTeam { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TeamId), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", members: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F3)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F4)]), lit(str(" }"))]).

def $types.Text :: arrow(adt(strata.types.Text, []), [], str).
$types.Text(Text(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Text(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TimeBucket :: arrow(adt(strata.types.TimeBucket, []), [], str).
$types.TimeBucket(TimeBucket(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TimeBucket { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.TimeBucketUnit), F1)]), lit(str(", offset_minutes: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F2)]), lit(str(", week_start: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F3)]), lit(str(" }"))]).

def $types.TimeBucketUnit :: arrow(adt(strata.types.TimeBucketUnit, []), [], str).
$types.TimeBucketUnit(Day()) := lit(str("Day")).
$types.TimeBucketUnit(Week()) := lit(str("Week")).
$types.TimeBucketUnit(Month()) := lit(str("Month")).

def $types.TimeZone :: arrow(adt(strata.types.TimeZone, []), [], str).
$types.TimeZone(TimeZone(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TimeZone(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.Timestamp :: arrow(adt(strata.types.Timestamp, []), [], str).
$types.Timestamp(Timestamp(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Timestamp(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).

def $types.TokenDecl :: arrow(adt(strata.types.TokenDecl, []), [], str).
$types.TokenDecl(TokenDecl(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TokenDecl { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", expression: "))]), app(ref(strata.kernel.debug.types.Expression), F2)]), lit(str(", fallback: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.Trace :: arrow(adt(strata.types.Trace, []), [], str).
$types.Trace(Trace(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Trace { ")), lit(str("kernel_version: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", scenario: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", seed: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", final_hash: "))]), app(ref(strata.kernel.debug.types.Hash), F4)]), lit(str(", steps: "))]), app(ref(strata.kernel.debug.u64), F5)]), lit(str(", hash: "))]), app(ref(strata.kernel.debug.types.Hash), F6)]), lit(str(" }"))]).

def $types.TransitionResult :: arrow(adt(strata.types.TransitionResult, []), [], str).
$types.TransitionResult(TransitionResult(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TransitionResult { ")), lit(str("delta: "))]), app(ref(strata.kernel.debug.types.StateDelta), F1)]), lit(str(", events: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.DomainEvent, [])]), ref(strata.kernel.debug.types.DomainEvent)), F2)]), lit(str(", effects: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Effect, [])]), ref(strata.kernel.debug.types.Effect)), F3)]), lit(str(", evidence: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F4)]), lit(str(", output: "))]), app(ref(strata.kernel.debug.types.Output), F5)]), lit(str(" }"))]).

def $types.TreeDef :: arrow(adt(strata.types.TreeDef, []), [], str).
$types.TreeDef(TreeDef(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TreeDef { ")), lit(str("via: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", root: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", max_depth: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $types.TriggerDef :: arrow(adt(strata.types.TriggerDef, []), [], str).
$types.TriggerDef(TriggerDef(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TriggerDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.TriggerId), F1)]), lit(str(", on: "))]), app(ref(strata.kernel.debug.types.TriggerEvent), F2)]), lit(str(", condition: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F3)]), lit(str(", automation: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F4)]), lit(str(", paused: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F5)]), lit(str(", defined_by: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.PrincipalId, [])]), ref(strata.kernel.debug.types.PrincipalId)), F6)]), lit(str(", defined_at: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Timestamp, [])]), ref(strata.kernel.debug.types.Timestamp)), F7)]), lit(str(" }"))]).

def $types.TriggerEvent :: arrow(adt(strata.types.TriggerEvent, []), [], str).
$types.TriggerEvent(RecordCreated(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordCreated { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(RecordUpdated(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordUpdated { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", transition: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).
$types.TriggerEvent(RecordDeleted(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("RecordDeleted { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(SegmentEntered(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentEntered { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(SegmentExited(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SegmentExited { ")), lit(str("segment: "))]), app(ref(strata.kernel.debug.types.SegmentId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(LedgerPosted(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LedgerPosted { ")), lit(str("unit: "))]), app(ref(strata.kernel.debug.types.LedgerUnit), F1)]), lit(str(" }"))]).
$types.TriggerEvent(SettingChanged(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SettingChanged { ")), lit(str("setting: "))]), app(ref(strata.kernel.debug.types.SettingId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(ScheduleDue(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ScheduleDue { ")), lit(str("schedule: "))]), app(ref(strata.kernel.debug.types.ScheduleId), F1)]), lit(str(" }"))]).
$types.TriggerEvent(InboundWebhook(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("InboundWebhook { ")), lit(str("endpoint: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$types.TriggerEvent(DeclaredEvent(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DeclaredEvent { ")), lit(str("kind: "))]), app(ref(strata.kernel.debug.types.EventKind), F1)]), lit(str(" }"))]).

def $types.TriggerId :: arrow(adt(strata.types.TriggerId, []), [], str).
$types.TriggerId(TriggerId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TriggerId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.TriggerScopes :: arrow(adt(strata.types.TriggerScopes, []), [], str).
$types.TriggerScopes(TriggerScopes(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TriggerScopes { ")), lit(str("record: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F1)]), lit(str(", old: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F2)]), lit(str(", new: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record)), F3)]), lit(str(" }"))]).

def $types.TriggerSuspension :: arrow(adt(strata.types.TriggerSuspension, []), [], str).
$types.TriggerSuspension(TriggerSuspension(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("TriggerSuspension { ")), lit(str("after: "))]), app(ref(strata.kernel.debug.types.TenantState), F1)]), lit(str(", result: "))]), app(ref(strata.kernel.debug.types.TransitionResult), F2)]), lit(str(" }"))]).

def $types.TurnId :: arrow(adt(strata.types.TurnId, []), [], str).
$types.TurnId(TurnId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("TurnId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.TurnState :: arrow(adt(strata.types.TurnState, []), [], str).
$types.TurnState(Streaming()) := lit(str("Streaming")).
$types.TurnState(Complete()) := lit(str("Complete")).
$types.TurnState(Interrupted()) := lit(str("Interrupted")).
$types.TurnState(Failed()) := lit(str("Failed")).

def $types.UiAction :: arrow(adt(strata.types.UiAction, []), [], str).
$types.UiAction(UiAction(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiAction { ")), lit(str("screen: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F3)]), lit(str(", form: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", row: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", arguments: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F6)]), lit(str(", confirm: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", on_success: "))]), app(ref(strata.kernel.debug.types.UiOutcome), F8)]), lit(str(", on_error: "))]), app(ref(strata.kernel.debug.types.UiErrorDisplay), F9)]), lit(str(", when_refused: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.UiWhenRefused, [])]), ref(strata.kernel.debug.types.UiWhenRefused)), F10)]), lit(str(" }"))]).

def $types.UiAuth :: arrow(adt(strata.types.UiAuth, []), [], str).
$types.UiAuth(Anyone()) := lit(str("Anyone")).
$types.UiAuth(Session()) := lit(str("Session")).

def $types.UiControl :: arrow(adt(strata.types.UiControl, []), [], str).
$types.UiControl(Text()) := lit(str("Text")).
$types.UiControl(Textarea()) := lit(str("Textarea")).
$types.UiControl(Password()) := lit(str("Password")).
$types.UiControl(Checkbox()) := lit(str("Checkbox")).
$types.UiControl(Select()) := lit(str("Select")).
$types.UiControl(Radio()) := lit(str("Radio")).
$types.UiControl(Date()) := lit(str("Date")).
$types.UiControl(Number()) := lit(str("Number")).

def $types.UiDisplayType :: arrow(adt(strata.types.UiDisplayType, []), [], str).
$types.UiDisplayType(Text()) := lit(str("Text")).
$types.UiDisplayType(RichText()) := lit(str("RichText")).
$types.UiDisplayType(Datetime()) := lit(str("Datetime")).
$types.UiDisplayType(Date()) := lit(str("Date")).
$types.UiDisplayType(Duration()) := lit(str("Duration")).
$types.UiDisplayType(Count()) := lit(str("Count")).
$types.UiDisplayType(Number()) := lit(str("Number")).
$types.UiDisplayType(Money()) := lit(str("Money")).
$types.UiDisplayType(Percent()) := lit(str("Percent")).
$types.UiDisplayType(Boolean()) := lit(str("Boolean")).
$types.UiDisplayType(Status()) := lit(str("Status")).
$types.UiDisplayType(Choice()) := lit(str("Choice")).
$types.UiDisplayType(Person()) := lit(str("Person")).
$types.UiDisplayType(Reference()) := lit(str("Reference")).
$types.UiDisplayType(References()) := lit(str("References")).
$types.UiDisplayType(Tags()) := lit(str("Tags")).
$types.UiDisplayType(Language()) := lit(str("Language")).
$types.UiDisplayType(Media()) := lit(str("Media")).
$types.UiDisplayType(Url()) := lit(str("Url")).
$types.UiDisplayType(Email()) := lit(str("Email")).
$types.UiDisplayType(Code()) := lit(str("Code")).

def $types.UiElement :: arrow(adt(strata.types.UiElement, []), [], str).
$types.UiElement(Screen(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Screen(")), app(ref(strata.kernel.debug.types.UiScreen), F1)]), lit(str(")"))]).
$types.UiElement(Form(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Form(")), app(ref(strata.kernel.debug.types.UiForm), F1)]), lit(str(")"))]).
$types.UiElement(Action(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Action(")), app(ref(strata.kernel.debug.types.UiAction), F1)]), lit(str(")"))]).
$types.UiElement(LiveBinding(F1)) := prim(strAppend, [prim(strAppend, [lit(str("LiveBinding(")), app(ref(strata.kernel.debug.types.UiLiveBinding), F1)]), lit(str(")"))]).
$types.UiElement(ErrorMessage(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ErrorMessage(")), app(ref(strata.kernel.debug.types.UiErrorMessage), F1)]), lit(str(")"))]).
$types.UiElement(Presentation(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Presentation(")), app(ref(strata.kernel.debug.types.UiPresentation), F1)]), lit(str(")"))]).

def $types.UiErrorDisplay :: arrow(adt(strata.types.UiErrorDisplay, []), [], str).
$types.UiErrorDisplay(Inline()) := lit(str("Inline")).
$types.UiErrorDisplay(Toast()) := lit(str("Toast")).

def $types.UiErrorField :: arrow(adt(strata.types.UiErrorField, []), [], str).
$types.UiErrorField(Name()) := lit(str("Name")).
$types.UiErrorField(Prefix()) := lit(str("Prefix")).

def $types.UiErrorMessage :: arrow(adt(strata.types.UiErrorMessage, []), [], str).
$types.UiErrorMessage(UiErrorMessage(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiErrorMessage { ")), lit(str("on: "))]), app(ref(strata.kernel.debug.types.UiErrorOn), F1)]), lit(str(", kinds: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", text: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", fallback: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", field: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.UiErrorField, [])]), ref(strata.kernel.debug.types.UiErrorField)), F5)]), lit(str(", applies_to: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(" }"))]).

def $types.UiErrorOn :: arrow(adt(strata.types.UiErrorOn, []), [], str).
$types.UiErrorOn(Check()) := lit(str("Check")).
$types.UiErrorOn(Error()) := lit(str("Error")).

def $types.UiField :: arrow(adt(strata.types.UiField, []), [], str).
$types.UiField(UiField(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiField { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", input: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", control: "))]), app(ref(strata.kernel.debug.types.UiControl), F4)]), lit(str(", options: "))]), app(app(ref(strata.kernel.debug.option, [array(adt(strata.types.UiOption, []))]), app(ref(strata.kernel.debug.array, [adt(strata.types.UiOption, [])]), ref(strata.kernel.debug.types.UiOption))), F5)]), lit(str(", trim: "))]), app(app(ref(strata.kernel.debug.option, [bool]), ref(strata.kernel.debug.bool)), F6)]), lit(str(" }"))]).

def $types.UiFieldDisplay :: arrow(adt(strata.types.UiFieldDisplay, []), [], str).
$types.UiFieldDisplay(UiFieldDisplay(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiFieldDisplay { ")), lit(str("display: "))]), app(ref(strata.kernel.debug.types.UiDisplayType), F1)]), lit(str(", props: "))]), app(app(ref(strata.kernel.debug.option, [map(str, str)]), app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str))), F2)]), lit(str(" }"))]).

def $types.UiForm :: arrow(adt(strata.types.UiForm, []), [], str).
$types.UiForm(UiForm(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiForm { ")), lit(str("screen: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", operation: "))]), app(ref(strata.kernel.debug.types.TenantOperationId), F2)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.UiField, [])]), ref(strata.kernel.debug.types.UiField)), F3)]), lit(str(", submit_label: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", on_success: "))]), app(ref(strata.kernel.debug.types.UiOutcome), F5)]), lit(str(", on_error: "))]), app(ref(strata.kernel.debug.types.UiErrorDisplay), F6)]), lit(str(", prefill: "))]), app(app(ref(strata.kernel.debug.option, [map(str, str)]), app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str))), F7)]), lit(str(" }"))]).

def $types.UiLiveBinding :: arrow(adt(strata.types.UiLiveBinding, []), [], str).
$types.UiLiveBinding(UiLiveBinding(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiLiveBinding { ")), lit(str("screen: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", event: "))]), app(ref(strata.kernel.debug.types.UiLiveEvent), F2)]), lit(str(", kinds: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", objects: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $types.UiLiveEvent :: arrow(adt(strata.types.UiLiveEvent, []), [], str).
$types.UiLiveEvent(Notice()) := lit(str("Notice")).
$types.UiLiveEvent(SessionEnded()) := lit(str("SessionEnded")).

def $types.UiOption :: arrow(adt(strata.types.UiOption, []), [], str).
$types.UiOption(UiOption(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiOption { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", label: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $types.UiOutcome :: arrow(adt(strata.types.UiOutcome, []), [], str).
$types.UiOutcome(UiOutcome(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiOutcome { ")), lit(str("toast: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(", navigate: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.UiPresentation :: arrow(adt(strata.types.UiPresentation, []), [], str).
$types.UiPresentation(UiPresentation(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiPresentation { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", title: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(", fields: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.UiFieldDisplay, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.UiFieldDisplay)), F3)]), lit(str(" }"))]).

def $types.UiScreen :: arrow(adt(strata.types.UiScreen, []), [], str).
$types.UiScreen(UiScreen(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UiScreen { ")), lit(str("route: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", view: "))]), app(ref(strata.kernel.debug.types.ViewId), F2)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.UiScreenKind), F4)]), lit(str(", auth: "))]), app(ref(strata.kernel.debug.types.UiAuth), F5)]), lit(str(", query: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(" }"))]).

def $types.UiScreenKind :: arrow(adt(strata.types.UiScreenKind, []), [], str).
$types.UiScreenKind(List()) := lit(str("List")).
$types.UiScreenKind(Detail()) := lit(str("Detail")).
$types.UiScreenKind(Editor()) := lit(str("Editor")).
$types.UiScreenKind(Settings()) := lit(str("Settings")).

def $types.UiWhenRefused :: arrow(adt(strata.types.UiWhenRefused, []), [], str).
$types.UiWhenRefused(Hide()) := lit(str("Hide")).
$types.UiWhenRefused(Disable()) := lit(str("Disable")).

def $types.UniqueDef :: arrow(adt(strata.types.UniqueDef, []), [], str).
$types.UniqueDef(UniqueDef(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UniqueDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ConstraintId), F1)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F2)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $types.Url :: arrow(adt(strata.types.Url, []), [], str).
$types.Url(Url(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Url(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.UsageCount :: arrow(adt(strata.types.UsageCount, []), [], str).
$types.UsageCount(UsageCount(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("UsageCount { ")), lit(str("quantity: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", count: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $types.ValidationFailure :: arrow(adt(strata.types.ValidationFailure, []), [], str).
$types.ValidationFailure(ValidationFailure(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ValidationFailure { ")), lit(str("check: "))]), app(ref(strata.kernel.debug.types.Check), F1)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F2)]), lit(str(" }"))]).

def $types.ValidationOutcome :: arrow(adt(strata.types.ValidationOutcome, []), [], str).
$types.ValidationOutcome(ValidationOutcome(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ValidationOutcome { ")), lit(str("passed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F1)]), lit(str(", failed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.ValidationFailure, [])]), ref(strata.kernel.debug.types.ValidationFailure)), F2)]), lit(str(" }"))]).

def $types.Value :: arrow(adt(strata.types.Value, []), [], str).
$types.Value(Null()) := lit(str("Null")).
$types.Value(Bool(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Bool(")), app(ref(strata.kernel.debug.bool), F1)]), lit(str(")"))]).
$types.Value(Int(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Int(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).
$types.Value(Str(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Str(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$types.Value(Time(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Time(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).
$types.Value(Ref(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Ref(")), app(ref(strata.kernel.debug.types.RecordId), F1)]), lit(str(")"))]).
$types.Value(List(F1)) := prim(strAppend, [prim(strAppend, [lit(str("List(")), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Value, [])]), ref(strata.kernel.debug.types.Value)), F1)]), lit(str(")"))]).

def $types.ValueMap :: arrow(adt(strata.types.ValueMap, []), [], str).
$types.ValueMap(ValueMap(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ValueMap(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ViewData :: arrow(adt(strata.types.ViewData, []), [], str).
$types.ViewData(ViewData(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewData { ")), lit(str("view: "))]), app(ref(strata.kernel.debug.types.ViewId), F1)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", params: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F3)]), lit(str(", sections: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.SectionData, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.SectionData)), F4)]), lit(str(", people: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.PersonEntry, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.PersonEntry, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.PersonEntry))), F5)]), lit(str(", depends_on: "))]), app(app(ref(strata.kernel.debug.set, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F6)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F7)]), lit(str(", schema_version: "))]), app(ref(strata.kernel.debug.types.SchemaVersion), F8)]), lit(str(" }"))]).

def $types.ViewDef :: arrow(adt(strata.types.ViewDef, []), [], str).
$types.ViewDef(ViewDef(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.ViewId), F1)]), lit(str(", route: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", title: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", sections: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.ViewSection, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.ViewSection)), F4)]), lit(str(" }"))]).

def $types.ViewId :: arrow(adt(strata.types.ViewId, []), [], str).
$types.ViewId(ViewId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("ViewId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.ViewProgress :: arrow(adt(strata.types.ViewProgress, []), [], str).
$types.ViewProgress(ViewProgress(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewProgress { ")), lit(str("done: "))]), app(app(app(ref(strata.kernel.debug.map, [str, option(adt(strata.types.Record, []))]), ref(strata.kernel.debug.str)), app(ref(strata.kernel.debug.option, [adt(strata.types.Record, [])]), ref(strata.kernel.debug.types.Record))), F1)]), lit(str(", sections: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.SectionData, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.SectionData)), F2)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F3)]), lit(str(" }"))]).

def $types.ViewSection :: arrow(adt(strata.types.ViewSection, []), [], str).
$types.ViewSection(ViewSection(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewSection { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.types.QueryId), F1)]), lit(str(", args: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.ArgSource, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.ArgSource)), F2)]), lit(str(", include: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F3)]), lit(str(", markdown: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.FieldId, [])]), ref(strata.kernel.debug.types.FieldId)), F4)]), lit(str(", single: "))]), app(ref(strata.kernel.debug.bool), F5)]), lit(str(", aggregate: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.AggregateId, [])]), ref(strata.kernel.debug.types.AggregateId)), F6)]), lit(str(", marks: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.RowMark, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.RowMark, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.RowMark))), F7)]), lit(str(", joins: "))]), app(app(ref(strata.kernel.debug.option, [map(str, adt(strata.types.RowJoin, []))]), app(app(ref(strata.kernel.debug.map, [str, adt(strata.types.RowJoin, [])]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.types.RowJoin))), F8)]), lit(str(" }"))]).

def $types.ViewTheme :: arrow(adt(strata.types.ViewTheme, []), [], str).
$types.ViewTheme(ViewTheme(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewTheme { ")), lit(str("accent: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", paper: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", theme: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(" }"))]).

def $types.Violation :: arrow(adt(strata.types.Violation, []), [], str).
$types.Violation(Violation(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Violation { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.types.RecordId), F2)]), lit(str(", check: "))]), app(ref(strata.kernel.debug.types.Check), F3)]), lit(str(", kind: "))]), app(ref(strata.kernel.debug.types.ErrorKind), F4)]), lit(str(" }"))]).

def $types.VisitorId :: arrow(adt(strata.types.VisitorId, []), [], str).
$types.VisitorId(VisitorId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("VisitorId(")), app(ref(strata.kernel.debug.types.Uuid), F1)]), lit(str(")"))]).

def $types.WakeEntry :: arrow(adt(strata.types.WakeEntry, []), [], str).
$types.WakeEntry(WakeEntry(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WakeEntry { ")), lit(str("tenant: "))]), app(ref(strata.kernel.debug.types.TenantId), F1)]), lit(str(", due_at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F2)]), lit(str(" }"))]).

def $types.WebhookDelivery :: arrow(adt(strata.types.WebhookDelivery, []), [], str).
$types.WebhookDelivery(WebhookDelivery(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WebhookDelivery { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", endpoint: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", subscription: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", status: "))]), app(ref(strata.kernel.debug.u16), F4)]), lit(str(", attempts: "))]), app(ref(strata.kernel.debug.u32), F5)]), lit(str(", at: "))]), app(ref(strata.kernel.debug.types.Timestamp), F6)]), lit(str(", state: "))]), app(ref(strata.kernel.debug.str), F7)]), lit(str(", outcome: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F8)]), lit(str(" }"))]).

def $types.WorkflowDef :: arrow(adt(strata.types.WorkflowDef, []), [], str).
$types.WorkflowDef(WorkflowDef(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WorkflowDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.types.WorkflowId), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.types.FieldId), F3)]), lit(str(", initial: "))]), app(app(ref(strata.kernel.debug.set, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", transitions: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.WorkflowTransition, [])]), ref(strata.kernel.debug.types.WorkflowTransition)), F5)]), lit(str(" }"))]).

def $types.WorkflowId :: arrow(adt(strata.types.WorkflowId, []), [], str).
$types.WorkflowId(WorkflowId(F1)) := prim(strAppend, [prim(strAppend, [lit(str("WorkflowId(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.WorkflowOutcome :: arrow(adt(strata.types.WorkflowOutcome, []), [], str).
$types.WorkflowOutcome(WorkflowOutcome(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WorkflowOutcome { ")), lit(str("draft: "))]), app(ref(strata.kernel.debug.types.Draft), F1)]), lit(str(", candidate: "))]), app(ref(strata.kernel.debug.types.Record), F2)]), lit(str(" }"))]).

def $types.WorkflowSearch :: arrow(adt(strata.types.WorkflowSearch, []), [], str).
$types.WorkflowSearch(WorkflowSearch(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WorkflowSearch { ")), lit(str("fired: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.WorkflowTransition, [])]), ref(strata.kernel.debug.types.WorkflowTransition)), F1)]), lit(str(", refused: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $types.WorkflowState :: arrow(adt(strata.types.WorkflowState, []), [], str).
$types.WorkflowState(WorkflowState(F1)) := prim(strAppend, [prim(strAppend, [lit(str("WorkflowState(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $types.WorkflowTransition :: arrow(adt(strata.types.WorkflowTransition, []), [], str).
$types.WorkflowTransition(WorkflowTransition(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("WorkflowTransition { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", from: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", to: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", guard: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.Expr)), F4)]), lit(str(", set: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.types.FieldId, []), adt(strata.types.Expr, [])]), ref(strata.kernel.debug.types.FieldId)), ref(strata.kernel.debug.types.Expr)), F5)]), lit(str(" }"))]).

