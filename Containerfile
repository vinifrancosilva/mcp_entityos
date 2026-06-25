FROM docker.io/library/rust:1.94-slim-bookworm AS builder
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && mkdir migrations && touch migrations/_dummy.sql
RUN cargo build --release && rm -rf src migrations
COPY src/ src/
COPY migrations/ migrations/
RUN cargo build --release

FROM docker.io/library/debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/mcp_entityos /usr/local/bin/entityos
COPY --from=builder /app/migrations/ /app/migrations/
WORKDIR /app
EXPOSE 3000
CMD ["/usr/local/bin/entityos"]
