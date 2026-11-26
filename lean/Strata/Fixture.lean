/-
The fixture the scenario runs start from: two tenants, each with an owner, an editor and two
writers, and two object types. The spec executable (`Main.lean`) and the executable kernel
(`Strata/Impl/World.lean`) both start from `initialWorld`, so the fixture is part of the library
and its facts are audited.
-/

import Strata.Model
import Strata.Reads

namespace Strata

/-- The object type every `op` without a `type` names (id `1`, the "item" type). Its fields:
    `0` an optional list of references to items that restricts the delete of the item;
    `1` a required string; `2` an optional integer; `3` an optional boolean;
    `4` an optional item reference cleared when its target is deleted (`set-null`);
    `5` an optional item reference that restricts the delete (`restrict`);
    `6` an optional integer whose default is the constant `7`;
    `7` an optional list of strings;
    `8` an optional list of item references that loses an element when its target is deleted;
    `10` an optional string that is unique (slice 3);
    `11` an optional reference to a part that restricts the delete of the part;
    `9` an optional string whose default is the caller's principal (slice 5);
    `12` an optional reference to a part cleared when the part is deleted (`set-null`). -/
def itemSchema : Schema :=
  [(0, { ty := .list (.ref 1 .restrict), required := false }),
   (1, { ty := .str, required := true }), (2, { ty := .int, required := false }),
   (3, { ty := .bool, required := false }),
   (4, { ty := .ref 1 .setNull, required := false }),
   (5, { ty := .ref 1 .restrict, required := false }),
   (6, { ty := .int, required := false, default := .lit (.int 7) }),
   (7, { ty := .list .str, required := false }),
   (8, { ty := .list (.ref 1 .setNull), required := false }),
   (9, { ty := .str, required := false, default := .principal }),
   (10, { ty := .str, required := false, unique := true }),
   (11, { ty := .ref 2 .restrict, required := false }),
   (12, { ty := .ref 2 .setNull, required := false })]

