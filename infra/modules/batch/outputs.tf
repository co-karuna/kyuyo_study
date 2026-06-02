output "task_definition_arn" {
  description = "Batch task definition ARN"
  value       = aws_ecs_task_definition.batch.arn
}

output "schedule_arns" {
  description = "Map of job name to EventBridge Schedule ARN"
  value       = { for k, v in aws_scheduler_schedule.this : k => v.arn }
}
