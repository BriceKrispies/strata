// The telemetry catalogue of the specification (D-TEL-2): checks it and generates from it.
//
//   node scripts/telemetry.mjs check      refuse a catalogue that breaks OBS-6101..OBS-6108 and a generated
//                                         or hand-written monitoring file that is stale or cites an
//                                         undeclared metric
//   node scripts/telemetry.mjs generate   write the files below from the specification
//
// Generated (never edited by hand):
//   deploy/monitoring/strata.rules.yaml                 Prometheus/Mimir rules (a ruler outside Grafana)
//   deploy/grafana/alerting/strata-alert-rules.yaml     the same alerts as Grafana-managed alert rules
//   deploy/grafana/dashboards/strata-overview.json      the dashboard of the local stack and of the operator
//
// The tables are the caseTables `cases-telemetry-*` and `cases-budget-measurement` of the
// specification. Rules and queries here are text over those tables; nothing is read from the code.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseJsonc } from './jsonc.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SERIES_BOUND = 250000; // OBS-6103: half of OPS-339
const RULES = 'deploy/monitoring/strata.rules.yaml';
const GRAFANA_RULES = 'deploy/grafana/alerting/strata-alert-rules.yaml';
const DASHBOARD = 'deploy/grafana/dashboards/strata-overview.json';
const SERVICE_JOBS = { runtime: 'strata-runtime', gateway: 'strata-gateway' };

// ---- reading the specification ---------------------------------------------------------------

export function loadSpec(dir = path.join(root, 'specifications')) {
  const manifest = parseJsonc(fs.readFileSync(path.join(dir, 'spec.jsonc'), 'utf8'));
  const merged = {};
  for (const part of manifest.specParts) {
    const j = parseJsonc(fs.readFileSync(path.join(dir, part), 'utf8'));
    for (const [k, v] of Object.entries(j)) if (Array.isArray(v)) (merged[k] ??= []).push(...v);
  }
  return merged;
}

// The rows of a markdown table of a case table, as objects keyed by column.
export function tableRows(spec, id) {
  const t = (spec.caseTables ?? []).find((x) => x.id === id);
  if (!t) throw new Error(`the specification has no case table ${id}`);
  const lines = t.body.split('\n').filter((l) => l.startsWith('|'));
  const cols = lines[0].split('|').slice(1, -1).map((c) => c.trim());
  return lines.slice(2).map((l) => {
    const cells = l.split('|').slice(1, -1).map((c) => c.trim());
    if (cells.length !== cols.length) throw new Error(`${id}: a row has ${cells.length} cells, expected ${cols.length}: ${l}`);
    return Object.fromEntries(cols.map((c, i) => [c, cells[i]]));
  });
}

const list = (s) => (s ? s.split(',').map((x) => x.trim()).filter(Boolean) : []);

export function loadCatalogue(spec) {
  const labels = new Map(tableRows(spec, 'cases-telemetry-labels').map((r) => [r.Case, { bound: Number(r.Bound), values: r.Values }]));
  const buckets = new Map(tableRows(spec, 'cases-telemetry-buckets').map((r) => [r.Case, { unit: r.Unit, bounds: list(r.Bounds).map(Number) }]));
  const metrics = tableRows(spec, 'cases-telemetry-metrics').map((r) => ({
    name: r.Case, prom: r.Prometheus, type: r.Type, unit: r.Unit, labels: list(r.Labels), buckets: r.Buckets, emitters: list(r.Emitter), meaning: r.Meaning,
  }));
  const processes = new Map(tableRows(spec, 'cases-telemetry-processes').map((r) => [r.Case, Number(r.Instances)]));
  const slos = tableRows(spec, 'cases-telemetry-objectives').map((r) => ({
    id: r.Case, requirement: r.Requirement, kind: r.Kind, metric: r.Metric, selector: r.Selector, threshold: r.Threshold === '' ? null : Number(r.Threshold),
    objective: Number(r.Objective), surface: r.Surface,
  }));
  const alerts = tableRows(spec, 'cases-telemetry-alerts').map((r) => ({
    id: r.Case, expr: r.Expression, for: r.For, severity: r.Severity, runbook: r.Runbook, summary: r.Summary,
  }));
  const spans = tableRows(spec, 'cases-telemetry-spans');
  const logs = tableRows(spec, 'cases-telemetry-logs');
  return { labels, buckets, metrics, processes, slos, alerts, spans, logs };
}

