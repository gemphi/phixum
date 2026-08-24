# Production Environment Configuration

aws_region             = "eu-west-1"
environment            = "production"
cluster_name           = "phixum-production"
terraform_state_bucket = "phixum-terraform-state-production"
terraform_lock_table   = "phixum-terraform-locks-production"

# EKS Configuration
node_instance_type = "t3.xlarge"
node_min_size      = 3
node_max_size      = 10
node_desired_size  = 5

# RDS Configuration
db_instance_class = "db.r6g.large"
db_multi_az       = true
