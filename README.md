# 🐳 Belajar Docker sebagai Environment Proyek

Roadmap belajar Docker **step by step dan langsung praktik**, dengan fokus pada
**Laravel (PHP)**, **JavaScript (Node.js)**, dan **Rust**, ditambah database yang
biasa dipakai bersamanya: **PostgreSQL, MySQL, Redis, MongoDB, SQLite**.

## 🗺️ Roadmap

```
LEVEL 1 · BASIC            LEVEL 2 · INTERMEDIATE        LEVEL 3 · ADVANCED
(± 10 hari · Fundamental)  (± 1–2 minggu)                (± 2–3 minggu)
─────────────────────────  ──────────────────────        ──────────────────────
Arsitektur & analogi       Docker Compose                Multi-stage build
Flow proses & lifecycle    Multi-service (app+db+cache)  Optimasi ukuran & cache
Kamus perintah CLI dasar   Healthcheck & depends_on      Keamanan (non-root, scan)
Bedah Dockerfile & cache   .env & konfigurasi            Build target & distroless
Volume, network, debug     Hot reload untuk development  Compose production
Database di container      Debugging container           Fullstack + reverse proxy
                                                          CI/CD (GitHub Actions)
   │                          │                             │
   ▼                          ▼                             ▼
5 Modul Fundamental         Node+Postgres                 Gateway Nginx →
+ Node, Rust, Laravel       Laravel+MySQL+Redis           Laravel+MySQL+Redis
+ Postgres/MySQL/Redis/     Rust(Axum)+Postgres           Node+MongoDB+Redis
  Mongo                                                    Rust+Postgres
```

| Level | Folder | Target Kompetensi |
|-------|--------|-------------------|
| 1. Basic | [`01-basic/`](01-basic/README.md) | Kuat fundamental (analogi, flow proses, CLI dasar), bisa menulis Dockerfile & menjalankan database di container |
| 2. Intermediate | [`02-intermediate/`](02-intermediate/README.md) | Bisa membuat **environment development lengkap** dengan Docker Compose untuk tiap stack |
| 3. Advanced | [`03-advanced/`](03-advanced/README.md) | Bisa membuat image **production-ready**, aman, kecil, dan otomatis lewat CI/CD |

Referensi wajib:
- 📋 [`CHEATSHEET.md`](CHEATSHEET.md) — ringkasan perintah cepat
- ⛔ [`LARANGAN-DAN-BEST-PRACTICES.md`](LARANGAN-DAN-BEST-PRACTICES.md) — **25 larangan yang wajib dihindari** agar bebas dari data hilang, bocor rahasia, & error klasik

## 📁 Struktur Repo

```
.
├── CHEATSHEET.md
├── LARANGAN-DAN-BEST-PRACTICES.md   # 25 pantangan & 10 aturan emas Docker
├── 01-basic/
│   ├── materi/                      # 6 modul fundamental (analogi, flow, CLI, Dockerfile, volume/net, praktik step-by-step)
│   ├── 01-node-hello/               # Dockerfile pertama (Express)
│   ├── 02-rust-hello/               # Rust tanpa dependency
│   ├── 03-laravel-sqlite/           # Laravel + SQLite, 1 container
│   ├── 04-databases/                # Postgres, MySQL, Redis, Mongo via CLI
│   └── 05-node-postgres-manual/     # Proyek nyata Buku Tamu (Node + Postgres manual via CLI)
├── 02-intermediate/
│   ├── 01-node-postgres/     # Express + PostgreSQL + Adminer + hot reload
│   ├── 02-laravel-mysql-redis/ # Nginx + PHP-FPM + MySQL + Redis + queue worker
│   └── 03-rust-postgres/     # Axum + SQLx + PostgreSQL + cargo-watch
└── 03-advanced/
    ├── 01-production-images/ # Dockerfile production (node, rust, laravel)
    ├── 02-fullstack/         # Semua service + gateway Nginx
    └── 03-ci-cd/             # GitHub Actions: build, scan, push
```

## ✅ Prasyarat

- Docker Engine / Docker Desktop terbaru (`docker --version`, `docker compose version`)
- Terminal Linux/macOS/WSL2
- Editor (VS Code + ekstensi *Docker* / *Dev Containers* direkomendasikan)
- **Tidak perlu** install PHP, Composer, Node, atau Rust di laptop — semuanya lewat container. Itulah intinya. 😉

## 🧭 Cara Belajar yang Disarankan

1. Kerjakan level secara berurutan, baca `README.md` di tiap level.
2. **Ketik ulang** perintahnya, jangan copy-paste semua — otot tangan ikut belajar.
3. Setiap selesai satu latihan, jawab bagian **"Cek Pemahaman"**.
4. Setelah level selesai, kerjakan **"Tantangan"** tanpa melihat contoh.
5. Terapkan langsung ke proyek kamu sendiri setelah Level 2.
