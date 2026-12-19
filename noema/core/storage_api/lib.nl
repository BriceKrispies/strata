module strata.storage_api.

type $Capabilities :: Capabilities(adapter: str, durable: bool, isolation: str, read_consistency: str, notes: array(str)).
derive $Capabilities :: [eq].
note $Capabilities :: doc("rust crates/storage-api/src/lib.rs:102 ::Capabilities -- What an adapter actually provides. Reported in diagnostics and checked by the conformance suite where it can be.").
type $StoreError :: Conflict(expected: option(adt(strata.types.StateRevision, [])), found: option(adt(strata.types.StateRevision, [])), found_generation: option(adt(strata.storage_api.generation.Generation, []))) | NotFound(str) | Invalid(str) | Unavailable(str) | Corrupt(str).
derive $StoreError :: [eq].
note $StoreError :: doc("rust crates/storage-api/src/lib.rs:115 ::StoreError").
type $JournalEntry :: JournalEntry(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), revision: adt(strata.types.StateRevision, []), kernel_version: str, intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, []), delta_hash: str, events_hash: str).
derive $JournalEntry :: [eq].
note $JournalEntry :: doc("rust crates/storage-api/src/lib.rs:165 ::JournalEntry -- One accepted transition as it was decided: enough to run it again.").
type $IdempotencyEntry :: IdempotencyEntry(principal: str, key: str, request_hash: str, recorded_at: adt(strata.types.Timestamp, []), retention_ms: i64, result: adt(strata.types.TransitionResult, [])).
derive $IdempotencyEntry :: [eq].
note $IdempotencyEntry :: doc("rust crates/storage-api/src/lib.rs:234 ::IdempotencyEntry -- What a commit records under an idempotency key, in the same atomic step as its state.").
type $IdempotentResult :: IdempotentResult(request_hash: str, result: adt(strata.types.TransitionResult, []), receipt: adt(strata.storage_api.Receipt, [])).
derive $IdempotentResult :: [eq].
note $IdempotentResult :: doc("rust crates/storage-api/src/lib.rs:252 ::IdempotentResult -- What [`Store::idempotent_result`] returns: the first result of a scope.").
type $Commit :: Commit(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), journal: adt(strata.storage_api.JournalEntry, []), revoke_sessions: array(adt(strata.types.PrincipalId, [])), idempotency: option(adt(strata.storage_api.IdempotencyEntry, [])), jobs: array(adt(strata.storage_api.jobs.NewJob, [])), exceptions: array(adt(strata.storage_api.jobs.ExceptionRecord, [])), audit: array(adt(strata.storage_api.AuditEntry, [])), expected_generation: option(adt(strata.storage_api.generation.Generation, []))).
derive $Commit :: [eq].
note $Commit :: doc("rust crates/storage-api/src/lib.rs:260 ::Commit -- Everything one accepted transition writes, applied atomically.").
type $Receipt :: Receipt(revision: adt(strata.types.StateRevision, []), last_position: option(u64), generation: adt(strata.storage_api.generation.Generation, [])).
derive $Receipt :: [eq].
note $Receipt :: doc("rust crates/storage-api/src/lib.rs:407 ::Receipt").
type $OutboxEntry :: OutboxEntry(position: u64, event: adt(strata.types.DomainEvent, [])).
derive $OutboxEntry :: [eq].
note $OutboxEntry :: doc("rust crates/storage-api/src/lib.rs:420 ::OutboxEntry -- An event waiting to be handed to subscribers.").
type $TenantSummary :: TenantSummary(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), schema_version: u64, event_seq: u64, records: u64).
derive $TenantSummary :: [eq].
note $TenantSummary :: doc("rust crates/storage-api/src/lib.rs:427 ::TenantSummary").
type $SessionRecord :: SessionRecord(id: adt(strata.types.SessionId, []), token_hash: str, csrf_token: str, tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), display_name: str, created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, [])), authenticated_at: adt(strata.types.Timestamp, []), network: option(str)).
derive $SessionRecord :: [eq].
note $SessionRecord :: doc("rust crates/storage-api/src/lib.rs:438 ::SessionRecord -- A server-side session. The cookie holds a random token; only its hash is stored.").
type $Account :: Account(tenant: adt(strata.types.TenantId, []), login: str, principal: adt(strata.types.PrincipalId, []), display_name: str, password_hash: str, verified_email: option(str)).
derive $Account :: [eq].
note $Account :: doc("rust crates/storage-api/src/lib.rs:463 ::Account -- A locally managed login. Authentication lives in the shell; the kernel only knows principals.").
type $PrincipalRemoval :: PrincipalRemoval(accounts: u64, passkeys: u64, passkey_challenges: u64, provider_flows: u64, identities: u64, totp_factors: u64, recovery_codes: u64, pending_sign_ins: u64, sign_in_links: u64, recovery_requests: u64).
derive $PrincipalRemoval :: [eq].
note $PrincipalRemoval :: doc("rust crates/storage-api/src/lib.rs:477 ::PrincipalRemoval -- What `Store::remove_principal` removed, by kind of row.").
type $ThrottleRule :: ThrottleRule(key: str, max: u32, window_ms: i64, lock_ms: i64, lock_resets: bool).
derive $ThrottleRule :: [eq].
note $ThrottleRule :: doc("rust crates/storage-api/src/lib.rs:507 ::ThrottleRule -- How one counter of failed attempts limits what follows it. Attempts are counted when they are reserved, before the credential is checked, and given back (or cleared) when it turns out to be right. So `max` attempts may be in flight at once, and no more, however they interleave.").
type $ThrottleRow :: ThrottleRow(failures: u32, window_start: i64, locked_until: i64, expires_at: i64).
derive $ThrottleRow :: [eq].
note $ThrottleRow :: doc("rust crates/storage-api/src/lib.rs:523 ::ThrottleRow -- What a counter holds.").
type $ThrottleVerdict :: Allowed() | Refused(until: adt(strata.types.Timestamp, [])).
derive $ThrottleVerdict :: [eq].
note $ThrottleVerdict :: doc("rust crates/storage-api/src/lib.rs:534 ::ThrottleVerdict -- The answer to a reservation.").
type $ThrottleSettle :: Clear() | Refund().
derive $ThrottleSettle :: [eq].
note $ThrottleSettle :: doc("rust crates/storage-api/src/lib.rs:543 ::ThrottleSettle -- What becomes of a reserved attempt once its credential has been checked and found right.").
type $PasskeyRecord :: PasskeyRecord(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), id: str, rp_id: str, label: str, credential: str, created_at: adt(strata.types.Timestamp, []), last_used_at: option(adt(strata.types.Timestamp, []))).
derive $PasskeyRecord :: [eq].
note $PasskeyRecord :: doc("rust crates/storage-api/src/lib.rs:594 ::PasskeyRecord -- A passkey a person registered: the relying party's record of one WebAuthn credential. The credential itself (public key, signature counter, flags) is the WebAuthn library's own serialisation, kept as it is.").
type $PasskeyCeremony :: Register() | SignIn().
derive $PasskeyCeremony :: [eq].
note $PasskeyCeremony :: doc("rust crates/storage-api/src/lib.rs:612 ::PasskeyCeremony -- What kind of ceremony a challenge was issued for.").
type $PasskeyChallenge :: PasskeyChallenge(tenant: adt(strata.types.TenantId, []), id_hash: str, ceremony: adt(strata.storage_api.PasskeyCeremony, []), session: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), origin: str, state: str, expires_at: adt(strata.types.Timestamp, [])).
derive $PasskeyChallenge :: [eq].
note $PasskeyChallenge :: doc("rust crates/storage-api/src/lib.rs:621 ::PasskeyChallenge -- A challenge the server issued and has not yet seen answered. It is held server-side, bound to the address it was requested at (and for a registration to the session that asked), is answered once, and lapses.").
type $SignInLink :: SignInLink(tenant: adt(strata.types.TenantId, []), id_hash: str, principal: adt(strata.types.PrincipalId, []), token_hash: str, binding_hash: str, origin: str, expires_at: adt(strata.types.Timestamp, [])).
derive $SignInLink :: [eq].
note $SignInLink :: doc("rust crates/storage-api/src/lib.rs:640 ::SignInLink -- An emailed sign-in link that has been sent and not yet used. The row holds the principal and no email address (PRV-365), the hash of the token and the hash of the binding nonce of the browser that asked, so the store holds nothing that opens the link.").
type $OidcFlow :: OidcFlow(tenant: adt(strata.types.TenantId, []), id_hash: str, provider: str, nonce: str, verifier: str, binding_hash: str, origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $OidcFlow :: [eq].
note $OidcFlow :: doc("rust crates/storage-api/src/lib.rs:661 ::OidcFlow -- A sign-in at an external identity provider that has been started and not yet answered. The row is held server-side, found by the hash of the `state` value the browser returns with, is answered once, and lapses. It holds what the callback must check: the nonce the identity token must carry, the proof-key verifier the code is redeemed with, the hash of the nonce kept in the starting browser's cookie, and the address the sign-in started at.").
type $SamlRequest :: SamlRequest(tenant: adt(strata.types.TenantId, []), id_hash: str, provider: str, request_id: str, binding_hash: str, origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $SamlRequest :: [eq].
note $SamlRequest :: doc("rust crates/storage-api/src/lib.rs:687 ::SamlRequest -- A sign-in at a SAML identity provider that has been started and not yet answered. The row is held server-side, found by the hash of the `RelayState` value the response returns with, is answered once, and lapses. It holds what the response must be checked against: the identifier of the authentication request it must answer, the hash of the nonce kept in the starting browser's cookie, and the address the sign-in started at.").
type $FederatedIdentity :: FederatedIdentity(tenant: adt(strata.types.TenantId, []), provider: str, subject: str, principal: adt(strata.types.PrincipalId, []), created_at: adt(strata.types.Timestamp, [])).
derive $FederatedIdentity :: [eq].
note $FederatedIdentity :: doc("rust crates/storage-api/src/lib.rs:709 ::FederatedIdentity -- A person at an external identity provider, tied to the principal they sign in as. Keyed by the tenant, the provider of its configuration and the provider's subject identifier, so that one provider's subject is never another provider's (FED-256).").
type $TotpRecord :: TotpRecord(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), secret: str, confirmed: bool, last_step: i64, created_at: adt(strata.types.Timestamp, [])).
derive $TotpRecord :: [eq].
note $TotpRecord :: doc("rust crates/storage-api/src/lib.rs:721 ::TotpRecord -- A time-based one-time password factor of one person (RFC 6238). The secret has to be read back to check a code, so it cannot be hashed; it is sealed with an authenticated cipher under a key the store never sees, and bound to the tenant and the person.").
type $PendingSignIn :: PendingSignIn(tenant: adt(strata.types.TenantId, []), id_hash: str, principal: adt(strata.types.PrincipalId, []), method: str, factors: u8, attempts: u32, expires_at: adt(strata.types.Timestamp, [])).
derive $PendingSignIn :: [eq].
note $PendingSignIn :: doc("rust crates/storage-api/src/lib.rs:738 ::PendingSignIn -- A sign-in whose first factor was right and which waits for the second. It is held server-side, found by the hash of the identifier the browser holds, and it lapses. It is the only thing a first factor alone yields (IDN-018).").
type $RecoveryRequest :: RecoveryRequest(tenant: adt(strata.types.TenantId, []), id_hash: str, principal: adt(strata.types.PrincipalId, []), login: str, token_hash: str, cancel_hash: str, requested_at: adt(strata.types.Timestamp, []), completes_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, [])).
derive $RecoveryRequest :: [eq].
note $RecoveryRequest :: doc("rust crates/storage-api/src/lib.rs:755 ::RecoveryRequest -- An account recovery that has been asked for and not yet completed. It holds the hashes of two tokens: the one that completes it once the delay has passed, and the one that cancels it.").
type $AuditEntry :: AuditEntry(at: i64, kind: str, event: str, correlation: str, data: str).
derive $AuditEntry :: [eq].
note $AuditEntry :: doc("rust crates/storage-api/src/lib.rs:773 ::AuditEntry -- One line of a tenant's security audit trail: an authentication decision or an audit event. `data` is JSON text the store does not read.").
type $PlatformSetting :: PlatformSetting(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Value, [])), revision: u64).
derive $PlatformSetting :: [eq].
note $PlatformSetting :: doc("rust crates/storage-api/src/lib.rs:789 ::PlatformSetting -- The platform level of one setting, as the control plane holds it (CT-303, SET-030). It is kept by the setting's name and belongs to no tenant. `value` is absent once the level has been removed; the row stays so that the revision, which rises at every change, is never reused (SET-051).").
type $PlatformWrite :: Written(now: adt(strata.storage_api.PlatformSetting, []), previous: option(adt(strata.types.Value, []))) | Conflict(current: u64).
derive $PlatformWrite :: [eq].
note $PlatformWrite :: doc("rust crates/storage-api/src/lib.rs:797 ::PlatformWrite -- What a write of the platform level of a setting did.").
type $SnapshotInfo :: SnapshotInfo(tenant: adt(strata.types.TenantId, []), id: u64, label: str, revision: adt(strata.types.StateRevision, []), hash: str, created_at: adt(strata.types.Timestamp, [])).
derive $SnapshotInfo :: [eq].
note $SnapshotInfo :: doc("rust crates/storage-api/src/lib.rs:808 ::SnapshotInfo").
type $StorageMigration :: StorageMigration(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $StorageMigration :: [eq].
note $StorageMigration :: doc("rust crates/storage-api/src/lib.rs:820 ::StorageMigration -- A step in the adapter's own storage layout history.").
type $Health :: Health(ok: bool, detail: str, tenants: u64, outbox_pending: u64).
derive $Health :: [eq].
note $Health :: doc("rust crates/storage-api/src/lib.rs:827 ::Health").
type $OutboxFault :: OutboxFault(tenant: adt(strata.types.TenantId, []), position: option(u64), reason: str).
derive $OutboxFault :: [eq].
note $OutboxFault :: doc("rust crates/storage-api/src/lib.rs:837 ::OutboxFault -- An outbox problem the store skipped past instead of failing the scan: a tenant whose file would not open, or an event that would not decode and was parked.").
type $ExecuteError :: Domain(adt(strata.types.DomainError, [])) | Store(adt(strata.storage_api.StoreError, [])).
derive $ExecuteError :: [eq].
note $ExecuteError :: doc("rust crates/storage-api/src/lib.rs:2131 ::ExecuteError -- Why an intent or read did not go through.").
type $Executed :: Executed(transition: adt(strata.types.TransitionResult, []), receipt: adt(strata.storage_api.Receipt, []), conflicts: int, rebased: int, replayed: bool).
derive $Executed :: [eq].
note $Executed :: doc("rust crates/storage-api/src/lib.rs:2161 ::Executed -- What `execute` did.").
type $AggregateRun :: AggregateRun(outcome: adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), state: adt(strata.types.State, []), rounds: int).
note $AggregateRun :: doc("rust crates/storage-api/src/lib.rs:2631 ::AggregateRun -- An aggregate decided against a snapshot loaded from the store.").

