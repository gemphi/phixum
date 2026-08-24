# Root Terraform configuration for phixum infrastructure

locals {
  azs = ["${var.aws_region}a", "${var.aws_region}b"]
}

# VPC Module
module "vpc" {
  source = "./modules/vpc"

  cluster_name       = var.cluster_name
  vpc_cidr           = "10.0.0.0/16"
  availability_zones = local.azs
}

# EKS Module
module "eks" {
  source = "./modules/eks"

  cluster_name       = var.cluster_name
  private_subnet_ids = module.vpc.private_subnet_ids
  instance_type      = var.node_instance_type
  node_desired_size  = var.node_desired_size
  node_min_size      = var.node_min_size
  node_max_size      = var.node_max_size
}

# RDS Module
module "rds" {
  source = "./modules/rds"

  cluster_name       = var.cluster_name
  environment        = var.environment
  private_subnet_ids = module.vpc.private_subnet_ids
  vpc_id             = module.vpc.vpc_id
  vpc_cidr           = "10.0.0.0/16"
  instance_class     = var.db_instance_class
  multi_az           = var.db_multi_az
}

# ECR Module
module "ecr" {
  source = "./modules/ecr"

  repository_name = var.cluster_name
}

# IAM Module
module "iam" {
  source = "./modules/iam"

  cluster_name     = var.cluster_name
  oidc_provider_arn = module.eks.oidc_provider_arn
  oidc_provider_url = module.eks.oidc_provider_url
}
