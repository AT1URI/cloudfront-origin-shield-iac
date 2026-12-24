variable "project_name" {
  type    = string
  default = "cf-origin-shield"
}

variable "environment" {
  type    = string
  default = "dev"
}

variable "aws_region" {
  type    = string
  default = "us-east-1"
}

variable "vpc_cidr" {
  type    = string
  default = "10.70.0.0/16"
}

variable "instance_type" {
  type    = string
  default = "t3.small"
}

variable "domain_name" {
  type        = string
  description = "Optional custom domain name attached to CloudFront + Route 53"
  default     = ""
}

variable "hosted_zone_id" {
  type        = string
  description = "Optional Route 53 Hosted Zone ID for custom domain alias"
  default     = ""
}

variable "acm_certificate_arn" {
  type        = string
  description = "Optional ACM certificate ARN (us-east-1 for CloudFront, regional for ALB)"
  default     = ""
}

variable "waf_rate_limit" {
  type        = number
  description = "WAFv2 rate limit per IP per 5-minute window"
  default     = 2000
}
