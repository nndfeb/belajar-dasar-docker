# Versi BASIC: satu stage saja.
# Image hasilnya BESAR (>1 GB) karena membawa seluruh compiler Rust.
# Di Level 3 (Advanced) kita kecilkan jadi ~30 MB dengan multi-stage build.
FROM rust:1-slim

WORKDIR /app

COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release

ENV PORT=8080
EXPOSE 8080

CMD ["./target/release/rust-hello"]
