terraform {
  required_version = ">= 1.10.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.82"
    }
    random = {
      source  = "hashicorp/random"
      version = "~> 3.6"
    }
  }

  # Uncomment after bootstrapping your state bucket (OpenTofu 1.10+ / Terraform 1.10+ native S3 locking):
  # backend "s3" {
  #   bucket       = "replace-with-org-tfstate-bucket"
  #   key          = "cloudfront-origin-shield-iac/prod/terraform.tfstate"
  #   region       = "us-east-1"
  #   encrypt      = true
  #   use_lockfile = true
  # }
}

provider "aws" {
  region = var.aws_region
}
