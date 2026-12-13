# 06 — Praktik Nyata Step-by-Step (Ikuti dari Nol sampai Jalan!)

Di modul ini tidak ada teori panjang—kita langsung **praktik nyata baris demi baris**.
Setiap langkah berisi:
1. **Perintah yang kamu ketik**
2. **Output yang seharusnya muncul**
3. **Apa yang sebenarnya terjadi di balik layar**

> 💡 **Tips:** Ketik ulang perintahnya sendiri (jangan copy-paste semua) dan
> pastikan kamu berada di folder root repo `/home/anoa/dev/belajar-dasar-docker`
> sebelum memulai.

---

## Misi 0 — Pastikan Mesin Docker Menyala

### Langkah 0.1 — Cek versi & nyalakan daemon
```bash
docker --version
docker info --format 'Docker Server: {{.ServerVersion}}'
```
- **Output diharapkan:** muncul nomor versi Docker Client dan Docker Server.
- **Jika muncul error `Cannot connect to the Docker daemon`:**
  - Linux: jalankan `sudo systemctl start docker`
  - Windows/macOS: buka aplikasi **Docker Desktop** tunggu sampai status *Running*.
- **Jika muncul `permission denied ... docker.sock` (Linux):**
  ```bash
  sudo usermod -aG docker $USER
  # lalu logout & login ulang (atau ketik: newgrp docker)
  ```

---

## Misi 1 — Aplikasi Node.js Pertama + Uji Cache & ENV

Target: membangun image Node.js (`01-node-hello`), menjalankannya, mengubah
konfigurasi **tanpa rebuild**, dan membuktikan kecepatan **Build Cache**.

### Langkah 1.1 — Masuk ke folder proyek & intip Dockerfile
```bash
cd 01-basic/01-node-hello
cat Dockerfile
```
Perhatikan urutannya: `COPY package*.json ./` → `RUN npm install` → `COPY . .`.

### Langkah 1.2 — Build image pertama
```bash
docker build -t node-hello:1.0 .
```
- **Output diharapkan:** langkah `1/6` sampai `6/6` berjalan lalu berakhir dengan `naming to docker.io/library/node-hello:1.0`.
- **Apa yang terjadi:** Docker mengunduh `node:24-alpine`, menyalin `package.json`, menjalankan `npm install` di dalam container build sementara, lalu menyalin `src/` dan membekukannya menjadi **Image `node-hello:1.0`**.

### Langkah 1.3 — Jalankan container & akses API-nya
```bash
docker run -d --name api-node -p 3000:3000 node-hello:1.0
docker ps
curl http://localhost:3000
```
- **Output diharapkan dari `curl`:**
  ```json
  {"message":"Halo dari Docker","hostname":"a1b2c3d4e5f6","node":"v24.x.x"}
  ```
- **Perhatikan `hostname`!** Itu adalah **Container ID** milik container tersebut (cocokkan dengan kolom `CONTAINER ID` di `docker ps`).

### Langkah 1.4 — Ubah konfigurasi saat Run Time (tanpa rebuild!)
```bash
docker rm -f api-node
docker run -d --name api-node -p 3001:3000 -e GREETING="Belajar Fundamental Sukses!" node-hello:1.0
curl http://localhost:3001
```
- **Output diharapkan:**
  ```json
  {"message":"Belajar Fundamental Sukses!","hostname":"...","node":"v24.x.x"}
  ```
- **Pelajaran nyata:**
  1. Image yang **sama** (`node-hello:1.0`) bisa menerima konfigurasi berbeda lewat `-e`.
  2. Port host diubah ke `3001` (`-p 3001:3000`), sementara aplikasi di dalam tetap listen di `3000`.

### Langkah 1.5 — Buktikan keajaiban Build Cache!
Ubah 1 kata di `src/index.js` (misalnya ganti `'Halo dari Docker'` menjadi `'Halo Versi 2'`), lalu build ulang:
```bash
docker build -t node-hello:1.1 .
```
- **Amati outputnya:** pada baris `COPY package*.json ./` dan `RUN npm install`,
  muncul tulisan **`CACHED`**! Build selesai dalam **< 1 detik** karena `package.json`
  tidak berubah.

