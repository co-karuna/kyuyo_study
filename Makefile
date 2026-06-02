.PHONY: dev build fmt lint dev-db dev-backend stop-db up down migrate-run migrate-add seed batch test-db test-unit test-accept test \
	tauri-dev tauri-build tauri-ios-init tauri-ios-dev tauri-android-init tauri-android-dev \
	tf-plan tf-apply tf-output tf-destroy

dev:
	cd frontend && trunk serve --open

build:
	cd frontend && trunk build --release

fmt:
	cargo fmt

lint:
	cargo clippy

dev-db:
	docker compose up -d db redis

dev-backend: dev-db
	cargo run -p backend

stop-db:
	docker compose down

up:
	docker compose up -d --build

down:
	docker compose down

migrate-run:
	cd backend && sqlx migrate run

migrate-add:
	cd backend && sqlx migrate add $(name)

seed:
	cargo run -p backend --bin seed

batch: dev-db
	cargo run -p backend --bin batch -- $(job)

test-db:
	@docker compose exec -T db psql -U app -d app_dev -tc "SELECT 1 FROM pg_database WHERE datname = 'app_test'" | grep -q 1 \
		|| docker compose exec -T db psql -U app -d app_dev -c "CREATE DATABASE app_test"

test-unit: test-db
	cargo test --lib -p backend -- --test-threads=1

test-accept: test-db
	cargo test --tests -p backend -- --test-threads=1

test: test-unit test-accept

# ----- Tauri -----

tauri-dev:
	cargo tauri dev

tauri-build:
	cargo tauri build

tauri-ios-init:
	cargo tauri ios init

tauri-ios-dev:
	cargo tauri ios dev

tauri-android-init:
	cargo tauri android init

tauri-android-dev:
	cargo tauri android dev

# ----- Infrastructure -----

tf-plan:
	cd infra/envs/staging && tofu plan -out=staging.tfplan

tf-apply:
	cd infra/envs/staging && tofu apply staging.tfplan

tf-output:
	cd infra/envs/staging && tofu output

tf-destroy:
	cd infra/envs/staging && tofu destroy
