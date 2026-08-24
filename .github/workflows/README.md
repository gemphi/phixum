# GitHub Actions Workflows

This directory contains CI/CD pipelines for the phixum trading engine.

## Workflows

### ci.yml — Continuous Integration

**Triggers**: Push to main/develop, pull requests

**Jobs**:
1. **Format** — `cargo fmt --check`
2. **Clippy** — `cargo clippy -- -D warnings`
3. **Test** — `cargo test --workspace` (with PostgreSQL service)
4. **Build** — `cargo build --release`

**Caching**: `~/.cargo` and `target/` cached between runs

### deploy.yml — Deployment Pipeline

**Triggers**: Push to main, manual dispatch

**Jobs**:
1. **Build & Push** — Build Docker image, push to ECR
2. **Terraform Plan** — Plan infrastructure changes (staging)
3. **Deploy Staging** — Apply Terraform, deploy with Helm
4. **Deploy Production** — Manual trigger only

**Environments**:
- Staging: Auto-deploy on merge to main
- Production: Manual approval required

### ml-train.yml — ML Training Pipeline

**Triggers**: Weekly (Monday 02:00 UTC), manual dispatch

**Jobs**:
1. **Pull Data** — Export last 30 days of fills from RDS
2. **Train Model** — Run `phixum-research train`
3. **Evaluate** — Compute Sharpe ratio
4. **Promote** — If Sharpe improves >5%, promote to staging

**Artifacts**: Model files, promotion records uploaded to S3

## Required Secrets

Configure these in GitHub Settings → Secrets and variables → Actions:

| Secret | Description |
|--------|-------------|
| `AWS_ROLE_ARN` | IAM role for OIDC authentication (staging) |
| `AWS_PROD_ROLE_ARN` | IAM role for OIDC authentication (production) |
| `STAGING_DATABASE_URL` | PostgreSQL connection string for ML pipeline |

## OIDC Configuration

GitHub Actions uses OIDC to authenticate with AWS (no long-lived credentials):

```yaml
- uses: aws-actions/configure-aws-credentials@v4
  with:
    role-to-assume: ${{ secrets.AWS_ROLE_ARN }}
    aws-region: eu-west-1
```

Required AWS configuration:
1. Create OIDC provider for GitHub
2. Create IAM role with trust policy for GitHub Actions
3. Grant role permissions for ECR, EKS, Terraform state

## Local Testing

Use [act](https://github.com/nektos/act) to test workflows locally:

```bash
# Test CI workflow
act -j test

# Test deployment (requires secrets)
act -j deploy-staging --secret-file .secrets
```

## Troubleshooting

### Workflow not triggering

- Check branch filters in `on.push.branches`
- Verify workflow file syntax with `actionlint`

### Docker build fails

- Check Dockerfile syntax: `docker build -t test .`
- Verify build context includes all necessary files

### Terraform apply fails

- Check IAM role permissions
- Verify Terraform state bucket and lock table exist
- Review plan output in PR comments

## References

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [AWS OIDC Integration](https://docs.github.com/en/actions/deployment/security-hardening-your-deployments/configuring-openid-connect-in-amazon-web-services)
