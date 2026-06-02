terraform {
  backend "s3" {
    bucket         = "rust-template-tfstate"
    key            = "staging/terraform.tfstate"
    region         = "ap-northeast-1"
    dynamodb_table = "rust-template-tflock"
    encrypt        = true
  }
}
