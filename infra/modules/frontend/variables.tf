variable "project" {
  description = "Project name"
  type        = string
}

variable "environment" {
  description = "Environment name"
  type        = string
}

variable "alb_dns_name" {
  description = "ALB DNS name for API proxy origin"
  type        = string
}

variable "basic_auth_user" {
  description = "Basic auth username for CloudFront (empty to disable)"
  type        = string
  default     = ""
}

variable "basic_auth_pass" {
  description = "Basic auth password for CloudFront (empty to disable)"
  type        = string
  default     = ""
  sensitive   = true
}
