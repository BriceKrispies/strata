# Strata on AWS: one ECS Fargate service of one task with two containers, the runtime (the backend)
# and the gateway (the BFF and the web bundle). The containers of a Fargate task share the loopback
# interface, which is what the backend requires: it listens on 127.0.0.1 only, and only the
# gateway, beside it, reaches it. Behind it, PostgreSQL on RDS (one schema per tenant, TLS
# verified against the RDS certificate bundle), EFS for the bytes of uploaded files, Secrets
# Manager for the secrets, and an application load balancer terminating HTTPS.
#
# One task, always: live events, rate limits and quotas are held in the memory of the runtime, and
# each tenant has one writer (D-PERF-1), so a second task would serve tenants it does not write and
# miss the events of the first. A deployment replaces the task (minimum healthy 0, maximum 100):
# a short interruption, and never two writers taking turns at a tenant.

locals {
  name = "strata-${var.environment}"
}

data "aws_vpc" "this" {
  id = var.vpc_id
}

# ---- Security groups ----------------------------------------------------------------------

resource "aws_security_group" "alb" {
  name        = "${local.name}-alb"
  description = "HTTPS from the internet to the load balancer"
  vpc_id      = var.vpc_id

  ingress {
    description = "HTTPS"
    from_port   = 443
    to_port     = 443
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
  ingress {
    description = "HTTP, redirected to HTTPS"
    from_port   = 80
    to_port     = 80
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
}

resource "aws_security_group" "task" {
  name        = "${local.name}-task"
  description = "The gateway port, from the load balancer only"
  vpc_id      = var.vpc_id

  ingress {
    description     = "gateway"
    from_port       = 4100
    to_port         = 4100
    protocol        = "tcp"
    security_groups = [aws_security_group.alb.id]
  }
  egress {
    description = "the database, the file system, the image registry, Secrets Manager, mail"
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
}

resource "aws_security_group" "db" {
  name        = "${local.name}-db"
  description = "PostgreSQL from the task only"
  vpc_id      = var.vpc_id

  ingress {
    from_port       = 5432
    to_port         = 5432
    protocol        = "tcp"
    security_groups = [aws_security_group.task.id]
  }
}

resource "aws_security_group" "efs" {
  name        = "${local.name}-efs"
  description = "NFS from the task only"
  vpc_id      = var.vpc_id

  ingress {
    from_port       = 2049
    to_port         = 2049
    protocol        = "tcp"
    security_groups = [aws_security_group.task.id]
  }
}

# ---- Secrets ------------------------------------------------------------------------------

resource "random_password" "service_token" {
  length  = 48
  special = false
}

resource "random_password" "operator_token" {
  length  = 48
  special = false
}

resource "random_password" "factor_key" {
  length  = 64
  special = false
}

resource "random_password" "db" {
  length  = 40
  special = false
}

resource "aws_secretsmanager_secret" "service_token" {
  name = "${local.name}/service-token"
}

resource "aws_secretsmanager_secret_version" "service_token" {
  secret_id     = aws_secretsmanager_secret.service_token.id
  secret_string = random_password.service_token.result
}

# The platform operator's credential: create-tenant and the platform diagnostics. It is not given
# to the gateway.
resource "aws_secretsmanager_secret" "operator_token" {
  name = "${local.name}/operator-token"
}

resource "aws_secretsmanager_secret_version" "operator_token" {
  secret_id     = aws_secretsmanager_secret.operator_token.id
  secret_string = random_password.operator_token.result
}

# TOTP secrets and signing keys are sealed under it. Losing it loses every second factor: keep
# the secret's recovery window, and rotate with STRATA_FACTOR_KEY_PREVIOUS.
resource "aws_secretsmanager_secret" "factor_key" {
  name = "${local.name}/factor-key"
}

resource "aws_secretsmanager_secret_version" "factor_key" {
  secret_id     = aws_secretsmanager_secret.factor_key.id
  secret_string = random_password.factor_key.result
}

resource "aws_secretsmanager_secret" "pg_url" {
  name = "${local.name}/pg-url"
}

resource "aws_secretsmanager_secret_version" "pg_url" {
  secret_id     = aws_secretsmanager_secret.pg_url.id
  secret_string = "postgres://strata:${random_password.db.result}@${aws_db_instance.this.address}:5432/strata?sslmode=require"
}

# ---- Database -----------------------------------------------------------------------------

resource "aws_db_subnet_group" "this" {
  name       = local.name
  subnet_ids = var.private_subnet_ids
}

resource "aws_db_parameter_group" "this" {
  name   = local.name
  family = "postgres16"

  # Only TLS connections are accepted.
  parameter {
    name  = "rds.force_ssl"
    value = "1"
  }
}

resource "aws_db_instance" "this" {
  identifier                   = local.name
  engine                       = "postgres"
  engine_version               = "16"
  instance_class               = var.db_instance_class
  allocated_storage            = var.db_allocated_storage
  max_allocated_storage        = var.db_allocated_storage * 4
  storage_type                 = "gp3"
  storage_encrypted            = true
  db_name                      = "strata"
  username                     = "strata"
  password                     = random_password.db.result
  db_subnet_group_name         = aws_db_subnet_group.this.name
  parameter_group_name         = aws_db_parameter_group.this.name
  vpc_security_group_ids       = [aws_security_group.db.id]
  multi_az                     = var.db_multi_az
  publicly_accessible          = false
  backup_retention_period      = 14
  deletion_protection          = true
  skip_final_snapshot          = false
  final_snapshot_identifier    = "${local.name}-final"
  performance_insights_enabled = true
  auto_minor_version_upgrade   = true
  copy_tags_to_snapshot        = true
}

# ---- Files --------------------------------------------------------------------------------

resource "aws_efs_file_system" "files" {
  creation_token = "${local.name}-files"
  encrypted      = true

  lifecycle_policy {
    transition_to_ia = "AFTER_30_DAYS"
  }
}

resource "aws_efs_mount_target" "files" {
  for_each        = toset(var.private_subnet_ids)
  file_system_id  = aws_efs_file_system.files.id
  subnet_id       = each.value
  security_groups = [aws_security_group.efs.id]
}

# The runtime runs as the image's user strata (10001), and sees only this directory.
resource "aws_efs_access_point" "files" {
  file_system_id = aws_efs_file_system.files.id

  posix_user {
    uid = 10001
    gid = 10001
  }
  root_directory {
    path = "/strata-files"
    creation_info {
      owner_uid   = 10001
      owner_gid   = 10001
      permissions = "0700"
    }
  }
}

resource "aws_efs_backup_policy" "files" {
  file_system_id = aws_efs_file_system.files.id
  backup_policy {
    status = "ENABLED"
  }
}

# ---- Logs ---------------------------------------------------------------------------------

resource "aws_cloudwatch_log_group" "runtime" {
  name              = "/strata/${var.environment}/runtime"
  retention_in_days = var.log_retention_days
}

resource "aws_cloudwatch_log_group" "gateway" {
  name              = "/strata/${var.environment}/gateway"
  retention_in_days = var.log_retention_days
}

# Every security event is logged as a warning whose event name starts with audit. (App::audit).
resource "aws_cloudwatch_log_metric_filter" "audit" {
  name           = "${local.name}-audit-events"
  log_group_name = aws_cloudwatch_log_group.runtime.name
  pattern        = "{ $.event = \"audit.*\" }"

  metric_transformation {
    name      = "AuditEvents"
    namespace = "Strata/${var.environment}"
    value     = "1"
  }
}

resource "aws_cloudwatch_log_metric_filter" "errors" {
  name           = "${local.name}-errors"
  log_group_name = aws_cloudwatch_log_group.runtime.name
  pattern        = "{ $.level = \"error\" }"

  metric_transformation {
    name      = "Errors"
    namespace = "Strata/${var.environment}"
    value     = "1"
  }
}

# The backend writes one `backend.metrics` line a minute (crates/backend/src/lib.rs, metrics_line):
# what the tenant writers did in that minute and the operations in flight.
locals {
  backend_metrics = {
    WriterBatches      = "writer_batches"
    WriterIntents      = "writer_intents"
    WriterTransactions = "writer_transactions"
    WriterTakeovers    = "writer_takeovers"
    WriterFenced       = "writer_fenced"
    InFlight           = "in_flight"
    Connections        = "connections"
  }
}

resource "aws_cloudwatch_log_metric_filter" "backend_metrics" {
  for_each       = local.backend_metrics
  name           = "${local.name}-${lower(each.key)}"
  log_group_name = aws_cloudwatch_log_group.runtime.name
  pattern        = "{ $.event = \"backend.metrics\" }"

  metric_transformation {
    name      = each.key
    namespace = "Strata/${var.environment}"
    value     = "$.${each.value}"
  }
}

# A writer fenced off by another one means two processes served one tenant: a routing fault.
resource "aws_cloudwatch_metric_alarm" "writer_fenced" {
  alarm_name          = "${local.name}-writer-fenced"
  namespace           = "Strata/${var.environment}"
  metric_name         = "WriterFenced"
  statistic           = "Sum"
  period              = 300
  evaluation_periods  = 1
  threshold           = 0
  comparison_operator = "GreaterThanThreshold"
  treat_missing_data  = "notBreaching"
  alarm_description   = "A tenant writer was fenced off: two processes served one tenant (see crates/backend/src/writer.rs)."
}
