# 🟢 Level 1 — BASIC

**Tujuan:** memahami konsep inti Docker, menguasai perintah CLI dasar, menulis
Dockerfile pertama untuk **Node.js, Rust, dan Laravel**, serta menjalankan
**PostgreSQL, MySQL, Redis, dan MongoDB** di dalam container.

**Estimasi:** ± 1 minggu (1–2 jam/hari)

| Hari | Materi | Praktik |
|------|--------|---------|
| 1 | Konsep + perintah dasar | [Modul 1–2](#modul-1--konsep-inti) |
| 2 | Dockerfile + Node | [Latihan A](#latihan-a--nodejs-express) |
| 3 | Rust + layer & cache | [Latihan B](#latihan-b--rust) |
| 4 | Laravel | [Latihan C](#latihan-c--laravel--sqlite) |
| 5 | Volume | [Modul 5](#modul-5--volume-menyimpan-data) |
| 6 | Network + Database | [Modul 6–7](#modul-6--network) |
| 7 | Review + Tantangan | [Tantangan](#-tantangan-level-1) |

---

## Modul 1 — Konsep Inti

### Kenapa Docker untuk environment proyek?
Tanpa Docker: "*di laptop saya jalan kok*" 🤷 — versi PHP beda, MySQL 5.7 vs 8,
Node 18 vs 22, Rust toolchain beda, dll.
Dengan Docker: environment **didefinisikan sebagai kode** (Dockerfile & compose),
sehingga semua anggota tim, server CI, dan production memakai environment yang **identik**.

### Istilah wajib

| Istilah | Analogi | Penjelasan |
|---------|---------|------------|
| **Image** | *Class* / cetakan kue | Template read-only berisi OS minimal + runtime + aplikasi |
| **Container** | *Object* / kue jadi | Instance image yang sedang berjalan (proses terisolasi) |
| **Dockerfile** | Resep | Instruksi untuk membangun image |
| **Layer** | Lapisan kue | Setiap instruksi Dockerfile = 1 layer, di-cache & dipakai ulang |
| **Registry** | App Store | Tempat menyimpan image (Docker Hub, GHCR) |
| **Volume** | Hardisk eksternal | Penyimpanan data persisten di luar siklus hidup container |
| **Network** | Jaringan LAN | Agar container bisa saling berkomunikasi lewat nama |

```
 Dockerfile ──docker build──▶ Image ──docker run──▶ Container
                                │                       │
                         docker push/pull         volume + network
                                │
                            Registry
```

> **Container ≠ VM.** Container berbagi kernel dengan host, jadi start dalam
> hitungan milidetik dan sangat ringan.

### ✅ Verifikasi instalasi
```bash
docker --version
docker compose version
docker run hello-world
```
> Linux: jika perlu `sudo`, jalankan `sudo usermod -aG docker $USER` lalu logout/login.

---

## Modul 2 — Perintah Dasar CLI

### Praktik 2.1 — Container pertama (Nginx)
```bash
docker pull nginx:alpine                         # unduh image
docker run -d --name web -p 8080:80 nginx:alpine # jalankan
```
Buka http://localhost:8080 🎉

Arti flag:
- `-d` → *detached* (jalan di background)
- `--name web` → beri nama container
- `-p 8080:80` → **`PORT_HOST:PORT_CONTAINER`**

### Praktik 2.2 — Mengelola container
```bash
docker ps                 # container yang berjalan
docker logs -f web        # lihat log (Ctrl+C untuk keluar)
docker exec -it web sh    # masuk ke shell container
  # di dalam container:
  cat /etc/os-release
  echo "<h1>Halo Docker</h1>" > /usr/share/nginx/html/index.html
  exit
docker stop web           # hentikan
docker start web          # jalankan lagi -> perubahan index.html MASIH ada
docker rm -f web          # hapus container
docker run -d --name web -p 8080:80 nginx:alpine  # buat baru -> perubahan HILANG!
docker rm -f web
```
> 💡 **Pelajaran penting:** filesystem container itu **sementara**. Hapus container
> = data hilang. Solusinya: **volume** (Modul 5).

### Praktik 2.3 — Container sekali pakai
```bash
docker run --rm -it alpine sh          # --rm: otomatis dihapus saat keluar
docker run --rm node:24-alpine node -e "console.log(1+1)"
docker run --rm php:8.4-cli-alpine php -v
docker run --rm rust:1-slim rustc --version
```
Lihat? Kamu bisa menjalankan PHP, Node, dan Rust **tanpa menginstalnya**.

### Cek Pemahaman
1. Apa beda `docker stop` dan `docker rm`?
2. Apa yang terjadi kalau `-p 8080:80` diganti `-p 9000:80`?
3. Kenapa perubahan file hilang setelah container dihapus?

---

## Modul 3 — Dockerfile

### Instruksi yang paling sering dipakai

| Instruksi | Fungsi |
|-----------|--------|
| `FROM` | Base image (wajib, paling atas) |
| `WORKDIR` | Set folder kerja (otomatis dibuat) |
| `COPY` | Salin file dari host ke image |
| `RUN` | Jalankan perintah **saat build** (install paket, compile) |
| `ENV` | Set environment variable |
| `ARG` | Variabel yang hanya ada saat build |
| `EXPOSE` | Dokumentasi port (tidak membuka port!) |
| `CMD` | Perintah default **saat container start** |
| `ENTRYPOINT` | Perintah utama yang tidak mudah ditimpa |

### Aturan emas layer caching
Docker membangun ulang layer **mulai dari layer pertama yang berubah**. Maka:
**salin file dependency dulu → install → baru salin source code.**

```dockerfile
COPY package*.json ./   # jarang berubah  → ter-cache
RUN npm install         # ter-cache selama package.json tidak berubah
COPY . .                # sering berubah  → hanya layer ini yang rebuild
```

### `.dockerignore`
Mirip `.gitignore`: file yang **tidak dikirim** ke proses build
(`node_modules`, `vendor`, `target`, `.env`, `.git`). Build jadi cepat & aman.

---

## Latihan A — Node.js (Express)

📁 [`01-node-hello/`](01-node-hello/) — baca [Dockerfile](01-node-hello/Dockerfile)-nya baris per baris.

```bash
cd 01-node-hello
docker build -t node-hello:1.0 .
docker run -d --name node-hello -p 3000:3000 node-hello:1.0
curl http://localhost:3000
```

Coba override environment variable:
```bash
docker rm -f node-hello
docker run -d --name node-hello -p 3000:3000 -e GREETING="Halo Anoa" node-hello:1.0
curl http://localhost:3000
```

Eksperimen caching:
```bash
# ubah teks di src/index.js lalu build ulang -> perhatikan "CACHED" pada npm install
docker build -t node-hello:1.1 .
```
Bersihkan: `docker rm -f node-hello`

---

## Latihan B — Rust

📁 [`02-rust-hello/`](02-rust-hello/)

```bash
cd ../02-rust-hello
docker build -t rust-hello:1.0 .
docker run -d --name rust-hello -p 8080:8080 rust-hello:1.0
curl http://localhost:8080
docker images rust-hello      # lihat ukurannya... besar sekali! 😱
docker history rust-hello:1.0 # layer mana yang besar?
```
> Image ini >1 GB karena membawa compiler Rust. Binary-nya sendiri hanya beberapa MB.
> Kita akan perbaiki dengan **multi-stage build** di Level 3.

> ⚠️ Aplikasi di container **harus listen di `0.0.0.0`**, bukan `127.0.0.1`.
> Kalau tidak, port mapping tidak akan bisa diakses dari host.

Bersihkan: `docker rm -f rust-hello`

---

## Latihan C — Laravel + SQLite

📁 [`03-laravel-sqlite/`](03-laravel-sqlite/)

**Langkah 1 — Buat proyek Laravel memakai container Composer** (tanpa install PHP!):
```bash
cd ../03-laravel-sqlite
docker run --rm -it \
  -v "$PWD":/app -w /app \
  -u "$(id -u):$(id -g)" \
  -e COMPOSER_HOME=/tmp/composer \
  composer:2 create-project laravel/laravel src
```
Arti:
- `-v "$PWD":/app` → **bind mount** folder saat ini ke `/app` di container
- `-u "$(id -u):$(id -g)"` → file yang dibuat dimiliki user kamu, bukan root

**Langkah 2 — Build & run:**
```bash
docker build -t laravel-basic:1.0 .
docker run -d --name laravel-basic -p 8000:8000 laravel-basic:1.0
```
Buka http://localhost:8000 → halaman welcome Laravel 🎉

**Langkah 3 — Jalankan artisan di dalam container:**
```bash
docker exec -it laravel-basic php artisan about
docker exec -it laravel-basic php artisan route:list
```
> `php artisan serve` dan SQLite di dalam image hanya cocok untuk belajar.
> Di Level 2 kita pakai **Nginx + PHP-FPM + MySQL + Redis**.

Bersihkan: `docker rm -f laravel-basic`

---

## Modul 5 — Volume (Menyimpan Data)

Ada 3 jenis mount:

| Jenis | Sintaks | Kapan dipakai |
|-------|---------|---------------|
| **Named volume** | `-v pgdata:/var/lib/postgresql/data` | Data database (dikelola Docker) |
| **Bind mount** | `-v "$PWD/src":/app/src` | Source code saat development (live edit) |
| **tmpfs** | `--tmpfs /tmp` | Data sementara di RAM |

### Praktik 5.1 — Bind mount untuk live edit
```bash
mkdir -p ~/docker-html && echo "<h1>Versi 1</h1>" > ~/docker-html/index.html
docker run -d --name web -p 8080:80 -v ~/docker-html:/usr/share/nginx/html:ro nginx:alpine
curl localhost:8080
echo "<h1>Versi 2</h1>" > ~/docker-html/index.html
curl localhost:8080           # langsung berubah tanpa rebuild!
docker rm -f web
```
(`:ro` = read-only)

### Praktik 5.2 — Named volume
```bash
docker volume create catatan
docker run --rm -v catatan:/data alpine sh -c 'echo "data penting" > /data/a.txt'
docker run --rm -v catatan:/data alpine cat /data/a.txt   # data masih ada!
docker volume inspect catatan
docker volume rm catatan
```

---

## Modul 6 — Network

Container dalam **user-defined network** yang sama bisa saling memanggil **pakai nama container** (DNS internal Docker).

```bash
docker network create belajar-net
docker run -d --name server --network belajar-net nginx:alpine
docker run --rm --network belajar-net alpine wget -qO- http://server   # pakai NAMA!
docker rm -f server && docker network rm belajar-net
```

> ⚠️ Di dalam container, `localhost` = **container itu sendiri**, bukan laptop
> kamu dan bukan container lain. Ini kesalahan #1 pemula saat koneksi ke database!
> Gunakan **nama container/service** sebagai host (misalnya `DB_HOST=mysql`).

---

## Modul 7 — Database di Container

📁 [`04-databases/`](04-databases/README.md) — praktik **PostgreSQL, MySQL, Redis, MongoDB**
dengan volume dan network, termasuk menghubungkan Adminer ke database.

---

## 🏆 Tantangan Level 1
Kerjakan **tanpa melihat contoh**:
1. Buat Dockerfile untuk aplikasi Node yang punya endpoint `/time` yang mengembalikan waktu sekarang. Gunakan environment variable `TZ=Asia/Jakarta`.
2. Ubah Rust hello agar membaca variabel `APP_NAME` dan tampilkan di response; jalankan 2 container dari image yang sama di port 8081 dan 8082 dengan `APP_NAME` berbeda.
3. Jalankan PostgreSQL dengan named volume, buat tabel & isi data, hapus container, buat container baru dengan volume yang sama → buktikan data masih ada.
4. Buat network `toko-net`, jalankan MySQL dan Adminer di dalamnya, login ke MySQL lewat Adminer di browser.

## ✅ Checklist Lulus Level 1
- [ ] Bisa menjelaskan beda image, container, volume, network
- [ ] Hafal: `run`, `ps`, `logs`, `exec`, `stop`, `rm`, `build`, `images`
- [ ] Bisa menulis Dockerfile dengan urutan layer yang efisien
- [ ] Paham `-p`, `-e`, `-v`, `--network`, `--rm`, `-it`, `-d`
- [ ] Paham kenapa `localhost` di container berbeda
- [ ] Bisa menjalankan 4 database di container dengan data persisten

➡️ Lanjut ke [Level 2 — Intermediate](../02-intermediate/README.md)
