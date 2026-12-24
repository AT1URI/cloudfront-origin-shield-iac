FROM rust:1-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --target x86_64-unknown-linux-musl \
    && strip target/x86_64-unknown-linux-musl/release/origin-guard

FROM gcr.io/distroless/static-debian12:nonroot

COPY --from=builder /src/target/x86_64-unknown-linux-musl/release/origin-guard /usr/local/bin/origin-guard

USER 65532:65532

ENV PORT=8080 \
    RUST_LOG=info

EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/origin-guard"]