### Langkah 1.6 — Bersih-bersih Misi 1
```bash
docker rm -f api-node
```

---

## Misi 2 — Aplikasi Rust + Multi-Instance + Bedah Layer

Target: menjalankan **2 server Rust sekaligus** dari **1 image yang sama**,
lalu membongkar kenapa ukurannya besar.

### Langkah 2.1 — Build image Rust
```bash
cd ../02-rust-hello
docker build -t rust-hello:1.0 .
```
*(Build pertama mengunduh base image `rust:1-slim`, tunggu beberapa saat.)*

### Langkah 2.2 — Jalankan 2 container sekaligus dari 1 image!
```bash
docker run -d --name rust-a -p 8081:8080 -e GREETING="Saya Server Rust A" rust-hello:1.0
docker run -d --name rust-b -p 8082:8080 -e GREETING="Saya Server Rust B" rust-hello:1.0
docker ps
```
Uji keduanya:
```bash
curl http://localhost:8081
# Output: {"message":"Saya Server Rust A"}

curl http://localhost:8082
# Output: {"message":"Saya Server Rust B"}
```
- **Pelajaran nyata:** 1 Image (`rust-hello:1.0`) = 1 cetakan; kita bisa
  melahirkan banyak Container dengan port host & env berbeda, meski di dalam
  keduanya sama-sama listen di port `8080`!

### Langkah 2.3 — Investigasi ukuran & layer image
```bash
docker images rust-hello
docker history rust-hello:1.0
```
- **Amati:** ukuran image >1 GB! Dari `docker history`, kamu bisa melihat
  biang keladinya adalah base image `rust:1-slim` yang membawa seluruh compiler Rust.
- Catat temuan ini: di **Level 3** kita akan memangkasnya menjadi **~35 MB** dengan
  **Multi-Stage Build**!

### Langkah 2.4 — Bersih-bersih Misi 2
```bash
docker rm -f rust-a rust-b
```

---

## Misi 3 — Laravel + SQLite (Tanpa Install PHP & Composer di Laptop!)

Target: membuat proyek Laravel baru dari nol menggunakan container Composer,
mem-build imagenya, lalu menjalankan perintah `php artisan` di dalam container.

### Langkah 3.1 — Buat proyek Laravel memakai container Composer
```bash
cd ../03-laravel-sqlite
docker run --rm -it \
  -v "$PWD":/app -w /app \
  -u "$(id -u):$(id -g)" \
  -e COMPOSER_HOME=/tmp/composer \
  composer:2 create-project laravel/laravel src
```
- **Output diharapkan:** Composer mengunduh Laravel dan membuat folder `src/` di laptopmu.
- **Cek kepemilikan file (Linux):** jalankan `ls -ld src` → pemiliknya adalah user
  kamu sendiri (bukan `root`), berkat flag `-u "$(id -u):$(id -g)"`!

### Langkah 3.2 — Build & jalankan Laravel
```bash
docker build -t laravel-basic:1.0 .
docker run -d --name web-laravel -p 8000:8000 laravel-basic:1.0
docker logs web-laravel
```
Buka browser ke **http://localhost:8000** → halaman welcome Laravel tampil! 🎉

### Langkah 3.3 — Jalankan perintah Artisan di dalam container yang berjalan
```bash
docker exec -it web-laravel php artisan about
docker exec -it web-laravel php artisan route:list
```
- **Pelajaran nyata:** setiap kali ingin menjalankan `php artisan ...` atau
  `composer ...` di container yang aktif, gunakan **`docker exec -it NAMA_CONTAINER ...`**.

### Langkah 3.4 — Bersih-bersih Misi 3
```bash
docker rm -f web-laravel
```

---

## Misi 4 — Proyek Nyata Multi-Container: Node.js + PostgreSQL (Manual CLI)