/-- The constraints of the item type, in id order (slice 5). The first, on field `2`, is violated by a
    negative integer; the second, on field `1`, by the name `forbidden`. Both are statically well typed
    (the kernel's schema check refuses a comparison of two kinds), so neither can fail to evaluate. -/
def itemConstraints : List Expr :=
  [.or (.isNull (.field .record 2)) (.cmp .ge (.field .record 2) (.lit (.int 0))),
   .cmp .ne (.field .record 1) (.lit (.str "forbidden"))]

/-- The constraint of the part type (WG-5664): a part names an item, through field `1` or through field
    `2`, a set-null reference, or has a number (field `4`), or was made by `p100` (field `5`, whose
    default is whether the caller is `p100`). A delete that clears the only reference of a part that
    has none of the others is refused. -/
def partConstraints : List Expr :=
  [.or (.or (.or (.not (.isNull (.field .record 1))) (.not (.isNull (.field .record 2))))
            (.not (.isNull (.field .record 4))))
       (.cmp .eq (.field .record 5) (.lit (.bool true)))]

/-- The profiles of a tenant (slice 16): the people a segment groups. Field `1` is the principal field, a required unique
    string holding the person's `p<n>`; field `2` is a score. -/
def profileSchema : Schema :=
  [(1, { ty := .str, required := true, unique := true }), (2, { ty := .int, required := false })]

/-- The segment every scenario's tenant defines (slice 16): `high_scorers`, the profiles whose score is at least 10, defined by
    the owner. -/
def fixtureSegments (owner : PrincipalId) : List (SegmentId × SegmentDef) :=
  [(1, { id := 1, name := "high scorers", subject := 20, predicate := .cmp .ge (.field .record 2) (.lit (.int 10)),
         version := 1, principalField := 1, definedBy := some owner })]

/-- The second object type, "part" (id `2`), whose references point into items and back:
    `1` a reference to an item that restricts its delete; `2` a reference to an item cleared when
    it is deleted (`set-null`); `3` a list of item references, each cleared (`set-null`);
    `4` an optional integer; `5` an optional boolean whose default is whether the caller is `p100`
    (an expression default). -/
def partSchema : Schema :=
  [(1, { ty := .ref 1 .restrict, required := false }),
   (2, { ty := .ref 1 .setNull, required := false }),
   (3, { ty := .list (.ref 1 .setNull), required := false }),
   (4, { ty := .int, required := false }),
   (5, { ty := .bool, required := false,
         default := .cmp .eq .principal (.lit (.str "p100")) })]

/-- The third object type, "ticket" (id `4`), which carries the fixture's workflow (slice 8): `1` the
    state, a string that a new ticket starts `open` (its default); `2` an optional integer, the votes the
    guards read; `3` an optional string, the note that a transition writes. The id `3` is left to the
    scenario that names an unknown type. -/
def ticketSchema : Schema :=
  [(1, { ty := .str, required := false, default := .lit (.str "open") }),
   (2, { ty := .int, required := false }),
   (3, { ty := .str, required := false })]

/-- The workflow of the tickets (slice 8), over field `1`: an open ticket is shipped when it has a vote
    (`closed`, the note `shipped`); a closed ticket may be reopened; an open ticket with no votes is
    archived and its votes are set to `0`; a closed ticket is archived with its note set; an open ticket
    is escalated with nine votes, which a writer may not write (the record it would be is over the writers'
    limit). -/
def ticketWorkflow : Workflow :=
  { id := "ticket_flow", field := 1, initial := ["open"],
    transitions :=
      [ { name := "ship", source := "open", target := "closed",
          guard := some (.cmp .ge (.field .new 2) (.lit (.int 1))),
          set := [(3, .lit (.str "shipped"))] },
        { name := "reopen", source := "closed", target := "open" },
        { name := "archive", source := "open", target := "archived", guard := some (.isNull (.field .old 2)),
          set := [(2, .lit (.int 0))] },
        { name := "archive_closed", source := "closed", target := "archived",
          set := [(3, .lit (.str "archived"))] },
        { name := "escalate", source := "open", target := "escalated", set := [(2, .lit (.int 9))] } ] }

/-- The role of an editor in the fixture (the kernel's `editor`). -/
def editorRole : RoleId := 2

/-- The role of a writer in the fixture (the kernel's `writer`). -/
def writerRole : RoleId := 3

/-- A writer may change or delete a record it created: `record.$created_by == principal`. -/
def ownRecord : Expr := .cmp .eq (.createdBy .record) .principal

/-- The policies of the fixture, for each of its object types (slice 6). An editor may do everything
    to the records of each type; a writer may read and create them and change or delete the ones it
    created. The public role, which every user holds too, may create a part only when there is no
    user, that is for an anonymous caller (`isNull principal`); the system holds no role. -/
def fixturePolicies : List Policy :=
  [ { role := editorRole, resource := .object 1, actions := [.read, .create, .update, .delete] },
    { role := writerRole, resource := .object 1, actions := [.read, .create] },
    { role := writerRole, resource := .object 1, actions := [.update, .delete], condition := some ownRecord },
    { role := editorRole, resource := .object 2, actions := [.read, .create, .update, .delete] },
    { role := writerRole, resource := .object 2, actions := [.read, .create] },
    { role := writerRole, resource := .object 2, actions := [.update, .delete], condition := some ownRecord },
    { role := publicRole, resource := .object 2, actions := [.create],
      condition := some (.isNull .principal) },
    -- Slice 7: an editor may manage the tenant's members (`editors_manage_members`), so a manager who
    -- is not the owner is in the fixture: it may confer the roles whose powers it holds.
    { role := editorRole, resource := .members, actions := [.manage] },
    -- Slice 8: the tickets. An editor may do everything to them; a writer may read and create them and
    -- change or delete the ones it created whose votes are at most five (so an assignment that sets nine
    -- votes makes the update one the writer may not make, which the authorisation of the result refuses).
    { role := editorRole, resource := .object 4, actions := [.read, .create, .update, .delete] },
    { role := writerRole, resource := .object 4, actions := [.read, .create] },
    { role := writerRole, resource := .object 4, actions := [.update, .delete],
      condition := some (.and ownRecord (.cmp .le (.field .new 2) (.lit (.int 5)))) } ]

/-- The setting definitions of the fixture (slice 12), one for each shape of definition the kernel holds: `notify`
    a flag open at the tenant and person levels; `density` a whole number from 0 to 9 open at every level;
    `label` a text open at the team and person levels; `banner` a text open at the tenant level only, locked
    there (so the person level is closed by the lock); `mode` a text of two values open at the tenant and team
    levels. None of them has an override in the initial tenants. -/
def fixtureSettings : List SettingDef :=
  [ { name := "notify", ty := .bool, levels := [.tenant, .person], default := .bool false },
    { name := "density", ty := .int, levels := [.tenant, .team, .person], default := .int 3,
      allowed := some (.range 0 9) },
    { name := "label", ty := .str, levels := [.team, .person], default := .str "plain" },
    { name := "banner", ty := .str, levels := [.tenant, .person], locked := some .tenant,
      default := .str "none" },
    { name := "mode", ty := .str, levels := [.tenant, .team], default := .str "plain",
      allowed := some (.closed [.str "plain", .str "bold"]) } ]

/-- The ledger declarations of every fixture tenant (slice 13): units 1 to 3 (unit 3 expires monthly after two
    periods), pool 1, a cap on unit 1 and a floor of zero on unit 2. No account limits and no ledger policies. -/
def fixtureLedgerDecls : LedgerDecls :=
  { units := [{ unit := 1 }, { unit := 2 }, { unit := 3, expiry := some { period := .month, periods := 2 } }],
    pools := [1],
    limits := [{ unit := 1, cap := some 1000 }, { unit := 2, floor := some 0 }] }

/-- The operations every scenario's tenants define (slice 14). Each is installed in the fixture batch, so it adds no
    event and no revision beyond those the batch already accounts for. Their names are the operation ids:
    `note` creates an item from its text; `note_count` also needs a count that is not negative (the count `null` is
    unevaluable-free: its condition is `null`, which refuses); `retag` (the editor's) updates the subject item's text;
    `drop` (the editor's) deletes the subject item; `grant` posts `amt` to the invoker's own account of unit `1`;
    `note_grant` creates an item and posts `amt`, so a refused posting refuses the item too. -/
def opNote : OpDef :=
  { id := "note", inputs := [⟨"text", .str, true⟩], signedIn := true, roles := [],
    steps := [.create "n" 1 [(1, .param "text")]] }

def opNoteCount : OpDef :=
  { id := "note_count", inputs := [⟨"text", .str, true⟩, ⟨"count", .int, false⟩], signedIn := true,
    roles := [], conditions := [⟨"count_ok", .cmp .ge (.param "count") (.lit (.int 0))⟩],
    steps := [.create "n" 1 [(1, .param "text"), (2, .param "count")]] }

def opRetag : OpDef :=
  { id := "retag", inputs := [⟨"item", .ref 1 .restrict, true⟩, ⟨"text", .str, true⟩], signedIn := false,
    roles := [editorRole], subject := some (1, "item"),
    steps := [.update "u" 1 (.param "item") [(1, .param "text")]] }

def opDrop : OpDef :=
  { id := "drop", inputs := [⟨"item", .ref 1 .restrict, true⟩], signedIn := false, roles := [editorRole],
    subject := some (1, "item"), steps := [.delete "d" 1 (.param "item")] }

def opGrant : OpDef :=
  { id := "grant", inputs := [⟨"amt", .int, true⟩], signedIn := true, roles := [],
    steps := [.post "p" .invoker 1 (.param "amt") "grant"] }

def opNoteGrant : OpDef :=
  { id := "note_grant", inputs := [⟨"text", .str, true⟩, ⟨"amt", .int, true⟩], signedIn := true, roles := [],
    steps := [.create "n" 1 [(1, .param "text")], .post "p" .invoker 1 (.param "amt") "grant"] }

def fixtureOperations : List (String × OpDef) :=
  [("note", opNote), ("note_count", opNoteCount), ("retag", opRetag), ("drop", opDrop),
   ("grant", opGrant), ("note_grant", opNoteGrant)]

/-- The automations every scenario's tenants define (slice 15), for the tenant whose owner is `owner`. The kernel checks a
    run key against the event parameters only (no record fields), and refuses a run-as that names `public`
    (`definitions.rs`, `automation_problems`), so: `1` runs as the writers, with no run key; `2` runs as the editors,
    with the run key `param.seq`; `3` runs as the editors, with the run key `param.transition`, which an event without
    a transition leaves unbound (so the run key declines); `4` is a draft that starts no run. -/
def fixtureAutomations (owner : PrincipalId) : List (Nat × AutomationDef) :=
  [(1, { id := 1, runAs := [writerRole], definedBy := some owner }),
   (2, { id := 2, runAs := [editorRole], definedBy := some owner, runKey := some (.param "seq") }),
   (3, { id := 3, runAs := [editorRole], definedBy := some owner, runKey := some (.param "transition") }),
   (4, { id := 4, runAs := [writerRole], definedBy := some owner, state := .draft }),
   (5, { id := 5, runAs := [ownerRole], definedBy := some owner })]

/-- The triggers every scenario's tenants define (slice 15): on an item created (`1`, the writers' automation), on a
    part created whose hop is positive (`2`, condition on `param.hop`), on an item updated (`3`), on an item deleted
    (`4`, the editors' automation with its run key), on a posting to unit 1 (`5`, automation 3, whose run key is unbound
    for a posting, so it declines), on a ticket created (`6`, a draft automation), on a part updated and paused (`7`), and on an
    item created whose third field is null (`8`). -/
def fixtureTriggers : List (Nat × TriggerDef) :=
  [(1, { id := 1, on := .recordCreated 1, automation := 1 }),
   (2, { id := 2, on := .recordCreated 2, condition := some (.cmp .gt (.param "hop") (.lit (.int 0))),
         automation := 1 }),
   (3, { id := 3, on := .recordUpdated 1 none, automation := 1 }),
   (4, { id := 4, on := .recordDeleted 1, automation := 2 }),
   (5, { id := 5, on := .ledgerPosted 1, automation := 3 }),
   (6, { id := 6, on := .recordCreated 4, automation := 4 }),
   (7, { id := 7, on := .recordUpdated 2 none, automation := 2, paused := true }),
   (8, { id := 8, on := .recordCreated 1, condition := some (.isNull (.field .new 3)), automation := 2 }),
   (9, { id := 9, on := .segmentEntered 1, automation := 5 }),
   (10, { id := 10, on := .segmentExited 1, automation := 5 })]

/-- The object types every scenario starts from, each tenant with an owner, an editor and two writers.
    Type `4` (the tickets, with the workflow) is part of the fixture too. The size limits are the kernel's. -/
def initialTenant (n : Nat) : Tenant :=
  { types := [(1, { schema := itemSchema, constraints := itemConstraints }),
               (2, { schema := partSchema, constraints := partConstraints }),
               (4, { schema := ticketSchema, workflows := [ticketWorkflow] }),
               (20, { schema := profileSchema })],
    members := [(n * 100, [ownerRole]), (n * 100 + 1, [editorRole]),
                (n * 100 + 2, [writerRole]), (n * 100 + 3, [writerRole])],
    grants := [(editorRole, .capability capSegmentsDefine)],
    policies := fixturePolicies,
    nextId := 1,
    limits := Limits.kernel,
    roles := [ownerRole, publicRole, editorRole, writerRole],
    -- The kernel's fixture installs the tenant by six accepted steps: its creation, two schema changes
    -- (one event each, the schema version raised by each), and three role assignments (one event each). The first
    -- schema change also defines the five settings, whose definitions emit one setting event each and set each
    -- setting's revision to one (the kernel's schema_change_effects), so the event sequence is 6 + 5 = 11.
    revision := 6, eventSeq := 11, schemaVersion := 3, settingDefs := fixtureSettings,
    settingRevs := fixtureSettings.map (fun d => (d.name, 1)), ledgerDecls := some fixtureLedgerDecls,
    operations := fixtureOperations, triggers := fixtureTriggers,
    automations := fixtureAutomations (n * 100), segments := fixtureSegments (n * 100) }

/-- The fields an `update` line names for each object type: the item's fields, or the part's.
    A line that does not name one of them gives it `null`, so it replaces the record (`patch`
    patches). -/
def fieldsOf (ty : TypeId) : List FieldId :=
  if ty = 1 then [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
  else if ty = 2 then [1, 2, 3, 4, 5]
  else if ty = 4 then [1, 2, 3]
  else []

def initialWorld : World := fun x =>
  if x = 1 then some (initialTenant 1) else if x = 2 then some (initialTenant 2) else none

/-- Every object type of every tenant of the fixture world starts with no records. -/
theorem initialWorld_records (x : TenantId) (t : Tenant) (h : initialWorld x = some t) :
    ∀ e ∈ t.types, e.2.records = [] := by
  unfold initialWorld initialTenant at h
  split at h
  · cases h; intro e he; simp at he; rcases he with rfl | rfl | rfl | rfl <;> rfl
  · split at h
    · cases h; intro e he; simp at he; rcases he with rfl | rfl | rfl | rfl <;> rfl
    · cases h


/-! ## The read declarations of the fixture (slice 10)

The kernel holds a field's read rule in its definition and a named query in the tenant's schema; the
model holds them beside the write model, in a `ReadSpec` (see the slice 10 review note). The kernel's
fixture (`crates/verification/src/lean.rs`) declares exactly these, in tenants `t1` and `t2`; a tenant
that a scenario creates (tenant `3`) declares none. Every query is one the kernel plans as a scan: it
orders, and either has no filter or orders by more than one key. -/

/-- The read rules of the fixture. An item's field `10` is shown only when its boolean field `3` is
    `true`; a part's field `4` only to `p100`; a ticket's note (field `3`) only once it has a vote. -/
def fixtureReadRules : FieldRules :=
  [(1, 10, .cmp .eq (.field .record 3) (.lit (.bool true))),
   (2, 4, .cmp .eq .principal (.lit (.str "p100"))),
   (4, 3, .cmp .ge (.field .record 2) (.lit (.int 1)))]

/-- Queries the kernel plans as a window or an index (`fixture_queries` in `crates/verification/src/lean.rs`):
    the window of every item (`q_all`, `q_all3` three to a page); a range on field `2` (`q_range`, and
    `q_flip` written with the parameter on the left); equalities on field `1` in id order (`q_name`,
    `q_elm`) and ordered by field `2` through the pair index (`q_pair`); a literal range on field `2` descending
    (`q_high`); the principal (`q_mine`); a hidden field, which is a scan (`q_hidden`); a conjunction whose
    first equality is the index (`q_flag`); `!=` alone, a scan (`q_not`); a range on text, a scan
    (`q_text`); an equality and a bound on the field it orders by (`q_two`). The `in` queries (ST-21): a literal list
    with a duplicate and a `null` (`q_in`), a list parameter in id order (`q_inp`), on the field it orders by
    (`q_in_rank`) and through the pair index (`q_in_pair`); an empty list (`q_in_none`); an equality that wins over a
    list (`q_in_eq`); a parameter in a list field, a scan (`q_tagged`); a hidden field, a scan (`q_in_hidden`); and,
    with a conjunct `f3 != false` that candidates marked `false` fail, through the pair index descending
    (`q_in_pair_desc`) and on the field it orders by ascending (`q_in_rank_on`). -/
def planQueries : List (QueryId × QueryDef) :=
  let f (n : FieldId) : Expr := .field .record n
  [("q_all", { ty := 1 }),
   ("q_all3", { ty := 1, limit := some 3 }),
   ("q_range",
    { ty := 1, params := ["lo", "hi"],
      filter := some (.and (.cmp .ge (f 2) (.param "lo")) (.cmp .le (f 2) (.param "hi"))),
      order := [(2, false)] }),
   ("q_name",
    { ty := 1, params := ["name"], filter := some (.cmp .eq (f 1) (.param "name")) }),
   ("q_elm",
    { ty := 1, filter := some (.cmp .eq (f 1) (.lit (.str "elm"))), limit := some 2 }),
   ("q_pair",
    { ty := 1, params := ["name"], filter := some (.cmp .eq (f 1) (.param "name")),
      order := [(2, true)], limit := some 3 }),
   ("q_high",
    { ty := 1, filter := some (.cmp .gt (f 2) (.lit (.int 5))), order := [(2, true)] }),
   ("q_mine",
    { ty := 1, filter := some (.cmp .eq (f 9) .principal) }),
   ("q_hidden",
    { ty := 1, params := ["name"], filter := some (.cmp .eq (f 10) (.param "name")) }),
   ("q_flag",
    { ty := 1, params := ["lo", "name"],
      filter := some (.and (.and (.cmp .eq (f 3) (.lit (.bool true))) (.cmp .ge (f 2) (.param "lo")))
        (.cmp .eq (f 1) (.param "name"))),
      limit := some 4 }),
   ("q_flip",
    { ty := 1, params := ["lo"], filter := some (.cmp .lt (.param "lo") (f 2)),
      order := [(2, true)] }),
   ("q_not",
    { ty := 1, filter := some (.cmp .ne (f 1) (.lit (.str "x"))) }),
   ("q_text",
    { ty := 1, params := ["name"], filter := some (.cmp .gt (f 1) (.param "name")),
      order := [(1, false)] }),
   ("q_two",
    { ty := 1, params := ["lo", "hi"],
      filter := some (.and (.cmp .eq (f 2) (.param "lo")) (.cmp .ge (f 2) (.param "hi"))),
      order := [(2, false)], limit := some 2 }),
   ("q_in",
    { ty := 1,
      filter := some (.mem (f 1) (.lit (.list [.str "elm", .str "oak", .str "elm", .null]))),
      limit := some 3 }),
   ("q_inp",
    { ty := 1, params := ["names"], filter := some (.mem (f 1) (.param "names")) }),
   ("q_in_rank",
    { ty := 1, params := ["ranks"], filter := some (.mem (f 2) (.param "ranks")),
      order := [(2, true)] }),
   ("q_in_pair",
    { ty := 1, params := ["names"], filter := some (.mem (f 1) (.param "names")),
      order := [(2, false)], limit := some 3 }),
   ("q_in_none",
    { ty := 1, filter := some (.mem (f 1) (.lit (.list []))) }),
   ("q_in_eq",
    { ty := 1, params := ["ranks", "name"],
      filter := some (.and (.mem (f 2) (.param "ranks")) (.cmp .eq (f 1) (.param "name"))) }),
   ("q_tagged",
    { ty := 1, params := ["name"], filter := some (.mem (.param "name") (f 7)) }),
   ("q_in_hidden",
    { ty := 1, params := ["names"], filter := some (.mem (f 10) (.param "names")) }),
   ("q_in_pair_desc",
    { ty := 1, params := ["names"],
      filter := some (.and (.mem (f 1) (.param "names")) (.cmp .ne (f 3) (.lit (.bool false)))),
      order := [(2, true)], limit := some 3 }),
   ("q_in_rank_on",
    { ty := 1, params := ["ranks"],
      filter := some (.and (.mem (f 2) (.param "ranks")) (.cmp .ne (f 3) (.lit (.bool false)))),
      order := [(2, false)] })]

/-- The named queries of the fixture. `items_by_rank` lists the items by field `2` descending;
    `items_not_elm` those not named `elm`, by field `3` then field `2` descending, three to a page,
    and declares a parameter `tag` that its filter does not read; `parts_ranked` the parts by field
    `4`; `tickets_open` the open tickets by field `2` then field `3`, two to a page. -/
def fixtureQueries : List (QueryId × QueryDef) :=
  [("items_by_rank",
    { ty := 1, order := [(2, true)], declared := [2, 3],
      aggregates :=
        [("count", { kind := .count, scanBound := 10000 }),
         ("bounded_count", { kind := .count, scanBound := 2 }),
         ("sum_rank", { kind := .sum, field := some 2, scanBound := 10000 }),
         ("min_rank", { kind := .minimum, field := some 2, scanBound := 10000 }),
         ("max_rank", { kind := .maximum, field := some 2, scanBound := 10000 }),
         ("top_rank", { kind := .top, field := some 2, n := some 2, descending := true, scanBound := 10000 }),
         ("count_by_flag", { kind := .count, groupBy := some 3, scanBound := 10000 })] }),
   ("items_not_elm",
    { ty := 1
      params := ["tag"]
      filter := some (.cmp .ne (.field .record 1) (.lit (.str "elm")))
      order := [(3, false), (2, true)]
      limit := some 3
      declared := [2, 3]
      aggregates :=
        [("count", { kind := .count, scanBound := 10000 }),
         ("sum_rank", { kind := .sum, field := some 2, scanBound := 10000 })] }),
   ("parts_ranked",
    { ty := 2, order := [(4, false)], declared := [4],
      aggregates :=
        [("count", { kind := .count, scanBound := 10000 }),
         ("sum", { kind := .sum, field := some 4, scanBound := 10000 }),
         ("max", { kind := .maximum, field := some 4, scanBound := 10000 })] }),
   ("tickets_open",
    { ty := 4
      filter := some (.cmp .eq (.field .record 1) (.lit (.str "open")))
      order := [(2, false), (3, false)]
      limit := some 2
      declared := [2, 3]
      aggregates :=
        [("count", { kind := .count, scanBound := 10000 }),
         ("sum_votes", { kind := .sum, field := some 2, scanBound := 10000 }),
         ("max_note", { kind := .maximum, field := some 3, scanBound := 10000 })] })] ++
  planQueries

/-- The searchable fields of the fixture's types: an item's string fields `1`, `7` (a list of strings), `9`
    and `10` (`10` has a read rule); a ticket's state `1` and note `3` (which has a read rule). A part has
    no text field. -/
def fixtureSearchable : List (TypeId × List FieldId) :=
  [(1, [1, 7, 9, 10]), (4, [1, 3])]

/-- The read declarations of the fixture's tenants `1` and `2`. -/
def fixtureReadSpec : ReadSpec :=
  { rules := fixtureReadRules, queries := fixtureQueries, searchable := fixtureSearchable }

/-- The read declarations of tenant `x`: the fixture's for the two tenants that start with it, none
    for a tenant a scenario creates. -/
def readSpecOf (x : TenantId) : ReadSpec :=
  if x = 1 ∨ x = 2 then fixtureReadSpec else {}

end Strata
