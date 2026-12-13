# Dockerfile DEVELOPMENT untuk Rust: compile ulang otomatis saat file berubah
FROM rust:1-slim

# cargo-watch: menjalankan ulang `cargo run` setiap ada perubahan source
RUN cargo install cargo-watch --locked

WORKDIR /app

EXPOSE 8080
# -w src -w Cargo.toml : hanya pantau folder src & Cargo.toml
CMD ["cargo", "watch", "-w", "src", "-w", "Cargo.toml", "-x", "run"]