def $AGGREGATE_ROUNDS :: arrow(unit, [], int).
$AGGREGATE_ROUNDS(Unit) := lit(int(8)).
note $AGGREGATE_ROUNDS :: doc("rust crates/storage-api/src/lib.rs:2628-2628 ::AGGREGATE_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- The most rounds an aggregate may spend loading the records a policy, a read rule or its filter names as missing.").

def $AUTOMATION_STEP_RETENTION_MS :: arrow(unit, [], i64).
$AUTOMATION_STEP_RETENTION_MS(Unit) := hole(i64, "crates/storage-api/src/lib.rs:193").
note $AUTOMATION_STEP_RETENTION_MS :: doc("rust crates/storage-api/src/lib.rs:193-194 ::AUTOMATION_STEP_RETENTION_MS [rules: const-as-unit-arrow] -- How long the key of an automation step's record change is kept: the longest a step can still retry, and then the retention of the run record, so that a retry that finds its run still finds the key (D-6528, SCH-1524, WG-5164). The longest retry span is D-6529's: at most ten attempts, a delay of at most one day before each attempt after the first, and an attempt of at most fifteen minutes; the run record is kept ninety days after the run ends ([`schedules::RUN_RETENTION_MS`]).").

def $Commit.of :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TransitionResult, []), [], arrow(option(adt(strata.storage_api.generation.Generation, [])), [], adt(strata.storage_api.Commit, []))))).
$Commit.of(Intent, Context, Transition, ExpectedGeneration) := hole(adt(strata.storage_api.Commit, []), "crates/storage-api/src/lib.rs:327").
note $Commit.of :: doc("rust crates/storage-api/src/lib.rs:327-403 ::Commit::of -- The commit for an accepted transition. `expected_generation` is the generation of the load the transition was decided on ([`Loaded::generation`]); `None` for a transition that creates the tenant. Implements: CT-262").

