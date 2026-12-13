module strata.types.

type $SpecTimeUnit :: Ms() | Us().
derive $SpecTimeUnit :: [eq, cmp].
note $SpecTimeUnit :: doc("scenarios.timeUnit vocabulary (ms|us in this dump); ticks are logical time (specifications/README.md Behaviour models: Ticks).").

type $SpecFaultKind :: EnableTransition() | DisableTransition() | DropEvent() | LoseEvent() | DelayEvent() | InjectEvent() | RetryEvent() | DuplicateEvent() | PauseInstance() | CrashInstance().
derive $SpecFaultKind :: [eq, cmp].
note $SpecFaultKind :: doc("faults.kind vocabulary; per-kind field profiles are in census.txt (decision 6 of convert_scenarios.py).").

type $SpecFailureModeKind :: Stop() | Loss() | DependencyOutage() | Crash() | ClockSkew() | Other() | Partition() | PartialApply() | ConcurrentChange() | Delay() | Duplicate().
derive $SpecFailureModeKind :: [eq, cmp].
note $SpecFailureModeKind :: doc("failureModes.kind vocabulary.").

type $SpecFailureModeScope :: Process() | Instance() | Provider() | Zone().
derive $SpecFailureModeScope :: [eq, cmp].
note $SpecFailureModeScope :: doc("failureModes.scope vocabulary; reused for SpecFaultModelBound.scope (same scope words; bounds corpus value is zone only).").

type $SpecFailureModelling :: Exercised() | NotModelled().
derive $SpecFailureModelling :: [eq, cmp].
note $SpecFailureModelling :: doc("failureModes.modelling vocabulary: exercised = a scenario fault realises the mode (README Behaviour models); not-modelled carries a modellingNote saying what answers it instead.").

type $SpecRatePer :: Day() | Week() | Month() | Year() | Minute() | Hour().
derive $SpecRatePer :: [eq, cmp].
note $SpecRatePer :: doc("failureModes.rate.per vocabulary (planning-estimate rates, assumption a-planning-rates).").

type $SpecImportLibrary :: Sqlite() | Postgres().
derive $SpecImportLibrary :: [eq, cmp].
note $SpecImportLibrary :: doc("imports.library vocabulary (external engines bound by imports.bind).").

type $SpecScenarioStep :: SpecScenarioStep(at: u64, event: str, payload: option(map(str, adt(strata.types.Value, []))), note: option(str)).
derive $SpecScenarioStep :: [eq, cmp].
note $SpecScenarioStep :: doc("scenarios.steps[] element: at = tick (logical time), event = events-section id (str cross-ref), payload = the event's payload fields as a $Value map (decision 4: 203 distinct key shapes corpus-wide, constant per event; values are str/int/bool scalars only), note = free text where present.").

type $SpecScenarioRoute :: SpecScenarioRoute(event: str, behavior: str, by: str, field: str).
derive $SpecScenarioRoute :: [eq, cmp].
note $SpecScenarioRoute :: doc("scenarios.routes[] element (253/253 one shape): routes a step event to a behavior payload field by key (by='key' in this dump); all four are str cross-references/keys.").

type $SpecScenarioMetrics :: SpecScenarioMetrics(quantiles: array(str)).
derive $SpecScenarioMetrics :: [eq, cmp].
note $SpecScenarioMetrics :: doc("scenarios.metrics (12 perf scenarios): quantile labels as written (['0.5','0.9','0.99'] in every occurrence).").

type $SpecScenario :: SpecScenario(id: str, name: str, description: option(str), behaviors: array(str), steps: array(adt(strata.types.SpecScenarioStep, [])), faults: option(array(str)), faultModel: option(str), timeUnit: option(adt(strata.types.SpecTimeUnit, [])), routes: option(array(adt(strata.types.SpecScenarioRoute, []))), tags: option(array(str)), horizon: option(str), workloads: option(array(str)), seed: option(str), maxSteps: option(u64), output: option(str), metrics: option(adt(strata.types.SpecScenarioMetrics, [])), stopAt: option(str), premises: option(array(str))).
derive $SpecScenario :: [eq, cmp].
note $SpecScenario :: doc("scenarios[] item (957): a runnable behaviour-model scenario - behaviors (str cross-refs) driven by timed event steps, optionally with fault ids, a faultModel id, routes and perf-only fields (timeUnit/horizon/workloads/seed/maxSteps/output/metrics/stopAt, the perf-* scenarios). faults/faultModel/workloads are str cross-references to the faults/faultModels/workloads sections; premises are assumption ids. Not the simulation-engine $Scenario of the types section (see module docstring).").

type $SpecFaultWindow :: SpecFaultWindow(at: u64, until: u64).
derive $SpecFaultWindow :: [eq, cmp].
note $SpecFaultWindow :: doc("faults.window (4 pause-instance faults, one shape): tick window [at, until) during which the instance is paused.").

