# Strata on AWS (ECS Fargate)

What this deploys, and why it is shaped as it is:

- **One ECS service, one task, two containers.** The runtime (the backend) listens on
  `127.0.0.1:4101` only; the gateway (the BFF with the web bundle) beside it in the same task
  reaches it over the task's shared loopback and is the only thing the load balancer reaches.
  Live events, rate limits and quotas are held in the runtime's memory and each tenant has one
  writer (D-PERF-1), so there is exactly one task. A deployment stops the old task before the new
  one starts: a short interruption, and never two writers at a tenant.
- **RDS PostgreSQL 16**, private, encrypted, Multi-AZ by default, `rds.force_ssl` on. The runtime
  connects with `sslmode=require` and verifies the server against the RDS certificate bundle the
  runtime image carries (`STRATA_PG_CA_FILE=/opt/strata/rds-ca.pem`). Each tenant is a schema.
- **EFS** for the bytes of uploaded files (`STRATA_FILES`), through an access point owned by the
  image's user, encrypted in transit and at rest, with AWS Backup on.
- **Secrets Manager** holds the service token, the operator token, the factor key and the database
  URL; the execution role injects them as environment variables. The gateway gets only the service
  token.
- **An application load balancer** terminating TLS 1.2/1.3, HTTP redirected to HTTPS, and the
  VPC's CIDR as the gateway's trusted proxies (`STRATA_TRUSTED_PROXIES`), so rate limits see the
  visitor, not the load balancer.
- **CloudWatch** logs of both containers (JSON lines), metric filters for `audit.*` events and
  errors, and the minute series of the backend's `backend.metrics` line (the tenant writers'
  batches, intents, transactions, takeovers and fenced batches, operations in flight and live
  connections). There are alarms on unhealthy targets, on errors and on any fenced writer, which
  means two processes served one tenant.

## Use

1. Build and push the two images from the repository root:

   ```sh
   podman build --format docker -f deploy/Containerfile --target runtime -t $REGISTRY/strata-runtime:$TAG .
   podman build --format docker -f deploy/Containerfile --target gateway -t $REGISTRY/strata-gateway:$TAG .
   podman push $REGISTRY/strata-runtime:$TAG && podman push $REGISTRY/strata-gateway:$TAG
   ```

2. Fill a `terraform.tfvars` (kept out of git, as is the state, which holds the generated
   secrets: use an encrypted remote backend for a shared deployment; VPC, subnets, certificate, `sites` such as
   `"notes.example.com=notes"`, the image references) and run `terraform init && terraform apply`.
   Point each site's host name at `load_balancer_dns`.

3. Create the first tenant, as the operator, inside the runtime container. ECS Exec is off by
   default (`enable_execute_command`): apply once with it on, create the tenant, then apply again
   with it off.

   ```sh
   aws ecs execute-command --cluster strata-prod --task <task id> --container runtime --interactive \
     --command "strata-backend create-tenant --bundle /opt/strata/tenants/fieldnotes/tenant.json \
                --owner you@example.com --origin https://notes.example.com"
   ```

   The owner is mailed a first sign-in link through the SMTP server in `smtp_url_secret_arn`, which
   is required: the backend does not start without it. The command prints the link
   (`first_sign_in`) for you to hand on only when that message could not be sent. A bundle of your own goes into the
   image's `tenants` directory, or onto the file system.

## Not covered

- More than one task, or more than one region: that needs the tenant directory and lease handoff
  of the cell design (D-PERF-1, `deploy/kubernetes` shows the target topology, most of whose units
  are not implemented).
- Metrics beyond the log-derived ones (request latency histograms, per-tenant series); there is no
  OpenTelemetry exporter yet. The runtime's `Telemetry` trait is the place to add one.
- Object storage for files: the file service works on a file system, hence EFS.
