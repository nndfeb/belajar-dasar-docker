# 🐙 Panduan Lengkap Docker Compose (Fundamental hingga Production)

Kalau di Level 1 kamu menyalakan container satu per satu pakai `docker run`,
**Docker Compose** adalah **dirigen orkestra** yang menyalakan, menghubungkan,
dan mengatur seluruh container proyekmu dari **satu file YAML (`compose.yaml`)**.

---

## 1. Analogi & Flow Proses `docker compose up -d`

### Analogi: Dirigen Orkestra & Partitur Musik
- **`compose.yaml`** = **Partitur musik** yang menulis semua pemain (Laravel, Nginx, MySQL, Redis, Queue) dan kapan masing-masing mulai bermain.
- **`docker compose up -d`** = **Dirigen mengangkat tongkat**—semua pemain masuk panggung sesuai urutan!

### Flow di Balik Layar Saat Kamu Ketik `docker compose up -d`

```
  $ docker compose up -d
        │
        ▼
  [1] Baca file `.env` di folder yang sama (untuk interpolasi `${VAR}`)
        │
        ▼
  [2] Cari & gabungkan file Compose:
      compose.yaml  (+ compose.override.yaml otomatis jika ada!)
      (atau sesuai flag `-f file1.yaml -f file2.yaml`)
        │
        ▼
  [3] Buat Default Network khusus proyek: `<nama_folder>_default`
      (user-defined bridge -> semua service otomatis punya DNS pakai nama service!)
        │
        ▼
  [4] Buat Named Volume yang dideklarasikan di blok `volumes:` (jika belum ada)
        │
        ▼
  [5] Build image untuk service yang memakai `build:` (jika image belum ada / pakai `--build`)
      Pull image untuk service yang memakai `image:` (jika belum ada di lokal)
        │
        ▼
  [6] Nyalakan container sesuai urutan `depends_on`:
      • Start database & cache dulu (mysql, postgres, redis)
      • Tunggu `healthcheck` lulus jika memakai `condition: service_healthy`
      • Baru nyalakan aplikasi (app, api, web, gateway)
        │
        ▼
  [7] Jika container sudah ada & konfigurasinya tidak berubah -> TIDAK dibuat ulang (idempotent!)
      Jika config/env berubah -> hanya container yang berubah yang dibuat ulang!
```

> 💡 **Cek hasil akhir sebelum menjalankan:** ketik **`docker compose config`**
> untuk melihat hasil gabungan file + nilai `${VAR}` yang sudah terisi (super ampuh untuk debug!).

---

## 2. Peta Lengkap Blok Top-Level `compose.yaml`

```yaml
name: proyek-toko        # (opsional) nama proyek -> prefix nama container, network, volume

include:                 # (opsional) impor file compose dari sub-proyek lain
  - ./infra/compose.yaml

x-common: &common        # extension field (awalan `x-`) untuk YAML anchor (DRY)
  restart: unless-stopped

services:                # WAJIB: daftar container yang dijalankan
  ...

networks:                # (opsional) definisi network custom (misal frontend vs backend internal)
  ...

volumes:                 # (opsional) deklarasi named volume persisten
  ...

configs:                 # (opsional) file konfigurasi non-rahasia
  ...

secrets:                 # (opsional) file rahasia (password/key) -> /run/secrets/...
  ...
```

---

## 3. Kamus Lengkap Properti di Dalam `services:`

### A. Image & Build
```yaml
services:
  app:
    # Pakai salah satu (atau keduanya: build lalu simpan dengan nama `image:` tersebut)
    image: belajar/laravel-app:1.0
    build:
      context: .                     # folder build context
      dockerfile: Dockerfile         # nama file (bisa Dockerfile.dev / Dockerfile.prod)
      target: app                    # stage target pada multi-stage build
      args:                          # dikirim ke instruksi ARG di Dockerfile
        UID: ${UID:-1000}
        PHP_VERSION: "8.4"
```

### B. Port & Jaringan
```yaml
services:
  web:
    ports:
      - "8000:80"                    # buka ke semua interface (0.0.0.0)
      - "127.0.0.1:5432:5432"        # AMAN: hanya bisa diakses dari laptop/localhost sendiri!
    expose:
      - "9000"                       # dokumentasi port internal (TIDAK dibuka ke host!)
    networks:
      - frontend
      - backend
    extra_hosts:                     # agar container di Linux bisa memanggil service di laptop
      - "host.docker.internal:host-gateway"
```

### C. Environment Variable — ⚠️ Pahami 3 Sumber & Urutan Prioritasnya!

Ini sumber kebingungan #1 di Docker Compose. Bedakan **3 tempat** ini:

