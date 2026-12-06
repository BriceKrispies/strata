# Observability

How Strata's telemetry is named, where it goes and how to watch it. The specification is the
authority: decisions D-21 and D-TEL-1 to D-TEL-4, requirements OBS-6101 to OBS-6115, and the tables
`cases-telemetry-*` and `cases-budget-measurement` (`specifications/requirements.jsonc`). This page
explains them and shows how to run them. What is built is tracked in Workgraph, not here; the code
exports nothing yet, and the instrumentation tasks are filed under WG-6327.

## The shape

```
 runtime ──┐                                   ┌─> Mimir or Prometheus  (metrics)
           │  OTLP/HTTP    ┌───────────────┐   │
 gateway ──┼─────────────> │ OpenTelemetry │ ──┼─> Loki                 (logs)       ──> Grafana
           │               │   Collector   │   │                                         dashboards
 (a laptop: the            └───────────────┘   └─> Tempo                (traces)          alerting
  grafana/otel-lgtm         telemetry-pipeline        outside the cluster, run by the operator
  container instead)
```

- A process exports over OTLP (HTTP with JSON, the interface of B-12) to the one endpoint in
  `OTEL_EXPORTER_OTLP_ENDPOINT`, and exports nothing when it is unset (OBS-6109). A failed export never
  slows or fails a request, and what cannot be sent is counted in `strata.telemetry.dropped`
  (OBS-6111, OBS-6112).
- In a cluster the endpoint is the telemetry pipeline, an OpenTelemetry Collector (contrib). It is the
  only holder of the credentials of the operator's stack (OBS-6110).
- Grafana reads from the stack. The platform never calls Grafana. Nothing here belongs to one cloud.

## The catalogue

Every metric, label, span and log event is declared once, in the tables of the specification
(OBS-6101). Alert rules, the dashboard and the budget rows cite only what is declared (OBS-6105).

| Table | Holds |
|---|---|
| `cases-telemetry-labels` | each label and the most values it takes |
| `cases-telemetry-metrics` | each metric: OTel name, Prometheus name, type, unit, labels, buckets, emitter |
| `cases-telemetry-buckets` | the histogram bucket sets (every latency threshold of an objective is a boundary) |
| `cases-telemetry-processes` | how many processes of each emitter run at the reference load |
| `cases-telemetry-spans`, `cases-telemetry-logs` | spans and log events with their attributes and fields |
| `cases-telemetry-objectives` | the service level objectives: budget requirement, metric, selector, threshold, objective |
| `cases-telemetry-alerts` | alerts that are not objective burn alerts |
| `cases-budget-measurement` | each budget requirement, and in `Telemetry` the objective that measures it, or `-` |

`node scripts/telemetry.mjs check` (also `npm run telemetry`) refuses a catalogue that breaks those rules
and any file of `deploy/monitoring` or `deploy/grafana` that cites a metric the tables do not declare,
holds a placeholder metric or differs from what the tables generate. `node scripts/telemetry.mjs
generate` (`npm run telemetry:generate`) writes the generated files:

| File | For |
|---|---|
| `deploy/monitoring/strata.rules.yaml` | the ruler of the metrics store (Mimir ruler, Prometheus `rule_files`) |
| `deploy/grafana/alerting/strata-alert-rules.yaml` | Grafana-managed alert rules (file provisioning) |
| `deploy/grafana/dashboards/strata-overview.json` | the dashboard |

The old `deploy/monitoring/budget-alerts.yaml` derived a metric name from each budget's boundary detail.
Sixty-three of its sixty-four rules named a metric nothing emits, so they never fired. It is removed. A
budget is now alerted on only through an objective of the objectives table (OBS-6106); the budgets
that a drill or a benchmark measures carry `-` and have no alert.

### Alerts

Each objective gets two multi-window burn alerts (OPS-340): a page when the error budget burns at more
than 14.4 times its rate over 5 minutes and 1 hour, and a ticket at more than 6 times over 30 minutes
and 6 hours. The `cases-telemetry-alerts` rules cover the silent failures: a process whose
`strata_build_info` is absent for 5 minutes (OBS-6115), dropped telemetry, a collector that cannot deliver,
a writer that is taken over again and again. Labels `severity` (`page`, `ticket`) and `surface` route
them. Each names the contract that carries its runbook (OPS-341).

