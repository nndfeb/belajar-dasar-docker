# 📝 Kuis Evaluasi Docker & Studi Kasus Nyata (30 Soal + Pembahasan)

Gunakan kuis ini untuk menguji seberapa kuat pemahamanmu di **Level 1 (Basic)**,
**Level 2 (Intermediate)**, dan **Level 3 (Advanced)**.

**Cara mengerjakan:**
1. Jawab dulu semua soal di kertas/pikiran **tanpa membuka `🔑 Kunci Jawaban`**.
2. Cocokkan jawabanmu dan baca **penjelasannya** (bukan cuma huruf A/B/C!).
3. Hitung skormu menggunakan tabel penilaian di bagian paling bawah.

---

## 🟢 Bagian 1 — Level BASIC (10 Soal · Fundamental, CLI, Dockerfile, Volume, Network)

### Soal 1 (Konsep)
Kenapa container Docker bisa menyala dalam < 1 detik sementara Virtual Machine (VM) butuh puluhan detik?
- A. Karena container tidak memakai RAM
- B. Karena container tidak mem-boot Guest OS baru, melainkan berbagi Kernel OS Host
- C. Karena container hanya bisa menjalankan 1 file kecil
- D. Karena container mematikan firewall host

### Soal 2 (CLI — Jebakan Urutan Argumen)
Perhatikan perintah berikut:
```bash
docker run --rm alpine -e APP=toko env
```
Apa yang terjadi saat perintah ini dijalankan?
- A. Menampilkan daftar environment variable termasuk `APP=toko`
- B. Berjalan normal di background
- C. Error, karena `-e` ditaruh setelah nama image `alpine` sehingga dianggap perintah di dalam container
- D. Menghapus image `alpine`

### Soal 3 (Siklus Hidup & Copy-on-Write)
Kamu menjalankan container `web` dari `nginx:alpine`, lalu mengubah `index.html` lewat `docker exec`. Kemudian kamu menjalankan `docker stop web` lalu `docker start web`. Apakah perubahan `index.html` masih ada? Bagaimana jika kamu menjalankan `docker rm -f web` lalu `docker run --name web ...`?
- A. Hilang saat `stop`; hilang saat `rm`
- B. Masih ada saat `stop` → `start`; **hilang** saat `rm` → `run` baru
- C. Masih ada di kedua kasus karena tersimpan di Image
- D. Hilang saat `stop`; muncul lagi saat `run`

### Soal 4 (Exit Code)
Saat kamu menjalankan `docker ps -a`, container Laravel-mu berstatus `Exited (126)`. Apa kemungkinan penyebab paling tepat?
- A. Aplikasi kehabisan RAM (OOM Killed)
- B. File `entrypoint.sh` tidak memiliki izin eksekusi (`chmod +x`)
- C. Perintah di `CMD` tidak ditemukan (`bash` tidak ada)
- D. Container berhenti dengan normal

### Soal 5 (Dockerfile — Build Time vs Run Time)
Mana instruksi berikut yang **SALAH** ditaruh di `Dockerfile` karena dijalankan saat **Build Time**?
- A. `RUN npm install`
- B. `RUN cargo build --release`
- C. `RUN php artisan migrate --force` (ke MySQL)
- D. `WORKDIR /var/www/html`

### Soal 6 (Dockerfile — `EXPOSE` vs `-p`)
Di dalam `Dockerfile` Node.js sudah tertulis `EXPOSE 3000`. Lalu kamu jalankan `docker run -d --name api my-node:1.0`. Kenapa `curl http://localhost:3000` di laptop gagal?
- A. Karena Node.js tidak mendukung port 3000
- B. Karena `EXPOSE` hanya dokumentasi, belum ada `-p 3000:3000` untuk membuka port ke host
- C. Karena lupa menambahkan `-it`
- D. Karena `my-node:1.0` harus memakai tag `:latest`

