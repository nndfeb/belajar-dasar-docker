# 📈 Progress Tracker & Jurnal Belajar Docker

Gunakan file ini untuk melacak kemajuan belajarmu dari **Level 1 → Level 3**,
mencatat hasil benchmark, serta menyimpan **"buku catatan error pribadi"** supaya
tidak pernah tersandung masalah yang sama dua kali.

---

## 🟢 Level 1 — BASIC (Fundamental)

### Materi Fundamental
- [ ] [01 — Arsitektur, Analogi & Mental Model](01-basic/materi/01-arsitektur-dan-analogi.md)
- [ ] [02 — Flow Proses di Balik Layar](01-basic/materi/02-flow-proses-docker.md)
- [ ] [03 — Panduan Lengkap Perintah Dasar CLI](01-basic/materi/03-panduan-perintah-dasar.md) + Lab CLI 15 menit
- [ ] [04 — Bedah Fundamental Dockerfile](01-basic/materi/04-bedah-dockerfile.md)
- [ ] [05 — Fundamental Volume, Network & Debugging](01-basic/materi/05-volume-network-debug.md)
- [ ] [⛔ 25 Larangan & Best Practices](LARANGAN-DAN-BEST-PRACTICES.md)

### Praktik & Lab
- [ ] Misi 1: Node.js Express (`01-basic/01-node-hello`) + uji cache & override ENV
- [ ] Misi 2: Rust (`01-basic/02-rust-hello`) + multi-instance 2 port + cek `docker history`
- [ ] Misi 3: Laravel + SQLite (`01-basic/03-laravel-sqlite`) + `php artisan` via `docker exec`
- [ ] Misi 4: Proyek Nyata Buku Tamu Node + PostgreSQL manual (`01-basic/05-node-postgres-manual`) + simulasi bencana & bug
- [ ] Praktik 4 Database (`01-basic/04-databases`): PostgreSQL, MySQL, Redis, MongoDB + Adminer
- [ ] 6 Lab Debugging Proyek Rusak (`01-basic/06-debug-labs`):
  - [ ] Lab 01 (`127.0.0.1` vs `0.0.0.0`)
  - [ ] Lab 02 (`Exit Code 126`)
  - [ ] Lab 03 (`Exit Code 127`)
  - [ ] Lab 04 (Audit Dockerfile)
  - [ ] Lab 05 (`Exit Code 1` ENV kurang)
  - [ ] Lab 06 (Network DNS)
- [ ] 5 Tantangan Mandiri Level 1

---

## 🟡 Level 2 — INTERMEDIATE (Docker Compose & Dev Environment)

- [ ] Paham anatomi `compose.yaml`, healthcheck, `service_healthy`, profiles, anchors
- [ ] Proyek A: Node.js + PostgreSQL + Adminer (`02-intermediate/01-node-postgres`) + hot reload
- [ ] Proyek B: Laravel (Nginx + PHP-FPM) + MySQL + Redis + Queue (`02-intermediate/02-laravel-mysql-redis`)
- [ ] Proyek C: Rust (Axum + SQLx) + PostgreSQL + `cargo-watch` (`02-intermediate/03-rust-postgres`)
- [ ] Coba `Makefile` workflow harian (`make up`, `make logs`, `make migrate`, `make backup`)
- [ ] Coba minimal 1 resep tambahan (`02-intermediate/recipes/`): Mailpit / MinIO / Caddy
- [ ] Coba 1 Tantangan Mandiri Level 2 (Node+Mongo / Laravel+Postgres / Rust+Redis)
- [ ] **Milestone Nyata:** Dockerize 1 proyek pribadimu memakai [DOCKERIZE-EXISTING-PROJECT.md](DOCKERIZE-EXISTING-PROJECT.md)

---

## 🔴 Level 3 — ADVANCED (Production, Security & CI/CD)

- [ ] Multi-stage build Node.js (`03-advanced/01-production-images/node`)
- [ ] Multi-stage build Rust + Distroless (`03-advanced/01-production-images/rust`)
- [ ] Multi-stage & Multi-target Laravel (`03-advanced/01-production-images/laravel`)
- [ ] Scan kerentanan image dengan Trivy / Docker Scout
- [ ] Jalankan Stack Fullstack di balik Gateway Nginx (`03-advanced/02-fullstack`)
- [ ] Uji isolasi network `internal: true`, `compose.debug.yaml`, scaling, dan graceful shutdown
- [ ] Coba backup & restore database di container
- [ ] Setup pipeline CI/CD GitHub Actions (`03-advanced/03-ci-cd/docker-publish.yml`)
- [ ] Coba stack monitoring cAdvisor + Prometheus + Grafana (`02-intermediate/recipes/monitoring.yaml`)
- [ ] Kerjakan **[30 Soal Kuis Evaluasi & Studi Kasus Nyata](KUIS-EVALUASI.md)** (target skor ≥ 25/30)

---

## 📊 Catatan Benchmark Ukuran Image (Isi Saat Praktik!)

Catat hasil `docker images` milikmu di sini untuk melihat efek nyata optimasi Level 1 → Level 3:

| Stack | Image Basic (Level 1) | Image Production (Level 3) | Penghematan | Tanggal |
|---|---|---|---|---|
| **Rust** | `___ MB` (`rust-hello:1.0`) | `___ MB` (`rust-api:prod`) | `___ %` | |
| **Node.js** | `___ MB` (`node-hello:1.0`) | `___ MB` (`node-catalog:prod`) | `___ %` | |
| **Laravel App** | `___ MB` (`laravel-basic:1.0`) | `___ MB` (`laravel-app:prod`) | `___ %` | |
| **Laravel Web** | — | `___ MB` (`laravel-web:prod`) | — | |

---

## 📝 Buku Catatan Error & Solusi Pribadi

Setiap kali kena error baru saat belajar/kerja, catat di sini—ini harta karunmu di masa depan:

| Tanggal | Stack / Konteks | Pesan Error | Akar Masalah | Solusi |
|---|---|---|---|---|
| *(contoh)* | Laravel + MySQL | `SQLSTATE[HY000] [2002] Connection refused` | `DB_HOST=127.0.0.1` di `.env` | Ubah menjadi `DB_HOST=mysql` |
| | | | | |

---

## 🚀 Daftar Proyek Nyata yang Sudah Saya Dockerize

| Nama Proyek | Stack & Database | Dev Compose | Prod Image | CI/CD | Catatan |
|---|---|---|---|---|---|
| | | [ ] | [ ] | [ ] | |