| Sumber | Fungsi | Masuk ke dalam container? |
|---|---|---|
| **1. File `.env`** (otomatis di folder yang sama) | Mengisi `${VAR}` di dalam `compose.yaml` | **TIDAK otomatis!** Kecuali disebut di `environment:` atau `env_file:` |
| **2. `env_file: .env`** | Memasukkan seluruh isi file sebagai env container | **YA** |
| **3. `environment:`** | Menulis pasangan KEY/VALUE langsung di `compose.yaml` | **YA** |

**Urutan Prioritas (dari PALING KUAT menimpa yang bawah):**
```
  1. Flag CLI (`docker compose run -e KEY=val ...`)     ◀── PALING KUAT
  2. `environment:` di `compose.yaml`
  3. `env_file:` di `compose.yaml`
  4. `ENV` di dalam `Dockerfile`                        ◀── PALING LEMAH
```

**Sintaks Interpolasi `${...}` di `compose.yaml`:**
| Sintaks | Arti |
|---|---|
| `${PORT}` | Ambil nilai `PORT` dari `.env` atau shell |
| `${PORT:-3000}` | Pakai `3000` jika `PORT` tidak di-set **atau kosong** |
| `${PORT:?APP_KEY wajib diisi!}` | **Gagalkan** `docker compose up` dengan pesan error jika kosong! (Sangat bagus untuk `APP_KEY` / password prod) |
| `$$MYSQL_ROOT_PASSWORD` | **Double dollar (`$$`)** = jangan diinterpolasi oleh Compose; kirim literal `$MYSQL_ROOT_PASSWORD` agar dibaca oleh shell di dalam container! |

### D. Volumes (Short Syntax vs Long Syntax)
```yaml
volumes:
  # Short syntax (ringkas, paling sering dipakai)
  - pgdata:/var/lib/postgresql/data      # Named volume
  - ./src:/var/www/html                  # Bind mount (read-write)
  - ./nginx.conf:/etc/nginx/conf.d/default.conf:ro   # Bind mount read-only
  - /app/node_modules                    # Anonymous volume (lindungi node_modules container)

  # Long syntax (lebih eksplisit & jelas)
  - type: bind
    source: ./src
    target: /app/src
    read_only: true
```

### E. `depends_on` — 3 Kondisi Wajib Tahu!

```yaml
services:
  # Contoh 1: Tunggu database SEHAT (healthcheck lulus)
  api:
    depends_on:
      postgres:
        condition: service_healthy

  # Contoh 2: Tunggu container migrasi SELESAI SUKSES (exit code 0)!
  # Pola sangat rapi untuk Laravel `php artisan migrate` / Prisma / SQLx migrate:
  migrate:
    image: my-app:1.0
    command: ["php", "artisan", "migrate", "--force"]
    depends_on:
      mysql:
        condition: service_healthy
    restart: "no"

  app:
    image: my-app:1.0
    depends_on:
      migrate:
        condition: service_completed_successfully   # ◀── tunggu migrate selesai dulu!
```

Ringkasan 3 kondisi `depends_on`:
1. `service_started` (default) → hanya tunggu container mulai start (belum tentu siap!)
2. `service_healthy` → tunggu **healthcheck** lulus ✅ (wajib untuk DB/Redis!)
3. `service_completed_successfully` → tunggu container **selesai dengan Exit Code 0** ✅ (cocok untuk job migrasi/seeding!)

### F. `healthcheck` Lengkap
```yaml
healthcheck:
  test: ["CMD-SHELL", "pg_isready -U $$POSTGRES_USER -d $$POSTGRES_DB"]
  interval: 5s         # cek setiap 5 detik
  timeout: 3s          # gagal jika perintah > 3 detik
  retries: 10          # dianggap unhealthy setelah 10x gagal berturut-turut
  start_period: 20s    # masa tenggang saat booting (kegagalan di 20 dtk awal tidak dihitung)
  start_interval: 2s   # (Compose v2.20+) cek lebih cepat selama masa start_period
```
*(Untuk mematikan healthcheck bawaan image di service tertentu, misal queue worker: `healthcheck: { disable: true }`.)*

### G. `restart` Policy
| Nilai | Perilaku | Kapan Dipakai |
|---|---|---|
| `"no"` (default) | Tidak pernah restart otomatis | Job sekali jalan (`migrate`, `seed`) |
| `on-failure` | Restart hanya jika Exit Code ≠ 0 (bisa dibatasi `on-failure:3`) | Worker / script yang boleh berhenti normal |
| `unless-stopped` ✅ | Selalu restart (termasuk saat server reboot), **kecuali** kamu hentikan manual dengan `docker stop` | **Rekomendasi utama** untuk semua app & database |
| `always` | Selalu restart bahkan setelah reboot walau sebelumnya di-stop manual | Jarang dibutuhkan dibanding `unless-stopped` |

