locals {
  name_prefix = "${var.project_name}-${var.environment}"
  tags = {
    Project     = var.project_name
    Environment = var.environment
    ManagedBy   = "opentofu"
  }
}

resource "random_password" "origin_verify" {
  length  = 40
  special = false
}

resource "aws_kms_key" "platform" {
  description             = "KMS key for Aurora Serverless v2, EBS volumes, and CloudWatch log groups"
  deletion_window_in_days = 7
  enable_key_rotation     = true
  tags                    = local.tags
}

module "vpc" {
  source = "./modules/vpc"

  name_prefix = local.name_prefix
  vpc_cidr    = var.vpc_cidr
  kms_key_arn = aws_kms_key.platform.arn
  tags        = local.tags
}

module "security" {
  source = "./modules/security"

  name_prefix = local.name_prefix
  vpc_id      = module.vpc.vpc_id
  tags        = local.tags
}

module "aurora" {
  source = "./modules/aurora"

  name_prefix       = local.name_prefix
  subnet_ids        = module.vpc.db_subnet_ids
  security_group_id = module.security.aurora_security_group_id
  kms_key_arn       = aws_kms_key.platform.arn
  deletion_protect  = var.environment == "prod"
  tags              = local.tags
}

module "alb_asg" {
  source = "./modules/alb_asg"

  name_prefix          = local.name_prefix
  vpc_id               = module.vpc.vpc_id
  public_subnet_ids    = module.vpc.public_subnet_ids
  app_subnet_ids       = module.vpc.app_subnet_ids
  alb_sg_id            = module.security.alb_security_group_id
  asg_sg_id            = module.security.asg_security_group_id
  kms_key_arn          = aws_kms_key.platform.arn
  origin_verify_secret = random_password.origin_verify.result
  acm_certificate_arn  = var.acm_certificate_arn
  instance_type        = var.instance_type
  min_size             = var.environment == "prod" ? 2 : 1
  max_size             = var.environment == "prod" ? 6 : 3
  deletion_protect     = var.environment == "prod"
  tags                 = local.tags
}

module "edge" {
  source = "./modules/edge"

  name_prefix          = local.name_prefix
  aws_region           = var.aws_region
  alb_dns_name         = module.alb_asg.alb_dns_name
  origin_verify_secret = random_password.origin_verify.result
  waf_rate_limit       = var.waf_rate_limit
  domain_name          = var.domain_name
  hosted_zone_id       = var.hosted_zone_id
  acm_certificate_arn  = var.acm_certificate_arn
  tags                 = local.tags
}
