from diagrams import Cluster, Diagram, Edge
from diagrams.aws.compute import ECS, ECR
from diagrams.aws.database import RDS, ElastiCache
from diagrams.aws.network import ALB, NATGateway, InternetGateway
from diagrams.aws.security import IAMRole
from diagrams.aws.management import SystemsManager
from diagrams.aws.storage import S3
from diagrams.onprem.client import Users

with Diagram(
    "Staging Architecture",
    filename="architecture",
    outformat="png",
    direction="LR",
    show=False,
):
    users = Users("Internet")

    with Cluster("VPC (10.0.0.0/16)"):
        with Cluster("Public Subnets"):
            igw = InternetGateway("IGW")
            alb = ALB("ALB\n:80")
            nat = NATGateway("NAT GW")

        with Cluster("Private Subnets"):
            ecs = ECS("ECS Fargate\n0.25 vCPU / 512 MB")

            with Cluster("Data Stores"):
                rds = RDS("RDS PostgreSQL 17\ndb.t3.micro")
                redis = ElastiCache("ElastiCache Redis 7\ncache.t3.micro")

    ecr = ECR("ECR")
    ssm = SystemsManager("SSM\nParameter Store")

    users >> igw >> alb >> ecs
    ecs >> nat >> igw
    ecs >> rds
    ecs >> redis
    ecs >> Edge(style="dashed") >> ecr
    ecs >> Edge(style="dashed") >> ssm
