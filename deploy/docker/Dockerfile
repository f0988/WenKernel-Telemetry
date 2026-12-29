# syntax=docker/dockerfile:1
FROM rust:1.86-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY crates ./crates
RUN cargo build --release -p telemetry-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/telemetry-api /usr/local/bin/telemetry-api
COPY migrations ./migrations
COPY config/telemetry.example.toml ./config/telemetry.example.toml
ENV TELEMETRY_CONFIG=/app/config/telemetry.toml
EXPOSE 8080
CMD ["telemetry-api"]