### Soal 7 (Dockerfile — Layer Caching)
Urutan mana yang membuat rebuild **paling cepat** ketika kamu sering mengedit file di folder `src/`?
- A. `FROM` → `COPY . .` → `RUN npm install` → `CMD`
- B. `FROM` → `RUN npm install` → `COPY package*.json ./` → `COPY . .`
- C. `FROM` → `COPY package*.json ./` → `RUN npm install` → `COPY . .` → `CMD`
- D. Semua sama cepatnya

### Soal 8 (Perintah Mirip)
Container PostgreSQL bernama `pg-dev` sedang **berjalan (`Up`)**. Kamu ingin masuk ke CLI `psql` di dalamnya tanpa membuat container baru. Perintah mana yang benar?
- A. `docker run -it pg-dev psql -U app`
- B. `docker start -it pg-dev psql -U app`
- C. `docker exec -it pg-dev psql -U app`
- D. `docker attach pg-dev psql -U app`

### Soal 9 (Network)
Container `api` dan `postgres` dijalankan di network custom `toko-net`. Container `postgres` di-publish dengan `-p 5433:5432`. Dari dalam container `api`, alamat mana yang benar untuk konek ke PostgreSQL?
- A. `localhost:5432`
- B. `localhost:5433`
- C. `postgres:5433`
- D. `postgres:5432`

### Soal 10 (Jebakan Bind Address)
Container Rust-mu `Up`, `docker logs` bersih, `-p 8080:8080` sudah dipasang, tapi `curl http://localhost:8080` selalu `Empty reply from server`. Di `src/main.rs` tertulis `TcpListener::bind("127.0.0.1:8080")`. Apa solusinya?
- A. Ubah `-p 8080:8080` jadi `-p 8080:80`
- B. Ubah bind di `src/main.rs` menjadi `"0.0.0.0:8080"`
- C. Tambahkan `EXPOSE 8080` di Dockerfile
- D. Hapus volume container

<details>
<summary>🔑 Kunci Jawaban & Pembahasan Bagian 1 (Basic)</summary>

1. **B** — Container berbagi Kernel Linux dari host dan hanya mengisolasi proses via Namespaces & cgroups (analogi Apartemen vs Rumah).
2. **C** — Semua flag Docker (`-e`, `-p`, `-v`, `--rm`) wajib di **sebelum** nama image. Yang benar: `docker run --rm -e APP=toko alpine env`.
3. **B** — `stop` & `start` memakai container (Container Layer) yang sama sehingga perubahan bertahan. `rm` menghancurkan Container Layer permanen.
4. **B** — `126` = tidak executable (`permission denied`). (`137` = SIGKILL/OOM, `127` = command not found, `0` = normal).
5. **C** — Saat `docker build` (Build Time), container database MySQL belum ada/terhubung. Migrasi dilakukan saat **Run Time**.
6. **B** — `EXPOSE` hanya metadata dokumentasi. Port baru benar-benar diteruskan ke host dengan `-p HOST:CONTAINER`.
7. **C** — Salin daftar dependency dulu → install → baru salin source code. Selama `package.json` tidak berubah, layer `npm install` selalu `CACHED`.
8. **C** — `docker exec` menjalankan perintah baru di dalam container yang **sedang berjalan**.
9. **D** — Antar container di network yang sama memakai **`<nama_container>:<port_internal>`** (`postgres:5432`), **bukan** `localhost` dan **bukan** port host `5433`!
10. **B** — `127.0.0.1` hanya menerima koneksi dari dalam container itu sendiri; harus `0.0.0.0` agar koneksi dari port forwarding bisa masuk.

</details>

---

## 🟡 Bagian 2 — Level INTERMEDIATE (8 Soal · Docker Compose & Dev Environment)

### Soal 11 (Prioritas Environment Variable)
Di `compose.yaml` sebuah service Node.js punya:
- `ENV PORT=3000` di `Dockerfile`
- `env_file: .env` (isi: `PORT=4000`)
- `environment: ["PORT=5000"]`
Saat `docker compose up -d`, nilai `process.env.PORT` di dalam container adalah:
- A. `3000`
- B. `4000`
- C. `5000`
- D. Error karena duplikat

