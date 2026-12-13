# 🔴 Level 3 — ADVANCED

**Tujuan:** membuat image **production-ready** (kecil, cepat di-build, aman),
menjalankan **stack fullstack** di balik reverse proxy, dan mengotomatiskan
build + security scan + publish lewat **CI/CD**.

**Estimasi:** ± 2–3 minggu

| Tahap | Materi | Praktik |
|-------|--------|---------|
| 1 | Multi-stage build & optimasi | [Modul 1](#modul-1--multi-stage-build--optimasi-image) |
| 2 | Keamanan container | [Modul 2](#modul-2--keamanan-container) |
| 3 | Image production per stack | [Modul 3](#modul-3--image-production-per-stack) |
| 4 | Fullstack + gateway | [Modul 4](#modul-4--proyek-fullstack) |
| 5 | Compose production patterns | [Modul 5](#modul-5--pola-compose-untuk-production) |
| 6 | CI/CD | [Modul 6](#modul-6--cicd-dengan-github-actions) |
| 7 | Observability & operasional | [Modul 7](#modul-7--observability--operasional) |

---

## Modul 1 — Multi-stage Build & Optimasi Image

> 📖 **Panduan Lengkap Dockerfile Lanjutan:** untuk referensi penuh instruksi
> lanjutan (`HEALTHCHECK`, `LABEL`, `STOPSIGNAL`, `SHELL`), scope `ARG`, `COPY --chown/--chmod`,
> 4 jenis BuildKit `--mount` (`cache`, `secret`, `bind`, `ssh`), Heredoc `<<EOF`,
> pola Rust `cargo-chef`, multi-platform `buildx`, dan checklist audit production,
> baca **[MATERI-DOCKERFILE-LENGKAP.md](MATERI-DOCKERFILE-LENGKAP.md)**.

**Masalah dari Level 1:** image Rust >1 GB karena compiler ikut terbawa.
**Solusi:** pisahkan *stage build* (alat lengkap) dan *stage runtime* (hanya hasil).

```dockerfile
FROM rust:1-slim-bookworm AS builder      # stage 1: punya compiler
RUN cargo build --release

FROM gcr.io/distroless/cc-debian12        # stage 2: hanya runtime
COPY --from=builder /app/target/release/app /app   # ambil binary saja
```
Hanya **stage terakhir** yang menjadi image akhir.

### Teknik optimasi

| Teknik | Efek |
|--------|------|
| Base image kecil (`alpine`, `slim`, `distroless`) | Ukuran ↓, attack surface ↓ |
| Urutan layer: dependency dulu, source belakangan | Rebuild cepat |
| `RUN --mount=type=cache,...` (BuildKit) | Cache npm/composer/cargo antar build |
| `.dockerignore` ketat | Build context kecil, rahasia tidak bocor |
| Gabungkan `RUN` + bersihkan cache paket di layer yang sama | Layer lebih kecil |
| `--omit=dev` / `--no-dev` | Dependency development tidak ikut |
| `strip`, `lto` (Rust) | Binary lebih kecil |
| Multi-target (`--target app`, `--target web`) | Satu Dockerfile, beberapa image |

### Praktik 1.1 — Bandingkan ukuran
```bash
cd 01-production-images/rust
docker build -t rust-api:prod .
docker images | grep -E "rust-hello|rust-api"
# rust-hello:1.0  (Level 1)  ~ 1.4 GB
# rust-api:prod              ~ 30-40 MB   🎉
```
Analisis layer secara interaktif dengan [`dive`](https://github.com/wagoodman/dive):
```bash
docker run --rm -it -v /var/run/docker.sock:/var/run/docker.sock wagoodman/dive rust-api:prod
```

---

## Modul 2 — Keamanan Container

| Praktik | Cara |
|---------|------|
| **Jangan jalan sebagai root** | `USER node` / `USER www-data` / `USER nonroot` |
| Image minimal | distroless / alpine, tanpa shell bila bisa |
| Filesystem read-only | `read_only: true` + `tmpfs` untuk folder yang perlu ditulis |
| Buang Linux capabilities | `cap_drop: [ALL]` |
| Cegah eskalasi privilege | `security_opt: [no-new-privileges:true]` |
| Isolasi database | network `internal: true`, jangan publish port DB |
| Rahasia **tidak** di image | Jangan `COPY .env`; pakai env runtime / Docker secrets |
| Pin versi image | `postgres:17-alpine`, bukan `postgres:latest` |
| Scan kerentanan | `docker scout cves IMAGE` atau `trivy image IMAGE` |
| Batasi resource | `deploy.resources.limits` (CPU & memory) |

### Praktik 2.1 — Scan image
```bash
docker scout quickview node-catalog:prod          # bila Docker Scout tersedia
docker run --rm -v /var/run/docker.sock:/var/run/docker.sock \
  aquasec/trivy image --severity HIGH,CRITICAL node-catalog:prod
```

### Praktik 2.2 — Buktikan non-root & read-only
```bash
docker run --rm node-catalog:prod id                       # uid=1000(node)
docker run --rm --read-only node-catalog:prod sh -c 'touch /app/x'   # Read-only file system ✅
```

### Docker Secrets (Compose)
Banyak image resmi mendukung varian `*_FILE` agar password dibaca dari file:
```yaml
services:
  postgres:
    image: postgres:17-alpine
    environment:
      POSTGRES_PASSWORD_FILE: /run/secrets/db_password
    secrets: [db_password]
secrets:
  db_password:
    file: ./secrets/db_password.txt   # jangan di-commit!
```
Didukung juga oleh `mysql` (`MYSQL_PASSWORD_FILE`) dan `mongo` (`MONGO_INITDB_ROOT_PASSWORD_FILE`).

---

## Modul 3 — Image Production per Stack

📁 [`01-production-images/`](01-production-images/)

### 3A. Node.js — [Dockerfile](01-production-images/node/Dockerfile)
Service katalog produk: **Express + MongoDB + cache Redis**, graceful shutdown.

Poin penting:
- `npm ci --omit=dev` → install **persis** sesuai `package-lock.json`, tanpa devDependencies
- `USER node`, `HEALTHCHECK`, `CMD ["node", ...]` (bukan `npm start` → agar SIGTERM sampai ke aplikasi)

```bash
cd 01-production-images/node
# npm ci butuh package-lock.json -> buat lewat container:
docker run --rm -v "$PWD":/app -w /app -u "$(id -u):$(id -g)" \
  -e npm_config_cache=/tmp/.npm node:24-alpine npm install --package-lock-only
docker build -t node-catalog:prod .
```

### 3B. Rust — [Dockerfile](01-production-images/rust/Dockerfile)
Service notes: **Axum + PostgreSQL**, graceful shutdown, subcommand `healthcheck`
(karena distroless tidak punya `curl`/`wget`/shell).

```bash
cd ../rust
docker build -t rust-api:prod .
docker run --rm rust-api:prod healthcheck; echo "exit code: $?"   # 1 (server belum jalan)
```

### 3C. Laravel — [Dockerfile](01-production-images/laravel/Dockerfile)
Satu Dockerfile dengan **5 stage**:

```
base (php-fpm + ekstensi)
 ├─▶ vendor  (composer install --no-dev)
 │                         assets (node: npm run build / Vite)
 │                            │
 └──────────▶ app  ◀──────────┘   ← target 1: PHP-FPM (app, queue, scheduler)
               │
               └──▶ web (nginx + public/)  ← target 2
```
- [`entrypoint.sh`](01-production-images/laravel/docker/entrypoint.sh): `config:cache`, `route:cache`, `view:cache` saat start + migrasi opsional, diakhiri `exec "$@"`
- [`php.ini`](01-production-images/laravel/docker/php.ini): OPcache `validate_timestamps=0` + JIT
- Image yang **sama** dipakai untuk web app, queue worker, dan scheduler (beda `command`)

```bash
cd ../laravel
# Siapkan source Laravel (atau salin dari Level 2: cp -r ../../../02-intermediate/02-laravel-mysql-redis/src .)
docker run --rm -v "$PWD":/app -w /app -u "$(id -u):$(id -g)" \
  -e COMPOSER_HOME=/tmp/composer composer:2 create-project laravel/laravel src

docker build --target app -t laravel-app:prod .
docker build --target web -t laravel-web:prod .
```

---

## Modul 4 — Proyek Fullstack

📁 [`02-fullstack/`](02-fullstack/) · [compose.yaml](02-fullstack/compose.yaml) · [gateway/nginx.conf](02-fullstack/gateway/nginx.conf)

```
                   http://localhost:8080
                           │
                     ┌─────▼─────┐
                     │  gateway  │  nginx reverse proxy
                     └─┬───┬───┬─┘
             /         │   │   │  /api/rust/
        ┌──────────────┘   │   └───────────────┐
        ▼                  ▼ /api/node/         ▼
  laravel-web        node-catalog           rust-api
        │ fastcgi     │        │                │
  laravel-app ─┐      │        │                │
  laravel-queue├─▶ mysql  redis◀┘  mongo      postgres
  laravel-sched┘        ▲  (shared)
                        └── network "backend" (internal: tanpa akses internet)
```

| Stack | Database | Peran |
|-------|----------|-------|
| Laravel | **MySQL** + **Redis** (cache, session, queue) | Web app utama + worker + scheduler |
| Node.js | **MongoDB** + **Redis** (cache) | Service katalog produk |
| Rust | **PostgreSQL** | Service performa tinggi (notes) |

### Menjalankan
Pastikan langkah Modul 3 sudah dilakukan (`package-lock.json` Node & `src/` Laravel tersedia).
```bash
cd 02-fullstack
cp .env.example .env
# isi APP_KEY:
docker run --rm php:8.4-cli-alpine php -r "echo 'base64:'.base64_encode(random_bytes(32)).PHP_EOL;"
# ganti semua password "change-me-..." (hindari karakter @ : / dalam password)

docker compose up -d --build
docker compose ps          # tunggu semua "healthy"
```

### Uji
```bash
curl -I localhost:8080/                       # Laravel
curl localhost:8080/up                        # health Laravel

curl -X POST localhost:8080/api/node/products -H 'Content-Type: application/json' \
  -d '{"name":"Kopi Toraja","price":75000}'
curl -i localhost:8080/api/node/products      # X-Cache: MISS
curl -i localhost:8080/api/node/products      # X-Cache: HIT  (dari Redis)

curl -X POST localhost:8080/api/rust/notes -H 'Content-Type: application/json' -d '{"title":"Halo"}'
curl localhost:8080/api/rust/notes
```

### Eksperimen
```bash
# 1. Database tidak bisa diakses dari luar
nc -zv localhost 3306                         # gagal ✅ (tidak dipublish)

# 2. Buka port DB sementara untuk debug (merge file compose)
docker compose -f compose.yaml -f compose.debug.yaml up -d

# 3. Scale service stateless
docker compose up -d --scale node-catalog=3
docker compose logs -f node-catalog          # request terbagi (DNS round-robin)

# 4. Graceful shutdown
docker compose stop rust-api && docker compose logs rust-api | tail -n 3

# 5. Self-healing: matikan proses -> restart policy menyalakan lagi
docker compose kill node-catalog && sleep 3 && docker compose ps node-catalog
```
> Catatan: setelah scale, restart gateway (`docker compose restart gateway`) agar
> nginx me-resolve ulang IP semua replika.

---

## Modul 5 — Pola Compose untuk Production

| Pola | Contoh di repo |
|------|----------------|
| `restart: unless-stopped` | semua service |
| Healthcheck + `depends_on: service_healthy` | gateway menunggu 3 service app |
| Rotasi log | `x-logging` (`max-size: 10m`) |
| Limit resource | `deploy.resources.limits` |
| Hardening | `x-hardening` (`cap_drop`, `no-new-privileges`) + `read_only` |
| Network segmentation | `frontend` vs `backend (internal)` |
| Variabel wajib | `${APP_KEY:?pesan error}` → compose gagal jika kosong |
| Override file | `compose.debug.yaml` (atau `compose.override.yaml` yang otomatis dimuat) |
| Satu image, banyak peran | `laravel-app`, `laravel-queue`, `laravel-scheduler` |
| Migrasi di satu tempat | `RUN_MIGRATIONS=true` hanya di `laravel-app` |

Pola umum dev vs prod dalam satu repo:
```
compose.yaml           # definisi dasar
compose.override.yaml  # dev: bind mount, hot reload, port DB (otomatis dimuat)
compose.prod.yaml      # prod: image dari registry, limit, tanpa bind mount
# dev : docker compose up -d
# prod: docker compose -f compose.yaml -f compose.prod.yaml up -d
```

> Skala lebih besar (multi-server, auto-scaling, rolling update) → lanjut ke
> **Docker Swarm** atau **Kubernetes**. Konsep image, healthcheck, env, volume,
> dan network yang kamu pelajari di sini tetap berlaku 100%.

---

## Modul 6 — CI/CD dengan GitHub Actions

📁 [`03-ci-cd/docker-publish.yml`](03-ci-cd/docker-publish.yml)

Alur pipeline:
```
push / PR ─▶ checkout ─▶ buildx ─▶ build (cache GHA) ─▶ Trivy scan ─┬─ PR  : stop (hanya validasi)
                                                                   └─ main/tag: push ke ghcr.io
```
- **Matrix**: 4 image (node, rust, laravel-app, laravel-web) di-build paralel
- **Cache GHA**: build berikutnya jauh lebih cepat
- **Tag otomatis**: `main`, `sha-abc123`, `1.2.0` (dari git tag `v1.2.0`)
- **Security gate**: pipeline gagal bila ada CVE CRITICAL/HIGH yang bisa diperbaiki

Pakai: salin ke `.github/workflows/docker-publish.yml` di root repo, push ke GitHub.
> Di proyek nyata, folder `src/` Laravel tentu ikut di-commit (di repo belajar ini
> di-*ignore* karena di-generate saat praktik).

Deploy ke server (contoh paling sederhana, via SSH):
```bash
docker compose -f compose.yaml -f compose.prod.yaml pull
docker compose -f compose.yaml -f compose.prod.yaml up -d --remove-orphans
docker image prune -f
```

---

## Modul 7 — Observability & Operasional

```bash
docker compose ps                         # status & health
docker compose logs -f --since 10m        # log semua service
docker stats                              # CPU, RAM, network, I/O realtime
docker inspect --format '{{json .State.Health}}' belajar-fullstack-rust-api-1 | jq
docker system df                          # pemakaian disk
docker events                             # event realtime (start, die, health_status)
```

### Backup & restore database
```bash
# PostgreSQL
docker compose exec -T postgres pg_dump -U rust notes > backup-notes.sql
docker compose exec -T postgres psql -U rust notes < backup-notes.sql

# MySQL
docker compose exec -T mysql sh -c 'mysqldump -uroot -p"$MYSQL_ROOT_PASSWORD" laravel' > backup-laravel.sql

# MongoDB
docker compose exec -T mongo sh -c 'mongodump -u root -p "$MONGO_INITDB_ROOT_PASSWORD" --archive' > backup-mongo.archive

# Backup volume mentah (cara universal)
docker run --rm -v belajar-fullstack_pgdata:/data -v "$PWD":/backup alpine \
  tar czf /backup/pgdata.tar.gz -C /data .
```

### Langkah lanjutan (opsional)
- **Monitoring:** Prometheus + Grafana + cAdvisor (metrik container)
- **Logging terpusat:** Loki + Promtail / Grafana Alloy
- **HTTPS otomatis:** ganti gateway nginx dengan **Traefik** atau **Caddy** (Let's Encrypt)
- **Dev Containers:** `.devcontainer/devcontainer.json` agar VS Code berjalan di dalam container
- **Multi-platform build:** `docker buildx build --platform linux/amd64,linux/arm64`
- **Laravel Octane / FrankenPHP** untuk performa PHP lebih tinggi

---

## 🏆 Tantangan Level 3 (Capstone)
1. Ukur ukuran & waktu build tiap image sebelum/sesudah optimasi, catat di tabel.
2. Ubah stack fullstack agar password dibaca dari **Docker secrets** (`*_FILE`).
3. Ganti gateway dengan **Traefik** menggunakan label Docker.
4. Tambahkan `compose.prod.yaml` yang memakai image dari `ghcr.io` (hasil CI) alih-alih `build:`.
5. Buat image Node & Rust **multi-platform** (amd64 + arm64).
6. Tambahkan Prometheus + Grafana + cAdvisor, buat dashboard pemakaian memori tiap service.
7. **Final:** dockerize proyek nyata kamu end-to-end — dev environment (Level 2) + image production + CI/CD (Level 3).

## ✅ Checklist Lulus Level 3
- [ ] Bisa membuat multi-stage build untuk Node, Rust, dan Laravel
- [ ] Image production berjalan sebagai **non-root** dan lolos scan CVE kritis
- [ ] Paham BuildKit cache mount & build target
- [ ] Bisa menyusun stack multi-service dengan reverse proxy & network terisolasi
- [ ] Paham graceful shutdown, healthcheck, restart policy, limit resource
- [ ] Punya pipeline CI yang build → scan → push image otomatis
- [ ] Bisa backup & restore database yang berjalan di container

🎓 **Selamat!** Kamu sudah siap memakai Docker sebagai environment standar untuk semua proyek. 🚀
