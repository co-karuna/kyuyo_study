FROM rust:1.88-slim AS builder

WORKDIR /app

# Install build dependencies for sqlx (OpenSSL alternative: rustls, but pkg-config may still be needed)
RUN apt-get update && apt-get install -y pkg-config && rm -rf /var/lib/apt/lists/*

# Copy workspace files
COPY Cargo.toml ./Cargo.toml
COPY backend/Cargo.toml ./backend/Cargo.toml

# Create dummy frontend crate so workspace resolves
RUN mkdir -p frontend/src && echo "fn main() {}" > frontend/src/main.rs
COPY frontend/Cargo.toml ./frontend/Cargo.toml

# Create dummy main for dependency caching
RUN mkdir -p backend/src/bin && echo "fn main() {}" > backend/src/main.rs && echo "fn main() {}" > backend/src/bin/seed.rs && echo "fn main() {}" > backend/src/bin/batch.rs
RUN cargo build --release -p backend && rm -rf backend/src

# Copy real source and migrations (required by sqlx::migrate! at compile time)
COPY backend/migrations ./backend/migrations
COPY backend/src ./backend/src
RUN touch backend/src/main.rs && cargo build --release -p backend

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/backend /usr/local/bin/backend
COPY --from=builder /app/target/release/batch /usr/local/bin/batch

EXPOSE 3000

CMD ["backend"]