### Cardinality

The tenant is a label of four metrics, on at most 50 tenants a process, and the rest are reported as
`other` (D-TEL-3, OBS-6104). `STRATA_TELEMETRY_TENANTS` lists tenants that are always named, and
`strata.telemetry.tenant_label.overflow` counts what was folded. Every other label has a declared
bound. The script multiplies the bounds, the bucket counts and the processes of the reference load: at
most 174,784 series, against the 250,000 of OBS-6103 (half of OPS-339).

## Process configuration

The standard OpenTelemetry variables, plus two of ours. A process picks its own `service.name`
(`strata-runtime`, `strata-gateway`) when `OTEL_SERVICE_NAME` is unset, so one environment serves both.

| Variable | Meaning |
|---|---|
| `OTEL_EXPORTER_OTLP_ENDPOINT` | the collector, for example `http://telemetry-pipeline.strata-operations:4318`. Unset: no export |
| `OTEL_EXPORTER_OTLP_PROTOCOL` | `http/json` |
| `OTEL_EXPORTER_OTLP_HEADERS` | extra headers, if a gateway in front of the collector needs them |
| `OTEL_RESOURCE_ATTRIBUTES` | `deployment.environment.name=<env>,strata.cell=<cell>` |
| `OTEL_METRIC_EXPORT_INTERVAL` | milliseconds, 15000 by default |
| `STRATA_TELEMETRY_TENANT_LIMIT` | tenants named in a label, 50 by default |
| `STRATA_TELEMETRY_TENANTS` | tenants always named |

## Running Grafana locally

Needs a container engine (`podman compose`, or `STRATA_COMPOSE="docker compose"`). The image is
`grafana/otel-lgtm`: Grafana, Prometheus, Loki, Tempo and a collector in one container. The dashboard
and the alert rules are provisioned into it from `deploy/grafana`.

**Beside a Strata started with `npm run dev`:**

```sh
npm run grafana:local            # Grafana on http://127.0.0.1:3000 (admin / admin), OTLP on 4317 and 4318
export OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318 OTEL_EXPORTER_OTLP_PROTOCOL=http/json
export OTEL_METRIC_EXPORT_INTERVAL=5000
npm run dev
```

PowerShell: `$env:OTEL_EXPORTER_OTLP_ENDPOINT='http://127.0.0.1:4318'; $env:OTEL_EXPORTER_OTLP_PROTOCOL='http/json'; $env:OTEL_METRIC_EXPORT_INTERVAL='5000'; npm run dev`.

**With the container stack:** `npm run grafana:containers` starts Strata and Grafana together; the
overlay `deploy/compose.local-grafana-stack.yaml` points the runtime and the gateway at the container.

Then open `http://127.0.0.1:3000/d/strata-overview`, sign in at `http://127.0.0.1:4100/` as a
development login (see docs/development.md) and click around. Within a few seconds the gateway and
write panels move, the logs panel shows the lines (paste a correlation id into the variable to follow
one request) and Tempo shows the traces (Explore, Tempo, TraceQL `{ resource.service.name =~ "strata-.+" }`).
Without Grafana, `curl -s http://127.0.0.1:9090/api/v1/label/__name__/values | grep strata_` lists the
metric names that arrived. `npm run grafana:down` stops it (`-- --volumes` deletes its data).

The Strata side of this (the exporter, the instruments, the log and span records) is the work filed
under WG-6327; the compose files, the data sources, the dashboard and the alert rules are ready for it.
Until it lands the dashboard is empty and `strata_build_info` is absent.

## An existing Grafana outside Kubernetes

What the operator supplies, and what Strata's side needs from it:

