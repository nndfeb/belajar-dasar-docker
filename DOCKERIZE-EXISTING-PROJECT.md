# 🛠️ Panduan Step-by-Step: Cara Dockerize Proyek yang Sudah Ada

Punya proyek **Laravel**, **JavaScript/Node.js**, atau **Rust** yang selama ini
berjalan langsung di laptop (XAMPP/Laragon/nvm/rustup lokal) dan ingin memindahkannya
ke environment Docker **tanpa merusak kode lama**? Ikuti playbook ini urut dari Fase 0.

---

## Fase 0 — Audit Proyek Lama (5 Menit)

Sebelum menulis satu baris Dockerfile pun, catat 6 hal ini dari proyekmu:

| Yang Dicek | Laravel | Node.js | Rust |
|---|---|---|---|
| **Versi Runtime** | `composer.json` (`"php": "^8.x"`) | `.nvmrc` / `package.json` (`engines`) | `Cargo.toml` (`edition`, `rust-version`) |
| **Ekstensi / Lib OS** | `ext-gd`, `ext-intl`, `ext-imagick`, `pdo_mysql`/`pdo_pgsql` | Native addons (`sharp`, `bcrypt`, `canvas` → mungkin butuh `python3`/`g++`) | Crate C (`openssl-sys` → `pkg-config libssl-dev`, atau pakai `rustls`) |
| **Database & Cache** | MySQL / Postgres + Redis | Postgres / MongoDB + Redis | Postgres / Redis |
| **Port Aplikasi** | `80` (Nginx) / `9000` (FPM) / `5173` (Vite) | `3000` / `4000` / `5173` | `8080` / `3000` |
| **Proses Tambahan** | `queue:work`, `schedule:work`, Vite | Worker BullMQ, Prisma migrate | Migration CLI (`sqlx migrate`) |
| **File Rahasia** | `.env` (`APP_KEY`, `DB_*`, `MAIL_*`) | `.env` (`DATABASE_URL`, `JWT_SECRET`) | `.env` (`DATABASE_URL`) |

> 💡 **Saran aman:** buat branch git baru dulu sebelum mulai:
> `git checkout -b feat/docker-environment`

---

## Fase 1 — Susun Struktur File Docker di Root Proyek

Taruh semua file config Docker di folder `docker/` agar root repo tetap rapi:

```
proyek-lama-kamu/
├── docker/
│   ├── nginx/default.conf    # (khusus Laravel)
│   └── php/php.ini           # (khusus Laravel)
├── Dockerfile                # resep image aplikasi
├── .dockerignore             # WAJIB! cegah .env, .git, vendor, node_modules, target ikut build
├── compose.yaml              # semua service (app + DB + cache)
├── Makefile                  # shortcut harian (make up, make migrate, make logs)
├── .env.example              # template variabel (AMAN di-commit)
├── .env                      # nilai asli (JANGAN di-commit!)
└── ... (kode proyek lamamu tetap utuh!)
```

---

## Fase 2 — Playbook Khusus per Bahasa

### A. Dockerize Proyek **Laravel** yang Sudah Ada

1. **Buat `.dockerignore`** di root proyek:
   ```
   vendor
   node_modules
   .git
   .env
   storage/logs/*
   storage/framework/cache/data/*
   storage/framework/sessions/*
   storage/framework/views/*
   public/hot
   ```
2. **Salin template dari repo ini:**
   - Ambil [`Dockerfile`](02-intermediate/02-laravel-mysql-redis/Dockerfile), [`docker/nginx/default.conf`](02-intermediate/02-laravel-mysql-redis/docker/nginx/default.conf), [`docker/php/php.ini`](02-intermediate/02-laravel-mysql-redis/docker/php/php.ini), dan [`compose.yaml`](02-intermediate/02-laravel-mysql-redis/compose.yaml) dari Level 2.
   - **Sesuaikan 3 hal:**
     - Versi PHP (`FROM php:8.3-fpm-alpine` atau `8.4`) sesuai `composer.json`.
     - Tambahkan ekstensi yang dipakai proyekmu di `install-php-extensions` (misal tambah `gd`, `exif`, `imagick`, `soap`).
     - Di `compose.yaml`, ubah bind mount `./src:/var/www/html` menjadi **`.:/var/www/html`** (karena di proyek nyata, kode Laravel langsung ada di root repo, bukan di subfolder `src/`).
3. **Update `.env` Laravel** (cukup ganti host dari `127.0.0.1` ke **nama service**):
   ```dotenv
   DB_HOST=mysql         # atau postgres
   REDIS_HOST=redis
   REDIS_CLIENT=phpredis
   ```
4. **Build, install dependency, & jalankan:**
   ```bash
   docker compose up -d --build
   docker compose exec app composer install
   docker compose exec app php artisan key:generate   # jika APP_KEY masih kosong
   docker compose exec app php artisan storage:link
   docker compose exec app php artisan migrate
   ```
5. **Jika ada frontend Vite:** pastikan di `vite.config.js` server menerima koneksi dari luar container:
   ```js
   server: { host: '0.0.0.0', port: 5173, hmr: { host: 'localhost' } }
   ```
   Lalu jalankan: `docker compose --profile frontend up -d`.

---

### B. Dockerize Proyek **JavaScript / Node.js** yang Sudah Ada

