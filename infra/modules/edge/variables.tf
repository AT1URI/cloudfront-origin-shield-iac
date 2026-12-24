variable "name_prefix" { type = string }
variable "aws_region" { type = string }
variable "alb_dns_name" { type = string }
variable "origin_verify_secret" {
  type      = string
  sensitive = true
}
variable "waf_rate_limit" { type = number }
variable "domain_name" { type = string }
variable "hosted_zone_id" { type = string }
variable "acm_certificate_arn" { type = string }
variable "tags" { type = map(string) }
