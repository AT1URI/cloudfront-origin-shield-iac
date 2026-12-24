variable "name_prefix" { type = string }
variable "vpc_id" { type = string }
variable "public_subnet_ids" { type = list(string) }
variable "app_subnet_ids" { type = list(string) }
variable "alb_sg_id" { type = string }
variable "asg_sg_id" { type = string }
variable "kms_key_arn" { type = string }
variable "origin_verify_secret" {
  type      = string
  sensitive = true
}
variable "acm_certificate_arn" { type = string }
variable "instance_type" { type = string }
variable "min_size" { type = number }
variable "max_size" { type = number }
variable "deletion_protect" { type = bool }
variable "tags" { type = map(string) }
