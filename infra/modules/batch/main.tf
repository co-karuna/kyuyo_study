locals {
  prefix = "${var.project}-${var.environment}"
  jobs   = { for j in var.jobs : j.name => j }
}

# ----- CloudWatch Logs -----

resource "aws_cloudwatch_log_group" "batch" {
  name              = "/ecs/${local.prefix}-batch"
  retention_in_days = 30

  tags = {
    Name = "${local.prefix}-batch"
  }
}

# ----- ECS Task Definition -----

resource "aws_ecs_task_definition" "batch" {
  family                   = "${local.prefix}-batch"
  requires_compatibilities = ["FARGATE"]
  network_mode             = "awsvpc"
  cpu                      = "256"
  memory                   = "512"
  execution_role_arn       = var.execution_role_arn
  task_role_arn            = var.execution_role_arn

  container_definitions = jsonencode([
    {
      name      = "batch"
      image     = "${var.ecr_repository_url}:latest"
      essential = true

      secrets = [
        for secret in var.ssm_secrets : {
          name      = secret.name
          valueFrom = secret.arn
        }
      ]

      environment = [
        {
          name  = "RUST_LOG"
          value = "info"
        }
      ]

      logConfiguration = {
        logDriver = "awslogs"
        options = {
          "awslogs-group"         = aws_cloudwatch_log_group.batch.name
          "awslogs-region"        = var.aws_region
          "awslogs-stream-prefix" = "batch"
        }
      }
    }
  ])

  tags = {
    Name = "${local.prefix}-batch"
  }
}

# ----- EventBridge Scheduler -----

resource "aws_scheduler_schedule" "this" {
  for_each = local.jobs

  name       = "${local.prefix}-batch-${each.key}"
  group_name = "default"

  schedule_expression          = each.value.schedule_expression
  schedule_expression_timezone = "Asia/Tokyo"

  flexible_time_window {
    mode = "OFF"
  }

  target {
    arn      = var.ecs_cluster_arn
    role_arn = aws_iam_role.scheduler.arn

    ecs_parameters {
      task_definition_arn = aws_ecs_task_definition.batch.arn
      launch_type         = "FARGATE"
      task_count          = 1

      network_configuration {
        subnets          = var.private_subnet_ids
        security_groups  = [var.ecs_task_sg_id]
        assign_public_ip = false
      }
    }

    input = jsonencode({
      containerOverrides = [
        {
          name    = "batch"
          command = ["batch", each.value.name]
        }
      ]
    })

    retry_policy {
      maximum_retry_attempts = 0
    }
  }
}