### H. `develop.watch` (Hot Reload Modern di Compose v2.22+)
Alternatif modern selain bind mount penuh—Docker memantau perubahan file dan
otomatis melakukan `sync` (salin file) atau `rebuild` (saat `package.json`/`Cargo.toml` berubah!):

```yaml
services:
  api:
    build: .
    develop:
      watch:
        - action: sync                 # edit file di src/ -> langsung salin ke container
          path: ./src
          target: /app/src
        - action: rebuild              # ubah package.json -> otomatis rebuild image!
          path: ./package.json
        - action: sync+restart         # ubah config -> salin + restart container
          path: ./nginx.conf
          target: /etc/nginx/conf.d/default.conf
```
Jalankan dengan: **`docker compose watch`** (atau `docker compose up --watch`).

### I. Profiles, Hardening, Resource Limits, Logging, & `init`
```yaml
services:
  api:
    profiles: ["tools"]              # hanya jalan jika `--profile tools`
    init: true                       # jalankan tini sebagai PID 1 (cegah zombie process!)
    read_only: true                  # filesystem container read-only
    tmpfs: ["/tmp"]                  # folder sementara di RAM
    security_opt:
      - no-new-privileges:true
    cap_drop:
      - ALL
    deploy:
      resources:
        limits:
          cpus: "0.50"               # maks 0.5 core CPU
          memory: 256M               # maks 256 MB RAM
        reservations:
          memory: 64M                # jaminan minimal RAM
    logging:
      driver: json-file
      options:
        max-size: "10m"              # WAJIB di prod: rotasi log maks 10 MB x 3 file
        max-file: "3"
```

### J. Secrets (Kirim Password dengan Aman)
```yaml
services:
  postgres:
    image: postgres:17-alpine
    environment:
      POSTGRES_USER: app
      POSTGRES_PASSWORD_FILE: /run/secrets/db_pass   # dibaca dari file, bukan env teks!
    secrets:
      - db_pass

secrets:
  db_pass:
    file: ./secrets/db_pass.txt      # pastikan `secrets/` ada di .gitignore!
```

---

## 4. Menghubungkan 2 Proyek Compose Berbeda (`external` Network)

Misal kamu punya **2 repo terpisah**: Repo A (`laravel-app`) dan Repo B (`rust-service`),
dan keduanya perlu saling berkomunikasi (atau memakai 1 container Reverse Proxy Caddy yang sama):

1. Buat 1 network bersama sekali saja:
   ```bash
   docker network create shared-proxy-net
   ```
2. Di **kedua** file `compose.yaml`, sambungkan ke network tersebut sebagai `external: true`:
   ```yaml
   services:
     api:
       networks:
         - default
         - shared-proxy-net

   networks:
     shared-proxy-net:
       external: true                # pakai network yang sudah ada, jangan buat baru
   ```
Sekarang service di Repo A bisa langsung memanggil service di Repo B lewat nama service-nya!

---

## 5. Multi-File Merge & YAML Anchors (Menghindari Copy-Paste)

### A. Pola Multi-File Dev vs Prod
- **`compose.yaml`** — konfigurasi inti (service, network, volume).
- **`compose.override.yaml`** — khusus **Development** (bind mount, port DB lokal, hot reload). **Otomatis dimuat** saat kamu ketik `docker compose up -d`!
- **`compose.prod.yaml`** — khusus **Production** (image dari registry, tanpa bind mount, resource limits, rotasi log).

```bash
# Development (otomatis merge compose.yaml + compose.override.yaml):
docker compose up -d

# Production (ABAIIKAN override, merge compose.yaml + compose.prod.yaml):
docker compose -f compose.yaml -f compose.prod.yaml up -d
```

### B. YAML Anchors (`&`), Aliases (`*`), dan Merge (`<<:`)
Sangat berguna di Laravel (saat `app`, `queue`, dan `scheduler` berbagi 90% konfigurasi yang sama):
```yaml
x-laravel-common: &laravel-common
  image: my-laravel:1.0
  restart: unless-stopped
  env_file: .env

services:
  app:
    <<: *laravel-common              # warisi semua properti di atas
  queue:
    <<: *laravel-common
    command: ["php", "artisan", "queue:work"]
  scheduler:
    <<: *laravel-common
    command: ["php", "artisan", "schedule:work"]
```

---

## 6. Kamus Lengkap Perintah CLI `docker compose`

