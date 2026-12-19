module strata.substrate.stages.

type $Stage :: Stage(version: str, changes: array(adt(strata.types.SchemaChange, [])), created: array(adt(strata.substrate.product.OwnedEntity, []))).
derive $Stage :: [eq].
note $Stage :: doc("rust crates/substrate/src/stages.rs:41 stages::Stage -- One stage of a staged upgrade: the schema changes of one `ChangeSchema` intent, which end with the record of the product at this stage's version.").
type $StagePlan :: StagePlan(stages: array(adt(strata.substrate.stages.Stage, [])), segments: adt(strata.substrate.product.SegmentChanges, [])).
derive $StagePlan :: [eq].
note $StagePlan :: doc("rust crates/substrate/src/stages.rs:52 stages::StagePlan -- A product upgrade split into stages. The last stage records the target version. The segments are not schema changes; they are defined after the last stage commits.").
type $StageCounts :: StageCounts(changes: int, kinds: map(str, int)).
derive $StageCounts :: [eq].
note $StageCounts :: doc("rust crates/substrate/src/stages.rs:60 stages::StageCounts -- The counts of a stage that is refused for being too large: its change count and the number of changes of each kind.").
type $Candidate :: Candidate(index: int, rank: u8, defines: option(adt(strata.substrate.product.OwnedEntity, [])), early_form: adt(strata.types.SchemaChange, [])).
note $Candidate :: doc("rust crates/substrate/src/stages.rs:293 stages::Candidate -- A change that may be early: its position in the single commit, its rank (dependency order among early changes), the entity it defines, and the form it takes in an early stage.").

def $candidate :: arrow(adt(strata.types.SchemaChange, []), [], arrow(int, [], arrow(set(tuple(str, str)), [], arrow(bool, [], arrow(str, [], option(adt(strata.substrate.stages.Candidate, []))))))).
$candidate(Item, Index, Created, ReachAll, Staging) := hole(option(adt(strata.substrate.stages.Candidate, [])), "crates/substrate/src/stages.rs:309").
note $candidate :: doc("rust crates/substrate/src/stages.rs:309-381 stages::candidate [rules: usize-as-int] -- The early candidacy of one change of the commit, by its kind alone (reachability is decided by the fixpoint). `None` leaves it to the last stage.").

def $collect_strings :: arrow(adt(strata.types.Json, []), [], arrow(set(str), [], set(str))).
$collect_strings(JNull(), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JNull").
$collect_strings(JBool(V), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JBool").
$collect_strings(JNum(V), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JNum").
$collect_strings(JStr(V), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JStr").
$collect_strings(JList(V), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JList").
$collect_strings(JObject(V), Out) := hole(set(str), "crates/substrate/src/stages.rs:395 JObject").
note $collect_strings :: doc("rust crates/substrate/src/stages.rs:393-402 stages::collect_strings [rules: mut-threading]").

def $counts_of :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(int, [], adt(strata.substrate.stages.StageCounts, []))).
$counts_of(Changes, Extra) := hole(adt(strata.substrate.stages.StageCounts, []), "crates/substrate/src/stages.rs:405").
note $counts_of :: doc("rust crates/substrate/src/stages.rs:405-419 stages::counts_of [rules: loop-as-recursion, usize-as-int] [loops: L407 for carries kinds: map(str, int); exits exhausted] -- The counts of the changes that make up a stage, by the name of their kind.").

def $entity :: arrow(str, [], arrow(str, [], adt(strata.substrate.product.OwnedEntity, []))).
$entity(Kind, Id) := hole(adt(strata.substrate.product.OwnedEntity, []), "crates/substrate/src/stages.rs:300").
note $entity :: doc("rust crates/substrate/src/stages.rs:300-305 stages::entity [rules: into-string-as-str]").

def $final_stage_too_large :: arrow(adt(strata.substrate.stages.StageCounts, []), [], str).
$final_stage_too_large(Counts) := hole(str, "crates/substrate/src/stages.rs:66").
note $final_stage_too_large :: doc("rust crates/substrate/src/stages.rs:66-78 stages::final_stage_too_large -- The message of the refusal `upgrade.final-stage-too-large`.").

def $invalid_bundle :: arrow(str, [], adt(strata.substrate.product.BundleError, [])).
$invalid_bundle(Message) := hole(adt(strata.substrate.product.BundleError, []), "crates/substrate/src/stages.rs:421").
note $invalid_bundle :: doc("rust crates/substrate/src/stages.rs:421-426 stages::invalid_bundle [rules: into-string-as-str]").

def $mentioned_strings :: arrow(adt(strata.types.SchemaChange, []), [], adt(strata.types.Result, [set(str), adt(strata.substrate.product.BundleError, [])])).
$mentioned_strings(Change) := hole(adt(strata.types.Result, [set(str), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/stages.rs:385").
note $mentioned_strings :: doc("rust crates/substrate/src/stages.rs:385-391 stages::mentioned_strings -- Every string a change holds, which is how it names other entities (ids and references). The planner treats each one as a mention; a mention that is too much only keeps a change last.").

def $plan_stages :: arrow(adt(strata.substrate.product.ProductChange, []), [], arrow(str, [], arrow(option(adt(strata.substrate.product.InstalledRecord, [])), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [option(adt(strata.substrate.stages.StagePlan, [])), adt(strata.substrate.product.BundleError, [])]))))).
$plan_stages(Change, Product, Installed, Schema) := hole(adt(strata.types.Result, [option(adt(strata.substrate.stages.StagePlan, [])), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/stages.rs:82").
note $plan_stages :: doc("rust crates/substrate/src/stages.rs:82-289 stages::plan_stages [rules: loop-as-recursion] [loops: L125 for carries candidates: array(adt(strata.substrate.stages.Candidate, [])); exits exhausted | L135 for carries created_by_id: map(str, array(tuple(str, str))); exits exhausted | L146 loop carries early: array(bool); exits break | L155 for (nested 1) carries early: array(bool), changed: bool; exits exhausted, continue | L188 for carries last: array(adt(strata.types.SchemaChange, [])); exits exhausted | L212 for carries groups: array(array(adt(strata.substrate.stages.Candidate, []))); exits exhausted | L228 for carries owned: set(adt(strata.substrate.product.OwnedEntity, [])), stages: ?; exits exhausted, ? | L244 for (nested 1) carries changes: ?, owned: set(adt(strata.substrate.product.OwnedEntity, [])), made: ?; exits exhausted] -- Plans a product upgrade over the cap. `Ok(None)` when the upgrade fits in one commit, which is then run as it is. The change must carry the record of the target version (an upgrade does).").

def $staging_role :: arrow(str, [], str).
$staging_role(Product) := hole(str, "crates/substrate/src/stages.rs:34").
note $staging_role :: doc("rust crates/substrate/src/stages.rs:34-36 stages::staging_role -- The reserved staging role of a product. It holds no permission and nobody holds it, and `assign-role` refuses it.").

