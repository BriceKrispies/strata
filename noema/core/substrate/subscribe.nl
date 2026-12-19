module strata.substrate.subscribe.

type $Notice :: Upsert(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64) | Remove(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | Schema(version: u64) | Membership() | Setting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, [])) | Ledger(account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, [])), sequence: u64) | Segment(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), direction: adt(strata.types.SegmentDirection, []), position: u64).
derive $Notice :: [eq].
note $Notice :: doc("rust crates/substrate/src/subscribe.rs:261 subscribe::Notice -- What a subscriber is told. It never carries record contents: the subscriber reads again through the ordinary authorized path.").

def $Selector.admits :: arrow(adt(strata.types.Selector, []), [], arrow(adt(strata.types.DomainEvent, []), [], bool)).
$Selector.admits(Self, Event) := hole(bool, "crates/substrate/src/subscribe.rs:222").
note $Selector.admits :: doc("rust crates/substrate/src/subscribe.rs:222-254 subscribe::Selector::admits [rules: extension-trait-as-functions]").

def $Selector.all :: arrow(unit, [], adt(strata.types.Selector, [])).
$Selector.all(Unit) := hole(adt(strata.types.Selector, []), "crates/substrate/src/subscribe.rs:115").
note $Selector.all :: doc("rust crates/substrate/src/subscribe.rs:115-123 subscribe::Selector::all [rules: extension-trait-as-functions]").

def $Selector.from_request :: arrow(option(array(str)), [], arrow(option(array(str)), [], arrow(option(array(str)), [], arrow(option(array(str)), [], arrow(option(array(str)), [], adt(strata.types.Result, [adt(strata.types.Selector, []), str])))))).
$Selector.from_request(Objects, Kinds, Segments, Units, Transitions) := hole(adt(strata.types.Result, [adt(strata.types.Selector, []), str]), "crates/substrate/src/subscribe.rs:125").
note $Selector.from_request :: doc("rust crates/substrate/src/subscribe.rs:125-220 subscribe::Selector::from_request [rules: extension-trait-as-functions]").

def $admit :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Selector, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])))).
$admit(Tenant, Principal, Selector) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/substrate/src/subscribe.rs:359").
note $admit :: doc("rust crates/substrate/src/subscribe.rs:359-381 subscribe::admit [rules: loop-as-recursion] [loops: L364 for carries nothing; exits exhausted, return] -- Whether a subscriber may subscribe to what the selector names (D-8402, ADM-1610, ADM-1632). A selector that names object types is admitted only when the subscriber holds a Read grant on each of them: a role permission or a Read policy of a role the subscriber holds, whatever its condition ([`may_attempt`]). A Read policy whose condition holds for some records only admits the subscription, and [`notice`] then decides each event for each record; a subscriber who has no grant at all is refused with `AudienceNotPermitted` and nothing of the type's events is ever sent to them. A type the tenant does not have is refused the same way, so the refusal does not tell which types exist. A selector that names no object type is admitted: it asks for every event and each one is decided by [`notice`] for the subscriber.").

def $emitted_kinds :: arrow(unit, [], array(str)).
$emitted_kinds(Unit) := hole(array(str), "crates/substrate/src/subscribe.rs:33").
note $emitted_kinds :: doc("rust crates/substrate/src/subscribe.rs:33-49 subscribe::emitted_kinds -- The names of the variants of the generated `event-body` union, as serde knows them, written the way the specification writes an event kind (`RecordUpdated` is `record-updated`). They are read from the generated type itself: deserializing a body under a name no variant has makes serde list every variant it knows. A variant added to the specification therefore has a kind here with nothing to remember.").

def $kebab :: arrow(str, [], str).
$kebab(Ident) := hole(str, "crates/substrate/src/subscribe.rs:52").
note $kebab :: doc("rust crates/substrate/src/subscribe.rs:52-65 subscribe::kebab [rules: loop-as-recursion] [loops: L54 for carries out: str; exits exhausted] -- `RecordUpdated` as `record-updated`.").

def $kind_of :: arrow(adt(strata.types.EventBody, []), [], str).
$kind_of(Body) := hole(str, "crates/substrate/src/subscribe.rs:71").
note $kind_of :: doc("rust crates/substrate/src/subscribe.rs:71-83 subscribe::kind_of -- The kind of an event: the name of its body's variant in the specification (`event-kind`). The name is the variant's own, taken from the first thing its derived `Debug` writes, so no match arm names it and a new variant has a kind at once.").

def $notice :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Selector, []), [], arrow(adt(strata.types.DomainEvent, []), [], option(adt(strata.substrate.subscribe.Notice, [])))))).
$notice(Tenant, Principal, Selector, Event) := hole(option(adt(strata.substrate.subscribe.Notice, [])), "crates/substrate/src/subscribe.rs:388").
note $notice :: doc("rust crates/substrate/src/subscribe.rs:388-406 subscribe::notice -- Decide what, if anything, a subscriber learns from an event. `tenant` is the state after the event's transition (records are not needed, only schema and members). Visibility is the kernel's read decision, evaluated on the record before and after the change, so a draft that was never visible to a reader produces no notice at all.").

def $notice_in :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Selector, []), [], arrow(adt(strata.types.DomainEvent, []), [], option(adt(strata.substrate.subscribe.Notice, [])))))).
$notice_in(State, Principal, Selector, Event) := hole(option(adt(strata.substrate.subscribe.Notice, [])), "crates/substrate/src/subscribe.rs:412").
note $notice_in :: doc("rust crates/substrate/src/subscribe.rs:412-428 subscribe::notice_in -- [`notice`] over a snapshot that holds the records the audience of the event follows ([`strata_kernel::audience_needs`]), so that a Read policy stated through a reference, such as \"the author of the content this engagement is about\", is decided on the record it reaches (D-8402, ADM-1632). A record the snapshot lacks denies, and nothing is told.").

def $notice_with :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Selector, []), [], arrow(adt(strata.types.DomainEvent, []), [], option(adt(strata.substrate.subscribe.Notice, [])))))).
$notice_with(Lookup, Principal, Selector, Event) := hole(option(adt(strata.substrate.subscribe.Notice, [])), "crates/substrate/src/subscribe.rs:430").
note $notice_with :: doc("rust crates/substrate/src/subscribe.rs:430-550 subscribe::notice_with").

def $segment_notice :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Selector, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(u64, [], arrow(adt(strata.kernel.segments.SegmentEvent, []), [], option(adt(strata.substrate.subscribe.Notice, [])))))))).
$segment_notice(State, Principal, Selector, Segment, Position, Logged) := hole(option(adt(strata.substrate.subscribe.Notice, [])), "crates/substrate/src/subscribe.rs:309").
note $segment_notice :: doc("rust crates/substrate/src/subscribe.rs:309-347 subscribe::segment_notice -- Decide what, if anything, a subscriber learns from an entry or exit event of a segment (D-7280). `state` holds the tenant with the subject record of the person of the event, and `segment` is the segment the event is of. The subscriber must have named the segment, hold the right to read its members (`segments-read`, and every object its predicate reaches in full, [`seg::may_read_members`]), and be able to read the subject record of the person ([`seg::member_visible`]): a person the subscriber could not be shown in a list of members is not announced either. An event about an erased person, whose record is gone, tells nobody.").

