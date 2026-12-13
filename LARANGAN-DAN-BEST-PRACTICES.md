# ⛔ Larangan Wajib Dihindari di Docker (Anti-Bencana & Best Practices)

Panduan ini merangkum **kesalahan paling sering dan paling berbahaya** saat
menggunakan Docker—mulai dari kehilangan data database, password bocor,
koneksi gagal, hingga disk penuh 100%.

Baca dan jadikan kebiasaan sejak Level 1 supaya proyek **Laravel, Node.js,
Rust, dan Database** kamu aman dari masalah.

---

## 🔴 Kategori 1 — Larangan Fatal Soal Data (Risiko Data Hilang Permanen!)

### 1. ❌ Menjalankan Database TANPA Volume
- **💥 Akibat:** Begitu container dihapus (`docker rm`) atau di-upgrade versinya,
  **seluruh tabel & data database hilang permanen!**
- **✅ Cara Benar:** Selalu pasang **Named Volume** pada folder data database:
  - PostgreSQL: `-v pgdata:/var/lib/postgresql/data`
  - MySQL: `-v mysqldata:/var/lib/mysql`
  - MongoDB: `-v mongodata:/data/db`
  - Redis: `-v redisdata:/data`

### 2. ❌ Asal Mengetik `docker compose down -v` atau `docker system prune --volumes`
- **💥 Akibat:** Flag **`-v` / `--volumes`** menghapus semua volume beserta **seluruh isi database** tanpa konfirmasi panjang! Banyak developer tidak sengaja menghapus database lokal/staging karena kebiasaan mengetik `-v`.
- **✅ Cara Benar:**
  - Untuk stop biasa, cukup **`docker compose down`** (tanpa `-v`).
  - Hanya gunakan `-v` jika kamu memang 100% berniat **mereset database dari nol**.

### 3. ❌ Mematikan Database dengan `docker kill` (atau `docker rm -f` di Production)
- **💥 Akibat:** `docker kill` mengirim `SIGKILL` (cabut listrik mendadak). Transaksi
  yang sedang ditulis ke disk bisa putus di tengah jalan dan memicu **korupsi data**.
- **✅ Cara Benar:** Gunakan **`docker stop`** (mengirim `SIGTERM`, memberi waktu
  database menyelesaikan transaksi dan *flush* data ke disk dengan bersih).

### 4. ❌ Mengedit Kode/File Langsung di Dalam Container lalu Berharap Permanen
- **💥 Akibat:** Edit lewat `docker exec -it app vi ...` hanya tersimpan di **Container Layer**.
  Saat container dibuat ulang, semua perubahan **raib**.
- **✅ Cara Benar:** Edit kode di laptop (lewat **Bind Mount** saat development), atau
  rebuild **Image** untuk perubahan permanen.

---

## 🔴 Kategori 2 — Larangan Keamanan & Rahasia (Risiko Bocor / Diretas!)

### 5. ❌ Memasukkan File `.env` atau Password ke Dalam Dockerfile / Image
```dockerfile
# ❌ SANGAT DILARANG!
COPY .env .
ENV DB_PASSWORD=rahasia_production
```
- **💥 Akibat:** Siapa pun yang punya akses ke image (termasuk lewat `docker history`
  atau `docker inspect`) bisa **langsung membaca semua password, API key, dan `APP_KEY`**!
  Meski kamu hapus `.env` di layer berikutnya (`RUN rm .env`), file itu **tetap ada**
  di layer sebelumnya!
- **✅ Cara Benar:**
  - Masukkan `.env` ke dalam **`.dockerignore`** dan **`.gitignore`**.
  - Kirim rahasia hanya saat **Run Time** lewat `-e`, `--env-file`, atau **Docker Secrets**.

### 6. ❌ Lupa Membuat File `.dockerignore`
- **💥 Akibat:**
  1. `.env` dan `.git` ikut masuk ke image (**kebocoran rahasia & source history**).
  2. `node_modules/` (Node), `vendor/` (Laravel), `target/` (Rust) dari laptop ikut
     dikirim ke Docker Daemon → build lemot & binary OS laptop menimpa versi Linux di container!