type $SpecFault :: SpecFault(id: str, name: str, kind: adt(strata.types.SpecFaultKind, []), description: str, transition: option(str), event: option(str), at: option(u64), realises: option(str), payload: option(map(str, adt(strata.types.Value, []))), occurrence: option(u64), by: option(u64), behavior: option(str), instance: option(u64), attempts: option(u64), window: option(adt(strata.types.SpecFaultWindow, [])), restartAfter: option(u64), notify: option(str)).
derive $SpecFault :: [eq, cmp].
note $SpecFault :: doc("faults[] item (911): one fault injection Exegra can apply to a scenario. kind selects the profile (census.txt decision 6): enable/disable-transition carry transition; inject-event carries at+event(+payload); delay/drop/duplicate-event carry event(+by/occurrence); pause-instance carries behavior+instance+window; crash-instance at+behavior+instance; retry-event attempts+event. transition/event/behavior/notify/realises are str cross-references (realises names a failureModes id). payload is a $Value map as in SpecScenarioStep (43 shapes, 64 occurrences, values scalar).").

type $SpecFailureModeRate :: SpecFailureModeRate(value: u64, per: adt(strata.types.SpecRatePer, []), source: str).
derive $SpecFailureModeRate :: [eq, cmp].
note $SpecFailureModeRate :: doc("failureModes.rate (67/67 one shape): planning-estimate rate value per SpecRatePer, source = assumption id (str cross-ref; a-planning-rates in this dump).").

type $SpecFailureMode :: SpecFailureMode(id: str, name: str, kind: adt(strata.types.SpecFailureModeKind, []), target: str, scope: adt(strata.types.SpecFailureModeScope, []), rate: adt(strata.types.SpecFailureModeRate, []), description: str, modelling: adt(strata.types.SpecFailureModelling, []), modellingNote: option(str)).
derive $SpecFailureMode :: [eq, cmp].
note $SpecFailureMode :: doc("failureModes[] item (67): a failure the design must survive, with planning rate and modelling status. target is a str cross-reference (27 distinct values naming components, events and actors heterogeneously in this dump).").

type $SpecFaultModelBound :: SpecFaultModelBound(scope: adt(strata.types.SpecFailureModeScope, []), maxConcurrent: u64, source: str).
derive $SpecFaultModelBound :: [eq, cmp].
note $SpecFaultModelBound :: doc("faultModels.bounds[] element (3/3 one shape): at most maxConcurrent modes of this scope exercised at once; source = decision id (str cross-ref).").

type $SpecFaultModel :: SpecFaultModel(id: str, name: str, environment: str, description: str, modes: array(str), bounds: option(array(adt(strata.types.SpecFaultModelBound, [])))).
derive $SpecFaultModel :: [eq, cmp].
note $SpecFaultModel :: doc("faultModels[] item (5): a named set of failureModes ids (modes, str cross-refs) for one environment (str cross-ref), with optional concurrency bounds.").

type $SpecUiLocator :: SpecUiLocator(role: str, name: option(str), namePattern: option(str)).
derive $SpecUiLocator :: [eq, cmp].
note $SpecUiLocator :: doc("UI element locator (within/element/a/b objects, 99 occurrences): role is required; exactly 3 shapes occur - {role}, {role,name}, {role,namePattern} - unified here by optionals (name and namePattern never co-occur).").

type $SpecUiCookieAttributes :: SpecUiCookieAttributes(httpOnly: bool, secure: bool, sameSite: str, path: str, hostPrefix: option(bool)).
derive $SpecUiCookieAttributes :: [eq, cmp].
note $SpecUiCookieAttributes :: doc("Cookie attributes object (expectCookie x1, setCookie x1): httpOnly/secure/sameSite/path in both; hostPrefix only in the expectCookie occurrence.").

type $SpecUiClickItem :: SpecUiClickItem(title: str).
derive $SpecUiClickItem :: [eq, cmp].
note $SpecUiClickItem :: doc("clickAction.item (4/4 one shape): the desk item acted on, by title.").

type $SpecUiViewport :: SpecUiViewport(width: u64, height: u64).
derive $SpecUiViewport :: [eq, cmp].
note $SpecUiViewport :: doc("uiScenarios.viewport (1 occurrence, ui-phone-layout).").

