output "ssm_parameters" {
  description = "List of SSM parameter names and ARNs for ECS secret injection"
  value = [
    { name = "DATABASE_URL", arn = aws_ssm_parameter.database_url.arn },
    { name = "REDIS_URL", arn = aws_ssm_parameter.redis_url.arn },
    { name = "JWT_SECRET", arn = aws_ssm_parameter.jwt_secret.arn },
    { name = "GOOGLE_CLIENT_ID", arn = aws_ssm_parameter.google_client_id.arn },
    { name = "GOOGLE_CLIENT_SECRET", arn = aws_ssm_parameter.google_client_secret.arn },
    { name = "FACEBOOK_CLIENT_ID", arn = aws_ssm_parameter.facebook_client_id.arn },
    { name = "FACEBOOK_CLIENT_SECRET", arn = aws_ssm_parameter.facebook_client_secret.arn },
    { name = "REDIRECT_BASE_URL", arn = aws_ssm_parameter.redirect_base_url.arn },
    { name = "FRONTEND_URL", arn = aws_ssm_parameter.frontend_url.arn },
  ]
}
