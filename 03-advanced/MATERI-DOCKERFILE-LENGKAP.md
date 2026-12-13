# 🏗️ Panduan Lengkap Dockerfile Lanjutan (Production & BuildKit)

Dokumen ini melengkapi **[04 — Bedah Fundamental Dockerfile](../01-basic/materi/04-bedah-dockerfile.md)**
dengan seluruh instruksi tersisa dan teknik modern (**BuildKit, Multi-Stage,
Secrets saat Build, Heredoc, Optimasi Rust/Laravel/Node, & Multi-Platform**)
agar pemahaman Dockerfile kamu 100% tuntas.

Selalu awali Dockerfile modern dengan baris parser directive ini di **baris ke-1**:
```dockerfile
# syntax=docker/dockerfile:1
```
*(Mengaktifkan fitur terbaru BuildKit seperti Heredoc, `COPY --chmod`, dan `--mount=type=...`.)*

---

## 1. Instruksi Dockerfile Lanjutan (Melengkapi Modul 04 Basic)

| Instruksi | Fungsi | Contoh Praktis |
|---|---|---|
| **`HEALTHCHECK`** | Menanam cara cek kesehatan langsung di dalam image | `HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 CMD wget -qO- http://127.0.0.1:3000/health \|\| exit 1` |
| **`LABEL`** | Metadata standar OCI (pembuat, URL repo, versi) | `LABEL org.opencontainers.image.source="https://github.com/user/repo"` |
| **`STOPSIGNAL`** | Mengubah sinyal yang dikirim `docker stop` (default: `SIGTERM`) | `STOPSIGNAL SIGQUIT` *(Nginx & PHP-FPM menutup koneksi lebih halus dengan `SIGQUIT`)* |
| **`SHELL`** | Mengubah shell default untuk Shell Form `RUN` | `SHELL ["/bin/bash", "-o", "pipefail", "-c"]` *(agar error di tengah pipe `a \| b` tidak diabaikan!)* |
| **`VOLUME`** | Menandai folder sebagai anonymous volume otomatis | `VOLUME ["/var/lib/postgresql/data"]` *(⚠️ hati-hati: untuk image app buatan sendiri, **lebih baik atur volume di `compose.yaml`**, bukan di Dockerfile, karena layer setelah `VOLUME` tidak bisa mengubah folder itu lagi!)* |
| **`ONBUILD`** | Instruksi tunda yang baru berjalan jika image ini dipakai sebagai `FROM` image lain | Jarang dipakai di proyek biasa (lebih untuk base image internal perusahaan) |

---

## 2. Jebakan Klasik Scope `ARG` (Sebelum `FROM` vs Sesudah `FROM`)

Ini bug yang sering bikin garuk-garuk kepala saat pakai `ARG`:

```dockerfile
# ARG di atas FROM hanya hidup untuk baris FROM itu sendiri!
ARG NODE_VERSION=24
FROM node:${NODE_VERSION}-alpine

# ❌ DI SINI $NODE_VERSION SUDAH KOSONG!
RUN echo "Versi: ${NODE_VERSION}"    # output: "Versi: "

# ✅ SOLUSI: deklarasikan ulang ARG di dalam stage tanpa nilai default!
ARG NODE_VERSION
RUN echo "Versi: ${NODE_VERSION}"    # output: "Versi: 24"
```

---

## 3. Hemat Ukuran Layer dengan `COPY --chown` & `--chmod`

```dockerfile
# ❌ BOROS! Layer `COPY` (100 MB) + layer `RUN chown` (100 MB LAGI karena Copy-on-Write!) = 200 MB!
COPY --from=vendor /var/www/html /var/www/html
RUN chown -R www-data:www-data /var/www/html

# ✅ HEMAT! Hak milik & izin langsung dipasang saat menyalin (tetap 100 MB, 1 layer!)
COPY --from=vendor --chown=www-data:www-data /var/www/html /var/www/html
COPY --chmod=755 docker/entrypoint.sh /usr/local/bin/entrypoint
```
*(Perhatikan `--chmod=755` juga membuat kamu tidak perlu `RUN chmod +x` terpisah!)*

