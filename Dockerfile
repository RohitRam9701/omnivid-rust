FROM rust:1.100-slim AS builder
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates tar && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
COPY public ./public
COPY migrations ./migrations
COPY ui ./ui
RUN cargo build --release
RUN rustup target add wasm32-unknown-unknown \
 && curl -fsSLO https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-gnu.tar.gz \
 && curl -fsSLO https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-gnu.tar.gz.sha256 \
 && EXPECTED=$(awk '{print $1}' trunk-x86_64-unknown-linux-gnu.tar.gz.sha256) \
 && ACTUAL=$(sha256sum trunk-x86_64-unknown-linux-gnu.tar.gz | awk '{print $1}') \
 && test "$EXPECTED" = "$ACTUAL" \
 && tar -xzf trunk-x86_64-unknown-linux-gnu.tar.gz \
 && install trunk /usr/local/bin/trunk \
 && cd ui && trunk build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/omnivid-rust /usr/local/bin/omnivid-rust
COPY --from=builder /app/dist ./dist
EXPOSE 3000
ENV RUST_LOG=info
CMD ["omnivid-rust"]
