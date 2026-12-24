output "cloudfront_domain_name" {
  value = module.edge.cloudfront_domain_name
}

output "waf_web_acl_arn" {
  value = module.edge.waf_web_acl_arn
}

output "alb_dns_name" {
  value = module.alb_asg.alb_dns_name
}

output "aurora_endpoint" {
  value = module.aurora.cluster_endpoint
}

output "vpc_id" {
  value = module.vpc.vpc_id
}
