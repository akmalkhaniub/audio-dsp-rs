FROM rust:1.98-slim AS builder

WORKDIR /usr/src/app

COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim AS runner

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/audio-dsp-bench /app/audio-dsp-bench

ENTRYPOINT ["/app/audio-dsp-bench"]
