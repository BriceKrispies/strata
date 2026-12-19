module strata.kernel.activation.

def $activated :: arrow(adt(strata.types.AutomationDef, []), [], adt(strata.types.AutomationDef, [])).
$activated(Def) := case(Def, [[I, L, Ra, Rk, St, Sp, Db, Da, Sf, _] => con(strata.types.AutomationDef, [], 'AutomationDef', [I, L, Ra, Rk, St, Sp, Db, Da, Sf, con(std.Option, [adt(strata.types.AutomationState, [])], 'Some', [con(strata.types.AutomationState, [], 'Active', [])])])]).
note $activated :: doc("rust crates/kernel/src/activation.rs:42-47 activation::activated -- The automation as activation defines it: the same definition with the state active.").

def $inactive_detail :: arrow(adt(strata.types.AutomationDef, []), [], str).
$inactive_detail(Def) := case(Def, [[IdW, _, _, _, _, _, _, _, _, _] => (IdS is case(IdW, [[S] => S]), prim(strAppend, [lit(str("automation ")), prim(strAppend, [IdS, prim(strAppend, [lit(str(" is ")), prim(strAppend, [case(app(ref(strata.kernel.activation.state_of), Def), [[] => lit(str("draft")), [] => lit(str("active")), [] => lit(str("suspended"))]), lit(str(", not active"))])])])]))]).
note $inactive_detail :: doc("rust crates/kernel/src/activation.rs:33-39 activation::inactive_detail -- Why a draft or suspended automation starts no run, for a declined record or a refusal.").

def $is_active :: arrow(adt(strata.types.AutomationDef, []), [], bool).
$is_active(Def) := app(app(eq(adt(strata.types.AutomationState, [])), app(ref(strata.kernel.activation.state_of), Def)), con(strata.types.AutomationState, [], 'Active', [])).
note $is_active :: doc("rust crates/kernel/src/activation.rs:28-30 activation::is_active -- Whether the automation may start runs.").

def $state_of :: arrow(adt(strata.types.AutomationDef, []), [], adt(strata.types.AutomationState, [])).
$state_of(Def) := case(Def, [[_, _, _, _, _, _, _, _, Susp, St] => case(Susp, [[] => case(St, [[] => con(strata.types.AutomationState, [], 'Active', []), [S] => S]), [_] => con(strata.types.AutomationState, [], 'Suspended', [])])]).
note $state_of :: doc("rust crates/kernel/src/activation.rs:20-25 activation::state_of -- The state of an automation: suspended when it has lost its definer's authority, else the state it was defined with, active when it names none.").