// ---- names ------------------------------------------------------------------------------------

// The Prometheus name of an OpenTelemetry metric (the translation of the Prometheus OTLP receiver).
export function promName(m) {
  if (m.type === 'native') return m.name;
  let n = m.name.replace(/\./g, '_');
  if (m.unit === 's') n += '_seconds';
  if (m.type === 'counter') n += '_total';
  return n;
}

// Every series name a metric produces in Prometheus.
export function seriesNames(m) {
  return m.type === 'histogram' ? [`${m.prom}_bucket`, `${m.prom}_sum`, `${m.prom}_count`] : [m.prom];
}

// The metric names a text cites, as the `strata_` or `otelcol_` words in it.
export function citedNames(text) {
  return [...new Set(text.match(/\b(?:strata|otelcol)_[a-z0-9_]+/g) ?? [])];
}

// The label matchers of an objective's selector as PromQL text, without braces.
export function selectorMatchers(selector) {
  if (!selector) return [];
  const m = /^([a-z_]+)(=|~)(.+)$/.exec(selector);
  if (!m) throw new Error(`bad selector ${selector}`);
  const [, label, op, value] = m;
  return op === '=' ? [`${label}="${value}"`] : [`${label}=~"${list(value).join('|')}"`];
}

// ---- the series bound -------------------------------------------------------------------------

export function worstCaseSeries(cat) {
  let total = 0;
  const perMetric = [];
  for (const m of cat.metrics) {
    let combos = 1;
    for (const l of m.labels) combos *= cat.labels.get(l)?.bound ?? NaN;
    const perCombo = m.type === 'histogram' ? cat.buckets.get(m.buckets).bounds.length + 3 : 1;
    const emitters = m.emitters.map((e) => cat.processes.get(e) ?? NaN);
    const instances = emitters.reduce((a, b) => a + b, 0);
    const n = combos * perCombo * instances;
    perMetric.push({ name: m.name, series: n });
    total += n;
  }
  return { total, perMetric };
}

// ---- the rules --------------------------------------------------------------------------------

const BURN = [
  { tier: 'fast', severity: 'page', rate: 14.4, short: '5m', long: '1h', for: '2m' },
  { tier: 'slow', severity: 'ticket', rate: 6, short: '30m', long: '6h', for: '15m' },
];

function sloParts(cat, s, window) {
  const m = cat.metrics.find((x) => x.name === s.metric);
  const sel = selectorMatchers(s.selector);
  const braces = (extra = []) => {
    const all = [...sel, ...extra];
    return all.length ? `{${all.join(',')}}` : '';
  };
  if (s.kind === 'latency') {
    return {
      good: `sum(rate(${m.prom}_bucket${braces([`le="${s.threshold}"`])}[${window}]))`,
      total: `sum(rate(${m.prom}_count${braces()}[${window}]))`,
    };
  }
  if (s.kind === 'availability') {
    return {
      good: `sum(rate(${m.prom}_count${braces(['status_class!="server_error"'])}[${window}]))`,
      total: `sum(rate(${m.prom}_count${braces()}[${window}]))`,
    };
  }
  return { good: `sum(rate(${m.prom}${braces()}[${window}]))`, total: `sum(rate(${m.prom.replace(/_total$/, '')}_total[${window}]))` };
}

// The share of bad events over a window.
function badShare(cat, s, window) {
  const { good, total } = sloParts(cat, s, window);
  return `(1 - ${good} / ${total})`;
}

const pascal = (id) => id.split('-').map((w) => w[0].toUpperCase() + w.slice(1)).join('');

export function buildRules(cat) {
  const rules = [];
  for (const s of cat.slos) {
    const budget = Number((1 - s.objective).toFixed(6));
    for (const b of BURN) {
      rules.push({
        id: `strata-${s.id}-${b.tier}-burn`,
        alert: `Strata${pascal(s.id)}${b.tier === 'fast' ? 'FastBurn' : 'SlowBurn'}`,
        expr: `${badShare(cat, s, b.short)} / ${budget} > ${b.rate} and ${badShare(cat, s, b.long)} / ${budget} > ${b.rate}`,
        for: b.for,
        labels: { severity: b.severity, surface: s.surface, slo: s.id, requirement: s.requirement },
        summary: `The error budget of ${s.id} (${s.requirement}) burns at more than ${b.rate} times its rate over ${b.short} and ${b.long}.`,
        runbook: 'read-diagnostics',
      });
    }
  }
  for (const a of cat.alerts) {
    rules.push({
      id: `strata-${a.id}`,
      alert: `Strata${pascal(a.id)}`,
      expr: a.expr,
      for: a.for,
      labels: { severity: a.severity, surface: 'platform' },
      summary: a.summary,
      runbook: a.runbook,
    });
  }
  return rules;
}