Ini adalah **latihan paling penting di Level 1**. Kamu akan merakit **aplikasi
Buku Tamu (Express)** yang terhubung ke **PostgreSQL** secara manual memakai
perintah dasar Docker (`network`, `volume`, `build`, `run`), lalu melakukan
**simulasi bencana** dan **simulasi bug**!

Arsitektur yang akan kamu bangun:
```
  curl / Browser (Laptop)
         │  http://localhost:3000
         ▼
  ┌────────────────────────── network: bukutamu-net ──────────────────────────┐
  │                                                                           │
  │  ┌───────────────────────┐   DB_HOST=pg-tamu    ┌──────────────────────┐  │
  │  │  Container: api-tamu  │ ───────────────────▶ │  Container: pg-tamu  │  │
  │  │  (Node.js :3000)      │    port 5432         │  (PostgreSQL :5432)  │  │
  │  └───────────────────────┘                      └──────────┬───────────┘  │
  └────────────────────────────────────────────────────────────┼──────────────┘
                                                               ▼
                                                    [Volume: pg-tamu-data]
                                                    (Data aman di luar container!)
```

### Langkah 4.1 — Buat Network & Named Volume
```bash
cd ../05-node-postgres-manual
docker network create bukutamu-net
docker volume create pg-tamu-data
```
- **Kenapa buat network custom?** Supaya container `api-tamu` bisa memanggil
  PostgreSQL lewat nama **`pg-tamu`** (DNS internal Docker).
- **Kenapa buat volume?** Supaya data tamu tidak ikut terhapus saat container PostgreSQL dihapus.

### Langkah 4.2 — Jalankan Container PostgreSQL
```bash
docker run -d \
  --name pg-tamu \
  --network bukutamu-net \
  -e POSTGRES_USER=app \
  -e POSTGRES_PASSWORD=rahasia \
  -e POSTGRES_DB=buku_tamu \
  -v pg-tamu-data:/var/lib/postgresql/data \
  postgres:17-alpine
```
> 🔎 **Perhatikan:** kita **TIDAK memakai `-p 5432:5432`**! Database tidak perlu
> dibuka ke luar karena `api-tamu` berkomunikasi langsung lewat network internal `bukutamu-net`.

Tunggu sampai PostgreSQL siap menerima koneksi:
```bash
docker logs -f pg-tamu
# Tunggu sampai muncul: "database system is ready to accept connections"
# Lalu tekan Ctrl+C untuk keluar dari log (container tetap berjalan!)
```

### Langkah 4.3 — Build & Jalankan Aplikasi Buku Tamu
```bash
docker build -t buku-tamu:1.0 .

docker run -d \
  --name api-tamu \
  --network bukutamu-net \
  -p 3000:3000 \
  -e DB_HOST=pg-tamu \
  -e DB_PORT=5432 \
  -e DB_USER=app \
  -e DB_PASSWORD=rahasia \
  -e DB_NAME=buku_tamu \
  buku-tamu:1.0
```
Cek status & log aplikasi:
```bash
docker ps
docker logs api-tamu
# Output diharapkan: Buku Tamu API jalan di port 3000 (DB_HOST=pg-tamu)
```

### Langkah 4.4 — Uji Aplikasi Nyata (Healthcheck & CRUD!)
```bash
# 1. Cek kesehatan koneksi database
curl http://localhost:3000/health
# Output: {"status":"ok","db_host":"pg-tamu"}

# 2. Tambah 2 data tamu (POST)
curl -X POST http://localhost:3000/guests \
  -H 'Content-Type: application/json' \
  -d '{"name":"Anoa","message":"Docker ternyata masuk akal!"}'

curl -X POST http://localhost:3000/guests \
  -H 'Content-Type: application/json' \
  -d '{"name":"Budi","message":"Siap lanjut ke Compose!"}'

# 3. Ambil semua data tamu (GET)
curl http://localhost:3000/guests
```
Cek langsung isi tabel di dalam database lewat `docker exec`:
```bash
docker exec -it pg-tamu psql -U app -d buku_tamu -c "SELECT id, name, message FROM guests;"
```
🎉 Selamat! Kamu baru saja membangun arsitektur aplikasi + database nyata di Docker dari nol!