1. **Pastikan server bind ke `0.0.0.0`!**
   - Express: `app.listen(PORT, '0.0.0.0')`
   - Fastify: `fastify.listen({ port: PORT, host: '0.0.0.0' })`
   - NestJS: `await app.listen(PORT, '0.0.0.0')`
   - Vite / Next.js dev: tambahkan flag `--host 0.0.0.0` / `-H 0.0.0.0`
2. **Buat `.dockerignore`:**
   ```
   node_modules
   dist
   .next
   .git
   .env
   npm-debug.log
   ```
3. **Salin template dari [`02-intermediate/01-node-postgres/`](02-intermediate/01-node-postgres/):**
   - Sesuaikan versi Node (`FROM node:22-alpine` atau `24-alpine`).
   - Pastikan script dev di `package.json` menggunakan watcher (`node --watch`, `tsx watch`, atau `nodemon`).
   - Pertahankan trik **anonymous volume** di `compose.yaml` agar `node_modules` container tidak tertimpa folder laptop:
     ```yaml
     volumes:
       - ./:/app
       - /app/node_modules
     ```
   - Jika pakai **Prisma**: jalankan `docker compose exec api npx prisma generate && docker compose exec api npx prisma migrate dev`.
4. **Update `.env`:** ganti host database di `DATABASE_URL` / `MONGO_URL` / `REDIS_URL` dari `localhost` menjadi nama service (`postgres`, `mongo`, `redis`).
5. **Jalankan:** `docker compose up -d --build`.

---

### C. Dockerize Proyek **Rust** yang Sudah Ada

1. **Pastikan bind ke `0.0.0.0`:**
   - Axum / Tokio: `TcpListener::bind("0.0.0.0:8080")`
   - Actix-web: `.bind(("0.0.0.0", 8080))?`
2. **Buat `.dockerignore`:**
   ```
   target
   .git
   .env
   ```
3. **Cek dependency C sistem (jika ada):**
   - Jika pakai `reqwest` / `sqlx` dengan OpenSSL: tambahkan di Dockerfile:
     `RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*`
   - **Tips lebih bersih:** aktifkan fitur `rustls` (misal `tls-rustls`) pada `sqlx`/`reqwest` agar tidak bergantung pada OpenSSL sistem!
4. **Salin template dari [`02-intermediate/03-rust-postgres/`](02-intermediate/03-rust-postgres/):**
   - Wajib pasang 2 Named Volume untuk cache agar recompile cepat:
     ```yaml
     volumes:
       - ./:/app
       - cargo-registry:/usr/local/cargo/registry
       - cargo-target:/app/target
     ```
5. **Update `DATABASE_URL`:** ubah host dari `localhost` ke nama service (`postgres`).
6. **Jalankan:** `docker compose up -d --build`.
7. **Siap deploy ke server?** Gunakan pola Multi-Stage Build + Distroless dari [`03-advanced/01-production-images/rust/Dockerfile`](03-advanced/01-production-images/rust/Dockerfile) agar ukuran image turun dari >1 GB jadi ~35 MB!

---

## Fase 3 — Memindahkan Data dari Database Lama ke Container

Sudah punya data di MySQL/PostgreSQL/MongoDB lokal (XAMPP/Laragon/install lokal)?
Jangan mulai dari kosong—**dump lalu import ke container**:

```bash
# === 1. MySQL lokal -> Container MySQL ===
mysqldump -u root -p nama_db_lama > dump-lama.sql
docker compose exec -T mysql mysql -u laravel -psecret laravel < dump-lama.sql

# === 2. PostgreSQL lokal -> Container PostgreSQL ===
pg_dump -U postgres -d nama_db_lama > dump-lama.sql
docker compose exec -T postgres psql -U app -d appdb < dump-lama.sql

# === 3. MongoDB lokal -> Container MongoDB ===
mongodump --db nama_db_lama --archive=dump-mongo.archive
docker compose exec -T mongo mongorestore --username root --password secret \
  --authenticationDatabase admin --archive < dump-mongo.archive
```
*(Perhatikan flag `-T` pada `docker compose exec -T`: wajib dipakai saat menerima input `< file.sql`!)*

> ⚠️ Setelah selesai migrasi & dites sukses, **matikan service MySQL/Postgres/Nginx
> bawaan laptop** (XAMPP/systemd) agar tidak bentrok port (`3306`, `5432`, `80`)
> dengan container Docker!

---

## Fase 4 — Uji "Tes Laptop Baru" (Checklist Selesai!)

Proyekmu dianggap **sukses di-Dockerize** jika semua poin ini lolos:

- [ ] File `.env` ada di `.gitignore` dan `.dockerignore`; `.env.example` ter-update dan lengkap
- [ ] Semua base image memakai versi spesifik (tidak ada `:latest`)
- [ ] `docker compose down` lalu `docker compose up -d` → aplikasi langsung menyala & data DB tetap utuh
- [ ] Edit 1 baris kode di VS Code → langsung terasa (hot reload / refresh browser tanpa rebuild)
- [ ] Teman satu tim (yang tidak install PHP/Node/Rust) cukup jalankan 3 perintah:
  ```bash
  git clone <repo>
  cp .env.example .env
  docker compose up -d --build
  ```
  ...dan proyek langsung berjalan identik di laptopnya! 🎉
