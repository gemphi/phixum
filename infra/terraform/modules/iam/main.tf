# IAM Module - IRSA roles for EKS pods

# IRSA role for phixum application
resource "aws_iam_role" "phixum_app" {
  name = "${var.cluster_name}-phixum-app"

  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Principal = {
          Federated = var.oidc_provider_arn
        }
        Action = "sts:AssumeRoleWithWebIdentity"
        Condition = {
          StringEquals = {
            "${var.oidc_provider_url}:sub" = "system:serviceaccount:default:phixum"
            "${var.oidc_provider_url}:aud" = "sts.amazonaws.com"
          }
        }
      }
    ]
  })
}

# Policy for Secrets Manager read
resource "aws_iam_policy" "secrets_read" {
  name        = "${var.cluster_name}-secrets-read"
  description = "Read secrets from Secrets Manager"

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = [
          "secretsmanager:GetSecretValue",
          "secretsmanager:DescribeSecret"
        ]
        Resource = "arn:aws:secretsmanager:*:*:secret:${var.cluster_name}-*"
      }
    ]
  })
}

# Policy for S3 model registry
resource "aws_iam_policy" "model_registry" {
  name        = "${var.cluster_name}-model-registry"
  description = "Access to S3 model registry bucket"

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = [
          "s3:GetObject",
          "s3:PutObject",
          "s3:DeleteObject",
          "s3:ListBucket"
        ]
        Resource = [
          "arn:aws:s3:::${var.cluster_name}-model-registry",
          "arn:aws:s3:::${var.cluster_name}-model-registry/*"
        ]
      }
    ]
  })
}

# Policy for CloudWatch metrics
resource "aws_iam_policy" "cloudwatch_metrics" {
  name        = "${var.cluster_name}-cloudwatch-metrics"
  description = "Write custom metrics to CloudWatch"

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = [
          "cloudwatch:PutMetricData",
          "logs:CreateLogGroup",
          "logs:CreateLogStream",
          "logs:PutLogEvents"
        ]
        Resource = "*"
        Condition = {
          StringEquals = {
            "cloudwatch:namespace" = "phixum"
          }
        }
      }
    ]
  })
}

# Attach policies to role
resource "aws_iam_role_policy_attachment" "phixum_app" {
  for_each = toset([
    aws_iam_policy.secrets_read.arn,
    aws_iam_policy.model_registry.arn,
    aws_iam_policy.cloudwatch_metrics.arn,
  ])

  role       = aws_iam_role.phixum_app.name
  policy_arn = each.value
}