def $ExecuteError.display.fmt :: arrow(adt(strata.storage_api.ExecuteError, []), [], str).
$ExecuteError.display.fmt(Self_) := hole(str, "crates/storage-api/src/lib.rs:2138").
note $ExecuteError.display.fmt :: doc("rust crates/storage-api/src/lib.rs:2138-2143 ::ExecuteError::fmt [rules: display-as-str]").

def $ExecuteError.from_store_error.from :: arrow(adt(strata.storage_api.StoreError, []), [], adt(strata.storage_api.ExecuteError, [])).
$ExecuteError.from_store_error.from(E) := hole(adt(strata.storage_api.ExecuteError, []), "crates/storage-api/src/lib.rs:2147").
note $ExecuteError.from_store_error.from :: doc("rust crates/storage-api/src/lib.rs:2147-2149 ::ExecuteError::from [rules: std-trait-as-functions]").

def $IDEMPOTENCY_RETENTION_MS :: arrow(unit, [], i64).
$IDEMPOTENCY_RETENTION_MS(Unit) := lit(i64(86400000)).
note $IDEMPOTENCY_RETENTION_MS :: doc("rust crates/storage-api/src/lib.rs:181-181 ::IDEMPOTENCY_RETENTION_MS [rules: const-as-unit-arrow] -- How long a store keeps the result recorded under an idempotency key, counted from the commit that recorded it: 24 hours. A repeat inside the period receives the first result; a repeat after it is a new request.").