### Soal 12 (`depends_on`)
Kenapa menulis `depends_on: [mysql]` saja **sering tetap menyebabkan error** `Connection refused` pada aplikasi Laravel saat baru pertama kali dinyalakan?
- A. Karena Laravel tidak mendukung `depends_on`
- B. Karena `depends_on` default (`service_started`) hanya menunggu container MySQL *mulai start*, bukan menunggu MySQL *siap menerima koneksi*
- C. Karena MySQL tidak boleh masuk ke `depends_on`
- D. Karena `depends_on` hanya bekerja di Kubernetes

### Soal 13 (Escaping `$$` di Compose)
Di dalam `compose.yaml`, kamu menulis healthcheck MySQL:
```yaml
test: ["CMD-SHELL", "mysqladmin ping -h 127.0.0.1 -uroot -p$MYSQL_ROOT_PASSWORD"]
```
Kenapa perintah di atas lebih aman ditulis dengan **double dollar** `$$MYSQL_ROOT_PASSWORD`?
- A. Agar password dienkripsi otomatis
- B. Agar Docker Compose tidak menginterpolasi variabel itu dari `.env` host, melainkan mengirim literal `$MYSQL_ROOT_PASSWORD` ke shell di dalam container MySQL
- C. Karena sintaks YAML melarang tanda `$` tunggal
- D. Supaya MySQL berjalan lebih cepat

### Soal 14 (`down` vs `down -v`)
Kamu ingin mematikan seluruh stack proyek Laravel (`app`, `web`, `mysql`, `redis`) untuk istirahat sore ini, dan besok mau melanjutkan dengan **semua data MySQL tetap utuh**. Perintah mana yang **HARUS** kamu pakai?
- A. `docker compose down -v`
- B. `docker compose down`
- C. `docker system prune -a --volumes`
- D. `docker compose rm -f`

### Soal 15 (Trik `node_modules` di Bind Mount)
Di `compose.yaml` proyek Node.js dev:
```yaml
volumes:
  - ./:/app
  - /app/node_modules
```
Apa fungsi baris kedua (`- /app/node_modules`)?
- A. Menghapus `node_modules` setiap container start
- B. Membuat *anonymous volume* agar folder `/app/node_modules` milik container tidak tertimpa/kosong oleh bind mount `./:/app` dari laptop
- C. Meng-upload `node_modules` ke Docker Hub
- D. Membatasi ukuran `node_modules` maksimal 100 MB

### Soal 16 (Rust di Docker Dev)
Kenapa di proyek Rust development (`02-intermediate/03-rust-postgres/compose.yaml`) kita memasang 2 named volume tambahan (`cargo-registry` dan `cargo-target`)?
- A. Agar PostgreSQL bisa membaca kode Rust
- B. Agar download crate dan hasil kompilasi tersimpan antar restart/rebuild sehingga recompile tidak mulai dari nol berulang kali
- C. Agar binary Rust otomatis ter-deploy ke server
- D. Karena `cargo-watch` error jika tidak ada 2 volume itu

### Soal 17 (Permission File Laravel di Linux)
Saat kamu menjalankan `composer create-project` lewat container di Linux, semua file di folder `src/` di laptopmu menjadi milik `root:root` sehingga VS Code gagal menyimpannya. Bagaimana cara mencegahnya?
- A. Menjalankan VS Code sebagai `sudo`
- B. Menyamakan `UID` dan `GID` user di container dengan user laptop (`-u "$(id -u):$(id -g)"` atau build arg `UID`/`GID` di Dockerfile)
- C. Mengubah semua file jadi `chmod 777` setiap kali selesai coding
- D. Mematikan Docker Daemon

### Soal 18 (Multi-File Compose)
Di folder proyekmu ada `compose.yaml`, `compose.override.yaml` (dev), dan `compose.prod.yaml` (prod). Perintah mana yang **hanya** menggabungkan `compose.yaml` + `compose.prod.yaml` tanpa memuat `compose.override.yaml`?
- A. `docker compose up -d --prod`
- B. `docker compose -f compose.yaml -f compose.prod.yaml up -d`
- C. `docker compose up -d`
- D. `docker compose -f compose.prod.yaml up -d`

