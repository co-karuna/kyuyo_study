variable "project" {
  description = "Project name"
  type        = string
}

variable "environment" {
  description = "Environment name"
  type        = string
}

variable "aws_region" {
  description = "AWS region"
  type        = string
}

variable "ecr_repository_url" {
  description = "ECR repository URL"
  type        = string
}

variable "ecs_cluster_arn" {
  description = "ECS cluster ARN to run batch tasks on"
  type        = string
}

variable "execution_role_arn" {
  description = "ECS task execution role ARN (pull images, read secrets, write logs)"
  type        = string
}

variable "private_subnet_ids" {
  description = "Private subnet IDs for batch tasks"
  type        = list(string)
}

variable "ecs_task_sg_id" {
  description = "Security group ID for ECS tasks"
  type        = string
}

variable "ssm_secrets" {
  description = "List of SSM parameter secrets to inject into the container"
  type = list(object({
    name = string
    arn  = string
  }))
}

variable "jobs" {
  description = "List of batch jobs to schedule"
  type = list(object({
    name                = string
    schedule_expression = string
  }))
}