def $MAX_CONFLICT_RETRIES :: arrow(unit, [], int).
$MAX_CONFLICT_RETRIES(Unit) := lit(int(8)).
note $MAX_CONFLICT_RETRIES :: doc("rust crates/storage-api/src/lib.rs:2156-2156 ::MAX_CONFLICT_RETRIES [rules: const-as-unit-arrow, usize-as-int] -- How often a commit is retried after losing a race, and how many rounds a single decision may spend loading state the kernel found missing. Each round adds every need the kernel can name at once, so the number of loads does not grow with the number of references a record holds.").

def $MAX_IDEMPOTENCY_KEY_LEN :: arrow(unit, [], int).
$MAX_IDEMPOTENCY_KEY_LEN(Unit) := lit(int(255)).
note $MAX_IDEMPOTENCY_KEY_LEN :: doc("rust crates/storage-api/src/lib.rs:222-222 ::MAX_IDEMPOTENCY_KEY_LEN [rules: const-as-unit-arrow, usize-as-int] -- The longest idempotency key a caller may choose, in bytes.").

def $MAX_NEED_ROUNDS :: arrow(unit, [], int).
$MAX_NEED_ROUNDS(Unit) := lit(int(32)).
note $MAX_NEED_ROUNDS :: doc("rust crates/storage-api/src/lib.rs:2157-2157 ::MAX_NEED_ROUNDS [rules: const-as-unit-arrow, usize-as-int]").

