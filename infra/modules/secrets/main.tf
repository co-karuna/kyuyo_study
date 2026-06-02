locals {
  database_url = "postgres://${var.db_username}:${var.db_password}@${var.db_address}:${var.db_port}/${var.db_name}"
  redis_url    = "rediss://${var.redis_endpoint}:${var.redis_port}"
  prefix       = "/${var.project}/${var.environment}"
}

resource "random_password" "jwt_secret" {
  length  = 64
  special = false
}

resource "aws_ssm_parameter" "database_url" {
  name  = "${local.prefix}/DATABASE_URL"
  type  = "SecureString"
  value = local.database_url

  tags = {
    Name = "${var.project}-${var.environment}-database-url"
  }
}

resource "aws_ssm_parameter" "redis_url" {
  name  = "${local.prefix}/REDIS_URL"
  type  = "SecureString"
  value = local.redis_url

  tags = {
    Name = "${var.project}-${var.environment}-redis-url"
  }
}

resource "aws_ssm_parameter" "jwt_secret" {
  name  = "${local.prefix}/JWT_SECRET"
  type  = "SecureString"
  value = random_password.jwt_secret.result

  tags = {
    Name = "${var.project}-${var.environment}-jwt-secret"
  }
}

resource "aws_ssm_parameter" "google_client_id" {
  name  = "${local.prefix}/GOOGLE_CLIENT_ID"
  type  = "SecureString"
  value = var.google_client_id

  tags = {
    Name = "${var.project}-${var.environment}-google-client-id"
  }
}

resource "aws_ssm_parameter" "google_client_secret" {
  name  = "${local.prefix}/GOOGLE_CLIENT_SECRET"
  type  = "SecureString"
  value = var.google_client_secret

  tags = {
    Name = "${var.project}-${var.environment}-google-client-secret"
  }
}

resource "aws_ssm_parameter" "facebook_client_id" {
  name  = "${local.prefix}/FACEBOOK_CLIENT_ID"
  type  = "SecureString"
  value = var.facebook_client_id

  tags = {
    Name = "${var.project}-${var.environment}-facebook-client-id"
  }
}

resource "aws_ssm_parameter" "facebook_client_secret" {
  name  = "${local.prefix}/FACEBOOK_CLIENT_SECRET"
  type  = "SecureString"
  value = var.facebook_client_secret

  tags = {
    Name = "${var.project}-${var.environment}-facebook-client-secret"
  }
}

resource "aws_ssm_parameter" "redirect_base_url" {
  name  = "${local.prefix}/REDIRECT_BASE_URL"
  type  = "SecureString"
  value = var.redirect_base_url

  tags = {
    Name = "${var.project}-${var.environment}-redirect-base-url"
  }
}

resource "aws_ssm_parameter" "frontend_url" {
  name  = "${local.prefix}/FRONTEND_URL"
  type  = "SecureString"
  value = var.frontend_url

  tags = {
    Name = "${var.project}-${var.environment}-frontend-url"
  }
}
