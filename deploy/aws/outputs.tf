output "load_balancer_dns" {
  description = "Point the sites' host names here (CNAME or alias)."
  value       = aws_lb.this.dns_name
}

output "cluster" {
  value = aws_ecs_cluster.this.name
}

output "service" {
  value = aws_ecs_service.this.name
}

output "operator_token_secret" {
  description = "The platform operator's credential, for create-tenant."
  value       = aws_secretsmanager_secret.operator_token.arn
}

output "database_endpoint" {
  value = aws_db_instance.this.address
}
