# rust_template

Rust フルスタック Web アプリケーションのテンプレート。

## 技術スタック

| レイヤー | 技術 |
|----------|------|
| Frontend | [Leptos](https://github.com/leptos-rs/leptos) v0.8 (CSR) / [Trunk](https://trunkrs.dev/) / [Tailwind CSS](https://tailwindcss.com/) v4 |
| Backend | [Axum](https://github.com/tokio-rs/axum) 0.7 / [SQLx](https://github.com/launchbadge/sqlx) 0.8 |
| DB | PostgreSQL 17 |
| Cache | Redis 7 |
| Auth | JWT + OAuth2 (Google, Facebook) |
| Infra | AWS (ECS Fargate / RDS / ElastiCache / ALB) — OpenTofu |

---

## 初回セットアップ

### 1. 前提ツールのインストール

```sh
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# WASM ターゲット
rustup target add wasm32-unknown-unknown

# Trunk (Frontend ビルド)
cargo install trunk

# SQLx CLI (マイグレーション)
cargo install sqlx-cli --no-default-features --features postgres

# Node.js (Tailwind CSS 用) — https://nodejs.org/

# Docker & Docker Compose — https://docs.docker.com/get-docker/
```

### 2. リポジトリのクローンと依存インストール

```sh
git clone <repository-url>
cd rust_template

# Frontend の依存パッケージ
cd frontend && npm install -D tailwindcss @tailwindcss/cli && cd ..
```

### 3. 環境変数の設定

`.env.example` を `.env` にコピーし、必要に応じて編集します。

```sh
cp .env.example .env
```

デフォルト値でローカル開発はそのまま動作します。OAuth を使う場合は Google / Facebook の Client ID / Secret を設定してください。

### 4. DB とバックエンドの起動

```sh
# PostgreSQL と Redis をバックグラウンドで起動
make dev-db

# マイグレーション実行
make migrate-run

# バックエンドを起動 (http://localhost:3000)
make dev-backend
```

### 5. Frontend の起動

別ターミナルで:

```sh
# 開発サーバー起動 (http://localhost:8080)
make dev
```

### 6. 動作確認

```sh
curl http://localhost:3000/api/v1/health
# => {"status":"ok"}
```

---

## コマンド一覧

| コマンド | 説明 |
|----------|------|
| `make dev` | Frontend 開発サーバー起動 |
| `make dev-db` | PostgreSQL + Redis をバックグラウンド起動 |
| `make dev-backend` | Backend 起動（dev-db も自動実行） |
| `make up` | Docker Compose で全サービス起動 |
| `make down` | Docker Compose 停止 |
| `make migrate-run` | マイグレーション実行 |
| `make migrate-add name=xxx` | マイグレーションファイル追加 |
| `make seed` | テストデータ投入 |
| `make test` | ユニットテスト + 受け入れテスト |
| `make test-unit` | ユニットテストのみ |
| `make test-accept` | 受け入れテストのみ |
| `make build` | Frontend リリースビルド |
| `make fmt` | コードフォーマット |
| `make lint` | Clippy 静的解析 |

---

## AWS 検証環境のセットアップ

OpenTofu で AWS 上に検証環境（staging）を構築できます。

### アーキテクチャ

```
Internet → ALB → ECS Fargate → RDS PostgreSQL / ElastiCache Redis
```

### 前提ツール

```sh
# OpenTofu — https://opentofu.org/docs/intro/install/
brew install opentofu

# AWS CLI — https://docs.aws.amazon.com/cli/latest/userguide/getting-started-install.html
brew install awscli
aws configure
```

### 手順

#### 1. Bootstrap（初回のみ）

State 管理用の S3 バケットと DynamoDB テーブルを作成します。

```sh
cd infra/bootstrap
tofu init
tofu plan
tofu apply
```

#### 2. Staging インフラ構築

```sh
cd infra/envs/staging

tofu init

# OAuth credentials を環境変数で渡す（tfvars にコミットしない）
export TF_VAR_google_client_id="..."
export TF_VAR_google_client_secret="..."
export TF_VAR_facebook_client_id="..."
export TF_VAR_facebook_client_secret="..."
export TF_VAR_frontend_url="https://your-frontend.example.com"

tofu plan -out=staging.tfplan
tofu apply staging.tfplan
```

#### 3. アプリケーションのデプロイ

```sh
cd infra/envs/staging

# ECR URL を取得
ECR_URL=$(tofu output -raw ecr_repository_url)

# ECR にログイン
aws ecr get-login-password --region ap-northeast-1 \
  | docker login --username AWS --password-stdin "$ECR_URL"

# ビルド & プッシュ
docker build -t "$ECR_URL:latest" -f backend/Dockerfile .
docker push "$ECR_URL:latest"

# ECS サービスを再デプロイ
aws ecs update-service \
  --cluster rust-template-staging \
  --service rust-template-staging-backend \
  --force-new-deployment
```

#### 4. 動作確認

```sh
ALB_DNS=$(cd infra/envs/staging && tofu output -raw alb_dns_name)
curl "http://${ALB_DNS}/api/v1/health"
# => {"status":"ok"}
```

### インフラの削除

```sh
cd infra/envs/staging
tofu destroy

cd infra/bootstrap
tofu destroy
```
