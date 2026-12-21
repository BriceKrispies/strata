# Development

## One command

```sh
npm run dev          # node scripts/dev.mjs
nu scripts/dev.nu    # the same, from Nushell
```

It builds the two Rust services, starts the backend on 127.0.0.1:4101, waits for it, starts the
BFF on 127.0.0.1:4100, starts Vite on 127.0.0.1:5173, prints the addresses and the development
logins, and stops all three on Ctrl+C.

| Flag | Effect |
|---|---|
| `--fresh` | Delete the development databases first (the control database and its tenant files) |
| `--no-vite` | No Vite: the BFF serves `web/dist` (builds it if missing) |
| `--no-build` | Use the binaries already in `target/debug` |
| `--store memory` | Keep everything in memory |
| `--db PATH` | Another control database; its tenant files go in `<stem>-tenants/` beside it |
| `--tenant-files DIR` | Keep the tenant files in another directory |
| `--backend-port`, `--bff-port`, `--vite-port` | Other ports |
| `--quiet` | Only warnings and errors on screen; everything still goes to the log files |

The service token is generated on each start and exists only in the two processes' environment.

The SQLite store keeps a control database (`var/strata.db`: the tenant directory and the session
directory, no tenant content) and one database file per tenant (`var/strata-tenants/<tenant>.db`)
holding that tenant's records, schema history, events, journal, snapshots, sessions and logins.
A database from before this layout, with every tenant in one file, is refused on start with a
message: development data is reseeded, so delete `var/strata.db` (with its `-wal` and `-shm`
files) or start with `--fresh`.

## Two kinds of live update

**Code.** Vite serves `web/` with hot module replacement. A stylesheet change is applied in
place; a script change reloads the page. Vite proxies `/api` and `/ws` to the BFF and keeps the
`Host` header, because the BFF picks the tenant from it.

**Data.** A committed change becomes a domain event, the outbox publisher hands it to the hub,
each connection asks the kernel whether its principal may know, and the browser's worker receives
a notice and reads the affected view again. No rebuild, no reload; focus, scroll position and
unsaved form text stay where they were. Try it: open the front page in one window, sign in as
`ines` in another, and change the accent colour under Publication settings.

The two do not interfere: one changes modules, the other changes state held in the worker.

## Tenants are files

`tenants/<name>/tenant.json` is a bundle: roles, object types, constraints, workflows, policies,
queries, views, members and seed records, with expressions in the authoring syntax
(`crates/substrate/src/syntax.rs`). `"template"` merges in the structural sections of another
file; `{ "$file": "posts/x.md" }` reads a field from a file. On start, any bundle whose tenant
does not exist is installed by issuing its intents through the ordinary command path, with the
timestamps written in the bundle, so the same bundles always produce the same state.

