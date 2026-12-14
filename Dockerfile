FROM rust:1.100-slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY public ./public
COPY migrations ./migrations
COPY ui ./ui
RUN cargo build --release
RUN rustup target add wasm32-unknown-unknown && cargo install trunk --locked && cd ui && trunk build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/omnivid-rust /usr/local/bin/omnivid-rust
COPY --from=builder /app/dist ./dist
EXPOSE 3000
ENV RUST_LOG=info
CMD ["omnivid-rust"]