---

## 4. Fitur Superpower BuildKit: 4 Jenis `RUN --mount`

### A. `--mount=type=cache` — Cache Package Manager Antar Build (Wajib Pakai!)
Menyimpan folder cache `npm`, `composer`, `cargo`, atau `apt` di host builder
agar **tidak terbuang saat rebuild**, sekaligus **tidak ikut masuk ke dalam ukuran image akhir!**

```dockerfile
# Node.js
RUN --mount=type=cache,target=/root/.npm npm ci --omit=dev

# Laravel / Composer
ENV COMPOSER_CACHE_DIR=/tmp/composer-cache
RUN --mount=type=cache,target=/tmp/composer-cache composer install --no-dev --prefer-dist

# Rust (cache registry + folder target)
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && cp target/release/my-app /usr/local/bin/my-app
```

### B. `--mount=type=secret` — Pakai Token Rahasia Saat Build TANPA Bocor ke Image!
Misalnya kamu perlu install paket dari **private npm registry** atau **private Composer repo**
yang butuh token. **JANGAN** pakai `ARG NPM_TOKEN` (karena nilai `ARG` tercatat di `docker history`!).
Gunakan **`--mount=type=secret`**:

```dockerfile
# syntax=docker/dockerfile:1
FROM node:24-alpine
WORKDIR /app
COPY package.json package-lock.json ./

# File /run/secrets/npmrc HANYA ada selama baris RUN ini, lalu hilang tanpa jejak di layer!
RUN --mount=type=secret,id=npmrc,target=/root/.npmrc \
    npm ci --omit=dev
```
Cara build-nya:
```bash
docker build --secret id=npmrc,src=$HOME/.npmrc -t private-app:1.0 .
```

### C. `--mount=type=bind` — Baca File Build Context Tanpa Perlu `COPY`
```dockerfile
RUN --mount=type=bind,source=package.json,target=package.json \
    --mount=type=bind,source=package-lock.json,target=package-lock.json \
    --mount=type=cache,target=/root/.npm \
    npm ci --omit=dev
```

### D. `--mount=type=ssh` — Clone Private Git Repo Saat Build
```dockerfile
RUN --mount=type=ssh git clone git@github.com:org/private-lib.git
# Build dengan: docker build --ssh default .
```

---

## 5. Heredoc Syntax (`<<EOF`) — Dockerfile Lebih Bersih & Mudah Dibaca

Dengan `# syntax=docker/dockerfile:1`, kamu tidak perlu lagi merangkai `&& \` panjang:

```dockerfile
# syntax=docker/dockerfile:1
FROM php:8.4-fpm-alpine

# 1. Multi-baris RUN yang rapi (set -e agar langsung berhenti jika ada baris error)
RUN <<EOF
set -e
apk add --no-cache git unzip libzip-dev
docker-php-ext-install zip opcache
EOF

# 2. Langsung buat file config di dalam image tanpa file eksternal kecil-kecil!
COPY <<EOF /usr/local/etc/php/conf.d/99-custom.ini
memory_limit = 256M
expose_php = Off
upload_max_filesize = 20M
EOF
```

---

## 6. Multi-Stage & Multi-Target dalam Satu Dockerfile (Dev + Prod)

Satu Dockerfile bisa melayani **Development** sekaligus **Production** dengan `--target`:

```dockerfile
# syntax=docker/dockerfile:1

# --- Stage 1: dasar bersama ---
FROM node:24-alpine AS base
WORKDIR /app
COPY package.json package-lock.json ./

# --- Stage 2: target DEVELOPMENT (punya devDependencies + hot reload) ---
FROM base AS dev
RUN --mount=type=cache,target=/root/.npm npm ci
COPY . .
CMD ["npm", "run", "dev"]

# --- Stage 3: dependency production saja ---
FROM base AS prod-deps
RUN --mount=type=cache,target=/root/.npm npm ci --omit=dev

