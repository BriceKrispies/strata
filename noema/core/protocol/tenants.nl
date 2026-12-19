module strata.protocol.tenants.

type $DevAccount :: DevAccount(login: str, password: str, principal: str, display_name: str, email: option(str)).
note $DevAccount :: doc("rust crates/protocol/src/tenants.rs:24 tenants::DevAccount -- A development login. Never part of the tenant's own data.").
type $LoadedTenant :: LoadedTenant(bundle: adt(strata.substrate.bundle.Bundle, []), dev_accounts: array(adt(strata.protocol.tenants.DevAccount, []))).
note $LoadedTenant :: doc("rust crates/protocol/src/tenants.rs:35 tenants::LoadedTenant").

def $TEMPLATE_SECTIONS :: arrow(unit, [], array(str)).
$TEMPLATE_SECTIONS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("roles"))]), lit(str("objects"))]), lit(str("workflows"))]), lit(str("policies"))]), lit(str("queries"))]), lit(str("views"))]).
note $TEMPLATE_SECTIONS :: doc("rust crates/protocol/src/tenants.rs:40-47 tenants::TEMPLATE_SECTIONS [rules: const-as-unit-arrow]").

