# Runbook: Zero-Downtime `X-Origin-Verify` Secret Rotation

1. Generate a new 40-character secret and temporarily allow both old and new values on the ALB `http_header` listener condition (or roll a blue/green header check in `origin-guard`).
2. Update the CloudFront distribution custom origin header (`X-Origin-Verify`) and wait for global edge propagation (`Deployed` status).
3. Monitor `origin_bypass_blocked_total` on `/metrics` — verify no legitimate CloudFront traffic receives `403`.
4. Remove the legacy secret value from the ALB rule and `origin-guard` config, then trigger an ASG rolling `instance_refresh`.
