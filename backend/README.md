# Backend

Axum + SQLx + PostgreSQL による API サーバー。

## テスト設計

### テストの種類

| 種類 | 対象 | DB | 実行方法 |
|------|------|----|----------|
| ユニットテスト | 純粋関数（パスワードハッシュ、トークン生成等） | 不要 | `cargo test -p backend` |
| インテグレーションテスト | API エンドポイント（handler → DB の一連の流れ） | 必要 | `cargo test -p backend` (テスト用 DB) |

### テスト対象の優先度

1. **Auth フロー** — signup → login → refresh → logout の一連の流れ
2. **認証ミドルウェア** — 有効/無効/期限切れトークンでのアクセス制御
3. **Repository** — アカウント作成、重複メールのエラー、ID/メール検索
4. **Health** — `/health`, `/ready` のレスポンス確認

### ディレクトリ構成

```
backend/
├── src/
│   └── ...
└── tests/                    # インテグレーションテスト
    ├── common/
    │   └── mod.rs            # テストヘルパー（DB セットアップ、テスト用 HTTP クライアント）
    ├── auth_test.rs          # 認証 API テスト
    └── health_test.rs        # ヘルスチェックテスト
```

ユニットテストは各ソースファイル内に `#[cfg(test)] mod tests` として書く。

### テスト用 DB の方針

- テスト用に専用の PostgreSQL データベース `app_test` を使う
- 各テストケースはトランザクション内で実行し、終了時にロールバックする（テスト間の干渉を防ぐ）
- マイグレーションはテスト起動時に自動適用する

### 必要な dev-dependencies

```toml
[dev-dependencies]
reqwest = { version = "0.12", features = ["json", "cookies"] }
tokio = { version = "1", features = ["full", "test-util"] }
```

### 環境変数

テスト実行時は `.env.test` を読み込む（または環境変数で直接指定）。

```
DATABASE_URL=postgres://app:password@localhost:5434/app_test
JWT_SECRET=test-secret
```

## テスト実行手順

```sh
# 1. DB を起動
make dev-db

# 2. テスト用 DB を作成（初回のみ）
psql -h localhost -p 5434 -U app -d app_dev -c "CREATE DATABASE app_test"

# 3. テスト実行
DATABASE_URL=postgres://app:password@localhost:5434/app_test JWT_SECRET=test-secret cargo test -p backend

# ユニットテストのみ
cargo test -p backend --lib

# インテグレーションテストのみ
DATABASE_URL=postgres://app:password@localhost:5434/app_test JWT_SECRET=test-secret cargo test -p backend --test '*'
```

## 開発コマンド

```sh
make dev-db         # PostgreSQL 起動
make dev-backend    # バックエンド起動
make migrate-run    # マイグレーション実行
make fmt            # フォーマット
make lint           # Clippy
```