type $SpecUiStep :: Goto(screen: str, params: option(map(str, str)), host: option(str)) | ExpectTitle(text: str) | ExpectRole(role: str, name: option(str), namePattern: option(str), level: option(u64), state: option(str), within: option(adt(strata.types.SpecUiLocator, [])), timeoutMs: option(u64)) | ExpectCount(role: str, count: u64, level: option(u64), name: option(str), namePattern: option(str), within: option(adt(strata.types.SpecUiLocator, []))) | ExpectNoText(text: str) | ExpectAttribute(attribute: str, value: option(str), pattern: option(str), role: option(str), name: option(str), timeoutMs: option(u64)) | RecordRequests(value: str) | ExpectNoRequest(log: str, path: str) | Mark(value: str) | Click(role: str, name: option(str), namePattern: option(str), within: option(adt(strata.types.SpecUiLocator, []))) | ExpectScreen(screen: str, params: map(str, str)) | ExpectText(text: option(str), pattern: option(str), within: option(adt(strata.types.SpecUiLocator, [])), timeoutMs: option(u64)) | ExpectNoReload(value: str) | Back() | Fill(form: option(str), field: option(str), role: option(str), name: option(str), value: str) | Press(value: str) | GotoPath(path: str) | ExpectStatus(value: u64) | ExpectRequests(log: str, to: str, atLeast: option(u64), fromWorker: option(bool), only: option(bool)) | ApiCall(method: str, path: str, as: option(str), anonymous: option(bool), host: option(str), headers: option(map(str, str)), body: option(map(str, adt(strata.types.Json, []))), expectStatus: option(u64), expectJson: option(map(str, adt(strata.types.Json, []))), expectBodyIncludes: option(array(str)), expectBodyExcludes: option(array(str)), capture: option(map(str, str))) | Submit(form: str) | ExpectLog(service: str, event: str, fields: map(str, str)) | ExpectCookie(name: str, absent: option(bool), attributes: option(adt(strata.types.SpecUiCookieAttributes, []))) | ClickAction(action: str, item: option(adt(strata.types.SpecUiClickItem, [])), confirm: option(bool)) | SwitchBrowser(value: str) | Capture(name: str, from: str, cookie: option(str), element: option(adt(strata.types.SpecUiLocator, []))) | Focus(role: str, name: str) | WaitFor(event: str) | LogScan(forbid: array(str)) | GoOffline() | GoOnline() | Emulate(colorScheme: option(str), mobile: option(bool), touch: option(bool)) | Reload() | AxeScan() | ExpectNoOverflow() | ExpectBeside(a: adt(strata.types.SpecUiLocator, []), b: adt(strata.types.SpecUiLocator, []), side: str) | SetCookie(name: str, value: str, host: str, attributes: adt(strata.types.SpecUiCookieAttributes, [])) | ExpectNoEvent(event: str, forMs: u64).
derive $SpecUiStep :: [eq, cmp].
note $SpecUiStep :: doc("uiScenarios.steps[] element (935 steps): a single-key {verb: payload} object in the dump, one variant per verb (38 verbs, first-appearance order). Scalar payloads ride on field `value`; empty-object payloads (back/reload/goOffline/goOnline/axeScan/expectNoOverflow) are zero-field variants. apiCall.body/expectJson are the $Json fallback (decision 5); everything else is typed inline or via SpecUiLocator/SpecUiCookieAttributes/SpecUiClickItem.").

type $SpecUiScenario :: SpecUiScenario(id: str, name: str, description: str, steps: array(adt(strata.types.SpecUiStep, [])), verifies: option(array(str)), browsers: option(array(str)), viewport: option(adt(strata.types.SpecUiViewport, []))).
derive $SpecUiScenario :: [eq, cmp].
note $SpecUiScenario :: doc("uiScenarios[] item (46): a browser journey (Exegra UI scenario) - verb steps, optionally verifying requirement/claim ids (verifies, str cross-refs), named browser contexts (browsers, str) and a viewport.").

type $SpecImportVersions :: SpecImportVersions(min: str, below: str).
derive $SpecImportVersions :: [eq, cmp].
note $SpecImportVersions :: doc("imports.versions (5/5 one shape): version range as written (min inclusive, below exclusive; '2.0.0'/'3.0.0' in this dump).").

type $SpecImportBind :: Element(element: str, to: str, note: str) | Event(event: str, to: str, note: str).
derive $SpecImportBind :: [eq, cmp].
note $SpecImportBind :: doc("imports.bind[] element (10): binds one library element or event (str cross-ref into the library, e.g. sqlite__database) to a spec object (to, str cross-ref) with a note. Exactly one of element/event per bind.").

type $SpecImport :: SpecImport(id: str, library: adt(strata.types.SpecImportLibrary, []), as: str, versions: adt(strata.types.SpecImportVersions, []), description: str, bind: array(adt(strata.types.SpecImportBind, []))).
derive $SpecImport :: [eq, cmp].
note $SpecImport :: doc("imports[] item (5): an external library bound into the spec under the alias `as` (str; cellsq/cellpg/... prefixes are the __ event heads seen in scenario steps), with a version range and element/event binds.").