const q = (s) => JSON.stringify(s);

export function renderPrometheusRules(rules) {
  const out = ['# @generated by scripts/telemetry.mjs from specifications/ (D-TEL-2). Do not edit; change the specification and run `node scripts/telemetry.mjs generate`.',
    '# Load into the ruler of the metrics store (Mimir ruler, Prometheus rule_files, or Grafana\'s data source managed rules).', 'groups:', '  - name: strata', '    interval: 1m', '    rules:'];
  for (const r of rules) {
    out.push(`      - alert: ${r.alert}`, `        expr: ${q(r.expr)}`, `        for: ${r.for}`, '        labels:');
    for (const [k, v] of Object.entries(r.labels)) out.push(`          ${k}: ${q(v)}`);
    out.push('        annotations:', `          summary: ${q(r.summary)}`, `          runbook_operation: ${q(r.runbook)}`);
  }
  return out.join('\n') + '\n';
}

// Grafana alert rule provisioning (file provisioning, apiVersion 1). The file is JSON, which is YAML.
export function renderGrafanaRules(rules) {
  const body = {
    apiVersion: 1,
    groups: [{
      orgId: 1, name: 'strata', folder: 'Strata', interval: '1m',
      rules: rules.map((r) => ({
        uid: r.id.slice(0, 40), title: r.alert, condition: 'C',
        data: [
          { refId: 'A', relativeTimeRange: { from: 3600, to: 0 }, datasourceUid: 'prometheus', model: { refId: 'A', expr: r.expr, instant: true, intervalMs: 1000, maxDataPoints: 43200 } },
          { refId: 'B', datasourceUid: '__expr__', model: { refId: 'B', type: 'reduce', expression: 'A', reducer: 'last', datasource: { type: '__expr__', uid: '__expr__' } } },
          { refId: 'C', datasourceUid: '__expr__', model: { refId: 'C', type: 'threshold', expression: 'B', conditions: [{ evaluator: { type: 'gt', params: [0] } }], datasource: { type: '__expr__', uid: '__expr__' } } },
        ],
        noDataState: 'OK', execErrState: 'Error', for: r.for,
        labels: r.labels, annotations: { summary: r.summary, runbook_operation: r.runbook },
      })),
    }],
  };
  return '# @generated by scripts/telemetry.mjs from specifications/ (D-TEL-2). Do not edit; change the specification and run `node scripts/telemetry.mjs generate`.\n# JSON is YAML. The data source uid is `prometheus`, the uid the grafana/otel-lgtm image gives its Prometheus; change it in an operator Grafana by provisioning a data source with that uid.\n' + JSON.stringify(body, null, 2) + '\n';
}

// ---- the dashboard ----------------------------------------------------------------------------