| Perintah | Fungsi | Catatan Penting |
|---|---|---|
| `docker compose up -d` | Buat & jalankan semua service di background | Tambah `--build` jika Dockerfile berubah; `--force-recreate` untuk paksa buat ulang; `--remove-orphans` untuk hapus service bekas yang dihapus dari YAML |
| `docker compose down` | Stop & hapus container + network | **Volume tetap aman!** |
| `docker compose down -v` | Stop & hapus container + network + **VOLUME** | ⚠️ **DATA DATABASE HILANG!** |
| `docker compose stop` / `start` | Hentikan / nyalakan kembali tanpa menghapus container | Lebih cepat dari `down` + `up` |
| `docker compose restart [svc]` | Restart 1 atau semua service | Cocok setelah edit config file / kode Queue Laravel |
| `docker compose ps` | Status, port, dan health semua service | Tambah `-a` untuk lihat yang `Exited` |
| `docker compose logs -f --tail 50 [svc]` | Ikuti log realtime | Tanpa `[svc]` = gabungan log semua service |
| `docker compose exec [svc] CMD` | Jalankan perintah di container yang **SEDANG JALAN** | Default harian untuk `php artisan`, `psql`, `npm`, `cargo` |
| `docker compose run --rm [svc] CMD` | Buat **container baru sementara**, jalankan CMD, lalu hapus | Cocok saat container belum jalan (misal `composer create-project` atau test terisolasi). Tambah `--no-deps` agar tidak menyalakan DB |
| `docker compose build [--no-cache]` | Build ulang image tanpa menyalakan container | — |
| `docker compose pull` | Tarik versi image terbaru dari registry (untuk deploy prod) | — |
| `docker compose watch` | Jalankan mode `develop.watch` (auto sync & rebuild) | Fitur modern Compose v2.22+ |
| `docker compose config` | Tampilkan YAML final hasil merge & interpolasi `.env` | Wajib untuk debug error YAML/env! |
| `docker compose ls` | Lihat **semua proyek Compose** yang sedang berjalan di laptop | Keren saat mengerjakan banyak proyek bersamaan! |
| `docker compose top` | Lihat proses yang jalan di tiap service | — |
| `docker compose cp svc:/path ./lokal` | Salin file antara service & laptop | — |
| `docker compose up -d --scale api=3` | Jalankan 3 replika container `api` | Syarat: service tidak boleh mem-publish port host tetap |

---

## 7. 5 Jebakan Klasik Docker Compose

1. **`.env` Compose ≠ `src/.env` Laravel!**
   File `.env` di sebelah `compose.yaml` mengisi variabel `${...}` untuk Compose. File `.env` di dalam folder Laravel dibaca oleh PHP/Laravel.
2. **Lupa `$$` di dalam `healthcheck` atau `command`:**
   Menulis `pg_isready -U $POSTGRES_USER` membuat Compose mencari variabel itu di `.env` host (sering kosong!). Tulis **`$$POSTGRES_USER`** agar dibaca oleh shell di dalam container.
3. **Mengubah `Dockerfile` lalu cuma ketik `docker compose up -d`:**
   Compose tidak otomatis rebuild image kalau imagenya sudah ada! Wajib tambahkan **`--build`**.
4. **Mengubah `db/init.sql` pada Postgres/MySQL lalu berharap tabel berubah:**
   Script di `/docker-entrypoint-initdb.d/` hanya dieksekusi **sekali saat volume kosong**. Untuk mengulang dari nol: `docker compose down -v && docker compose up -d`.
5. **Menjalankan 2 proyek Compose berbeda dengan port host sama (`8000:80`):**
   Akan bentrok (`port is already allocated`). Selalu jadikan port host dinamis lewat `.env`: `"${APP_PORT:-8000}:80"`.

---

## 8. Cek Pemahaman

1. Kapan kamu memakai `condition: service_completed_successfully` di `depends_on`?
2. Jika di `compose.yaml` ada `env_file: .env` (berisi `PORT=3000`) DAN `environment: [PORT=4000]`, nilai `PORT` mana yang diterima aplikasi?
3. Apa bedanya `docker compose exec app php artisan test` dengan `docker compose run --rm app php artisan test`?
4. Kamu punya `compose.yaml` dan `compose.override.yaml` di folder yang sama. Saat deploy ke server production, perintah apa yang harus dipakai agar `compose.override.yaml` **tidak** ikut dimuat?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. Saat sebuah service harus menunggu container *one-shot* (seperti container migrasi database `php artisan migrate` / `prisma migrate`) selesai dengan Exit Code `0` sebelum aplikasi utama dinyalakan.
2. **`PORT=4000`**, karena `environment:` punya prioritas lebih tinggi daripada `env_file:`.
3. `exec` menjalankan perintah di dalam container `app` yang **sudah berjalan** (cepat, berbagi state). `run --rm` membuat **container baru sementara** yang terpisah, menjalankan test, lalu langsung menghapus container sementara tersebut.
4. `docker compose -f compose.yaml -f compose.prod.yaml up -d` (begitu flag `-f` dipakai secara eksplisit, `compose.override.yaml` tidak lagi dimuat otomatis).

</details>