<details>
<summary>🔑 Kunci Jawaban & Pembahasan Bagian 2 (Intermediate)</summary>

11. **C** — Prioritas dari terkuat: CLI `-e` > `environment:` > `env_file:` > `Dockerfile ENV`. Jadi `5000` menang!
12. **B** — MySQL butuh 5–15 detik untuk inisialisasi setelah container start. Solusinya: pasang `healthcheck` di MySQL + `depends_on: { mysql: { condition: service_healthy } }`.
13. **B** — Satu `$` dibaca oleh Docker Compose sebelum dikirim ke container; dua `$$` di-escape menjadi satu `$` untuk dievaluasi shell di dalam container.
14. **B** — `docker compose down` menghapus container & network saja; Named Volume database tetap aman! Jangan pernah asal pakai `-v`.
15. **B** — Bind mount `./:/app` akan menimpa seluruh `/app`; anonymous volume `/app/node_modules` melindungi folder dependency hasil `npm install` di dalam container.
16. **B** — Tanpa cache `cargo-registry` & `cargo-target`, Rust akan mengunduh dan meng-compile ulang semua crate dari nol setiap container dibuat ulang.
17. **B** — Menyamakan UID/GID user container dengan user host (`id -u` & `id -g`) adalah solusi bersih dan aman (jangan `chmod 777`!).
18. **B** — Begitu flag `-f` ditulis eksplisit, `compose.override.yaml` tidak dimuat otomatis.

</details>

---

## 🔴 Bagian 3 — Level ADVANCED (7 Soal · Multi-Stage, Keamanan, Production, BuildKit)

### Soal 19 (Ukuran Image & `COPY --chown`)
Perhatikan 2 potongan Dockerfile Laravel production berikut:
```dockerfile
# Potongan X                              # Potongan Y
COPY --from=vendor /app /app              COPY --from=vendor --chown=www-data:www-data /app /app
RUN chown -R www-data:www-data /app
```
Jika folder `/app` berukuran 120 MB, mana yang ukuran image akhirnya jauh lebih kecil dan kenapa?
- A. Sama saja (~120 MB)
- B. **Potongan Y** (~120 MB), sedangkan Potongan X menjadi ~240 MB karena `RUN chown -R` menyalin ulang semua file ke layer baru (Copy-on-Write)
- C. Potongan X lebih kecil karena `RUN` mengompres file
- D. Potongan Y error karena `COPY` tidak punya flag `--chown`

### Soal 20 (Rahasia Saat Build)
Tim kamu butuh token `NPM_TOKEN` untuk mengunduh paket dari private npm registry saat `docker build`. Cara mana yang **PALING AMAN** agar token tidak bisa dibaca dari `docker history` maupun isi layer image?
- A. `ENV NPM_TOKEN=xxx`
- B. `ARG NPM_TOKEN` lalu `RUN echo "//registry/:_authToken=$NPM_TOKEN" > .npmrc && npm ci && rm .npmrc`
- C. `RUN --mount=type=secret,id=npmrc,target=/root/.npmrc npm ci --omit=dev`
- D. `COPY .npmrc /root/.npmrc` lalu hapus di akhir

### Soal 21 (Scope `ARG`)
```dockerfile
ARG PHP_VER=8.4
FROM php:${PHP_VER}-fpm-alpine
RUN echo "PHP=${PHP_VER}"
```
Apa yang dicetak oleh baris `RUN echo` di atas?
- A. `PHP=8.4`
- B. `PHP=` (kosong!), karena `ARG` sebelum `FROM` habis scope-nya setelah `FROM` kecuali dideklarasikan ulang `ARG PHP_VER` di dalam stage
- C. Build error saat baris `FROM`
- D. `PHP=latest`