- **✅ Cara Benar:** Selalu buat `.dockerignore` di samping setiap `Dockerfile`.

### 7. ❌ Membuka Port Database ke Publik (`0.0.0.0`) di Server Production
```yaml
# ❌ BAHAYA di server VPS! (otomatis bind ke 0.0.0.0, bahkan bisa melewati firewall UFW!)
ports:
  - "3306:3306"
  - "5432:5432"
  - "6379:6379"
```
- **💥 Akibat:** Database (terutama **Redis tanpa password**, MySQL, Postgres, MongoDB)
  langsung terbuka ke seluruh internet dan diserang bot dalam hitungan menit!
  > ⚠️ **Fakta penting Linux:** Docker memanipulasi `iptables` langsung, sehingga
  > port yang di-publish dengan `-p 3306:3306` **sering melewati aturan firewall UFW!**
- **✅ Cara Benar:**
  - Di production: **jangan publish port database sama sekali!** Taruh di network
    `internal: true` (lihat Level 3).
  - Jika terpaksa membuka port untuk debug lokal/SSH tunnel, ikat khusus ke loopback:
    **`127.0.0.1:5432:5432`**.

### 8. ❌ Menjalankan Container Production sebagai `root`
- **💥 Akibat:** Jika aplikasi (PHP/Node/Rust) punya celah keamanan dan berhasil
  ditembus penyerang, penyerang langsung punya hak **`root`** di dalam container
  (dan memperbesar risiko *container escape*).
- **✅ Cara Benar:** Gunakan instruksi **`USER`** non-root di Dockerfile:
  - Node: `USER node`
  - Laravel/PHP: `USER www-data`
  - Rust: `gcr.io/distroless/cc-debian12:nonroot` + `USER nonroot:nonroot`

### 9. ❌ Meng-mount `/var/run/docker.sock` ke Container Sembarangan
- **💥 Akibat:** Container yang bisa mengakses `docker.sock` pada dasarnya punya
  **kontrol `root` penuh terhadap seluruh server host**.
- **✅ Cara Benar:** Jangan pernah mount `docker.sock` ke container aplikasi web/API
  (Laravel, Node, Rust). Hanya alat infrastruktur khusus (seperti reverse proxy
  terpercaya/monitoring) dengan `:ro` bila benar-benar perlu.

---

## 🟠 Kategori 3 — Larangan Jaringan & Koneksi (Sumber 80% Error Pemula!)

### 10. ❌ Memakai `localhost` / `127.0.0.1` untuk Koneksi Antar Container
```dotenv
# ❌ SALAH di dalam container Laravel / Node / Rust!
DB_HOST=127.0.0.1
```
- **💥 Akibat:** `ECONNREFUSED` / `Connection refused`! Karena di dalam container,
  `localhost` berarti **container itu sendiri**, bukan laptop dan bukan container database.
- **✅ Cara Benar:** Pakai **nama container / nama service** di network yang sama:
  `DB_HOST=mysql` / `DB_HOST=postgres` / `REDIS_HOST=redis`.

### 11. ❌ Aplikasi Hanya Listen di `127.0.0.1` di Dalam Container
- **💥 Akibat:** Container jalan (`Up`), tidak ada error di log, tapi saat dibuka
  dari browser `http://localhost:8000` muncul `Empty reply from server` / `Connection reset`.
- **✅ Cara Benar:** Bind aplikasi ke **`0.0.0.0`**:
  - Laravel: `php artisan serve --host=0.0.0.0 --port=8000`
  - Node: `app.listen(3000, '0.0.0.0')`
  - Rust: `TcpListener::bind("0.0.0.0:8080")`

### 12. ❌ Memakai Default `bridge` Network untuk Multi-Container
- **💥 Akibat:** Container tidak bisa saling memanggil lewat nama (`ping postgres` gagal)
  karena default `bridge` **tidak punya DNS internal otomatis**.
- **✅ Cara Benar:** Buat network sendiri (`docker network create nama-net`) atau
  gunakan **Docker Compose** (otomatis membuat network custom).

