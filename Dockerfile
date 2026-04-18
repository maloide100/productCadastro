FROM rust:latest as builder

WORKDIR /app
COPY . .

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y libsqlite3-0 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/api-cadastro-produto /usr/local/bin/

EXPOSE 3000

CMD ["api-cadastro-produto"]
