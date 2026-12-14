FROM rust:1.100-slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY public ./public
COPY migrations ./migrations
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/omnivid-rust /usr/local/bin/omnivid-rust
EXPOSE 3000
ENV RUST_LOG=info
CMD ["omnivid-rust"]