# --- Stage 4: target PRODUCTION (ringkas, non-root, aman) ---
FROM node:24-alpine AS prod
ENV NODE_ENV=production
WORKDIR /app
COPY --from=prod-deps --chown=node:node /app/node_modules ./node_modules
COPY --chown=node:node package.json ./
COPY --chown=node:node src ./src
USER node
CMD ["node", "src/index.js"]
```

Cara memakainya:
- Dev (`compose.yaml`): `build: { context: ., target: dev }`
- Prod (`docker build`): `docker build --target prod -t my-app:1.0 .`

---

## 7. Khusus Rust — 2 Teknik Caching Compile Super Cepat

Compile Rust dari nol di Docker bisa makan 3–8 menit. Ada **2 cara modern**:

| Teknik | Cara Kerja | Cocok Untuk |
|---|---|---|
| **1. BuildKit Cache Mount** (dipakai di [Level 3 Rust](01-production-images/rust/Dockerfile)) | Mount cache `/usr/local/cargo/registry` & `/app/target` saat `cargo build --release` | **Simpel, tanpa tool tambahan**, sangat cepat untuk build lokal & GitHub Actions dengan `cache-to: type=gha` |
| **2. `cargo-chef`** (Standar proyek Rust besar) | Memisahkan stage `planner` → `cacher` (compile semua crate di `Cargo.toml` jadi layer cache permanen) → `builder` (hanya compile kodemu!) | **Proyek Rust besar di CI/CD** agar layer dependency bisa di-share antar mesin lewat Docker Registry |

Contoh pola **`cargo-chef`** (simpan sebagai referensi saat proyek Rust-mu membesar):
```dockerfile
# syntax=docker/dockerfile:1
FROM lukemathwalker/cargo-chef:latest-rust-1-slim-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Layer ini HANYA rebuild jika Cargo.toml / Cargo.lock berubah!
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin rust-api

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
COPY --from=builder /app/target/release/rust-api /usr/local/bin/rust-api
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/rust-api"]
```

---

## 8. Multi-Platform Build (`linux/amd64` + `linux/arm64`)

Jika laptop kamu Apple Silicon (`arm64`) tetapi server VPS kamu Intel/AMD (`amd64`),
image biasa yang di-build di Mac akan error **`exec format error`** di server Linux!

**Solusi: Docker Buildx**
```bash
# 1. Buat builder multi-platform (sekali saja)
docker buildx create --name multiarch --use --bootstrap

# 2. Build & langsung push untuk 2 arsitektur sekaligus ke registry
docker buildx build \
  --platform linux/amd64,linux/arm64 \
  -t ghcr.io/username/my-app:1.0 \
  --push .
```
Docker menyediakan variabel otomatis `BUILDPLATFORM`, `TARGETPLATFORM`, `TARGETOS`,
dan `TARGETARCH` jika kamu butuh *cross-compilation* di dalam Dockerfile.

---

## 9. Checklist Audit Dockerfile Sebelum Production

Gunakan daftar ini setiap kali me-review `Dockerfile` sebelum merge/deploy:

- [ ] Baris pertama memakai `# syntax=docker/dockerfile:1`
- [ ] Semua base image di-pin versinya (tidak ada `:latest`)
- [ ] Ada file `.dockerignore` yang mengecualikan `.env`, `.git`, `node_modules`, `vendor`, `target`
- [ ] Urutan layer benar: manifest dependency dulu → install/compile → baru `COPY` source code
- [ ] Memakai **Multi-Stage Build** agar compiler, Composer, Node/Vite, dan `devDependencies` tidak ikut di image akhir
- [ ] Tidak ada rahasia di `COPY`, `ENV`, atau `ARG` (pakai `--mount=type=secret` jika butuh saat build)
- [ ] Memakai `COPY --chown` / `--chmod` (bukan `RUN chown -R` terpisah)
- [ ] Menjalankan proses sebagai **non-root** (`USER node` / `www-data` / `nonroot`)
- [ ] Memakai **Exec Form** `["cmd", "arg"]` pada `CMD` / `ENTRYPOINT` agar `SIGTERM` diterima aplikasi
- [ ] Memiliki `HEALTHCHECK` (atau diatur di `compose.yaml`)
- [ ] Sudah di-scan kerentanan dengan `trivy image` / `docker scout cves`
