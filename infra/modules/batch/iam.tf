locals {
  scheduler_role_name = "${var.project}-${var.environment}-batch-scheduler"
}

# ----- Scheduler Execution Role -----

resource "aws_iam_role" "scheduler" {
  name = local.scheduler_role_name

  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Action = "sts:AssumeRole"
        Effect = "Allow"
        Principal = {
          Service = "scheduler.amazonaws.com"
        }
      }
    ]
  })

  tags = {
    Name = local.scheduler_role_name
  }
}

resource "aws_iam_role_policy" "scheduler_run_task" {
  name = "${var.project}-${var.environment}-batch-run-task"
  role = aws_iam_role.scheduler.id

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = "ecs:RunTask"
        Resource = aws_ecs_task_definition.batch.arn
      },
      {
        Effect = "Allow"
        Action = "iam:PassRole"
        Resource = var.execution_role_arn
      }
    ]
  })
}
