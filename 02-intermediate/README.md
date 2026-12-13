# 🟡 Level 2 — INTERMEDIATE

**Tujuan:** membangun **environment development lengkap** untuk tiap stack
dengan **Docker Compose**: aplikasi + database + cache + tools, dengan
hot reload, healthcheck, dan konfigurasi lewat `.env`.

**Estimasi:** ± 1–2 minggu

| Tahap | Materi | Praktik |
|-------|--------|---------|
| 1 | Anatomi `compose.yaml` | [Modul 1](#modul-1--anatomi-docker-compose) |
| 2 | Node + PostgreSQL | [Proyek A](#proyek-a--nodejs--postgresql--adminer) |
| 3 | Laravel + MySQL + Redis | [Proyek B](#proyek-b--laravel--mysql--redis--queue) |
| 4 | Rust + PostgreSQL | [Proyek C](#proyek-c--rust-axum--postgresql) |
| 5 | Debugging & workflow harian | [Modul 5](#modul-5--debugging--workflow-harian) |

---

## Modul 1 — Anatomi Docker Compose

> 📖 **Panduan Lengkap Docker Compose:** untuk penjelasan mendalam seluruh properti
> YAML, flow `docker compose up`, prioritas `.env` vs `env_file` vs `environment`,
> 3 kondisi `depends_on`, `develop.watch`, `secrets`, `external` network, multi-file
> merge, dan kamus lengkap CLI, baca **[MATERI-DOCKER-COMPOSE-LENGKAP.md](MATERI-DOCKER-COMPOSE-LENGKAP.md)**.

Compose = mendefinisikan **banyak container sekaligus** dalam satu file YAML.
Semua service otomatis masuk ke **satu network**, dan bisa saling memanggil
pakai **nama service**.

```yaml
services:              # daftar container
  api:                 # nama service = hostname di network
    build: .           # build dari Dockerfile lokal
    ports: ["3000:3000"]
    env_file: .env     # inject semua variabel dari .env
    volumes:
      - ./:/app        # bind mount source code
    depends_on:
      db:
        condition: service_healthy   # tunggu db sehat
  db:
    image: postgres:17-alpine        # pakai image jadi
    volumes:
      - dbdata:/var/lib/postgresql/data
    healthcheck:                      # cara Docker mengecek "sehat"
      test: ["CMD-SHELL", "pg_isready"]

volumes:
  dbdata:              # deklarasi named volume
```

### Konsep penting

| Konsep | Penjelasan |
|--------|------------|
| `depends_on` biasa | Hanya mengatur **urutan start**, tidak menunggu siap |
| `depends_on` + `service_healthy` | Menunggu **healthcheck lulus** → mencegah error "connection refused" |
| `${VAR}` | Interpolasi dari file `.env` di folder yang sama |
| `${VAR:-default}` | Pakai default bila VAR kosong |
| `env_file` | Semua isi file dikirim sebagai env ke **container** |
| `profiles` | Service opsional, hanya jalan bila profilnya diaktifkan |
| `x-...` + `&anchor` | Pakai ulang blok konfigurasi (DRY) |

### Perintah Compose
```bash
docker compose up -d            # jalankan
docker compose up -d --build    # setelah ubah Dockerfile
docker compose ps               # status + health
docker compose logs -f api      # log
docker compose exec api sh      # masuk container
docker compose run --rm api ... # perintah sekali jalan
docker compose down             # stop & hapus (volume tetap)
docker compose down -v          # termasuk volume (reset DB)
```

---

## Proyek A — Node.js + PostgreSQL + Adminer

📁 [`01-node-postgres/`](01-node-postgres/) · [compose.yaml](01-node-postgres/compose.yaml)

```
 laptop:3000 ─▶ api (Express, node --watch) ─▶ postgres:5432 ◀─ adminer (laptop:8081)
```

```bash
cd 01-node-postgres
cp .env.example .env
docker compose up -d --build
docker compose ps        # tunggu postgres "healthy"
```

Uji API:
```bash
curl localhost:3000/health
curl localhost:3000/todos
curl -X POST localhost:3000/todos -H 'Content-Type: application/json' -d '{"title":"Deploy app"}'
curl -X PATCH localhost:3000/todos/1/done
```

**Rasakan hot reload:** ubah pesan di `src/index.js` → simpan →
`docker compose logs -f api` akan menampilkan restart otomatis. Tanpa rebuild! 🔥

**Trik `node_modules`:**
```yaml
volumes:
  - ./:/app           # menimpa seluruh /app dengan folder laptop
  - /app/node_modules # ...kecuali node_modules (pakai yang di container)
```
Install paket baru:
```bash
docker compose exec api npm install dayjs
docker compose up -d --build   # agar image juga ter-update
```

**Lihat data:** http://localhost:8081 → System *PostgreSQL*, Server `postgres`,
user `app`, password `secret`, database `todos`.

> 💡 `db/init.sql` hanya dijalankan saat volume **masih kosong**. Untuk
> menjalankan ulang: `docker compose down -v && docker compose up -d`.

---

## Proyek B — Laravel + MySQL + Redis + Queue

📁 [`02-laravel-mysql-redis/`](02-laravel-mysql-redis/) · [compose.yaml](02-laravel-mysql-redis/compose.yaml)

```
 laptop:8000 ─▶ web (nginx) ─fastcgi─▶ app (php-fpm 8.4) ─┬─▶ mysql:3306
                                       queue (worker) ────┴─▶ redis:6379
 opsional: phpmyadmin (--profile tools), node/vite (--profile frontend)
```

Kenapa dipisah Nginx dan PHP-FPM? **Satu container = satu proses/tanggung jawab.**
Nginx melayani file statis & meneruskan request PHP ke FPM.

### Langkah 1 — Siapkan env & build
```bash
cd ../02-laravel-mysql-redis
cp .env.example .env
sed -i "s/^UID=.*/UID=$(id -u)/; s/^GID=.*/GID=$(id -g)/" .env
mkdir src                       # penting: buat dulu agar tidak dimiliki root
docker compose build
```

### Langkah 2 — Buat proyek Laravel via container
```bash
docker compose run --rm --no-deps app composer create-project laravel/laravel .
```

### Langkah 3 — Arahkan Laravel ke MySQL & Redis
Edit `src/.env`, ubah/aktifkan baris berikut:
```dotenv
DB_CONNECTION=mysql
DB_HOST=mysql          # nama service, BUKAN localhost / 127.0.0.1
DB_PORT=3306
DB_DATABASE=laravel
DB_USERNAME=laravel
DB_PASSWORD=secret

REDIS_CLIENT=phpredis
REDIS_HOST=redis
SESSION_DRIVER=redis
CACHE_STORE=redis
QUEUE_CONNECTION=redis
```

### Langkah 4 — Jalankan
```bash
docker compose up -d
docker compose exec app php artisan migrate
```
Buka http://localhost:8000 🎉

### Langkah 5 — Uji Redis & Queue
```bash
docker compose exec app php artisan tinker
```
```php
Cache::put('halo', 'dari redis', 60);
Cache::get('halo');
dispatch(function () { logger('Job dijalankan oleh container queue!'); });
exit
```
```bash
docker compose logs queue                  # job diproses
docker compose exec app tail -n 5 storage/logs/laravel.log
docker compose exec redis redis-cli KEYS '*'
```

### Workflow harian Laravel
```bash
docker compose exec app php artisan make:model Product -mcr
docker compose exec app composer require laravel/sanctum
docker compose restart queue                # setelah ubah kode job
docker compose --profile tools up -d        # phpMyAdmin di :8082
docker compose --profile frontend up -d     # Vite dev server di :5173
```
> 💡 Buat alias agar singkat: `alias art="docker compose exec app php artisan"`
> → `art migrate`, `art tinker`.

---

## Proyek C — Rust (Axum) + PostgreSQL

📁 [`03-rust-postgres/`](03-rust-postgres/) · [compose.yaml](03-rust-postgres/compose.yaml)

```
 laptop:8080 ─▶ api (cargo watch -x run) ─▶ postgres:5432 (host: 5433)
                 ├─ volume cargo-registry (cache crate)
                 └─ volume cargo-target   (cache hasil compile)
```

```bash
cd ../03-rust-postgres
cp .env.example .env
docker compose up -d --build
docker compose logs -f api   # compile pertama agak lama (download crate), sabar ☕
```
Uji:
```bash
curl localhost:8080/health
curl -X POST localhost:8080/notes -H 'Content-Type: application/json' -d '{"title":"Rust + Docker"}'
curl localhost:8080/notes
```

**Kenapa ada volume `cargo-target`?** Tanpa volume itu, setiap container
dibuat ulang Rust akan compile **dari nol** (bisa menit-menit). Dengan volume,
hasil compile tersimpan → recompile hanya beberapa detik.

Tambah crate:
```bash
docker compose exec api cargo add chrono --features serde
```
> ⚠️ Container berjalan sebagai root, jadi `Cargo.lock` yang dibuat bisa
> dimiliki root. Perbaiki dengan `sudo chown -R $USER: .` bila perlu.
> (Di Level 3 kita belajar menjalankan container sebagai non-root.)

---

## Modul 5 — Debugging & Workflow Harian

### ⚡ Shortcut Harian dengan `Makefile`
Setiap proyek di Level 2 sudah dilengkapi **`Makefile`** siap pakai agar kamu
tidak perlu mengetik perintah `docker compose exec ...` panjang berulang kali:

```bash
make            # tampilkan semua shortcut yang tersedia (help)
make up         # docker compose up -d
make build      # docker compose up -d --build
make logs       # ikuti log aplikasi
make shell      # masuk shell container aplikasi
make down       # hentikan (data DB tetap aman)
make backup     # dump database ke file .sql

# Khusus Laravel (di 02-laravel-mysql-redis/):
make migrate
make tinker
make artisan cmd="make:model Product -mcr"
make composer cmd="require laravel/sanctum"
make tools      # nyalakan phpMyAdmin

# Khusus Rust (di 03-rust-postgres/):
make test
make check
make add crate=chrono
```

> 🛠️ Ingin menerapkan struktur Level 2 ini ke proyekmu yang sudah ada? Ikuti
> panduan langkah demi langkah di [**DOCKERIZE-EXISTING-PROJECT.md**](../DOCKERIZE-EXISTING-PROJECT.md).
>
> 🍳 Butuh service tambahan (Mailpit untuk email, MinIO untuk S3 lokal, Caddy untuk HTTPS otomatis, Monitoring Grafana, atau VS Code Dev Containers)? Lihat kumpulan resep siap pakai di [**`recipes/`**](recipes/README.md).

### Tabel Troubleshooting Cepat

| Masalah | Cara cek / solusi |
|---------|-------------------|
| Container langsung mati | `docker compose logs NAMA`, `docker compose ps -a` |
| `connection refused` ke DB | Host harus **nama service**; pakai healthcheck + `service_healthy` |
| `port is already allocated` | Port host dipakai proses lain → ganti `APP_PORT` di `.env` |
| Perubahan Dockerfile tidak berefek | `docker compose up -d --build` |
| Perubahan `.env` tidak berefek | `docker compose up -d` (container dibuat ulang) |
| Permission denied di `storage/` | Samakan UID/GID (lihat Proyek B), atau `chmod -R 775 storage` |
| Data DB ingin di-reset | `docker compose down -v` |
| Ingin lihat konfigurasi final | `docker compose config` |
| Cek pemakaian resource | `docker stats` |
| Cek jaringan antar service | `docker compose exec api ping postgres` / `nslookup postgres` |

### Cek Pemahaman
1. Apa bedanya `docker compose run` dan `docker compose exec`?
2. Kenapa `depends_on` tanpa `condition` tidak cukup?
3. Apa beda variabel di `.env` (untuk compose) dan `src/.env` (untuk Laravel)?
4. Kenapa `node_modules` perlu anonymous volume?

---

## 🏆 Tantangan Level 2
1. **Node + MongoDB:** ubah Proyek A agar memakai MongoDB (driver `mongodb`) + `mongo-express` sebagai GUI.
2. **Laravel + PostgreSQL:** ganti MySQL di Proyek B dengan PostgreSQL (ekstensi `pdo_pgsql` sudah terpasang).
3. **Rust + Redis:** tambahkan service Redis di Proyek C, buat endpoint `/counter` yang menambah angka di Redis (crate `redis`).
4. **Mailpit:** tambahkan service `axllent/mailpit` ke Proyek B, set `MAIL_HOST=mailpit` `MAIL_PORT=1025`, kirim email test dari tinker, lihat di UI-nya.
5. Terapkan pola Level 2 ke **salah satu proyek nyata kamu**.

## ✅ Checklist Lulus Level 2
- [ ] Bisa menulis `compose.yaml` multi-service dari nol
- [ ] Paham healthcheck + `depends_on: condition`
- [ ] Bisa mengatur hot reload untuk Node, Laravel, dan Rust
- [ ] Paham bind mount vs named volume vs anonymous volume
- [ ] Bisa menjalankan composer/artisan/npm/cargo **hanya lewat container**
- [ ] Bisa debug container yang gagal start

➡️ Lanjut ke [Level 3 — Advanced](../03-advanced/README.md)
