# Project Skills

This project uses skills located in `.claude/skills/`:

- `axum` - Axum web framework (routing, extractors, middleware, state)
- `leptos-guide` - Leptos frontend (components, signals, resources, forms)
- `rust-fullstack` - Full-stack patterns (Leptos + Axum + PostgreSQL)

# Backend Architecture

## Module Structure

各機能モジュール（`auth`, `health` 等）は自身の `mod.rs` に `pub fn router()` を持ち、`main.rs` は merge するだけにする。

```
backend/src/
├── main.rs          # router の merge、CORS、OpenAPI 等のアプリ全体設定
├── error.rs
├── auth/
│   ├── mod.rs       # router() + サブモジュール宣言
│   ├── domain/      # ビジネスエンティティ（フレームワーク非依存な型）
│   └── infra/       # handler, middleware, repository, token 等（axum/sqlx 依存）
└── health/
    └── mod.rs       # router() + handler
```

## domain と infra の分離方針

- `domain/` — ビジネスエンティティ。フレームワーク（axum, sqlx 等）に依存しない純粋な型を置く
- `infra/` — フレームワークに依存する実装（handler, middleware, repository, DB 行マッピング等）

## 関数の並び順

ファイル内では `pub` 関数を上に、プライベート関数（ヘルパー等）を下に配置する。

## データ構造の置き場所

- HTTP リクエスト/レスポンスの DTO（`SignupRequest`, `AuthResponse` 等）は、使用する handler 内に定義する。別ファイルに分けない
- 複数ファイルから参照される型（`Claims`, `CurrentUser` 等）は共有ファイル（例: `token.rs`）に置く。`model.rs` という名前はドメインモデルと混同するため避ける

## テスト方針

ユニットテストと受け入れテストを分離する。

- **ユニットテスト** — ソースファイル末尾の `#[cfg(test)] mod tests { ... }` に書く。個々の関数・モジュールの振る舞いを検証する。DB が必要なテスト（repository 等）もここに含む
- **受け入れテスト** — `backend/tests/` にモジュール単位のファイル（`auth_test.rs`, `health_test.rs`）を置く。Router 経由で HTTP リクエスト/レスポンスを検証する

テストケースには Given/When/Then の Gherkin コメントを `#[tokio::test]` の直前に付ける。

```rust
// Given: 未登録のメールアドレスと8文字以上のパスワード
// When:  POST /auth/signup にリクエストする
// Then:  200 が返り、レスポンスにユーザー情報が含まれる
//   And: access_token と refresh_token の HttpOnly Cookie が設定される
#[tokio::test]
async fn signup_creates_user_and_sets_cookies() {
```

テスト用 DB (`app_test`) を使用し、各テスト冒頭で TRUNCATE して干渉を防ぐ。DB を使うテストは `--test-threads=1` で実行する。

実行コマンド:

```sh
make test-unit    # ユニットテストのみ
make test-accept  # 受け入れテストのみ
make test         # 両方実行
```
