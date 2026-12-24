<div align="center">

# CloudFront Origin Shield IaC

**Triple-Layer Edge Defense • AWS CloudFront + WAFv2 + Origin Shield • Constant-Time Rust Origin Guard • Private ASG & Aurora Serverless v2**

[![CI - Rust Origin Guard, Trivy IaC & Signed Distroless Build](https://github.com/AT1URI/cloudfront-origin-shield-iac/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/AT1URI/cloudfront-origin-shield-iac/actions/workflows/ci.yaml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

![Rust](https://img.shields.io/badge/Rust-Axum_%2B_Tokio-000000?logo=rust&logoColor=white)
![AWS CloudFront](https://img.shields.io/badge/Edge-CloudFront_%2B_Origin_Shield-FF9900?logo=amazonaws&logoColor=white)
![WAFv2](https://img.shields.io/badge/Security-AWS_WAFv2-DD344C)
![OpenTofu](https://img.shields.io/badge/IaC-OpenTofu_%2F_Terraform-FFDA18?logo=terraform&logoColor=black)
![Aurora](https://img.shields.io/badge/Database-Aurora_Serverless_v2-3B48CC)
![Distroless](https://img.shields.io/badge/Container-Distroless_Static_NonRoot-2496ED)
![Sigstore Cosign](https://img.shields.io/badge/Supply_Chain-Cosign_%2B_SBOM-4B32C3)

</div>

---

> Putting AWS WAFv2 in front of CloudFront **does not stop attackers** who hit your ALB directly, nor does it excuse placing ASG instances inside public subnets or chaining Terraform modules with serial `depends_on` hacks.
> **`cloudfront-origin-shield-iac`** closes every gap with **triple-layer origin bypass defense**: CloudFront's managed prefix list at **L3/L4**, ALB listener header matching at **L7**, and a **constant-time Rust `origin-guard` proxy** enforcing `X-Origin-Verify` + per-viewer token-bucket rate limiting in front of **private ASG + KMS Aurora Serverless v2**.

---

## Triple-Layer Edge Defense Architecture

```mermaid
flowchart TB
  Client["Internet Client / k6"] -->|"HTTPS / TLS 1.2+"| WAF["AWS WAFv2 (Rate Limit + OWASP Common + Anonymous IP)"]
  WAF --> CF["CloudFront + Origin Shield (Injects X-Origin-Verify)"]
  Attacker["Direct Bypass Attempt"] -.->|"BLOCKED (L3/L4 Prefix List)"| ALB
  subgraph VPC["AWS VPC (10.70.0.0/16) + KMS Flow Logs"]
    CF -->|"HTTPS :443 (Prefix List ONLY)"| ALB["Edge ALB (L7 Header Rule -> Default 403)"]
    ALB -->|"SG-to-SG (:8080)"| ASG["Private ASG (Zero SSH, IMDSv2, Target Tracking)"]
    subgraph App["origin-guard (Distroless Static Rust, UID 65532)"]
      Check["Constant-Time X-Origin-Verify + Token-Bucket Limiter"]
      Metrics["/metrics (OpenMetrics) + /readyz (Drain-Aware)"]
    end
    ASG --> Check
    Check -->|"SG-to-SG (:3306)"| Aurora[("Private Aurora MySQL Serverless v2 (KMS + Secrets Manager)")]
  end
```

### Origin Verification & Rate-Limit Lifecycle

```mermaid
sequenceDiagram
  participant Caller as Edge / Bypass Caller
  participant Guard as origin-guard (Rust)
  participant Limiter as Token Bucket
  participant Obs as /metrics & JSON Logs

  Caller->>Guard: GET /api/v1/origin/status
  alt Missing or Wrong X-Origin-Verify (subtle::ConstantTimeEq)
    Guard->>Obs: inc origin_bypass_blocked_total + warn log
    Guard-->>Caller: 403 Forbidden
  else Header Valid
    Guard->>Limiter: check_and_consume(viewer_ip)
    alt Burst Exhausted
      Limiter-->>Guard: Err(retry_after_secs)
      Guard->>Obs: inc origin_rate_limited_total
      Guard-->>Caller: 429 Too Many Requests (Retry-After)
    else Allowed
      Guard-->>Caller: 200 OK (origin_verified: true)
    end
  end
```

---

## Core Engineering Upgrades (Legacy → Hardened)

| Layer | Legacy Anti-Pattern Replaced | Implemented Control |
|---|---|---|
| **Edge Origin Bypass** | Public ALB reachable directly bypassing WAF/CloudFront | **3 layers:** [`security/main.tf`](infra/modules/security/main.tf) (`cloudfront.origin-facing` prefix list), [`alb_asg/main.tf`](infra/modules/alb_asg/main.tf) (default `403` unless `X-Origin-Verify` matches), and constant-time Rust [`state.rs`](apps/origin-guard/src/state.rs) (`subtle::ConstantTimeEq`) |
| **Compute Placement & Scaling** | ASG instances in **public subnets**, `t2.micro`, `SimpleScaling` | Private app subnets only, IMDSv2 required, encrypted `gp3`, zero SSH (SSM only), `TargetTrackingScaling` (60% CPU), and rolling `instance_refresh` |
| **Terraform / OpenTofu Graph** | Serial `depends_on = [module.xxx]` & `gather.tf` lookups | Pure implicit module-output dependency graph across [`vpc`](infra/modules/vpc/main.tf), [`security`](infra/modules/security/main.tf), [`aurora`](infra/modules/aurora/main.tf), [`alb_asg`](infra/modules/alb_asg/main.tf), and [`edge`](infra/modules/edge/main.tf) |
| **Edge Rate Limiting & Telemetry** | No application-level flood guard or bypass telemetry | Thread-safe Rust [`rate_limit.rs`](apps/origin-guard/src/rate_limit.rs) token bucket (`429` + `Retry-After`) + OpenMetrics `/metrics` (`origin_bypass_blocked_total`, `origin_rate_limited_total`, `service_draining`) |
| **Supply Chain & Runtime** | Unsigned/bloated runtime containers | Static musl Rust binary on `gcr.io/distroless/static-debian12:nonroot` ([`Dockerfile`](apps/origin-guard/Dockerfile)), Trivy IaC + container CVE gates, SPDX SBOM, and keyless Cosign signing in [`ci.yaml`](.github/workflows/ci.yaml) |

---

## Verified Local Checks

| Check | Command | Observed Result |
|---|---|---|
| Rust Format Check | `cd apps/origin-guard && cargo fmt --check` | **Passed** (`exit 0`) |
| Rust Linter (`clippy`) | `cd apps/origin-guard && cargo clippy --all-targets -- -D warnings` | **0 warnings, 0 errors** (`exit 0`) |
| Rust Integration & Bypass Tests | `cd apps/origin-guard && cargo test --locked` | **3/3 tests passed** (bypass `403`, rate limit `429` + `Retry-After`, drain-aware `/readyz`) |
| Rust Release Build | `cd apps/origin-guard && cargo build --release --locked` | **Compiled cleanly** (`49.57s`) |
| YAML Syntax & Hygiene | Python `yaml.safe_load_all` + legacy scan | **1/1 YAML valid, 0 legacy-owner traces** |

---

## Quickstart

```bash
# Run Rust checks, bypass/rate-limit tests, and release build
make fmt
make lint
make test
make build

# Run origin-guard locally and test direct bypass vs. verified request
make run
curl -i http://localhost:8080/api/v1/origin/status                                     # 403 Forbidden
curl -i -H "X-Origin-Verify: dev-local-secret" http://localhost:8080/api/v1/origin/status # 200 OK
```

### Provision CloudFront + WAFv2 + Private ASG + Aurora (OpenTofu)

```bash
cd infra
cp terraform.tfvars.example terraform.tfvars
tofu init
tofu plan -out=tfplan
tofu apply tfplan
```

---

## Architecture Decision Records & Runbooks

- [ADR-001: Triple-Layer CloudFront Origin Protection](docs/adr/001-triple-layer-origin-protection.md)
- [ADR-002: Implicit OpenTofu Dependency Graph & Private ASG Placement](docs/adr/002-implicit-tofu-graph-and-private-asg.md)
- [Runbook: Zero-Downtime `X-Origin-Verify` Secret Rotation](docs/runbooks/origin-secret-rotation.md)

---

## License

MIT License — see [`LICENSE`](LICENSE) for details.