export function buildDashboard(cat) {
  const byName = (n) => cat.metrics.find((m) => m.name === n).prom;
  const DS = { type: 'prometheus', uid: '${ds_prometheus}' };
  let id = 0;
  let y = 0;
  const panels = [];
  const row = (title) => { panels.push({ id: ++id, type: 'row', title, collapsed: false, gridPos: { h: 1, w: 24, x: 0, y: y++ }, panels: [] }); };
  const ts = (title, exprs, unit, x, w = 8, h = 8, desc) => {
    panels.push({
      id: ++id, type: 'timeseries', title, description: desc ?? '', datasource: DS, gridPos: { h, w, x, y },
      fieldConfig: { defaults: { unit, custom: { lineWidth: 1, fillOpacity: 10 } }, overrides: [] },
      options: { legend: { displayMode: 'list', placement: 'bottom' }, tooltip: { mode: 'multi' } },
      targets: exprs.map(([expr, legend], i) => ({ refId: String.fromCharCode(65 + i), datasource: DS, expr, legendFormat: legend ?? '' })),
    });
    if (x + w >= 24) y += h;
  };
  const stat = (title, expr, unit, x) => {
    panels.push({ id: ++id, type: 'stat', title, datasource: DS, gridPos: { h: 4, w: 6, x, y }, fieldConfig: { defaults: { unit }, overrides: [] }, options: { reduceOptions: { calcs: ['lastNotNull'] } }, targets: [{ refId: 'A', datasource: DS, expr }] });
    if (x + 6 >= 24) y += 4;
  };
  const lat = (m, by = '', sel = '') => `histogram_quantile(0.99, sum by (le${by ? ', ' + by : ''}) (rate(${byName(m)}_bucket${sel}[$__rate_interval])))`;

  row('Gateway');
  const route = byName('strata.gateway.route.duration');
  stat('Requests per second', `sum(rate(${route}_count[$__rate_interval]))`, 'reqps', 0);
  stat('Server errors', `sum(rate(${route}_count{status_class="server_error"}[$__rate_interval])) / sum(rate(${route}_count[$__rate_interval]))`, 'percentunit', 6);
  stat('In flight', `sum(${byName('strata.gateway.requests.in_flight')})`, 'short', 12);
  stat('Live connections', `sum(${byName('strata.gateway.live.connections')})`, 'short', 18);
  ts('Requests by route class', [[`sum by (route_class) (rate(${route}_count[$__rate_interval]))`, '{{route_class}}']], 'reqps', 0);
  ts('p99 latency by route class', [[lat('strata.gateway.route.duration', 'route_class'), '{{route_class}}']], 's', 8);
  ts('Responses by status class', [[`sum by (status_class) (rate(${route}_count[$__rate_interval]))`, '{{status_class}}']], 'reqps', 16);
  ts('Slowest tenants (p99, gateway)', [[`topk(10, ${lat('strata.gateway.request.duration', 'tenant')})`, '{{tenant}}']], 's', 0, 12, 8, 'Tenants a process names (D-TEL-3); the rest are `other`.');
  ts('Quota refusals by tenant', [[`topk(10, sum by (tenant, resource) (rate(${byName('strata.quota.refusals')}[$__rate_interval])))`, '{{tenant}} {{resource}}']], 'reqps', 12, 12);

  row('Write path');
  const commit = byName('strata.commit.duration');
  ts('Intents by outcome', [[`sum by (outcome) (rate(${byName('strata.intents')}[$__rate_interval]))`, '{{outcome}}']], 'ops', 0);
  ts('Commit p50 and p99 (OPS-334 is 300 ms)', [[`histogram_quantile(0.5, sum by (le) (rate(${commit}_bucket[$__rate_interval])))`, 'p50'], [lat('strata.commit.duration'), 'p99']], 's', 8);
  ts('Refusals by error kind', [[`topk(10, sum by (intent, kind) (rate(${byName('strata.intent.refusals')}[$__rate_interval])))`, '{{intent}} {{kind}}']], 'ops', 16);
  const batch = byName('strata.writer.batch.size');
  ts('Writer batch size (p50, p99)', [[`histogram_quantile(0.5, sum by (le) (rate(${batch}_bucket[$__rate_interval])))`, 'p50'], [`histogram_quantile(0.99, sum by (le) (rate(${batch}_bucket[$__rate_interval])))`, 'p99']], 'short', 0);
  ts('Takeovers, fenced commits and conflicts', [[`sum(rate(${byName('strata.writer.takeovers')}[$__rate_interval]))`, 'takeovers'], [`sum(rate(${byName('strata.writer.fenced')}[$__rate_interval]))`, 'fenced'], [`sum(rate(${byName('strata.writer.conflicts')}[$__rate_interval]))`, 'conflicts']], 'ops', 8);
  ts('Store call p99 by operation', [[lat('strata.store.operation.duration', 'store, operation'), '{{store}} {{operation}}']], 's', 16);

  row('Live delivery, outbox and jobs');
  ts('Hub connections and active tenants', [[`sum(${byName('strata.hub.connections')})`, 'connections'], [`sum(${byName('strata.tenants.active')})`, 'active tenants']], 'short', 0);
  ts('Delivery lag p99', [[lat('strata.hub.delivery.lag'), 'p99']], 's', 8);
  ts('Outbox lag', [[`max(${byName('strata.outbox.lag')})`, 'oldest entry']], 's', 16);
  ts('Job start delay p99 (SCH-002 is 5 s)', [[lat('strata.job.start.delay'), 'p99']], 's', 0);
  ts('Job runs by result', [[`sum by (job_result) (rate(${byName('strata.job.runs')}[$__rate_interval]))`, '{{job_result}}']], 'ops', 8);
  ts('Copy share of delivery (CPY-010 is 95 percent)', [[`sum(rate(${byName('strata.delivery.requests')}{source="copy"}[$__rate_interval])) / sum(rate(${byName('strata.delivery.requests')}[$__rate_interval]))`, 'copy']], 'percentunit', 16);

  row('Identity');
  ts('Sign-in attempts', [[`sum by (method, result) (rate(${byName('strata.sign_in.attempts')}[$__rate_interval]))`, '{{method}} {{result}}']], 'ops', 0);
  ts('Session lookup p99 (IDN-015 is 20 ms)', [[lat('strata.session.lookup.duration'), 'p99']], 's', 8);

  row('Telemetry itself');
  ts('Processes reporting', [[`count by (job) (${byName('strata.build.info')})`, '{{job}}']], 'short', 0);
  ts('Dropped records', [[`sum by (signal, reason) (rate(${byName('strata.telemetry.dropped')}[$__rate_interval]))`, '{{signal}} {{reason}}'], [`sum(rate(${byName('strata.telemetry.tenant_label.overflow')}[$__rate_interval]))`, 'tenant label overflow']], 'ops', 8);
  ts('Collector export failures', [[`sum by (exporter) (rate(otelcol_exporter_send_failed_metric_points_total[$__rate_interval]))`, '{{exporter}}']], 'ops', 16);

  row('Logs and traces');
  panels.push({
    id: ++id, type: 'logs', title: 'Logs (filter by correlation id with the variable)', datasource: { type: 'loki', uid: '${ds_loki}' },
    gridPos: { h: 10, w: 24, x: 0, y: y }, options: { showTime: true, wrapLogMessage: true, enableLogDetails: true, sortOrder: 'Descending' },
    targets: [{ refId: 'A', datasource: { type: 'loki', uid: '${ds_loki}' }, expr: '{service_name=~"strata-.+"} | correlation=~".*$correlation.*"' }],
  });
  y += 10;
  panels.push({
    id: ++id, type: 'table', title: 'Slow or failed traces', datasource: { type: 'tempo', uid: '${ds_tempo}' },
    gridPos: { h: 10, w: 24, x: 0, y: y }, targets: [{ refId: 'A', datasource: { type: 'tempo', uid: '${ds_tempo}' }, queryType: 'traceql', query: '{ resource.service.name =~ "strata-.+" && (status = error || duration > 1s) }' }],
  });

  return {
    uid: 'strata-overview', title: 'Strata overview', tags: ['strata'], timezone: 'browser', schemaVersion: 39, version: 1,
    refresh: '30s', time: { from: 'now-1h', to: 'now' }, editable: true,
    description: '@generated by scripts/telemetry.mjs from specifications/ (D-TEL-2). Do not edit; change the specification and run `node scripts/telemetry.mjs generate`.',
    templating: {
      list: [
        { name: 'ds_prometheus', label: 'Metrics', type: 'datasource', query: 'prometheus', current: {}, hide: 0 },
        { name: 'ds_loki', label: 'Logs', type: 'datasource', query: 'loki', current: {}, hide: 0 },
        { name: 'ds_tempo', label: 'Traces', type: 'datasource', query: 'tempo', current: {}, hide: 0 },
        { name: 'correlation', label: 'Correlation id', type: 'textbox', query: '', current: { text: '', value: '' }, hide: 0 },
      ],
    },
    panels,
  };
}