---

### Eksperimen A — Simulasi Bencana: Hapus Container Database!
Mari buktikan apakah data benar-benar aman di Named Volume:

```bash
# 1. Hapus KEDUA container secara paksa!
docker rm -f api-tamu pg-tamu
docker ps -a   # pastikan keduanya benar-benar hilang

# 2. Nyalakan ulang container PostgreSQL BARU dengan volume YANG SAMA (`pg-tamu-data`)
docker run -d \
  --name pg-tamu \
  --network bukutamu-net \
  -e POSTGRES_USER=app \
  -e POSTGRES_PASSWORD=rahasia \
  -e POSTGRES_DB=buku_tamu \
  -v pg-tamu-data:/var/lib/postgresql/data \
  postgres:17-alpine

# Tunggu 3 detik, lalu nyalakan ulang api-tamu:
docker run -d \
  --name api-tamu \
  --network bukutamu-net \
  -p 3000:3000 \
  -e DB_HOST=pg-tamu \
  -e DB_PORT=5432 \
  -e DB_USER=app \
  -e DB_PASSWORD=rahasia \
  -e DB_NAME=buku_tamu \
  buku-tamu:1.0

# 3. Cek data!
curl http://localhost:3000/guests
```
✅ **Data Anoa dan Budi MASIH ADA UTUH!** Karena data tersimpan di `pg-tamu-data`,
bukan di Container Layer.

---

### Eksperimen B — Simulasi Bug #1 Pemula (`DB_HOST=localhost`)
Sekarang kita **sengaja bikin rusak** supaya kamu hafal error-nya dan tahu cara debug-nya:

```bash
# 1. Jalankan api-rusak dengan DB_HOST=localhost (SALAH!)
docker run -d \
  --name api-rusak \
  --network bukutamu-net \
  -p 3005:3000 \
  -e DB_HOST=localhost \
  -e DB_USER=app \
  -e DB_PASSWORD=rahasia \
  -e DB_NAME=buku_tamu \
  buku-tamu:1.0

# 2. Cek status -> lihat container langsung MATI (Exited 1)!
docker ps -a

# 3. Pakai SOP Debugging: baca log!
docker logs api-rusak
```
- **Output error yang muncul:** `ECONNREFUSED 127.0.0.1:5432`!
- **Kenapa?** Karena di dalam `api-rusak`, `localhost` menunjuk ke container `api-rusak`
  itu sendiri (yang tidak menjalankan Postgres), bukan ke `pg-tamu`!
- **Perbaikan:** selalu gunakan **nama container** (`DB_HOST=pg-tamu`) dalam network yang sama.

---

### Langkah 4.5 — Bersih-bersih Misi 4
```bash
docker rm -f api-tamu api-rusak pg-tamu
docker network rm bukutamu-net
docker volume rm pg-tamu-data    # ⚠️ hapus volume hanya karena ini latihan!
```

---

## 💡 Refleksi Sebelum Naik ke Level 2

Rasakan pengalaman di Misi 4 tadi:
- Baru **2 container** (Node + Postgres), kamu sudah harus mengetik 4 perintah panjang (`network create`, `volume create`, `run pg-tamu`, `run api-tamu`).
- Bayangkan kalau proyek Laravel-mu punya **5 container** (Nginx + PHP-FPM + Queue + MySQL + Redis)!

Sekarang kamu **merasakan sendiri alasannya** mengapa **Docker Compose** (Level 2)
diciptakan: semua langkah Misi 4 di atas diringkas menjadi **1 file `compose.yaml`**
dan dijalankan cukup dengan **`docker compose up -d`**!

---

⚠️ Sebelum lanjut lebih jauh, wajib baca **[Larangan yang Harus Dihindari di Docker](../../LARANGAN-DAN-BEST-PRACTICES.md)**
agar kamu terhindar dari kesalahan fatal (kehilangan data, rahasia bocor, disk penuh, dll.).