### Soal 22 (Graceful Shutdown & Exec Form)
Kenapa untuk aplikasi server Node.js/Rust/PHP di production kita sangat dianjurkan memakai `CMD ["node", "src/index.js"]` daripada `CMD node src/index.js` atau `CMD ["npm", "start"]`?
- A. Karena Exec Form membuat Node berjalan 2x lebih cepat
- B. Agar proses `node` langsung menjadi **PID 1** dan menerima sinyal `SIGTERM` dari `docker stop` untuk *graceful shutdown* (tidak menunggu timeout 10 detik lalu di-`SIGKILL`)
- C. Karena `npm start` tidak bisa membaca port 3000
- D. Karena Shell Form tidak didukung di Alpine Linux

### Soal 23 (Keamanan Port Database di Server VPS Linux)
Di server VPS production (Ubuntu + UFW aktif blokir semua port kecuali 22, 80, 443), kamu menaruh `ports: ["5432:5432"]` pada service `postgres` di `compose.yaml`. Apakah port 5432 aman terblokir oleh UFW?
- A. Ya, UFW otomatis memblokir port 5432 dari internet
- B. **TIDAK!** Docker memanipulasi `iptables` langsung sehingga port yang di-publish ke `0.0.0.0` (`5432:5432`) sering melewati aturan UFW dan terbuka ke internet!
- C. Aman selama passwordnya panjang
- D. Hanya terbuka kalau memakai MySQL

### Soal 24 (Image Distroless & Healthcheck)
Image Rust production kamu memakai base image `gcr.io/distroless/cc-debian12:nonroot`. Kamu memasang `HEALTHCHECK CMD curl -f http://127.0.0.1:8080/health || exit 1`. Apa yang akan terjadi?
- A. Healthcheck selalu `healthy`
- B. Healthcheck akan **selalu gagal (`unhealthy`)** karena image distroless **tidak memiliki `sh` maupun `curl`**! Solusinya: sediakan subcommand healthcheck di dalam binary Rust sendiri (`["/usr/local/bin/rust-api", "healthcheck"]`)
- C. Docker otomatis menginstall `curl` saat runtime
- D. Container menolak untuk di-build

### Soal 25 (Operasional — Disk Penuh di Production)
Aplikasi production-mu berjalan lancar selama 2 bulan di VPS, lalu tiba-tiba seluruh server hang dengan error `no space left on device` padahal data database cuma 500 MB. Penyebab klasik Docker apa yang paling mungkin terjadi?
- A. Image Alpine membesar sendiri seiring waktu
- B. File log container (`json-file` driver) tidak diberi batas rotasi (`max-size` & `max-file`) sehingga membengkak puluhan GB!
- C. Network bridge memakan seluruh ruang disk
- D. Redis menyimpan log ke `/tmp`

<details>
<summary>🔑 Kunci Jawaban & Pembahasan Bagian 3 (Advanced)</summary>

19. **B** — Karena Copy-on-Write, `RUN chown -R` di layer baru menyalin seluruh file yang berubah metadata-nya sehingga menggandakan ukuran image! Selalu gunakan `COPY --chown`.
20. **C** — `--mount=type=secret` hanya memasang file rahasia selama instruksi `RUN` itu berjalan dan tidak pernah tersimpan di layer mana pun. (Opsi B & D tetap meninggalkan jejak di `docker history` / layer sebelumnya!)
21. **B** — `ARG` di atas `FROM` hanya berlaku untuk `FROM`. Deklarasikan ulang `ARG PHP_VER` setelah `FROM` untuk memakainya di dalam stage.
22. **B** — Shell Form (`/bin/sh -c`) dan `npm start` sering tidak meneruskan `SIGTERM` ke proses anak (`node`), sehingga setiap `docker stop` macet 10 detik lalu dipaksa `SIGKILL`.
23. **B** — Jangan publish port database di VPS! Taruh database di network `internal: true`, atau jika butuh tunnel lokal ikat ke `127.0.0.1:5432:5432`.
24. **B** — Keunggulan sekaligus konsekuensi distroless adalah tidak ada shell dan tidak ada tools CLI (`curl`/`wget`). Solusi elegan: tanam subcommand `healthcheck` di binary Rust-nya sendiri (lihat [`03-advanced/01-production-images/rust/src/main.rs`](03-advanced/01-production-images/rust/src/main.rs)).
25. **B** — Default logging driver Docker tidak punya batas ukuran. Wajib set `max-size: "10m"` dan `max-file: "3"` pada setiap service production!

