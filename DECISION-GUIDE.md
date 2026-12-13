# 🧭 Decision Guide — Kapan Pakai Apa di Docker?

Referensi cepat saat mengambil keputusan teknis di proyek **Laravel, JavaScript/Node.js,
Rust, dan Database**—supaya kamu tidak sekadar ikut-ikutan, tapi paham *trade-off*-nya.

---

## 1. Memilih Base Image (`alpine` vs `slim` vs `distroless`)

| Base Image | Ukuran | Kelebihan | Kekurangan | Rekomendasi Utama |
|---|---|---|---|---|
| **`:alpine`** | Sangat kecil (~5–150 MB) | Cepat download, sedikit CVE, ringan | Memakai `musl libc` (kadang bermasalah dengan binary native C/Python/Node tertentu) | **Node.js, PHP-FPM, Nginx, PostgreSQL, Redis** |
| **`:-slim`** (Debian) | Sedang (~80–200 MB) | Memakai `glibc` standar, kompatibel luas dengan native library | Sedikit lebih besar dari alpine | **Builder Rust**, Node dengan native addon (`sharp`/`bcrypt`/`canvas`), PHP dengan ekstensi rumit |
| **`distroless`** | Super kecil (~20–40 MB) | Tanpa shell (`sh`), tanpa `apt`/`apk` → permukaan serangan minimal | Tidak bisa `docker exec sh` untuk debug biasa | **Runtime production Rust** (dan Go) |
| **Default (tanpa suffix)** | Besar (300 MB–1 GB+) | Paket sangat lengkap | Lambat build/pull, banyak CVE | Hindari untuk production; hanya sesekali untuk eksperimen cepat |

> **Aturan cepat per bahasa:**
> - **Node.js:** `node:24-alpine` (pindah ke `node:24-slim` hanya jika ada native addon yang error di alpine).
> - **Laravel:** `php:8.4-fpm-alpine` + `nginx:1.27-alpine`.
> - **Rust:** Build di `rust:1-slim-bookworm` → Runtime di `gcr.io/distroless/cc-debian12:nonroot` (atau `debian:bookworm-slim` jika butuh `sh`/`curl`).

---

## 2. Memilih Penyimpanan (Named Volume vs Bind Mount vs tmpfs)

```
  Apakah data perlu diedit langsung dari editor laptop (VS Code)?
    ├── YA  ──▶ BIND MOUNT  (-v ./src:/app/src)
    │           Contoh: kode Laravel/Node/Rust saat dev, file config nginx.conf
    │
    └── TIDAK ──▶ Apakah data harus tetap hidup walau container dihapus?
                    ├── YA  ──▶ NAMED VOLUME  (-v pgdata:/var/lib/postgresql/data)
                    │           Contoh: Postgres, MySQL, Mongo, Redis, cargo-target, file upload
                    │
                    └── TIDAK ──▶ TMPFS  (--tmpfs /tmp)
                                  Contoh: cache sementara, file sementara di container read-only
```

---

## 3. Memilih Reverse Proxy (`Nginx` vs `Caddy` vs `Traefik`)

