FROM rust:1.91-alpine AS builder

WORKDIR /app

RUN apk add --no-cache musl-dev

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN rustup target add x86_64-unknown-linux-musl
RUN cargo build --release --target x86_64-unknown-linux-musl

FROM scratch

WORKDIR /app

COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/real-ip /usr/local/bin/real-ip
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/real-ip-healthcheck /usr/local/bin/real-ip-healthcheck

ENV HOST=0.0.0.0
ENV PORT=3000

EXPOSE 3000

USER 65532:65532

CMD ["real-ip"]
