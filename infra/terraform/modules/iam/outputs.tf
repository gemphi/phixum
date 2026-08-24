# IAM Module Outputs

output "phixum_app_role_arn" {
  description = "ARN of the phixum application IAM role"
  value       = aws_iam_role.phixum_app.arn
}