### 13. ❌ Salah Mengira `EXPOSE` Sudah Membuka Port
- **💥 Akibat:** Menulis `EXPOSE 3000` di Dockerfile lalu lupa `-p 3000:3000` saat
  `docker run` → web tidak bisa diakses dari laptop.
- **✅ Cara Benar:** Ingat: `EXPOSE` = catatan dokumentasi; **`-p HOST:CONTAINER`** = buka port sungguhan.

### 14. ❌ Salah Urutan Flag di Perintah `docker run`
```bash
# ❌ SALAH: flag -p dan -e di belakang nama image!
docker run nginx:alpine -p 8080:80
```
- **💥 Akibat:** Docker mengira `-p 8080:80` adalah perintah untuk dijalankan di dalam
  Nginx → container langsung crash!
- **✅ Cara Benar:** Taruh **semua flag Docker SEBELUM nama image**:
  `docker run -p 8080:80 nginx:alpine`.

---

## 🟠 Kategori 4 — Larangan Dockerfile & Build (Penyebab Build Lemot & Image Gendut!)

### 15. ❌ Memakai Tag `:latest` di Dockerfile atau Compose
```dockerfile
# ❌ BAHAYA: bulan depan bisa diam-diam naik versi mayor & bikin breaking change!
FROM postgres:latest
FROM node:latest
```
- **💥 Akibat:** Hari ini proyek jalan, 3 bulan lagi saat build ulang di server
  tiba-tiba rusak (misal PostgreSQL naik dari 16 ke 17 sehingga folder data lama tidak kompatibel!).
- **✅ Cara Benar:** Selalu **pin versi** yang jelas: `postgres:17-alpine`, `node:24-alpine`,
  `php:8.4-fpm-alpine`, `mysql:8.4`, `rust:1-slim-bookworm`.

### 16. ❌ `COPY . .` Sebelum Install Dependency
```dockerfile
# ❌ LAMBAT: setiap edit 1 karakter kode, npm install / composer install diulang dari nol!
COPY . .
RUN npm install
```
- **💥 Akibat:** Build cache selalu rusak setiap kali kamu mengedit kode.
- **✅ Cara Benar:** Salin file manifest dependency dulu (`package*.json` / `composer.*` /
  `Cargo.toml`) → install → **baru** `COPY . .`.

### 17. ❌ Menjalankan `php artisan migrate` / Database Query di Instruksi `RUN`
- **💥 Akibat:** Build gagal karena pada saat **Build Time**, container database belum
  ada dan jaringan belum terhubung.
- **✅ Cara Benar:** Jalankan migrasi saat **Run Time** (lewat `docker exec` saat dev,
  atau lewat `entrypoint.sh` / release job saat production).

### 18. ❌ Membawa Compiler & Dev Tools ke Image Production
- **💥 Akibat:** Image Rust membengkak >1 GB (padahal binary-nya cuma ~15 MB),
  image Node penuh `devDependencies`, image Laravel membawa Composer & Node/Vite.
  Selain boros bandwidth & lambat deploy, makin banyak tools = makin banyak celah keamanan (CVE).
- **✅ Cara Benar:** Pakai **Multi-Stage Build** (Level 3), `npm ci --omit=dev`,
  dan `composer install --no-dev`.

### 19. ❌ Menggabungkan Banyak Service ke Dalam 1 Container ("Fat Container")
- **💥 Akibat:** Menaruh Nginx + PHP-FPM + MySQL + Redis dalam 1 container
  menghilangkan semua keunggulan Docker: susah debug log, susah upgrade versi salah
  satu komponen, dan tidak bisa di-scale terpisah.
- **✅ Cara Benar:** Prinsip **1 Container = 1 Tanggung Jawab**. Hubungkan dengan
  Docker Network / Docker Compose.

### 20. ❌ Memakai Shell Form untuk `CMD` Aplikasi Server
```dockerfile
# ❌ KURANG BAIK: dibungkus /bin/sh -c, `docker stop` jadi lambat (tunggu 10 dtk lalu kill!)
CMD node src/index.js
```
- **💥 Akibat:** Proses `node`/`php-fpm`/`rust-api` bukan PID 1, sehingga sinyal
  `SIGTERM` dari `docker stop` tidak diterima → graceful shutdown gagal.