| Reverse Proxy | Cara Konfigurasi | HTTPS Otomatis (Let's Encrypt) | Kapan Dipilih |
|---|---|---|---|
| **Nginx** | File `nginx.conf` manual | Tidak (butuh Certbot tambahan) | **Standar industri**, wajib paham (terutama untuk **Laravel FastCGI**), kontrol super detail, performa tinggi |
| **Caddy** | `Caddyfile` 5 baris! | **Otomatis bawaan!** | Cara paling cepat & anti-ribet untuk HTTPS otomatis di 1 VPS atau domain `.localhost` lokal |
| **Traefik** | Label Docker di `compose.yaml` | **Otomatis bawaan!** | Banyak microservice dinamis yang sering naik-turun / di-scale tanpa edit file config manual |

> 💡 **Rekomendasi belajar:** Kuasai **Nginx** dulu (karena dipakai di mana-mana & pasangan wajib PHP-FPM), lalu coba **Caddy** (lihat resep di [`02-intermediate/recipes/caddy.yaml`](02-intermediate/recipes/caddy.yaml)) saat mau deploy ke VPS dengan HTTPS dalam 2 menit!

---

## 4. Menjalankan Laravel di Docker (`Nginx + PHP-FPM` vs `Octane / FrankenPHP`)

| Opsi | Cara Kerja | Kapan Dipilih |
|---|---|---|
| **Nginx + PHP-FPM** (2 container) | Model klasik Laravel: 1 request = 1 lifecycle PHP bersih, terisolasi | **Default terbaik untuk 90% proyek** — stabil, aman dari memory leak state antar request, mudah di-debug |
| **Laravel Octane + FrankenPHP** (1 container) | Aplikasi Laravel di-boot sekali di RAM, melayani ribuan req/dtk (plus HTTPS bawaan) | Aplikasi butuh latensi sangat rendah / throughput tinggi, dan tim paham aturan state-safe Octane (tidak bocor static/singleton antar user) |
| **`php artisan serve`** | Single-threaded dev server PHP | **Hanya untuk belajar 5 menit (Level 1)** — jangan pernah dipakai di production! |

---

## 5. Memilih Database untuk Stack Kamu

| Database | Paling Cocok Untuk | Catatan Penting di Docker |
|---|---|---|
| **PostgreSQL (`postgres:17-alpine`)** | **Serba bisa** (Laravel, Node, Rust). JSONB kuat, relasional ketat, fitur modern | Volume di `/var/lib/postgresql/data`; cek siap pakai `pg_isready` |
| **MySQL (`mysql:8.4`)** | Ekosistem klasik **Laravel**, proyek legacy | Butuh RAM lebih besar (~300–500 MB) & startup lebih lama → beri `retries: 20` di healthcheck |
| **Redis (`redis:7-alpine`)** | **Cache, Session, Queue Laravel, Rate Limit** (mendampingi SQL/Mongo) | Nyalakan `--appendonly yes` jika data queue tidak boleh hilang saat restart; wajib `--requirepass` di prod |
| **MongoDB (`mongo:8`)** | Dokumen fleksibel/katalog/log, populer di **Node.js** | Volume di `/data/db`; pastikan `?authSource=admin` saat pakai root user |
| **SQLite** | Prototipe cepat, CLI tool, proyek kecil 1 server | Cukup file biasa di Named Volume (tanpa container database terpisah) |

---

## 6. Strategi Development vs Production (`compose.yaml`)

Jangan memakai 1 file yang sama persis untuk dev dan production. Gunakan pola **Base + Override**:

| Aspek | Development (`compose.override.yaml`) | Production (`compose.prod.yaml`) |
|---|---|---|
| **Source code** | Bind mount `./:/app` (hot reload) | Sudah di-`COPY` ke dalam image (immutable) |
| **Build / Image** | `build: .` (stage dev) | `image: ghcr.io/user/app:v1.2.0` (hasil CI) |
| **Port database** | Boleh buka ke `127.0.0.1:5432:5432` | **Tertutup!** Di network `internal: true` |
| **Restart policy** | `no` / `unless-stopped` | `unless-stopped` / `always` |
| **Log & Limit** | Default | Wajib `max-size` rotasi log + `resources.limits` |
| **Keamanan** | User UID sama dengan laptop | Non-root, `read_only`, `cap_drop: [ALL]`, Secrets |

---

## 7. Kapan Cukup `Docker Compose` vs Pindah ke `Swarm` / `Kubernetes`?

| Skala Proyek | Alat yang Tepat | Alasan |
|---|---|---|
| **Laptop lokal (Dev)** | **Docker Compose** | Cepat, simpel, 1 file YAML |
| **1 Server VPS (Proyek kecil–menengah, startup awal, SaaS < puluhan ribu user/hari)** | **Docker Compose + Caddy/Nginx + GitHub Actions** | Murah, mudah dirawat 1–3 developer, minim kompleksitas operasional |
| **2–5 Server (Butuh rolling update & HA sederhana)** | **Docker Swarm** atau PaaS (Coolify / Dokploy / Fly.io) | Sintaks mirip Compose, kurva belajar rendah |
| **Banyak server, tim besar, auto-scaling kompleks, multi-region** | **Kubernetes (K8s)** | Standar enterprise, tapi overhead operasional tinggi (jangan over-engineering di awal!) |

> 💡 **Prinsip pragmatis:** 80% proyek web bisa berjalan mulus dan murah di **1 VPS memakai Docker Compose + CI/CD (Level 3)**. Semua pondasi yang kamu pelajari di repo ini (Image, Multi-stage, Healthcheck, ENV/Secrets, Non-root, Graceful Shutdown) langsung terpakai jika suatu hari kamu naik ke Kubernetes.
