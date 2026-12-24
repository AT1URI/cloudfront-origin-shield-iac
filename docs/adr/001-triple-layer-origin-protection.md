# ADR-001: Triple-Layer CloudFront Origin Protection

## Context
Attaching AWS WAFv2 to CloudFront does not protect an internet-facing ALB if attackers discover the ALB DNS name or IP and send requests directly to it.

## Decision
Enforce three independent bypass-prevention gates:
1. **L3/L4 (VPC Security Group):** ALB inbound HTTPS `443` accepts traffic **exclusively** from the AWS-managed `com.amazonaws.global.cloudfront.origin-facing` prefix list.
2. **L7 (ALB Listener Rule):** Default listener action returns `403 Forbidden`; forwarding happens **only** when `X-Origin-Verify` matches the generated secret header injected by CloudFront.
3. **Origin Application (Rust `origin-guard`):** Performs constant-time (`subtle::ConstantTimeEq`) verification of `X-Origin-Verify`, emits `origin_bypass_blocked_total` metrics, and enforces per-viewer token-bucket rate limiting (`429` + `Retry-After`).
