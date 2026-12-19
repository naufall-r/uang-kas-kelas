FROM rust:1.83-slim AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app
COPY --from=builder /app/target/release/uang-kas-kelas /app/uang-kas-kelas
COPY --from=builder /app/templates /app/templates

RUN mkdir -p /app/data

EXPOSE 8080
CMD ["/app/uang-kas-kelas"]
