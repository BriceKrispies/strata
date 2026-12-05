# ---- Roles --------------------------------------------------------------------------------

data "aws_iam_policy_document" "assume_task" {
  statement {
    actions = ["sts:AssumeRole"]
    principals {
      type        = "Service"
      identifiers = ["ecs-tasks.amazonaws.com"]
    }
  }
}

# The execution role pulls the images, writes the logs and reads the secrets into the containers.
resource "aws_iam_role" "execution" {
  name               = "${local.name}-execution"
  assume_role_policy = data.aws_iam_policy_document.assume_task.json
}

resource "aws_iam_role_policy_attachment" "execution" {
  role       = aws_iam_role.execution.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy"
}

data "aws_iam_policy_document" "secrets" {
  statement {
    actions = ["secretsmanager:GetSecretValue"]
    resources = compact([
      aws_secretsmanager_secret.service_token.arn,
      aws_secretsmanager_secret.operator_token.arn,
      aws_secretsmanager_secret.factor_key.arn,
      aws_secretsmanager_secret.pg_url.arn,
      var.smtp_url_secret_arn,
    ])
  }
}

resource "aws_iam_role_policy" "execution_secrets" {
  name   = "secrets"
  role   = aws_iam_role.execution.id
  policy = data.aws_iam_policy_document.secrets.json
}

# The task role: the file system, through its access point, and ECS Exec for the operator's
# commands (create-tenant). Nothing else.
resource "aws_iam_role" "task" {
  name               = "${local.name}-task"
  assume_role_policy = data.aws_iam_policy_document.assume_task.json
}

data "aws_iam_policy_document" "task" {
  statement {
    actions   = ["elasticfilesystem:ClientMount", "elasticfilesystem:ClientWrite"]
    resources = [aws_efs_file_system.files.arn]
    condition {
      test     = "StringEquals"
      variable = "elasticfilesystem:AccessPointArn"
      values   = [aws_efs_access_point.files.arn]
    }
  }
  statement {
    actions = [
      "ssmmessages:CreateControlChannel",
      "ssmmessages:CreateDataChannel",
      "ssmmessages:OpenControlChannel",
      "ssmmessages:OpenDataChannel",
    ]
    resources = ["*"]
  }
}

resource "aws_iam_role_policy" "task" {
  name   = "task"
  role   = aws_iam_role.task.id
  policy = data.aws_iam_policy_document.task.json
}

# ---- Task ---------------------------------------------------------------------------------

resource "aws_ecs_cluster" "this" {
  name = local.name
  setting {
    name  = "containerInsights"
    value = "enabled"
  }
}

locals {
  log = {
    runtime = {
      logDriver = "awslogs"
      options = {
        awslogs-group         = aws_cloudwatch_log_group.runtime.name
        awslogs-region        = var.region
        awslogs-stream-prefix = "runtime"
      }
    }
    gateway = {
      logDriver = "awslogs"
      options = {
        awslogs-group         = aws_cloudwatch_log_group.gateway.name
        awslogs-region        = var.region
        awslogs-stream-prefix = "gateway"
      }
    }
  }

  runtime_secrets = concat(
    [
      { name = "STRATA_SERVICE_TOKEN", valueFrom = aws_secretsmanager_secret.service_token.arn },
      # The runtime compares the operator's calls with it; create-tenant, run in this container
      # by ECS Exec, presents it.
      { name = "STRATA_OPERATOR_TOKEN", valueFrom = aws_secretsmanager_secret.operator_token.arn },
      { name = "STRATA_FACTOR_KEY", valueFrom = aws_secretsmanager_secret.factor_key.arn },
      { name = "STRATA_PG_URL", valueFrom = aws_secretsmanager_secret.pg_url.arn },
    ],
    var.smtp_url_secret_arn == "" ? [] : [{ name = "STRATA_SMTP_URL", valueFrom = var.smtp_url_secret_arn }],
  )

  runtime_environment = concat(
    [
      { name = "STRATA_BACKEND_ADDR", value = "127.0.0.1:4101" },
      { name = "STRATA_STORE", value = "postgres" },
      { name = "STRATA_PG_CA_FILE", value = "/opt/strata/rds-ca.pem" },
      { name = "STRATA_FILES", value = "/var/lib/strata/files" },
      # The image holds the demonstration tenants under /opt/strata/tenants; a deployment installs
      # none at start unless asked, and creates its tenants with create-tenant.
      { name = "STRATA_TENANTS", value = var.install_demo_tenants ? "/opt/strata/tenants" : "/opt/strata/no-tenants" },
    ],
    var.mail_from == "" ? [] : [{ name = "STRATA_MAIL_FROM", value = var.mail_from }],
  )
}

