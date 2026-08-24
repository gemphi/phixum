# ECR Module - Container registry for phixum

resource "aws_ecr_repository" "phixum" {
  name                 = var.repository_name
  image_tag_mutability = "MUTABLE"

  image_scanning_configuration {
    scan_on_push = true
  }

  encryption_configuration {
    encryption_type = "KMS"
  }

  tags = {
    Name = var.repository_name
  }
}

# Lifecycle policy to keep last 10 images
resource "aws_ecr_lifecycle_policy" "phixum" {
  repository = aws_ecr_repository.phixum.name

  policy = jsonencode({
    rules = [
      {
        rulePriority = 1
        description  = "Keep last 10 images"
        selection = {
          tagStatus     = "any"
          countType     = "imageCountMoreThan"
          countNumber   = 10
        }
        action = {
          type = "expire"
        }
      }
    ]
  })
}

# IAM policy for ECR pull
resource "aws_iam_policy" "ecr_pull" {
  name        = "${var.repository_name}-ecr-pull"
  description = "Allow pulling images from ${var.repository_name} ECR repo"

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = [
          "ecr:GetDownloadUrlForLayer",
          "ecr:BatchGetImage",
          "ecr:BatchCheckLayerAvailability"
        ]
        Resource = aws_ecr_repository.phixum.arn
      },
      {
        Effect   = "Allow"
        Action   = "ecr:GetAuthorizationToken"
        Resource = "*"
      }
    ]
  })
}