def $OPERATION_RETENTION_MS :: arrow(unit, [], i64).
$OPERATION_RETENTION_MS(Unit) := lit(i64(604800000)).
note $OPERATION_RETENTION_MS :: doc("rust crates/storage-api/src/lib.rs:185-185 ::OPERATION_RETENTION_MS [rules: const-as-unit-arrow] -- How long the run record of an accepted invocation of a tenant operation is kept: seven days (D-6548, rec-tenant-operation-run, OPR-1544).").

def $PrincipalRemoval.is_empty :: arrow(adt(strata.storage_api.PrincipalRemoval, []), [], bool).
$PrincipalRemoval.is_empty(Self) := hole(bool, "crates/storage-api/src/lib.rs:496").
note $PrincipalRemoval.is_empty :: doc("rust crates/storage-api/src/lib.rs:496-498 ::PrincipalRemoval::is_empty -- Whether nothing of the principal was held.").

def $StoreError.display.fmt :: arrow(adt(strata.storage_api.StoreError, []), [], str).
$StoreError.display.fmt(Self_) := hole(str, "crates/storage-api/src/lib.rs:135").
note $StoreError.display.fmt :: doc("rust crates/storage-api/src/lib.rs:135-156 ::StoreError::fmt [rules: display-as-str]").

def $changed_objects :: arrow(adt(strata.types.StateDelta, []), [], set(adt(strata.types.ObjectTypeId, []))).
$changed_objects(Delta) := hole(set(adt(strata.types.ObjectTypeId, [])), "crates/storage-api/src/lib.rs:298").
note $changed_objects :: doc("rust crates/storage-api/src/lib.rs:298-308 ::changed_objects -- The object types of the records a delta writes or deletes, which an adapter that keeps a change counter per object type raises in the commit of the delta ([`Store::object_revisions`]).").