| | |
|---|---|
| Metrics | An OTLP/HTTP endpoint: Mimir at `/otlp`, or Prometheus started with `--web.enable-otlp-receiver` at `/api/v1/otlp`. Cumulative temporality (the default) |
| Logs | Loki's OTLP endpoint `/otlp` (Loki 3.x). The tenant is a structured-metadata attribute, never a Loki label |
| Traces | Tempo's OTLP receiver, HTTP 4318 |
| Auth | One identity the collector uses: basic auth or a bearer token at the gateway in front of the stack, and the tenant header `X-Scope-OrgID` if it is multi-tenant. A second, read-only one for Grafana's data sources |
| Alerting | Grafana alerting: the rules are loaded as Grafana-managed rules (`deploy/grafana/alerting`) or into the ruler (`deploy/monitoring/strata.rules.yaml`); contact points and the notification policy are the operator's (`deploy/grafana/external/alerting.example.yaml`) |

**The path from the cluster.** Processes send to the collector's ClusterIP Service inside the
cluster (4317 and 4318, allowed by network policy from the `strata-*` namespaces only). The collector
pod is the only pod with egress to the operator's stack: HTTPS on 443 (and 4318 for Tempo), to an
address the operator names, over TLS with the credentials above. Nothing connects into the cluster, so
the operator's Grafana needs no route to it. How the egress reaches the stack is the platform's
choice and none of it is in the design: public HTTPS with TLS and auth; a VPN or peering; on AWS, a
VPC peering or a PrivateLink endpoint with a security group that allows the collector's nodes. Tighten
the egress rule's `ipBlock` to that address.

**Credentials.** The collector reads them from the Secret `strata-telemetry-backend`, filled by the
cluster's secret mechanism (on AWS, Secrets Manager through External Secrets; elsewhere the
equivalent). No process other than the collector can read that Secret (OBS-6110).

**Apply.**

1. Provision the data sources (`deploy/grafana/external/datasources.example.yaml`), the dashboard
   (`deploy/grafana/dashboards`) and, for Grafana-managed alerts, `deploy/grafana/alerting`, or load
   `deploy/monitoring/strata.rules.yaml` into the ruler. Use one of the two alert paths, not both.
2. Provision contact points and a notification policy (`alerting.example.yaml`).
3. Edit `strata-telemetry-endpoints` in `deploy/telemetry/kubernetes.yaml`, create the Secret, and
   `kubectl apply -k deploy/telemetry`.
4. Set `OTEL_EXPORTER_OTLP_ENDPOINT` (and `OTEL_RESOURCE_ATTRIBUTES`) on the runtime and gateway
   Deployments.
5. Check that `strata_build_info` appears for both jobs in Grafana, then silence nothing: the alerts
   that follow are the ones to tune.

### The CloudWatch alarms of deploy/aws

The two alarms there notify nobody, and `Strata/<env> Errors` is a metric nothing emits. The first
(`HealthyHostCount`) is an infrastructure fact that Grafana can read through its CloudWatch data
source or the collector's `awscloudwatch` receiver, and also worth keeping as a second line that does
not depend on Grafana, with an SNS topic as its action. The second is removed. Both are tasks under
WG-6327.

## Kubernetes

`deploy/kubernetes/operations/telemetry-pipeline.yaml` is generated from the component and names an
image, `strata/telemetry-pipeline:dev`, that is not built. `deploy/telemetry` is the hand-written
deployment of the collector that replaces it; making the generator emit that Deployment is a task
under WG-6327. One replica runs, because tail sampling needs every span of a trace in one collector.

## Open questions for the owner

- What the existing Grafana stack accepts: Mimir or Prometheus, Loki and Tempo or others, behind what
  gateway and with what auth (basic, bearer, mTLS), and whether it is multi-tenant. The collector
  configuration covers all of them by environment; the choice of Grafana-managed alerts or a ruler
  depends on it.
- Alert routing: the pager or chat receiver, and the severities that page.
- Data leaving the cluster: telemetry carries tenant identifiers but never record content (OBS-003).
  Whether a tenant identifier may leave the region of the tenant (the residency requirements) needs a
  decision before a production export.
- D-TEL-4: an exporter of our own, or the `opentelemetry` crates with `tracing`.
- A collector with a standby: one replica loses telemetry while it restarts. A second tier with
  trace-id load balancing removes that and costs another deployment.