</details>

---

## 🔥 Bagian 4 — 5 Studi Kasus Nyata ("Kamu Jadi DevOps — Pecahkan!")

Baca skenario berikut dan tuliskan **akar masalah** + **langkah perbaikannya** sebelum membuka kunci jawaban!

### Kasus 26 — Laravel + MySQL Gagal Start & Error Permission
Kamu baru memindahkan proyek Laravel ke Docker Compose (`web`, `app`, `mysql`).
Saat diakses di browser, muncul 2 error berurutan:
1. Pertama: `The stream or file "/var/www/html/storage/logs/laravel.log" could not be opened: Permission denied`
2. Setelah itu: `SQLSTATE[HY000] [2002] Connection refused` (padahal `docker compose ps` menunjukkan `mysql` berstatus `Up`).

**Pertanyaan:** Apa penyebab kedua masalah tersebut dan bagaimana memperbaikinya?

### Kasus 27 — Tragedi Upgrade PostgreSQL & Hilangnya `node_modules`
Seorang developer memakai `image: postgres:latest` tanpa volume untuk dev lokal, lalu suatu hari image terbaru rilis dan ia menjalankan `docker compose down && docker compose up -d`. Data 2 minggu hilang! Selain itu, di proyek Node.js-nya ia menambahkan `- ./:/app` di `compose.yaml` dan tiba-tiba muncul error `Cannot find module 'express'`.

**Pertanyaan:** Sebutkan **3 kesalahan fatal** di skenario ini beserta perbaikannya!

### Kasus 28 — Deploy Rust dari MacBook M2 ke VPS Ubuntu x86_64
Kamu membangun image Rust di MacBook M2 (`arm64`) pakai `FROM rust:1-slim` (1 stage). Ukuran imagenya **1,45 GB**. Setelah di-push dan di-pull di VPS Ubuntu Intel (`amd64`), container langsung crash dengan pesan:
`exec /app/target/release/rust-api: exec format error`.

**Pertanyaan:** Kenapa muncul `exec format error` dan bagaimana membuat image jadi ~35 MB sekaligus jalan mulus di VPS `amd64`?

### Kasus 29 — Build CI Lambat 6 Menit & Kebocoran `.env`
Setiap kali tim mengubah 1 baris teks di halaman frontend Laravel/Node, pipeline CI butuh 6 menit karena mengulang `composer install` & `npm install` dari nol. Selain itu, saat auditor mengecek image hasil build dengan `docker run --rm img ls -la`, terlihat file `.env` dan folder `.git` ikut ada di dalam image!

**Pertanyaan:** Bagaimana memperbaiki **keduanya** secara permanen?

### Kasus 30 — Migrasi Database Berjalan 3 Kali Bersamaan
Di server production, proyek Laravel-mu dijalankan dengan 3 service yang memakai image sama: `laravel-app`, `laravel-queue`, dan `laravel-scheduler`. Di `entrypoint.sh`, kamu menaruh `php artisan migrate --force` tanpa kondisi apa pun. Saat deploy, sering terjadi error deadlock database `Table already exists`!

**Pertanyaan:** Kenapa deadlock terjadi dan sebutkan **2 pola solusi** yang benar!

<details>
<summary>🔑 Kunci Jawaban & Pembahasan Bagian 4 (Studi Kasus Nyata)</summary>

- **Kasus 26 (Laravel):**
  1. *Permission denied `storage/`*: user PHP-FPM (`www-data`) tidak punya hak tulis ke folder bind mount milik user host. **Solusi:** samakan UID/GID user PHP-FPM dengan user host (seperti di `02-intermediate/02-laravel-mysql-redis/Dockerfile`), atau atur kepemilikan `storage/` & `bootstrap/cache/`.
  2. *`Connection refused`*: di `src/.env`, `DB_HOST` masih `127.0.0.1` (harus diubah ke nama service **`mysql`**), atau aplikasi mencoba konek sebelum MySQL selesai booting (tambahkan `healthcheck` + `depends_on: condition: service_healthy`).

