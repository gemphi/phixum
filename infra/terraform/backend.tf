# Terraform backend configuration
# S3 backend with DynamoDB locking

terraform {
  required_version = ">= 1.5.0"

  backend "s3" {
    bucket         = var.terraform_state_bucket
    key            = "phixum/terraform.tfstate"
    region         = var.aws_region
    dynamodb_table = var.terraform_lock_table
    encrypt        = true
  }

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
    kubernetes = {
      source  = "hashicorp/kubernetes"
      version = "~> 2.23"
    }
    helm = {
      source  = "hashicorp/helm"
      version = "~> 2.11"
    }
  }
}

provider "aws" {
  region = var.aws_region

  default_tags {
    tags = {
      Project     = "phixum"
      Environment = var.environment
      ManagedBy   = "terraform"
    }
  }
}