resource "aws_ecs_task_definition" "this" {
  family                   = local.name
  requires_compatibilities = ["FARGATE"]
  network_mode             = "awsvpc"
  cpu                      = var.task_cpu
  memory                   = var.task_memory
  execution_role_arn       = aws_iam_role.execution.arn
  task_role_arn            = aws_iam_role.task.arn

  runtime_platform {
    operating_system_family = "LINUX"
    cpu_architecture        = "X86_64"
  }

  volume {
    name = "files"
    efs_volume_configuration {
      file_system_id     = aws_efs_file_system.files.id
      transit_encryption = "ENABLED"
      authorization_config {
        access_point_id = aws_efs_access_point.files.id
        iam             = "ENABLED"
      }
    }
  }

  container_definitions = jsonencode([
    {
      name         = "runtime"
      image        = var.runtime_image
      essential    = true
      environment  = local.runtime_environment
      secrets      = local.runtime_secrets
      mountPoints  = [{ sourceVolume = "files", containerPath = "/var/lib/strata/files" }]
      portMappings = []
      healthCheck = {
        command     = ["CMD", "wget", "-q", "-O", "/dev/null", "http://127.0.0.1:4101/internal/health"]
        interval    = 10
        timeout     = 3
        retries     = 6
        startPeriod = 60
      }
      logConfiguration = local.log.runtime
      linuxParameters  = { initProcessEnabled = true }
      stopTimeout      = 30
    },
    {
      name      = "gateway"
      image     = var.gateway_image
      essential = true
      environment = concat(
        [
          { name = "STRATA_BFF_ADDR", value = "0.0.0.0:4100" },
          { name = "STRATA_BACKEND_URL", value = "http://127.0.0.1:4101" },
          { name = "STRATA_SITES", value = var.sites },
          { name = "STRATA_WEB_DIST", value = "/opt/strata/web/dist" },
          # The load balancer's nodes are in the VPC and have no fixed address.
          { name = "STRATA_TRUSTED_PROXIES", value = data.aws_vpc.this.cidr_block },
        ],
        var.origins == "" ? [] : [{ name = "STRATA_ORIGINS", value = var.origins }],
      )
      secrets = [
        { name = "STRATA_SERVICE_TOKEN", valueFrom = aws_secretsmanager_secret.service_token.arn },
      ]
      portMappings = [{ containerPort = 4100, protocol = "tcp" }]
      dependsOn    = [{ containerName = "runtime", condition = "HEALTHY" }]
      healthCheck = {
        command     = ["CMD", "wget", "-q", "-O", "/dev/null", "http://127.0.0.1:4100/api/session"]
        interval    = 10
        timeout     = 3
        retries     = 6
        startPeriod = 30
      }
      logConfiguration = local.log.gateway
      linuxParameters  = { initProcessEnabled = true }
    },
  ])
}

resource "aws_ecs_service" "this" {
  name                   = local.name
  cluster                = aws_ecs_cluster.this.id
  task_definition        = aws_ecs_task_definition.this.arn
  desired_count          = 1
  launch_type            = "FARGATE"
  enable_execute_command = var.enable_execute_command
  # One task at a time (see main.tf): the old task stops before the new one starts.
  deployment_minimum_healthy_percent = 0
  deployment_maximum_percent         = 100
  health_check_grace_period_seconds  = 120

  deployment_circuit_breaker {
    enable   = true
    rollback = true
  }

  network_configuration {
    subnets          = var.private_subnet_ids
    security_groups  = [aws_security_group.task.id]
    assign_public_ip = false
  }

  load_balancer {
    target_group_arn = aws_lb_target_group.gateway.arn
    container_name   = "gateway"
    container_port   = 4100
  }

  depends_on = [aws_lb_listener.https, aws_efs_mount_target.files]
}

# ---- Load balancer ------------------------------------------------------------------------

resource "aws_lb" "this" {
  name                       = local.name
  load_balancer_type         = "application"
  internal                   = false
  subnets                    = var.public_subnet_ids
  security_groups            = [aws_security_group.alb.id]
  drop_invalid_header_fields = true
  # The live connection is a WebSocket; the gateway pings it well within this.
  idle_timeout = 120
}

resource "aws_lb_target_group" "gateway" {
  name        = local.name
  port        = 4100
  protocol    = "HTTP"
  target_type = "ip"
  vpc_id      = var.vpc_id

  health_check {
    path                = "/api/session"
    matcher             = "200"
    interval            = 15
    healthy_threshold   = 2
    unhealthy_threshold = 3
  }
  deregistration_delay = 30
}

resource "aws_lb_listener" "https" {
  load_balancer_arn = aws_lb.this.arn
  port              = 443
  protocol          = "HTTPS"
  ssl_policy        = "ELBSecurityPolicy-TLS13-1-2-2021-06"
  certificate_arn   = var.certificate_arn

  default_action {
    type             = "forward"
    target_group_arn = aws_lb_target_group.gateway.arn
  }
}

resource "aws_lb_listener" "http" {
  load_balancer_arn = aws_lb.this.arn
  port              = 80
  protocol          = "HTTP"

  default_action {
    type = "redirect"
    redirect {
      port        = "443"
      protocol    = "HTTPS"
      status_code = "HTTP_301"
    }
  }
}

# ---- Alarms -------------------------------------------------------------------------------

resource "aws_cloudwatch_metric_alarm" "unhealthy" {
  alarm_name          = "${local.name}-unhealthy"
  namespace           = "AWS/ApplicationELB"
  metric_name         = "HealthyHostCount"
  statistic           = "Minimum"
  period              = 60
  evaluation_periods  = 3
  threshold           = 1
  comparison_operator = "LessThanThreshold"
  dimensions = {
    LoadBalancer = aws_lb.this.arn_suffix
    TargetGroup  = aws_lb_target_group.gateway.arn_suffix
  }
}

resource "aws_cloudwatch_metric_alarm" "errors" {
  alarm_name          = "${local.name}-errors"
  namespace           = "Strata/${var.environment}"
  metric_name         = "Errors"
  statistic           = "Sum"
  period              = 300
  evaluation_periods  = 1
  threshold           = 10
  comparison_operator = "GreaterThanThreshold"
  treat_missing_data  = "notBreaching"
}
