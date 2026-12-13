# 🍳 Kumpulan Resep Service Siap Pakai (Recipes)

Potongan file Docker Compose siap pakai untuk kebutuhan sehari-hari di proyek nyata
**Laravel, JavaScript/Node.js, dan Rust**.

| Resep | File | Fungsi | URL Web UI |
|---|---|---|---|
| **Mailpit** | [`mailpit.yaml`](mailpit.yaml) | Tangkap & lihat semua email keluar lokal (SMTP `:1025`) | http://localhost:8025 |
| **MinIO** | [`minio.yaml`](minio.yaml) | Object storage lokal kompatibel AWS S3 (`:9000`) | http://localhost:9001 |
| **Caddy** | [`caddy.yaml`](caddy.yaml) + [`Caddyfile`](Caddyfile) | Reverse proxy ringkas + HTTPS otomatis | `https://*.localhost` |
| **Monitoring** | [`monitoring.yaml`](monitoring.yaml) + [`prometheus.yml`](prometheus.yml) | Monitor CPU/RAM seluruh container (cAdvisor + Prometheus + Grafana) | Grafana: http://localhost:3001 |
| **Dev Containers** | [`devcontainers/`](devcontainers/README.md) | Buka proyek langsung di dalam container pakai VS Code | — |

## Cara Pakai

### 1. Jalankan Mandiri (untuk tes cepat / monitoring global)
```bash
docker compose -f mailpit.yaml up -d
docker compose -f minio.yaml up -d
docker compose -f monitoring.yaml up -d
```

### 2. Gabungkan ke Proyek Compose Kamu (Merge)
Misal menambahkan Mailpit ke proyek Laravel di `02-intermediate/02-laravel-mysql-redis/`:
```bash
cd ../02-laravel-mysql-redis
docker compose -f compose.yaml -f ../recipes/mailpit.yaml up -d
```
Lalu set di `src/.env` Laravel:
```dotenv
MAIL_MAILER=smtp
MAIL_HOST=mailpit
MAIL_PORT=1025
```
Semua email dari Laravel langsung tertangkap rapi di **http://localhost:8025** tanpa
perlu SMTP Gmail/Mailgun sungguhan!

### 3. Salin Blok Service ke `compose.yaml` Proyekmu
Kamu juga bebas langsung menyalin blok `services:` yang dibutuhkan dari file resep
ke `compose.yaml` proyek pribadimu.
