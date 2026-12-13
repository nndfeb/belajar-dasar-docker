# 🟢 Level 1 — BASIC (Pondasi & Fundamental Kuat)

**Tujuan:** membangun **fundamental yang benar-benar kuat** tentang cara kerja
Docker (analogi, arsitektur, flow proses, perintah dasar & fungsinya), lalu
mempraktikkannya langsung ke **Node.js, Rust, Laravel**, serta **PostgreSQL,
MySQL, Redis, dan MongoDB**.

**Estimasi:** ± 10 hari (1–1,5 jam/hari) — jangan terburu-buru; makin kuat
Level 1, makin mudah Level 2 & 3!

---

## 📅 Jadwal Belajar Step by Step

| Hari | Fokus | Baca Materi | Praktik |
|---|---|---|---|
| **1** | Mental model, analogi, arsitektur, layer & CoW | [01 — Arsitektur & Analogi](materi/01-arsitektur-dan-analogi.md) | Verifikasi instalasi di bawah |
| **2** | Flow `docker run`, lifecycle, cache build, port & network | [02 — Flow Proses Docker](materi/02-flow-proses-docker.md) | Pahami & jawab kuis di akhir modul |
| **3** | Kamus perintah CLI dasar, flag, & beda perintah mirip | [03 — Panduan Perintah Dasar](materi/03-panduan-perintah-dasar.md) | [Lab CLI 15 menit](materi/03-panduan-perintah-dasar.md#5-lab-latihan-cli-15-menit--langsung-praktik) + Praktik Nginx di bawah |
| **4** | Build vs Run time, instruksi Dockerfile, `.dockerignore` | [04 — Bedah Dockerfile](materi/04-bedah-dockerfile.md) | Baca Dockerfile ketiga stack |
| **5** | Praktik Dockerfile #1 (JavaScript) | — | [Latihan A — Node.js (Express)](#latihan-a--nodejs-express) |
| **6** | Praktik Dockerfile #2 (Rust + layer inspection) | — | [Latihan B — Rust](#latihan-b--rust) |
| **7** | Praktik Dockerfile #3 (PHP/Laravel via Composer container) | — | [Latihan C — Laravel + SQLite](#latihan-c--laravel--sqlite) |
| **8** | Volume, Bind Mount, Network, `0.0.0.0`, SOP Debugging | [05 — Volume, Network & Debug](materi/05-volume-network-debug.md) | [Praktik Volume & Network](#praktik-volume--network) |
| **9** | Database di container + Proyek Nyata App ↔ DB manual | [`04-databases/README.md`](04-databases/README.md) & [06 — Praktik Step-by-Step](materi/06-praktik-nyata-step-by-step.md) | Jalankan semua DB + [Misi 4: Buku Tamu (Node + Postgres)](materi/06-praktik-nyata-step-by-step.md#misi-4--proyek-nyata-multi-container-nodejs--postgresql-manual-cli) |
| **10** | Lab debugging + Larangan + Uji mandiri tanpa contekan | [🩺 6 Lab Debugging](06-debug-labs/README.md) & [⛔ Larangan](../LARANGAN-DAN-BEST-PRACTICES.md) | Selesaikan 6 lab rusak + [Tantangan Level 1](#-tantangan-level-1) |

---

## 📚 6 Modul Fundamental & Praktik Wajib Baca

Urut dari atas ke bawah—setiap modul dilengkapi **analogi**, **diagram flow**,
dan **kuis dengan kunci jawaban**:

1. **[01 — Arsitektur Docker, Analogi, dan Mental Model](materi/01-arsitektur-dan-analogi.md)**
   *Container vs VM (Apartemen vs Rumah), Analogi Restoran & Resep, Arsitektur Client–Daemon–Registry, Cara Kerja Layer & Copy-on-Write, Cara baca Tag (`alpine`, `slim`, `distroless`).*
2. **[02 — Flow Proses di Balik Layar Docker](materi/02-flow-proses-docker.md)**
   *7 langkah di balik `docker run`, Siklus Hidup Container & arti Exit Code, Flow `docker build` & Build Cache, Flow Port Mapping, Flow DNS/Network, Flow Volume vs Bind Mount.*
3. **[03 — Panduan Lengkap Perintah Dasar CLI & Fungsinya](materi/03-panduan-perintah-dasar.md)**
   *Anatomi perintah, bedah semua flag `docker run`, kamus perintah per kategori, perbandingan `run` vs `start` vs `exec`, `stop` vs `kill`, `rm` vs `rmi`, `exec` vs `attach`, plus Lab Praktik CLI.*
4. **[04 — Bedah Fundamental Dockerfile](materi/04-bedah-dockerfile.md)**
   *Build Time vs Run Time, semua instruksi Dockerfile, `RUN` vs `CMD` vs `ENTRYPOINT`, Exec Form vs Shell Form, `ARG` vs `ENV`, `COPY` vs `ADD`, `EXPOSE` vs `-p`, `.dockerignore`, pola 3 bahasa.*
5. **[05 — Fundamental Volume, Network & Debugging](materi/05-volume-network-debug.md)**
   *Named Volume vs Bind Mount vs tmpfs, masalah permission Linux, driver network, kenapa wajib `0.0.0.0` (bukan `127.0.0.1`), SOP Debugging 5 langkah, dan 7 error paling sering.*
6. **[06 — Praktik Nyata Step-by-Step (Dari Nol sampai Jalan!)](materi/06-praktik-nyata-step-by-step.md)**
   *Panduan hands-on baris demi baris (perintah + output yang diharapkan + simulasi bencana & simulasi bug): Node.js, Rust, Laravel, hingga proyek nyata Buku Tamu **Node.js + PostgreSQL** (`05-node-postgres-manual`) secara manual lewat CLI.*

> ⛔ **Wajib Baca Sebelum Proyek Nyata:** [**25 Larangan yang Harus Dihindari di Docker**](../LARANGAN-DAN-BEST-PRACTICES.md) (data hilang, `.env` bocor, port DB terbuka, disk penuh, jebakan `localhost`, dll.).

---

## ✅ Verifikasi Instalasi (Hari 1)

```bash
docker --version
docker compose version
docker run --rm hello-world
```
> Linux: jika butuh `sudo`, jalankan `sudo usermod -aG docker $USER`, lalu logout & login ulang.
> Jika muncul error `Cannot connect to the Docker daemon`, nyalakan dulu: `sudo systemctl start docker`.

### Pemanasan Cepat: Jalankan Runtime Tanpa Install di Laptop (Hari 3)
```bash
docker run --rm node:24-alpine node -e "console.log('Node jalan:', process.version)"
docker run --rm php:8.4-cli-alpine php -v
docker run --rm rust:1-slim rustc --version
```
Semua berjalan dari **Image**, tanpa menginstall Node, PHP, atau Rust di sistem kamu,
dan otomatis dibersihkan berkat `--rm`.

---

## 💻 Praktik Nyata — 3 Bahasa Pemrograman

### Latihan A — Node.js (Express)

📁 [`01-node-hello/`](01-node-hello/) — baca dulu [`Dockerfile`](01-node-hello/Dockerfile) dan [`.dockerignore`](01-node-hello/.dockerignore) baris per baris.

```bash
cd 01-node-hello

# 1. Build image (perhatikan setiap step layer-nya!)
docker build -t node-hello:1.0 .

# 2. Jalankan container & mapping port 3000 (host) -> 3000 (container)
docker run -d --name node-hello -p 3000:3000 node-hello:1.0

# 3. Uji endpoint & lihat log
curl http://localhost:3000
docker logs node-hello
```

**Eksperimen 1 — Override ENV saat Run Time (tanpa rebuild!):**
```bash
docker rm -f node-hello
docker run -d --name node-hello -p 3000:3000 -e GREETING="Halo Fundamental Docker" node-hello:1.0
curl http://localhost:3000
```

**Eksperimen 2 — Buktikan Build Cache (lihat Flow 3 di Modul 02):**
```bash
# Ubah 1 baris teks di src/index.js, lalu build ulang:
docker build -t node-hello:1.1 .
# Perhatikan di output: step "COPY package*.json" & "RUN npm install" bertanda CACHED! ⚡
```

Bersihkan: `docker rm -f node-hello`

---

### Latihan B — Rust

📁 [`02-rust-hello/`](02-rust-hello/) — baca [`Dockerfile`](02-rust-hello/Dockerfile) dan [`src/main.rs`](02-rust-hello/src/main.rs).

```bash
cd ../02-rust-hello

# 1. Build & jalankan
docker build -t rust-hello:1.0 .
docker run -d --name rust-hello -p 8080:8080 rust-hello:1.0
curl http://localhost:8080

# 2. Investigasi ukuran & isi layer image!
docker images rust-hello
docker history rust-hello:1.0
```
> 🔎 **Amati hasil `docker images`:** ukuran image >1 GB karena seluruh compiler Rust
> (`rust:1-slim`) ikut terbawa, padahal binary-nya sendiri hanya beberapa MB.
> Catat ukuran ini—di **Level 3** kita perkecil jadi **~35 MB** dengan *multi-stage build*!

> ⚠️ Perhatikan di `src/main.rs`: server bind ke `0.0.0.0`, bukan `127.0.0.1`
> (ingat alasan di [Modul 05](materi/05-volume-network-debug.md#kenapa-0000-wajib-di-dalam-container-bukan-127001)).

Bersihkan: `docker rm -f rust-hello`

---

### Latihan C — Laravel + SQLite

📁 [`03-laravel-sqlite/`](03-laravel-sqlite/) — baca [`Dockerfile`](03-laravel-sqlite/Dockerfile).

**Langkah 1 — Buat proyek Laravel memakai container Composer** (tanpa install PHP/Composer di laptop!):
```bash
cd ../03-laravel-sqlite
docker run --rm -it \
  -v "$PWD":/app -w /app \
  -u "$(id -u):$(id -g)" \
  -e COMPOSER_HOME=/tmp/composer \
  composer:2 create-project laravel/laravel src
```
Pahami tiap flag yang baru kamu ketik (dari Modul 03 & 05):
- `--rm` → hapus container Composer begitu selesai membuat proyek
- `-v "$PWD":/app` → **Bind Mount** folder saat ini ke `/app` di container
- `-w /app` → set working directory ke `/app`
- `-u "$(id -u):$(id -g)"` → agar folder `src/` dimiliki user kamu, bukan `root`

**Langkah 2 — Build & jalankan:**
```bash
docker build -t laravel-basic:1.0 .
docker run -d --name laravel-basic -p 8000:8000 laravel-basic:1.0
```
Buka http://localhost:8000 → halaman welcome Laravel tampil 🎉

**Langkah 3 — Jalankan perintah Artisan lewat `docker exec`:**
```bash
docker exec -it laravel-basic php artisan about
docker exec -it laravel-basic php artisan route:list
```
> `php artisan serve` + SQLite di dalam image cocok untuk belajar konsep dasar.
> Di Level 2 kita upgrade ke arsitektur sungguhan: **Nginx + PHP-FPM + MySQL + Redis**.

Bersihkan: `docker rm -f laravel-basic`

---

## 💾 Praktik Volume & Network (Hari 8)

Pastikan sudah membaca [Modul 05](materi/05-volume-network-debug.md) sebelum menjalankan lab ini.

### Praktik 1 — Bind Mount (Live Edit Tanpa Rebuild)
```bash
mkdir -p ~/docker-html && echo "<h1>Versi 1</h1>" > ~/docker-html/index.html
docker run -d --name web -p 8080:80 -v ~/docker-html:/usr/share/nginx/html:ro nginx:alpine
curl http://localhost:8080

echo "<h1>Versi 2 — langsung berubah!</h1>" > ~/docker-html/index.html
curl http://localhost:8080          # langsung update tanpa rebuild/restart!

docker rm -f web
```
(`:ro` = *read-only*, container hanya boleh membaca folder tersebut.)

### Praktik 2 — Named Volume (Data Bertahan Walau Container Dihapus)
```bash
docker volume create catatan
docker run --rm -v catatan:/data alpine sh -c 'echo "data penting" > /data/a.txt'
# Container pertama sudah DIHAPUS oleh --rm, sekarang baca dari container BARU:
docker run --rm -v catatan:/data alpine cat /data/a.txt   # "data penting" masih ada! ✅
docker volume inspect catatan
docker volume rm catatan
```

### Praktik 3 — User-Defined Network (Koneksi Antar Container Pakai Nama)
```bash
docker network create belajar-net
docker run -d --name server --network belajar-net nginx:alpine
docker run --rm --network belajar-net alpine wget -qO- http://server   # panggil lewat NAMA!
docker network inspect belajar-net    # lihat IP internal yang dibagi Docker
docker rm -f server && docker network rm belajar-net
```

---

## 🗄️ Praktik Database di Container (Hari 9)

📁 **[`04-databases/README.md`](04-databases/README.md)** — praktik menjalankan
**PostgreSQL, MySQL, Redis, MongoDB**, plus menghubungkan **Adminer** dalam
satu network dengan data persisten di Named Volume.

---

## 🏆 Tantangan Level 1 (Hari 10 — Tanpa Contekan!)

Selesaikan 5 tantangan ini untuk memastikan fundamentalmu benar-benar lengket:

1. **Node + ENV & Timezone:** Buat Dockerfile untuk aplikasi Node yang punya endpoint `/time` yang mengembalikan waktu sekarang. Set `TZ=Asia/Jakarta` saat `docker run` tanpa mengubah kode.
2. **Multi-Instance dari 1 Image (Rust):** Ubah `rust-hello` agar membaca env `APP_NAME` dan menampilkannya di JSON response. Jalankan **2 container sekaligus** dari image yang sama: container A di port `8081` (`APP_NAME=Toko-A`), container B di port `8082` (`APP_NAME=Toko-B`).
3. **Uji Persistensi PostgreSQL:** Jalankan PostgreSQL dengan Named Volume `uji-pg`, buat tabel & insert 3 baris data, hapus container dengan `docker rm -f`, jalankan container PostgreSQL baru dengan volume `uji-pg` → buktikan 3 baris data masih utuh.
4. **Koneksi Antar Container:** Buat network `toko-net`, jalankan MySQL (tanpa `-p`!) dan Adminer (`-p 8081:8080`) di `toko-net`. Login ke MySQL lewat Adminer di browser menggunakan nama container MySQL.
5. **Simulasi Debugging:** Jalankan `docker run -d --name broken node:24-alpine node file-tidak-ada.js`. Gunakan SOP Debugging 5 langkah (`docker ps -a` → `docker logs`) untuk mengidentifikasi Exit Code dan pesan errornya, lalu hapus container-nya.

---

## ✅ Checklist Lulus Level 1

Sebelum naik ke Level 2, pastikan kamu bisa menjawab/melakukan semuanya tanpa ragu:

- [ ] Bisa menjelaskan dengan analogi: **Image, Container, Layer/CoW, Volume, Network, Daemon**
- [ ] Paham perbedaan **Container vs VM** dan kenapa container ringan
- [ ] Paham flow di balik `docker run`, `docker build` (layer caching), port mapping, dan DNS internal
- [ ] Hafal fungsi perintah: `run`, `ps`, `logs`, `exec`, `stop`, `start`, `rm`, `rmi`, `build`, `images`, `inspect`, `volume`, `network`
- [ ] Bisa membedakan: `run` vs `start` vs `exec`, `stop` vs `kill`, `RUN` vs `CMD` vs `ENTRYPOINT`, `EXPOSE` vs `-p`, `ENV` vs `ARG`
- [ ] Paham kenapa aplikasi di container harus bind ke `0.0.0.0` dan kenapa `localhost` di container berbeda dengan host
- [ ] Bisa menjalankan Node, Rust, Laravel, dan 4 database (Postgres, MySQL, Redis, MongoDB) lewat Docker

➡️ Siap naik level? Lanjut ke **[Level 2 — Intermediate](../02-intermediate/README.md)**
