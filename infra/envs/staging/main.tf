provider "aws" {
  region = var.aws_region

  default_tags {
    tags = {
      Project     = var.project
      Environment = var.environment
      ManagedBy   = "opentofu"
    }
  }
}

# ----- ECS Task Security Group -----
# Created here to break circular dependency between modules.
# RDS and ElastiCache SGs reference this SG, and ECS uses it for tasks.

resource "aws_security_group" "ecs_task" {
  name_prefix = "${var.project}-${var.environment}-ecs-task-"
  description = "Security group for ECS Fargate tasks"
  vpc_id      = module.vpc.vpc_id

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }

  tags = {
    Name = "${var.project}-${var.environment}-ecs-task"
  }

  lifecycle {
    create_before_destroy = true
  }
}

resource "aws_security_group_rule" "ecs_task_from_alb" {
  type                     = "ingress"
  from_port                = 3000
  to_port                  = 3000
  protocol                 = "tcp"
  source_security_group_id = module.alb.security_group_id
  security_group_id        = aws_security_group.ecs_task.id
  description              = "Allow traffic from ALB"
}

# ----- Modules -----

module "vpc" {
  source = "../../modules/vpc"

  project            = var.project
  environment        = var.environment
  single_nat_gateway = true
}

module "ecr" {
  source = "../../modules/ecr"

  project     = var.project
  environment = var.environment
}

module "rds" {
  source = "../../modules/rds"

  project            = var.project
  environment        = var.environment
  vpc_id             = module.vpc.vpc_id
  private_subnet_ids = module.vpc.private_subnet_ids
  ecs_task_sg_id     = aws_security_group.ecs_task.id
}

module "elasticache" {
  source = "../../modules/elasticache"

  project            = var.project
  environment        = var.environment
  vpc_id             = module.vpc.vpc_id
  private_subnet_ids = module.vpc.private_subnet_ids
  ecs_task_sg_id     = aws_security_group.ecs_task.id
}

module "alb" {
  source = "../../modules/alb"

  project           = var.project
  environment       = var.environment
  vpc_id            = module.vpc.vpc_id
  public_subnet_ids = module.vpc.public_subnet_ids
}

module "frontend" {
  source = "../../modules/frontend"

  project         = var.project
  environment     = var.environment
  alb_dns_name    = module.alb.dns_name
  basic_auth_user = var.basic_auth_user
  basic_auth_pass = var.basic_auth_pass
}

module "secrets" {
  source = "../../modules/secrets"

  project     = var.project
  environment = var.environment

  db_address  = module.rds.address
  db_port     = module.rds.port
  db_name     = module.rds.db_name
  db_username = module.rds.username
  db_password = module.rds.password

  redis_endpoint = module.elasticache.primary_endpoint
  redis_port     = module.elasticache.port

  google_client_id       = var.google_client_id
  google_client_secret   = var.google_client_secret
  facebook_client_id     = var.facebook_client_id
  facebook_client_secret = var.facebook_client_secret

  redirect_base_url = "http://${module.alb.dns_name}"
  frontend_url      = var.frontend_url != "" ? var.frontend_url : "https://${module.frontend.cloudfront_domain_name}"
}

module "ecs" {
  source = "../../modules/ecs"

  project            = var.project
  environment        = var.environment
  aws_region         = var.aws_region
  ecr_repository_url = module.ecr.repository_url
  private_subnet_ids = module.vpc.private_subnet_ids
  ecs_task_sg_id     = aws_security_group.ecs_task.id
  target_group_arn   = module.alb.target_group_arn
  ssm_secrets        = module.secrets.ssm_parameters
}

module "batch" {
  source = "../../modules/batch"

  project            = var.project
  environment        = var.environment
  aws_region         = var.aws_region
  ecr_repository_url = module.ecr.repository_url
  ecs_cluster_arn    = module.ecs.cluster_arn
  execution_role_arn = module.ecs.execution_role_arn
  private_subnet_ids = module.vpc.private_subnet_ids
  ecs_task_sg_id     = aws_security_group.ecs_task.id
  ssm_secrets        = module.secrets.ssm_parameters

  jobs = [
    {
      name                = "cleanup-expired-tokens"
      schedule_expression = "cron(0 18 * * ? *)" # 毎日 03:00 JST
    },
  ]
}