def $default_retention_ms :: arrow(unit, [], i64).
$default_retention_ms(Unit) := hole(i64, "crates/storage-api/src/lib.rs:217").
note $default_retention_ms :: doc("rust crates/storage-api/src/lib.rs:217-219 ::default_retention_ms").

def $field_matches :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.Value, []), [], bool))).
$field_matches(Record, Field, Value) := hole(bool, "crates/storage-api/src/lib.rs:1962").
note $field_matches :: doc("rust crates/storage-api/src/lib.rs:1962-1969 ::field_matches -- Whether a record answers a `ByField` need.").

def $idempotency_retention :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], i64)).
$idempotency_retention(Intent, Context) := hole(i64, "crates/storage-api/src/lib.rs:201").
note $idempotency_retention :: doc("rust crates/storage-api/src/lib.rs:201-215 ::idempotency_retention -- How long an idempotency entry is kept, from what the request is: an invocation of a tenant operation seven days ([`OPERATION_RETENTION_MS`]); a change made by an automation principal as one of its steps ([`AUTOMATION_STEP_RETENTION_MS`]); every other request twenty-four hours ([`IDEMPOTENCY_RETENTION_MS`]). The caller states how long by what it asks for, and the entry holds the answer.").

def $idempotency_scope :: arrow(adt(strata.types.Principal, []), [], str).
$idempotency_scope(Principal) := hole(str, "crates/storage-api/src/lib.rs:292").
note $idempotency_scope :: doc("rust crates/storage-api/src/lib.rs:292-294 ::idempotency_scope -- The scope of an idempotency key within a tenant: the principal, as canonical JSON.").

