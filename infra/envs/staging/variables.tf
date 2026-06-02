variable "project" {
  description = "Project name"
  type        = string
  default     = "rust-template"
}

variable "environment" {
  description = "Environment name"
  type        = string
  default     = "staging"
}

variable "aws_region" {
  description = "AWS region"
  type        = string
  default     = "ap-northeast-1"
}

# ----- OAuth credentials (pass via TF_VAR_*) -----

variable "google_client_id" {
  description = "Google OAuth client ID"
  type        = string
  sensitive   = true
}

variable "google_client_secret" {
  description = "Google OAuth client secret"
  type        = string
  sensitive   = true
}

variable "facebook_client_id" {
  description = "Facebook OAuth client ID"
  type        = string
  sensitive   = true
}

variable "facebook_client_secret" {
  description = "Facebook OAuth client secret"
  type        = string
  sensitive   = true
}

variable "frontend_url" {
  description = "Frontend URL for CORS (overrides CloudFront domain when set)"
  type        = string
  default     = ""
}

# ----- CI/CD -----

variable "github_repository" {
  description = "GitHub repository (owner/repo) for OIDC trust policy"
  type        = string
}

# ----- Basic Auth (pass via TF_VAR_*) -----

variable "basic_auth_user" {
  description = "Basic auth username for staging CloudFront"
  type        = string
  default     = "admin"
}

variable "basic_auth_pass" {
  description = "Basic auth password for staging CloudFront"
  type        = string
  sensitive   = true
}
