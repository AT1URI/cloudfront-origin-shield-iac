# Restrict ALB inbound strictly to AWS CloudFront origin-facing IP ranges (Layer 1 defense).
data "aws_ec2_managed_prefix_list" "cloudfront" {
  name = "com.amazonaws.global.cloudfront.origin-facing"
}

resource "aws_security_group" "alb" {
  name        = "${var.name_prefix}-alb-sg"
  description = "ALB accepts HTTPS exclusively from AWS CloudFront managed prefix list"
  vpc_id      = var.vpc_id
  tags        = merge(var.tags, { Name = "${var.name_prefix}-alb-sg" })
}

resource "aws_vpc_security_group_ingress_rule" "alb_from_cloudfront" {
  security_group_id = aws_security_group.alb.id
  description       = "Allow HTTPS 443 exclusively from CloudFront origin-facing prefix list"
  ip_protocol       = "tcp"
  from_port         = 443
  to_port           = 443
  prefix_list_id    = data.aws_ec2_managed_prefix_list.cloudfront.id
}

resource "aws_security_group" "asg" {
  name        = "${var.name_prefix}-asg-sg"
  description = "Private ASG instances (zero SSH): inbound strictly from ALB on 8080"
  vpc_id      = var.vpc_id
  tags        = merge(var.tags, { Name = "${var.name_prefix}-asg-sg" })
}

resource "aws_vpc_security_group_egress_rule" "alb_to_asg" {
  security_group_id            = aws_security_group.alb.id
  description                  = "Forward verified requests to private origin-guard ASG"
  ip_protocol                  = "tcp"
  from_port                    = 8080
  to_port                      = 8080
  referenced_security_group_id = aws_security_group.asg.id
}

resource "aws_vpc_security_group_ingress_rule" "asg_from_alb" {
  security_group_id            = aws_security_group.asg.id
  description                  = "Accept HTTP 8080 exclusively from edge ALB SG"
  ip_protocol                  = "tcp"
  from_port                    = 8080
  to_port                      = 8080
  referenced_security_group_id = aws_security_group.alb.id
}

resource "aws_vpc_security_group_egress_rule" "asg_https_nat" {
  security_group_id = aws_security_group.asg.id
  description       = "Outbound HTTPS via NAT for SSM, Secrets Manager, and CloudWatch"
  ip_protocol       = "tcp"
  from_port         = 443
  to_port           = 443
  cidr_ipv4         = "0.0.0.0/0"
}

resource "aws_security_group" "aurora" {
  name        = "${var.name_prefix}-aurora-sg"
  description = "Private Aurora MySQL ingress strictly from ASG SG"
  vpc_id      = var.vpc_id
  tags        = merge(var.tags, { Name = "${var.name_prefix}-aurora-sg" })
}

resource "aws_vpc_security_group_egress_rule" "asg_to_aurora" {
  security_group_id            = aws_security_group.asg.id
  description                  = "Allow MySQL egress from ASG to Aurora cluster"
  ip_protocol                  = "tcp"
  from_port                    = 3306
  to_port                      = 3306
  referenced_security_group_id = aws_security_group.aurora.id
}

resource "aws_vpc_security_group_ingress_rule" "aurora_from_asg" {
  security_group_id            = aws_security_group.aurora.id
  description                  = "Allow MySQL 3306 exclusively from ASG security group"
  ip_protocol                  = "tcp"
  from_port                    = 3306
  to_port                      = 3306
  referenced_security_group_id = aws_security_group.asg.id
}