export function dashboardExpressions(dash) {
  return dash.panels.flatMap((p) => (p.targets ?? []).map((t) => t.expr ?? '')).filter(Boolean);
}

// ---- generating and checking ------------------------------------------------------------------

export function generated(cat) {
  const rules = buildRules(cat);
  return {
    [RULES]: renderPrometheusRules(rules),
    [GRAFANA_RULES]: renderGrafanaRules(rules),
    [DASHBOARD]: JSON.stringify(buildDashboard(cat), null, 2) + '\n',
  };
}

export function check(spec, cat, read = (p) => (fs.existsSync(path.join(root, p)) ? fs.readFileSync(path.join(root, p), 'utf8') : null), listFiles = defaultList) {
  const errors = [];
  const err = (rule, msg) => errors.push(`${rule}: ${msg}`);
  const components = new Set((spec.components ?? []).map((c) => c.id));
  const contracts = new Set((spec.contracts ?? []).map((c) => c.id));
  const requirements = new Map((spec.claims ?? []).filter((c) => c.kind === 'requirement').map((c) => [c.ref, c]));

  // OBS-6101, OBS-6102: names, units, labels, emitters
  const seen = new Set();
  for (const m of cat.metrics) {
    if (seen.has(m.name)) err('OBS-6101', `metric ${m.name} is declared twice`);
    seen.add(m.name);
    if (!['counter', 'updowncounter', 'gauge', 'histogram', 'native'].includes(m.type)) err('OBS-6101', `${m.name}: unknown type ${m.type}`);
    if (m.type !== 'native' && m.unit === '') err('OBS-6101', `${m.name}: no unit`);
    if (m.type !== 'native' && promName(m) !== m.prom) err('OBS-6101', `${m.name}: the Prometheus name is ${promName(m)}, the table says ${m.prom}`);
    if (m.type === 'histogram' && !cat.buckets.has(m.buckets)) err('OBS-6101', `${m.name}: unknown bucket set ${m.buckets}`);
    if (m.type !== 'histogram' && m.buckets) err('OBS-6101', `${m.name}: buckets on a ${m.type}`);
    for (const l of m.labels) if (!cat.labels.has(l) || !(cat.labels.get(l).bound > 0)) err('OBS-6102', `${m.name}: label ${l} has no declared bound`);
    for (const e of m.emitters) if (!components.has(e)) err('OBS-6101', `${m.name}: emitter ${e} is not a component`);
    if (m.labels.includes('tenant') !== /Tenant-scoped/.test(m.meaning)) err('OBS-6104', `${m.name}: the tenant label and the words "Tenant-scoped" must go together`);
  }
  const tenantScoped = cat.metrics.filter((m) => m.labels.includes('tenant')).length;
  if (tenantScoped !== 4) err('OBS-6104', `D-TEL-3 names four tenant-scoped metrics, the catalogue has ${tenantScoped}`);
  for (const f of cat.logs.flatMap((r) => list(r.Fields))) if (/password|secret|token\b|content|body/i.test(f) && !/^csrf/.test(f)) err('OBS-003', `log field ${f} may carry a secret or a content`);
  for (const s of cat.spans) for (const e of list(s.Emitter)) if (!components.has(e)) err('OBS-6101', `span ${s.Case}: emitter ${e} is not a component`);

  // OBS-6103
  const { total, perMetric } = worstCaseSeries(cat);
  if (!(total < SERIES_BOUND)) err('OBS-6103', `the worst case is ${total} series, the bound is ${SERIES_BOUND} (${perMetric.sort((a, b) => b.series - a.series).slice(0, 3).map((p) => `${p.name} ${p.series}`).join(', ')})`);

  // OBS-6107: objectives
  const budgetRefs = new Set([...requirements.values()].filter((r) => r.evaluate?.method === 'budget').map((r) => r.ref));
  for (const s of cat.slos) {
    const m = cat.metrics.find((x) => x.name === s.metric);
    if (!m) { err('OBS-6107', `objective ${s.id}: metric ${s.metric} is not declared`); continue; }
    if (!budgetRefs.has(s.requirement)) err('OBS-6107', `objective ${s.id}: ${s.requirement} is not a budget requirement`);
    if (!['latency', 'availability', 'ratio'].includes(s.kind)) err('OBS-6107', `objective ${s.id}: unknown kind ${s.kind}`);
    if (!(s.objective > 0 && s.objective < 1)) err('OBS-6107', `objective ${s.id}: objective ${s.objective} is not between 0 and 1`);
    if (s.kind === 'latency') {
      if (m.type !== 'histogram') err('OBS-6107', `objective ${s.id}: ${s.metric} is not a histogram`);
      else if (!cat.buckets.get(m.buckets).bounds.includes(s.threshold)) err('OBS-6107', `objective ${s.id}: ${s.threshold} is not a bucket boundary of ${s.metric}`);
    }
    if (s.kind === 'availability' && !m.labels.includes('status_class')) err('OBS-6107', `objective ${s.id}: ${s.metric} has no status_class label`);
    if (s.kind === 'ratio' && m.type !== 'counter') err('OBS-6107', `objective ${s.id}: ${s.metric} is not a counter`);
    for (const matcher of selectorMatchers(s.selector)) {
      const label = matcher.split(/=|!/)[0];
      if (!m.labels.includes(label)) err('OBS-6107', `objective ${s.id}: ${s.metric} has no label ${label}`);
    }
  }

  // OBS-6106: the budget measurement table
  const rows = tableRows(spec, 'cases-budget-measurement');
  const sloIds = new Set(cat.slos.map((s) => s.id));
  for (const r of rows) {
    const t = r.Telemetry;
    if (t === undefined || t === '') err('OBS-6106', `budget row ${r.Case} (${r.Requirement}) has no Telemetry cell`);
    else if (t !== '-' && !sloIds.has(t)) err('OBS-6106', `budget row ${r.Case}: ${t} is not an objective`);
    const mine = cat.slos.filter((s) => s.requirement === r.Requirement).map((s) => s.id);
    if (mine.length && !mine.includes(r.Telemetry)) err('OBS-6106', `budget row ${r.Case}: ${r.Requirement} is measured by ${mine.join(', ')} but the row says ${r.Telemetry}`);
    if (!mine.length && r.Telemetry !== '-' && r.Telemetry !== undefined) err('OBS-6106', `budget row ${r.Case} names objective ${r.Telemetry} that does not measure ${r.Requirement}`);
  }

  // OBS-6105: alerts, rules, dashboard and any file of deploy/monitoring cite declared metrics only
  const declared = new Set(cat.metrics.flatMap(seriesNames));
  const jobs = new Set(Object.values(SERVICE_JOBS));
  const checkText = (where, text) => {
    for (const n of citedNames(text)) if (!declared.has(n)) err('OBS-6105', `${where} cites ${n}, which the catalogue does not declare`);
    for (const j of text.matchAll(/job="([^"]+)"/g)) if (!jobs.has(j[1])) err('OBS-6105', `${where} names job ${j[1]}`);
  };
  for (const a of cat.alerts) {
    checkText(`alert ${a.id}`, a.expr);
    if (!contracts.has(a.runbook)) err('OPS-341', `alert ${a.id}: runbook ${a.runbook} is not a contract`);
    if (!/^\d+[smh]$/.test(a.for)) err('OBS-6105', `alert ${a.id}: bad duration ${a.for}`);
  }
  for (const f of listFiles('deploy/monitoring')) {
    const text = read(f) ?? '';
    if (/PLACEHOLDER|metric_placeholder/.test(text)) err('OBS-6105', `${f} holds a placeholder metric; the deployment generator must not derive metric names (D-TEL-2)`);
    checkText(f, text);
  }
  for (const f of listFiles('deploy/grafana')) {
    if (!/\.(json|yaml|yml)$/.test(f)) continue;
    const text = read(f) ?? '';
    checkText(f, text);
  }

  // OBS-6108: generated files are what the tables produce
  for (const [file, want] of Object.entries(generated(cat))) {
    const have = read(file);
    if (have === null) err('OBS-6108', `${file} is missing; run node scripts/telemetry.mjs generate`);
    else if (have !== want) err('OBS-6108', `${file} is stale or edited by hand; run node scripts/telemetry.mjs generate`);
  }
  return { errors, series: total };
}

function defaultList(dir) {
  const base = path.join(root, dir);
  if (!fs.existsSync(base)) return [];
  const out = [];
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p);
      else out.push(path.relative(root, p).split(path.sep).join('/'));
    }
  };
  walk(base);
  return out;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const mode = process.argv[2];
  const spec = loadSpec();
  const cat = loadCatalogue(spec);
  if (mode === 'generate') {
    for (const [file, text] of Object.entries(generated(cat))) {
      fs.mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
      fs.writeFileSync(path.join(root, file), text);
      console.log(`wrote ${file}`);
    }
  } else if (mode === 'check') {
    const { errors, series } = check(spec, cat);
    if (errors.length) {
      for (const e of errors) console.error(`error[${e}`.replace(/^error\[([^:]+):/, 'error[$1]:'));
      process.exit(1);
    }
    console.log(`telemetry catalogue ok: ${cat.metrics.length} metrics, ${cat.slos.length} objectives, ${cat.alerts.length} alerts, at most ${series} series`);
  } else {
    console.error('usage: node scripts/telemetry.mjs check | generate');
    process.exit(2);
  }
}
