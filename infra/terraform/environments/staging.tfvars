# Staging Environment Configuration

aws_region             = "eu-west-1"
environment            = "staging"
cluster_name           = "phixum-staging"
terraform_state_bucket = "phixum-terraform-state-staging"
terraform_lock_table   = "phixum-terraform-locks-staging"

# EKS Configuration
node_instance_type = "t3.large"
node_min_size      = 2
node_max_size      = 4
node_desired_size  = 2

# RDS Configuration
db_instance_class = "db.t3.micro"
db_multi_az       = false