`POST /api/dev/reset` (development only, the site's owner signed in) removes the owner's own tenant
and installs its bundle again; other tenants are not touched. Development logins
(`accounts.dev.json`) are installed only in development mode, and a start without `STRATA_DEV=1`
removes any that still open with their published password and ends their sessions.

## SQLite or PostgreSQL

SQLite (one file per tenant) is the default store. PostgreSQL is a swap by configuration, and the
swap is tested here, locally, not assumed.

**Run the backend on PostgreSQL.** Start a server, then start the backend with the store and the URL;
nothing else changes:

```text
npm run pg:up                                     # PostgreSQL 17 on 127.0.0.1:55432 (podman compose)
STRATA_PG_URL='postgres://strata:strata@127.0.0.1:55432/strata?sslmode=disable' npm run dev -- --store postgres
npm run pg:down                                   # stop it (add --volumes to drop its data)
```

Without the dev script the backend takes `STRATA_STORE=postgres` and the same `STRATA_PG_URL`.
`sslmode=disable` is for this local server only; any other server is reached over verified TLS
(`docs/storage.md`). Each tenant is a schema in the database the URL names.

**Prove the swap.** The same code runs on both backends:

| Command | What runs |
|---|---|
| `npm run pg:conformance` | `conformance::adapter_suite` (`crates/storage-api/src/conformance/adapter.rs`) on SQLite, then on PostgreSQL, and a line per backend: passed or FAILED. Each adapter's test file states only how to make a fresh store; every group (the conformance table, generation, header and record residency, scoped commits, statistics, ledger audit, read differential, bulk jobs, archive tier) runs on every backend |
| `npm run pg:roundtrip` | Seeds the corpus tenant on SQLite (`strata-corpus build --scale small --seed 1`), copies it to PostgreSQL through the store contract and back to a second SQLite file (`strata-corpus roundtrip`, `crates/corpus/src/copy.rs`), and after each copy compares the content hash, every journal entry, every event and the records of every object type |
| `npm run pg:swap` | Both of the above |

All three need the server (`STRATA_PG_URL`, default the one `pg:up` starts) and say so when it does not
answer. `cargo test -p strata-storage-postgres --test storage_postgres_slow -- --ignored` runs the
PostgreSQL half alone; its tests are `#[ignore]`d so a plain `cargo test` needs no server.

**In the gate.** `npm run spec` always runs the PostgreSQL half of the suite and the round trip
(STO-022). It starts the local server itself (`npm run pg:up`, which does nothing if it is already
running) unless `STRATA_PG_URL` names another server, and the step fails if no server can be had.
Its time counts against the gate's wall budget.

The copy replays the tenant's journal. It does not carry segments, sessions, accounts, jobs, snapshots
or outbox positions, and the tenant move's export format (WG-6331) replaces it.

## Logs

Both services write one JSON object per line: `ts`, `level`, `service`, `event`, `correlation`
and event-specific fields. `scripts/dev.mjs` shows a short form on screen and appends the full
lines to `var/logs/backend.jsonl`, `bff.jsonl` and `vite.jsonl`.

The domain events (`tenant.created`, `schema.changed`, `member.changed`, `record.created`,
`record.updated`, `record.deleted`, `session.started`, `session.ended`) are written through the
generated `strata_model::telemetry` functions. Which fields each line holds is stated in the
specification (`event.logging`): the tenant and an allowlist of scalar fields, never record
contents, tokens or secrets. `record.updated` names the workflow `transition` an update took, such
as `publish` or `unpublish`. End-to-end journeys check these lines with `expectLog`.

To follow one request end to end, search for its correlation id:

```sh
grep '"c-41-9f3a02"' var/logs/*.jsonl
```

```
bff      bff.request        POST /api/records 200
backend  api.request        /internal/session 200        (the CSRF check)
backend  kernel.accepted    update_record revision 31, 22 checks
backend  api.request        /internal/mutate 200
backend  record.updated     tenant=fieldnotes seq=31 revision=31 object=post id=9 version=4 transition=publish
```

The same id is in the `correlation` field of the `event` frame each subscriber receives. In
development the worker also sends its own failures over the socket; they appear with
`service: "browser"`.

Passwords, session tokens and CSRF tokens are never passed to the logger. A browser test reads
the log files and fails if any of them appears.

## Telemetry in Grafana

Metrics, logs and traces leave a process over OTLP when `OTEL_EXPORTER_OTLP_ENDPOINT` is set.
`npm run grafana:local` starts Grafana with Prometheus, Loki and Tempo in one container beside a
Strata started with `npm run dev`, and `npm run grafana:containers` starts it with the container
stack. What is exported, the dashboard and how to point Strata at an existing Grafana are in
docs/observability.md.

## Diagnostics

`GET /api/diagnostics` (schema managers only), or the Diagnostics tab of the Impact Lab, reports
the caller's own tenant and nothing of any other: store capabilities, health and layout history;
the tenant's revision, schema version and event sequence; its live sessions (ids, never tokens);
its WebSocket connections with their subscriptions and delivery counters; operations in flight;
its kernel transitions accepted and rejected by intent; its rejections by kind; its recent
rejections with the checks that failed; its recent published events; its recent simulation runs.

`POST /internal/platform/diagnostics` on the backend reports every tenant, plus the audit entries
(such as a session token presented on another tenant's site). It needs only the service token and
the BFF has no route to it. `GET /internal/health` on the backend needs no token and reports the
store's own integrity check.

## Tests

| Command | What runs |
|---|---|
| `cargo test --workspace` | The Rust tests: kernel behaviour and properties, substrate, storage conformance on both adapters, simulation, verification (with Lean when installed), backend and BFF as running services |
| `npm run test:web` | The tests of the frontend kernel and client (`web/test/kernel.test.js`, `web/test/client.test.js`, `web/test/tenant-ui.test.js`) as plain functions |
| `npm run test:scripts` | The tests of the scripts under `scripts/` (`generated-share`, the gate checks, test tiers and selection, the semantic hash) and the Python tests of the Noema tools (`scripts/noema-python.test.mjs`: `noema/core/test_*.py` and `noema/pipeline/emit/test_*.py`, but for the three emitter parity and doc-note tests it lists as slow, which run by hand) |
| `npm run check` | `tsc --checkJs` over the JSDoc-typed JavaScript |
| `npm run e2e` | The Playwright tests (`tests/e2e/site.spec.js`, `hmr.spec.js`) on two private stacks (ports 4200/4201 and 4210/4211/5183). The stacks build the backend, the BFF and the frontend first. The Lean test fails when Lean is missing unless `STRATA_E2E_SKIP_LEAN=1` |
| `npm run e2e:generated`, `npm run e2e:steps` | The generated journeys, and the step fixtures against their own server |
| `STRATA_BLESS=1 cargo test -p strata-verification` | Regenerate the Lean correspondence fixtures after an intended change |
| `npm run spec` | The specification gate: `cargo test --workspace --lib --bins --tests` (no doctest pass), `lake build`, the web and script tests, the type check, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo audit` and `npm audit`, then Exegra against `specifications/spec.jsonc` (its `claims` and `validate` run alongside the tests) and the requirement-to-evidence check (`scripts/gate-evidence.mjs`). A tool that is missing is printed as NOT RUN and counted; `--require-all` fails on it. `npm run spec:browser` adds the three browser suites. `node scripts/spec-gate.mjs --no-test --allow-recorded` re-reads the recorded results. See `specifications/README.md` |

### Tiers

A routine check has to be quick enough to run before every change is stacked, so the Rust test binaries
are in two tiers, listed with their measured times in `scripts/test-tiers.json`:

- **Routine**: the unit tests of every package and the integration tests that run in seconds. The
  budget is two minutes of test time, compilation excluded, on the development machine; the list holds
  the budget and the measured total, and the gate fails when the total passes it.
- **Full**: everything, including the binaries kept out of the routine tier. Each of those is in the
  list with its measured time and the reason it is out (the whole-specification comparisons with Exegra,
  the Lean correspondence, the running-service suites). The gate (`npm run spec`) runs the full tier.

The gate also fails when a test binary exists that is in neither tier, or an entry names one that does
not, so a new test file has to be given a tier in the same change. Run builds with
`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2`: the machine has 16 GB.

### The test suite budget

The gate has a wall-time budget of `fullBudgetSeconds` (300) in `scripts/test-tiers.json`: the whole run, the
`time: N s in all` line, with the `--browser` suites left out. "The gate fits its wall-time budget" fails when it
passes. The test phase (`cargo test --workspace --lib --bins --tests` build and run, `lake build`, the web and
script node tests, `tsc`) is held to the same number, and every test binary's run has a cap of
`binaryCapSeconds` (90). The gate times each step by wall clock and each binary from cargo's `finished in` line,
from the run it makes. The check "the test suite fits its budget" fails when the phase total passes the budget or
any binary passes the cap, and it names the steps and binaries over. No flag skips or waives it.
`--no-test --allow-recorded` judges the measurement stored in the gate record, and fails if there is none.
`node scripts/test-tiers.mjs check` judges the `measured` record in the tier list.

What keeps the gate inside it besides fast tests:

- One `specc check-all` process runs every freshness check (`check`, `check-web`, `check-e2e` twice,
  `check-catalogue`, `check-conformance` twice, `check-deploy`, `lint`) and reports each apart; the gate prints
  one line per check as before. The separate `specc` commands still work.
- Exegra `claims` and `validate` are started before the tests and awaited before the evidence step. They are the
  only work run beside the tests, which keep `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=2`.
- There is no doctest pass (rustdoc runs once per crate). A code example in a doc comment is a `text` block, or an
  ordinary test when it is a check.

The way under the budget is to make tests faster, fold test binaries together, or remove tests that do not
prove a requirement. Raising `fullBudgetSeconds` or `binaryCapSeconds` needs a recorded owner decision, written
into the tier list with the reason; a change to either number is not a fix for a slow suite.

| Command | What runs |
|---|---|
| `npm run test:routine` | The routine tier: `cargo test --workspace` on the unit tests and the routine binaries (with the backend's `development` feature), then the web tests. Fails when its test time passes the budget |
| `npm run test:changed` | Only what the change touches: the files `git diff --name-only` names against the base (`--base <ref>`, default `integration`, else `main`) select the packages that own them and every package that depends on those, and their test binaries from both tiers run; the web tests and type check run when `web/` changed, the script tests when `scripts/` changed, Exegra validation and the specc freshness checks when `specifications/` changed. The very slow binaries are skipped unless `--slow`; `--dry-run` prints the plan |
| `npm run test:module -- <module>` | One module of the specification (a component id such as `kernel` or `mail-dispatcher`; `--list` names them): Exegra evaluates the module's claims in one process, the specc freshness checks run, the system-differential test runs the module's scenarios only (`STRATA_MODULE_SCENARIOS_FILE`), and the generated journeys of the uiScenarios that verify its claims run. Sets `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2`, fails when any step fails or is killed or the run passes 120 s (`--budget`), and records the step times and the machine's peak used memory in `var/module-runs/<module>.json`. `--dry-run` prints the plan |
| `npm run test:tiers` | The tier check alone: every test binary is in a tier. Reads manifests, builds nothing |
| `node scripts/test-tiers.mjs times <cargo test log> [--write] [--steps <json>] [--machine <note>]` | Times every binary in a `cargo test --workspace` log (the log must keep cargo's `Running` lines, which the gate's `var/test-results/cargo-test.txt` does). `--write` records the times, the marks on the very slow ones, and a `measured` record (date, machine, total, per-step seconds from `--steps`, per-binary seconds) in the tier list |

The two whole-specification comparisons with Exegra (`crates/system-differential/tests/exegra.rs`
and `crates/spec-compiler/tests/strata_differential.rs`) get their traces from one Exegra process per
job (`scripts/exegra-traces.mjs`, `STRATA_TRACE_SHARDS` and `STRATA_DIFFERENTIAL_JOBS`, two by
default) that loads the specification once; `exegra trace` once per scenario loaded it once per
scenario.

Dependencies are optimised in dev builds (`[profile.dev.package."*"]` in `Cargo.toml`) because the
tests run Argon2id, signature checks and SQLite; crates no test calls are listed there at the default
level to shorten a cold build.

`node scripts/shots.mjs [base-url] [filter]` captures screenshots of a running stack into
`var/shots/` for visual review; the browser tests also save theirs under
`tests/e2e/screenshots/`. `python scripts/covers.py` redraws the cover plates.

### Run history

Every gate run writes a `gate` record, pass or fail, and every gate test run writes a `tests` record, to
`var/runs/<kind>/<UTC second>.json` (`var/` is gitignored). The module is `scripts/run-history.mjs`; the
records are written atomically (a temporary file, then a rename), and each kind keeps its newest runs only:
10 by default, or `STRATA_RUNS_KEEP` (a whole number of at least 1).

- The `gate` record holds the start time, the total seconds, the commit and whether its tree had changes, the
  flags, the verdict (`passed`, `failed`, or `stopped` when the run ended part way), the failed and not-run check
  names, and each command as a step: name, command, seconds, ok, and the check lines that followed it with their
  pass or fail. A run stopped by an error or a kill still records what ran (the record is written on process exit).
- The `tests` record holds each test binary (package, target, label, seconds, status, passed, failed) and each
  test that ran (package, binary, name, seconds, ok), with the test phase's steps. Per-test seconds are present
  only when the run reported them (`perTestTimes`).

`node scripts/runs.mjs [gate|tests] [--json]` prints the latest run of a kind, with each time's change in
seconds (Δ) against the run before it. A gate run lists its steps slowest first and the total; a test run lists
the 20 slowest binaries and the 20 slowest tests. A time that grew by more than 20% is marked `REGRESSED`.

Per-test times are not in the gate's test record. libtest prints them only with
`-Z unstable-options --report-time`, which needs `RUSTC_BOOTSTRAP=1` in the environment. Setting that variable
changes cargo's build fingerprint: on `cargo test -p strata-spec-expr --test spec_expr_it`, setting it after an
unset build recompiled `quote`, `strata-spec-expr` and `strata-spec-parts` (about 47 s), and every unset/set
switch in a shared target directory repeats that. The gate therefore runs cargo test with no flag and reads each
binary's time from `finished in`. Running the built binaries directly with `RUSTC_BOOTSTRAP=1 <exe> -Z unstable-options --report-time`
needs no rebuild, but it runs every test a second time, so it is not the gate's path. The test record reads
per-test times when a log carries them (the parser handles both forms).

## Environment

| Variable | Service | Default |
|---|---|---|
| `STRATA_SERVICE_TOKEN` | both | none; required, at least 24 characters |
| `STRATA_DEV` | both | unset; `1` enables development logins and fixture endpoints |
| `STRATA_BACKEND_ADDR` | backend | `127.0.0.1:4101` (must be loopback) |
| `STRATA_STORE`, `STRATA_DB` | backend | `sqlite`, `var/strata.db` (the control database) |
| `STRATA_TENANT_FILES` | backend | `var/strata-tenants` (one `<tenant>.db` per tenant) |
| `STRATA_TENANTS`, `STRATA_LEAN_DIR` | backend | `tenants`, `lean` |
| `STRATA_SESSION_TTL_MS`, `STRATA_SESSION_IDLE_MS` | backend | 12 hours, 2 hours |
| `STRATA_BFF_ADDR`, `STRATA_BACKEND_URL` | BFF | `127.0.0.1:4100`, `http://127.0.0.1:4101` |
| `STRATA_SITES` | BFF | `127.0.0.1=fieldnotes,localhost=fieldnotes,tidewater.localhost=tidewater` |
| `STRATA_ORIGINS` | BFF | every site host on the BFF port and on 5173 |
| `STRATA_WEB_DIST` | BFF | `web/dist` |

### Resource limits

Every limit refuses with `429` (or closes the connection) and none of them is a quality knob: a
deployment sets them from the memory and cores it has.

| Variable | Service | Default |
|---|---|---|
| `STRATA_HEADER_TIMEOUT_SECS`, `STRATA_REQUEST_TIMEOUT_SECS` | both | 10, 30 (a request over its time is answered `408`; sockets are not subject to the second) |
| `STRATA_MAX_CONNECTIONS` | both | 2048 |
| `STRATA_WRITE_IDLE_TIMEOUT_SECS` | both | 30 (a connection whose client has not read for this long while there are bytes to send is dropped) |
| `STRATA_HOSTS_MAX_AGE_SECS`, `STRATA_HOSTS_MISS_INTERVAL_SECS` | gateway | 60, 5 (how old the tenant hosts learned from the backend may be; the least time between two calls for them) |
| `STRATA_TRUSTED_PROXIES` | BFF | none. Comma-separated proxy addresses or CIDR networks (`10.0.0.0/8`, as a load balancer in a VPC has no fixed address); only their `X-Forwarded-For` is believed, the rightmost hop that is not itself a trusted proxy is the visitor, and from any other peer the header is ignored. Without it every visitor behind a reverse proxy shares the proxy's address |
| `STRATA_BFF_SOCKETS_PER_SESSION`, `STRATA_BFF_SOCKETS_PER_SOURCE` | BFF | 8, 32 |
| `STRATA_SOCKETS_PER_SESSION`, `STRATA_SOCKETS_PER_SOURCE` | backend | 8, 32 |
| `STRATA_DIAG_PER_SOCKET`, `STRATA_DIAG_PER_SOURCE` | backend | 50 per socket, 200 per source per minute |
| `STRATA_LOGINS_PER_SOURCE` | backend | 30 per source per minute |
| `STRATA_ARGON2_MEMORY_MIB`, `STRATA_ARGON2_WAIT_MS` | backend | 64 (three 19 MiB verifications at once), 3000 |
| `STRATA_ARGON2_COST_MEMORY_KIB`, `STRATA_ARGON2_COST_ITERATIONS`, `STRATA_ARGON2_COST_PARALLELISM` | backend | 19456 KiB, 2, 1 (the floor; below it the backend refuses to start) |
| `STRATA_LAB_WORKERS`, `STRATA_LAB_QUEUE`, `STRATA_LAB_RUNS_PER_TENANT` | backend | 2, 4, 2 |
| `STRATA_TENANT_WRITER` | backend | on. `off` decides each intent on its own with optimistic retries instead of through the tenant's writer (D-PERF-1), for comparison |
| `STRATA_PG_CA_FILE` | backend | none. PEM certificates the PostgreSQL server's certificate is verified against, besides the Web PKI roots (Amazon RDS's bundle, for example) |
| `STRATA_VERIFY_INTERVAL_MS` | backend | 60000 (and one Lean build at a time on the whole backend) |

The BFF states the visitor's source to the backend in `x-strata-source`, replacing anything a
browser sent under that name. A backend call without it (an operator's tool) is not limited per
source.
