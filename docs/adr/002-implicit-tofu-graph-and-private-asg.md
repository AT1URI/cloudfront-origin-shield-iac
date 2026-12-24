# ADR-002: Implicit OpenTofu Dependency Graph & Private ASG Placement

## Context
The legacy template placed ASG EC2 instances inside public subnets, used `gather.tf` data lookups across local modules, chained modules with explicit `depends_on = [module.xxx]`, and relied on `t2.micro` + `SimpleScaling`.

## Decision
1. Place ASG instances strictly in private app subnets with IMDSv2 required, encrypted `gp3` volumes, and SSM-only access (zero SSH port 22).
2. Remove all module-level `depends_on` chains and rely exclusively on typed module output references so OpenTofu plans and applies in parallel.
3. Replace `SimpleScaling` with `TargetTrackingScaling` (`ASGAverageCPUUtilization = 60%`) and `instance_refresh` (`min_healthy_percentage = 90`).