- **✅ Cara Benar:** Pakai **Exec Form**: `CMD ["node", "src/index.js"]`.

---

## 🟡 Kategori 5 — Larangan Operasional & Resource (Agar Laptop/Server Tidak Penuh!)

### 21. ❌ Membiarkan Log Container Tanpa Rotasi di Production
- **💥 Akibat:** Secara default, Docker menyimpan log JSON **tanpa batas ukuran**.
  Setelah beberapa minggu/bulan, file log membengkak puluhan GB hingga **disk server penuh 100%**
  dan seluruh aplikasi mati!
- **✅ Cara Benar:** Selalu atur rotasi log di Compose production:
  ```yaml
  logging:
    driver: json-file
    options:
      max-size: "10m"
      max-file: "3"
  ```

### 22. ❌ Tidak Pernah Mengecek Pemakaian Disk Docker di Laptop
- **💥 Akibat:** Setelah sering `docker build` (terutama Rust & Node), sisa dangling
  image, container `Exited`, dan build cache diam-diam bisa memakan **20–50 GB** SSD!
- **✅ Cara Benar:** Cek rutin dengan **`docker system df`**, lalu bersihkan dengan
  aman memakai `docker container prune`, `docker image prune`, dan `docker builder prune`
  *(tanpa `--volumes` jika masih butuh data DB)*.

### 23. ❌ Menjalankan Container Tanpa Batas Resource di Production
- **💥 Akibat:** Satu container mengalami *memory leak* → memakan seluruh RAM server
  → mematikan database dan container lain di host yang sama!
- **✅ Cara Benar:** Pasang limit resource (`--memory`, `--cpus` atau
  `deploy.resources.limits` di Compose).

### 24. ❌ Mengabaikan Permission User (`root`) saat Bind Mount di Linux
- **💥 Akibat:** Folder hasil `composer create-project`, `npm install`, atau `cargo`
  di laptop dimiliki `root:root` → editor/IDE tidak bisa mengedit atau menghapus file.
- **✅ Cara Benar:** Tambahkan `-u "$(id -u):$(id -g)"` saat menjalankan tool lewat
  `docker run`, atau samakan UID/GID user di Dockerfile dev.

### 25. ❌ Menggunakan `depends_on` Biasa dan Mengira Database Sudah Siap
- **💥 Akibat:** Container aplikasi menyala 0,5 detik setelah container MySQL/Postgres
  mulai start (padahal DB butuh 5–15 detik untuk siap) → aplikasi langsung crash!
- **✅ Cara Benar:** Pasang **`healthcheck`** pada database + **`depends_on: condition: service_healthy`** (Level 2).

---

## 📋 10 Aturan Emas Anti-Masalah (Ringkasan Cepat)

| # | Selalu Lakukan (✅) | Jangan Pernah (❌) |
|---|---|---|
| 1 | Pasang **Named Volume** untuk setiap database | Simpan data DB tanpa volume |
| 2 | Pakai `docker compose down` (tanpa `-v`) | Asal ketik `down -v` atau `prune --volumes` |
| 3 | Taruh `.env` di `.dockerignore` & kirim saat Run Time | `COPY .env` atau hardcode password di Dockerfile |
| 4 | Pin versi image (`postgres:17-alpine`, `node:24-alpine`) | Pakai tag `:latest` di proyek nyata |
| 5 | Bind aplikasi ke `0.0.0.0` di dalam container | Bind ke `127.0.0.1` |
| 6 | Konek antar container pakai **nama service** (`DB_HOST=mysql`) | Pakai `localhost` antar container |
| 7 | `COPY` file dependency dulu → install → baru `COPY . .` | `COPY . .` sebelum `npm`/`composer install` |
| 8 | Jalankan container production sebagai **non-root** (`USER`) | Jalankan app production sebagai `root` |
| 9 | Isolasi port database di server (`internal: true` / `127.0.0.1:...`) | Publish `3306`/`5432`/`6379` ke `0.0.0.0` di VPS |
| 10 | Atur rotasi log (`max-size`) & cek `docker system df` rutin | Biarkan log & cache menumpuk sampai disk penuh |
