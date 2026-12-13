# syntax=docker/dockerfile:1
# ===== Production Dockerfile: Rust =====
# Hasil akhir: image ~30-40 MB, tanpa shell, berjalan sebagai non-root.

# ---- Stage 1: builder ----
# Pakai varian bookworm agar versi glibc cocok dengan distroless debian12
FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock* ./
COPY src ./src

# Cache mount untuk registry crate & folder target:
# build berikutnya hanya meng-compile ulang yang berubah.
# Binary disalin keluar dari folder target karena cache mount tidak ikut ke layer.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release \
    && cp target/release/rust-api /usr/local/bin/rust-api

# ---- Stage 2: runtime ----
# distroless/cc: hanya berisi glibc + libgcc + ca-certificates. Tanpa shell, tanpa package manager.
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime

COPY --from=builder /usr/local/bin/rust-api /usr/local/bin/rust-api

ENV PORT=8080
EXPOSE 8080
USER nonroot:nonroot

HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
  CMD ["/usr/local/bin/rust-api", "healthcheck"]

ENTRYPOINT ["/usr/local/bin/rust-api"]