- **Kasus 27 (Postgres & Node):**
  1. Memakai tag **`:latest`** → ganti ke versi spesifik (`postgres:17-alpine`).
  2. Menjalankan database **tanpa Named Volume** → pasang `-v pgdata:/var/lib/postgresql/data` agar data bertahan.
  3. Bind mount `./:/app` menimpa `/app/node_modules` di container → tambahkan anonymous volume **`- /app/node_modules`** di bawahnya.

- **Kasus 28 (Rust Mac → VPS):**
  1. *`exec format error`*: binary di-compile untuk arsitektur ARM64 (Apple Silicon) lalu dijalankan di CPU AMD64 (VPS Intel). **Solusi:** build memakai **`docker buildx build --platform linux/amd64`** (atau multi-platform `linux/amd64,linux/arm64` via GitHub Actions runner `ubuntu-latest`).
  2. *Ukuran 1,45 GB*: masih 1 stage (compiler Rust terbawa). **Solusi:** pakai **Multi-Stage Build** → stage runtime `gcr.io/distroless/cc-debian12:nonroot` + `[profile.release] strip = true, lto = true` → ukuran turun jadi ~30–40 MB!

- **Kasus 29 (CI Lambat & Bocor `.env`):**
  1. *Bocor `.env` & `.git`*: lupa membuat **`.dockerignore`** → tambahkan `.env`, `.git`, `vendor`, `node_modules` ke `.dockerignore`, lalu segera **rotasi/ganti** semua password & API key yang sempat masuk image!
  2. *Build 6 menit*: urutan `COPY . .` sebelum install dependency + belum ada cache build → pindahkan `COPY composer.*`/`package*.json` + `RUN install` **sebelum** `COPY . .`, pakai BuildKit `--mount=type=cache`, dan aktifkan `cache-from/cache-to: type=gha` di GitHub Actions.

- **Kasus 30 (Migrasi Deadlock 3x):**
  - *Penyebab:* Ketiga container (`app`, `queue`, `scheduler`) start bersamaan dan ketiganya menjalankan `php artisan migrate --force` di detik yang sama → balapan menulis skema (race condition/deadlock).
  - *Solusi A (Flag env):* Jalankan migrasi di `entrypoint.sh` hanya jika `RUN_MIGRATIONS=true`, dan aktifkan flag itu **hanya di 1 service** (`laravel-app`), seperti di [`03-advanced/02-fullstack/compose.yaml`](03-advanced/02-fullstack/compose.yaml).
  - *Solusi B (Container migrasi khusus — lebih bersih!):* Buat 1 service `migrate` sekali jalan (`restart: "no"`), lalu buat `app`, `queue`, dan `scheduler` menunggu `depends_on: { migrate: { condition: service_completed_successfully } }`.

</details>

---

## 🏆 Skala Penilaian

Hitung jawaban benar kamu (1 soal = 1 poin, total 30 poin):

| Skor | Status | Rekomendasi Langkah Berikutnya |
|---|---|---|
| **26 – 30** | 🏆 **Master Fundamental & Siap Production** | Siap Dockerize semua proyek nyata & setup CI/CD! |
| **20 – 25** | 🟢 **Kuat — Hampir Tuntas** | Review ulang soal yang salah (terutama bagian Advanced/Studi Kasus) |
| **13 – 19** | 🟡 **Cukup — Perlu Lebih Banyak Praktik** | Ulangi [6 Lab Debugging](01-basic/06-debug-labs/README.md) & [Misi 4 Praktik Nyata](01-basic/materi/06-praktik-nyata-step-by-step.md) |
| **0 – 12** | 🔵 **Baru Mulai — Fokus Pondasi** | Baca pelan [Modul 01–05 Basic](01-basic/README.md) sambil langsung ketik perintahnya di terminal |
