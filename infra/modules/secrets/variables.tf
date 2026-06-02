variable "project" {
  description = "Project name"
  type        = string
}

variable "environment" {
  description = "Environment name"
  type        = string
}

# ----- Database outputs -----

variable "db_address" {
  description = "RDS hostname"
  type        = string
}

variable "db_port" {
  description = "RDS port"
  type        = number
}

variable "db_name" {
  description = "Database name"
  type        = string
}

variable "db_username" {
  description = "Database username"
  type        = string
}

variable "db_password" {
  description = "Database password"
  type        = string
  sensitive   = true
}

# ----- Redis outputs -----

variable "redis_endpoint" {
  description = "Redis primary endpoint address"
  type        = string
}

variable "redis_port" {
  description = "Redis port"
  type        = number
}

# ----- OAuth credentials -----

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

# ----- Application URLs -----

variable "redirect_base_url" {
  description = "OAuth redirect base URL"
  type        = string
}

variable "frontend_url" {
  description = "Frontend URL for CORS"
  type        = string
}
