variable "region" {
  type    = string
  default = "eu-west-1"
}

variable "environment" {
  description = "A short name for this deployment, used in resource names."
  type        = string
  default     = "prod"
}

variable "vpc_id" {
  description = "The VPC to deploy into."
  type        = string
}

variable "public_subnet_ids" {
  description = "Subnets of the load balancer, in at least two availability zones."
  type        = list(string)
}

variable "private_subnet_ids" {
  description = "Subnets of the task, the database and the file system, in at least two availability zones, with a route to the internet (a NAT gateway) for pulling images and sending mail."
  type        = list(string)
}

variable "certificate_arn" {
  description = "ACM certificate for the sites' host names, on the load balancer."
  type        = string
}

variable "sites" {
  description = "Which tenant each host name serves: STRATA_SITES of the gateway, \"host=tenant,host=tenant\"."
  type        = string
}

variable "origins" {
  description = "STRATA_ORIGINS of the gateway: the https origins browsers may send requests from, comma-separated. Empty derives them from the sites."
  type        = string
  default     = ""
}

variable "runtime_image" {
  description = "The runtime image (deploy/Containerfile, target runtime), for example <account>.dkr.ecr.<region>.amazonaws.com/strata-runtime:<tag>."
  type        = string
}

variable "gateway_image" {
  description = "The gateway image (deploy/Containerfile, target gateway)."
  type        = string
}

variable "task_cpu" {
  type    = number
  default = 2048
}

variable "task_memory" {
  type    = number
  default = 4096
}

variable "db_instance_class" {
  type    = string
  default = "db.t4g.medium"
}

variable "db_allocated_storage" {
  type    = number
  default = 50
}

variable "db_multi_az" {
  type    = bool
  default = true
}

variable "smtp_url_secret_arn" {
  description = "Required: a Secrets Manager secret holding STRATA_SMTP_URL (smtps://user:password@host:465). Outside development the backend refuses to start without an SMTP server (RUN-1383), so the task never starts without this secret."
  type        = string
}

variable "mail_from" {
  type    = string
  default = ""
}

variable "log_retention_days" {
  type    = number
  default = 30
}

variable "install_demo_tenants" {
  description = "Install the demonstration tenants of the image (fieldnotes, tidewater) at start."
  type        = bool
  default     = false
}

variable "enable_execute_command" {
  description = "Allow ECS Exec into the running task. Off by default: a shell in the task can read every secret the containers are given. Turn it on for an investigation, together with session logging (execute_command_configuration on the cluster)."
  type        = bool
  default     = false
}