def $idempotency_scope_for :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], str)).
$idempotency_scope_for(Intent, Context) := hole(str, "crates/storage-api/src/lib.rs:313").
note $idempotency_scope_for :: doc("rust crates/storage-api/src/lib.rs:313-319 ::idempotency_scope_for -- The scope an intent's key is recorded under: the principal, and for an invocation of a tenant operation also the operation, so that one person's key is a different key for another operation (D-6548, rec-tenant-operation-run).").

def $need_by_scan :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.StateNeed, []), [], array(adt(strata.types.Record, [])))).
$need_by_scan(Records, Record(Object, Id)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2021 Record").
$need_by_scan(Records, ByField(Object, Field, Value)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:1975 ByField").
$need_by_scan(Records, AllOf(Value)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2021 AllOf").
$need_by_scan(Records, PageOf(Object, After, Limit)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2021 PageOf").
$need_by_scan(Records, ByFields(Object, Fields)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:1979 ByFields").
$need_by_scan(Records, Ledger(Value)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2021 Ledger").
$need_by_scan(Records, IndexPage(Object, Field, Lower, Upper, Descending, After, Limit)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:1995 IndexPage").
$need_by_scan(Records, PairPage(Object, Field, Value, Order, Descending, After, Limit)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2012 PairPage").
$need_by_scan(Records, Summary(Value)) := hole(array(adt(strata.types.Record, [])), "crates/storage-api/src/lib.rs:2021 Summary").
note $need_by_scan :: doc("rust crates/storage-api/src/lib.rs:1973-2023 ::need_by_scan -- The records of `records` (all of one object type) that answer `need`, by the kernel's own definitions: how an adapter answers a need whose index a bulk job withdrew (D-8712).").

def $partial_state :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.types.StateNeed, [])), [], adt(strata.types.State, []))).
$partial_state(Tenant, Needs) := hole(adt(strata.types.State, []), "crates/storage-api/src/lib.rs:2026").
note $partial_state :: doc("rust crates/storage-api/src/lib.rs:2026-2127 ::partial_state [rules: loop-as-recursion] [loops: L2033 for carries thin: ?; exits exhausted | L2114 for (nested 1) carries thin: ?; exits exhausted] -- Cut a complete tenant state down to the records that answer `needs`.").

def $throttle_refund :: arrow(adt(strata.storage_api.ThrottleRow, []), [], arrow(u32, [], adt(strata.storage_api.ThrottleRow, []))).
$throttle_refund(Row, Max) := hole(adt(strata.storage_api.ThrottleRow, []), "crates/storage-api/src/lib.rs:582").
note $throttle_refund :: doc("rust crates/storage-api/src/lib.rs:582-588 ::throttle_refund -- The row after a reserved attempt is given back.").

def $throttle_step :: arrow(option(adt(strata.storage_api.ThrottleRow, [])), [], arrow(adt(strata.storage_api.ThrottleRule, []), [], arrow(i64, [], adt(strata.types.Result, [adt(strata.storage_api.ThrottleRow, []), i64])))).
$throttle_step(Row, Rule, Now) := hole(adt(strata.types.Result, [adt(strata.storage_api.ThrottleRow, []), i64]), "crates/storage-api/src/lib.rs:552").
note $throttle_step :: doc("rust crates/storage-api/src/lib.rs:552-579 ::throttle_step -- Count one more attempt on a counter, or refuse it. Shared by the adapters, so that they cannot disagree on what a limit means.").

def $valid_idempotency_key :: arrow(str, [], bool).
$valid_idempotency_key(Key) := hole(bool, "crates/storage-api/src/lib.rs:226").
note $valid_idempotency_key :: doc("rust crates/storage-api/src/lib.rs:226-230 ::valid_idempotency_key -- Whether `key` is acceptable as an idempotency key: 1 to [`MAX_IDEMPOTENCY_KEY_LEN`] visible ASCII characters.").

