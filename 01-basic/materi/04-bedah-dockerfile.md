# 04 — Bedah Fundamental Dockerfile

Dockerfile adalah **resep otomatis** untuk merakit environment proyekmu.
Kesalahan paling umum pemula adalah mencampuradukkan mana yang terjadi saat
**Build Time** (`docker build`) dan mana yang terjadi saat **Run Time** (`docker run`).

---

## 1. Kunci Utama: Build Time vs Run Time

Pahami garis pemisah ini dulu—setengah kebingungan tentang Dockerfile langsung hilang!

```
  ╔═══════════════════════════════════╗     ╔═══════════════════════════════════╗
  ║          BUILD TIME               ║     ║            RUN TIME               ║
  ║      (saat `docker build`)        ║     ║        (saat `docker run`)        ║
  ╠═══════════════════════════════════╣     ╠═══════════════════════════════════╣
  ║  Analogi:                         ║     ║  Analogi:                         ║
  ║  Memasak & membekukan makanan     ║     ║  Memanaskan & menyajikan di meja  ║
  ║  di pabrik (sekali saja)          ║     ║  (bisa berkali-kali, beda meja)   ║
  ║                                   ║     ║                                   ║
  ║  Instruksi yang aktif:            ║     ║  Instruksi yang aktif:            ║
  ║  • FROM       • ARG               ║     ║  • CMD        • ENTRYPOINT        ║
  ║  • WORKDIR    • COPY / ADD        ║     ║  • ENV (terbawa dari build)       ║
  ║  • RUN        • ENV (disimpan)    ║     ║  • flag -e, -p, -v, --network     ║
  ╚═══════════════════════════════════╝     ╚═══════════════════════════════════╝
```

> ⚠️ **Konsekuensi nyata:**
> - **Jangan** jalankan `php artisan migrate` di `RUN`! Saat `docker build`,
>   database belum ada dan tidak terhubung. Migrasi dilakukan saat **Run Time**.
> - **Jangan** `COPY .env` ke dalam image! Password/secret berbeda antara dev,
>   staging, dan production—kirim saat **Run Time** lewat `-e` / `--env-file`.

---

## 2. Daftar Lengkap Instruksi Dockerfile

| Instruksi | Analogi Dapur | Fungsi | Kapan Dieksekusi |
|---|---|---|---|
| `FROM` | Pilih bahan dasar / wajan | Menentukan base image (wajib baris pertama, kecuali `ARG` sebelumnya) | Build Time |
| `WORKDIR` | Pindah ke meja kerja | Set folder kerja aktif (otomatis `mkdir -p` + `cd`). Semua perintah setelahnya berjalan di sini | Build & Run |
| `COPY` | Taruh bahan ke meja | Salin file/folder dari laptop (build context) ke dalam image | Build Time |
| `ADD` | Seperti `COPY` + auto-ekstrak `.tar.gz` | Sama seperti `COPY`, tapi punya perilaku otomatis tambahan. **Default: selalu pakai `COPY`** | Build Time |
| `RUN` | Proses memasak (potong, rebus) | Jalankan perintah untuk membentuk image (`npm install`, `composer install`, `cargo build`) | Build Time |
| `ARG` | Catatan takaran di pabrik | Variabel **hanya saat build** (`--build-arg`). Hilang saat container jalan | Build Time saja |
| `ENV` | Bumbu yang melekat di masakan | Environment variable yang tersimpan di image & aktif saat container jalan (bisa di-override `-e`) | Build & Run |
| `EXPOSE` | Label "pintu ada di port 3000" | **Dokumentasi** port yang didengarkan aplikasi. **TIDAK membuka port ke laptop!** | Metadata |
| `USER` | Siapa koki yang bertugas | Mengganti user aktif (default `root`). Penting untuk keamanan & permission file | Build & Run |
| `CMD` | Instruksi penyajian default | Perintah default saat container dinyalakan. **Mudah ditimpa** lewat argumen `docker run` | Run Time |
| `ENTRYPOINT` | Mesin utama yang pasti jalan | Perintah utama container. Argumen tambahan di `docker run` akan **ditempelkan** di belakangnya | Run Time |

---

## 3. Lima Pasangan Konsep yang Wajib Kamu Bedakan

### Pasangan 1 — `RUN` vs `CMD` vs `ENTRYPOINT`

Ini yang paling sering membuat pemula bingung. Lihat alurnya:

```dockerfile
FROM node:24-alpine
WORKDIR /app
COPY package*.json ./
RUN npm install              # ◀── dieksekusi SAAT `docker build` (membentuk layer image)
COPY . .
CMD ["node", "src/index.js"] # ◀── dieksekusi SAAT `docker run` (menjadi PID 1 container)
```

Sekarang bandingkan **`CMD`** vs **`ENTRYPOINT`**:

```dockerfile
# Kasus A: Hanya pakai CMD
CMD ["echo", "Halo"]
# docker run img           -> jalan: echo Halo
# docker run img ls -la    -> CMD DITIMPA! jalan: ls -la

# Kasus B: Gabungan ENTRYPOINT + CMD (pola paling rapi!)
ENTRYPOINT ["php", "artisan"]
CMD ["list"]
# docker run img           -> jalan: php artisan list
# docker run img migrate   -> CMD diganti, ENTRYPOINT tetap! jalan: php artisan migrate
```

> **Analogi:**
> - `ENTRYPOINT` = **Nama aplikasinya** (misal `php artisan` atau `cargo`).
> - `CMD` = **Argumen default-nya** (misal `list` atau `run`) jika user tidak memberi argumen tambahan.

---

### Pasangan 2 — Exec Form vs Shell Form (Penting untuk PID 1!)

`RUN`, `CMD`, dan `ENTRYPOINT` bisa ditulis dengan 2 cara:

```dockerfile
# ❌ SHELL FORM (string biasa)
CMD node src/index.js
# Docker membungkusnya jadi:  /bin/sh -c "node src/index.js"
# PID 1 = /bin/sh  (bukan node!) -> sinyal SIGTERM dari `docker stop` sering tidak sampai ke node!

# ✅ EXEC FORM (array JSON dengan tanda kutip ganda)
CMD ["node", "src/index.js"]
# PID 1 = node langsung! -> menerima SIGTERM dengan bersih, stop dalam < 1 detik!
```

> 💡 **Aturan praktis:**
> - Untuk **`CMD`** dan **`ENTRYPOINT`** → **selalu pakai Exec Form** `["cmd", "arg1"]`.
> - Untuk **`RUN`** → Shell Form boleh dipakai jika butuh fitur shell seperti `&&`, pipe `|`, atau `$VAR`.

---

### Pasangan 3 — `ARG` vs `ENV`

```
                       docker build --build-arg VER=24 .     docker run -e PORT=4000 img
                                     │                                   │
                                     ▼                                   ▼
  ARG VER=24      ──▶  [ Hidup di Dockerfile saat build ]  ──▶  (HILANG saat container jalan ❌)
  ENV PORT=3000   ──▶  [ Hidup saat build ]                ──▶  [ TETAP HIDUP di container ✅ ]
                                                                (bisa di-override dengan `-e`)
```

Contoh pemakaian nyata:
```dockerfile
ARG NODE_VERSION=24                 # pilih versi base image saat build
FROM node:${NODE_VERSION}-alpine
ENV PORT=3000                       # default port yang dibaca process.env.PORT
```

---

### Pasangan 4 — `COPY` vs `ADD`

- **`COPY`** = Transparan, hanya menyalin file/folder lokal (atau dari stage lain dengan `--from`).
- **`ADD`** = Punya perilaku "ajaib": kalau file-nya `.tar.gz`, otomatis diekstrak; bisa download URL.

**Best practice:** selalu gunakan **`COPY`** kecuali kamu memang secara spesifik ingin mengekstrak arsip lokal.

---

### Pasangan 5 — `EXPOSE` vs `-p` (Mitos Terbesar Pemula!)

Banyak pemula mengira menulis `EXPOSE 3000` di Dockerfile otomatis membuat
`http://localhost:3000` bisa dibuka di browser. **TIDAK!**

- **`EXPOSE 3000`** di Dockerfile = **Catatan/dokumentasi** untuk developer lain ("eh, aplikasi di dalam image ini mendengarkan port 3000 lho").
- **`-p 3000:3000`** di `docker run` = **Kabel sungguhan** yang benar-benar menghubungkan port laptop ke port container.

---

## 4. Pentingnya `.dockerignore`

Saat kamu mengetik `docker build .`, Docker mengirim **SELURUH isi folder** sebagai
*build context* ke Docker Daemon.

Bayangkan proyekmu punya:
- `node_modules/` (300 MB, 40.000 file)
- `target/` milik Rust (1,5 GB!)
- `vendor/` milik Laravel (100 MB)
- `.git/` (riwayat repo)
- `.env` (berisi password DB & API key!)

Tanpa `.dockerignore`:
1. Build jadi **sangat lambat** karena mengirim ratusan MB sebelum build bahkan dimulai.
2. `node_modules` atau `target` versi OS laptop (misal binary macOS/Windows) bisa menimpa versi Linux di container → **crash!**
3. File `.env` rahasia ikut masuk ke dalam image → **bocor!**

### Template `.dockerignore` per Stack

| Node.js | Laravel (PHP) | Rust |
|---|---|---|
| `node_modules` | `vendor` | `target` |
| `npm-debug.log` | `node_modules` | `.git` |
| `.git` | `.git` | `.env` |
| `.env` | `.env` | `Dockerfile` |
| `Dockerfile` | `storage/logs/*` | `.dockerignore` |

---

## 5. Pola Dasar Dockerfile untuk 3 Bahasa Pilihanmu

Lihat kemiripan pola di ketiga stack—semuanya mengikuti **aturan emas caching**
(salin file daftar dependency → install/compile → salin source code):

```
┌───────────────────────────┬───────────────────────────┬───────────────────────────┐
│        NODE.JS            │         LARAVEL           │           RUST            │
├───────────────────────────┼───────────────────────────┼───────────────────────────┤
│ FROM node:24-alpine       │ FROM php:8.4-cli-alpine   │ FROM rust:1-slim          │
│ WORKDIR /app              │ WORKDIR /var/www/html     │ WORKDIR /app              │
│ COPY package*.json ./     │ COPY composer.* ./        │ COPY Cargo.toml ./        │
│ RUN npm install           │ RUN composer install      │ COPY src ./src            │
│ COPY . .                  │ COPY . .                  │ RUN cargo build --release │
│ EXPOSE 3000               │ EXPOSE 8000               │ EXPOSE 8080               │
│ CMD ["node","src/app.js"] │ CMD ["php","artisan",...] │ CMD ["./target/.../app"]  │
└───────────────────────────┴───────────────────────────┴───────────────────────────┘
```
*(Untuk Rust dengan banyak crate, di Level 3 kita pakai **BuildKit cache mount**
+ **multi-stage build** agar compile cepat dan ukuran image turun dari >1 GB jadi ~35 MB.)*

---

## 6. Tips Menulis Layer `RUN` yang Bersih

Setiap perintah `RUN` membuat **1 layer baru**. Jadi:

```dockerfile
# ❌ KURANG BAIK: 3 layer terpisah & cache apt tetap tersimpan di layer 2
RUN apt-get update
RUN apt-get install -y curl
RUN rm -rf /var/lib/apt/lists/*

# ✅ BAIK: digabung dalam 1 RUN dengan `&&` -> 1 layer kecil & bersih!
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*

# ✅ DI ALPINE: cukup pakai --no-cache (tidak menyimpan index paket)
RUN apk add --no-cache curl
```

---

## 7. Cek Pemahaman

1. Di Dockerfile ada `EXPOSE 8000`, lalu kamu jalankan `docker run -d my-laravel`. Kenapa `http://localhost:8000` di browser tidak bisa dibuka?
2. Apa bedanya `RUN php artisan migrate` dengan menjalankan `docker exec app php artisan migrate`? Mana yang benar?
3. Kenapa `CMD ["node", "src/index.js"]` lebih disarankan daripada `CMD node src/index.js`?
4. Kalau kamu menaruh `ENV APP_ENV=production` di Dockerfile, apakah nilainya bisa diubah menjadi `local` saat `docker run` tanpa rebuild image? Bagaimana caranya?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. Karena `EXPOSE 8000` **hanya dokumentasi**, tidak mem-publish port. Harus tambahkan `-p 8000:8000` saat `docker run`.
2. `RUN` dijalankan saat **Build Time** (ketika database belum ada/belum jalan), sedangkan `docker exec` dijalankan saat **Run Time** ketika container app dan database sudah aktif & terhubung. Yang benar adalah saat **Run Time**.
3. Exec Form (`["node", ...]`) menjadikan `node` langsung sebagai **PID 1** tanpa dibungkus `/bin/sh -c`, sehingga sinyal `SIGTERM` dari `docker stop` diterima langsung oleh aplikasi untuk shutdown dengan bersih.
4. **Bisa!** Cukup override saat `docker run` dengan flag `-e`: `docker run -e APP_ENV=local ...`.

</details>

---

➡️ Lanjut ke **[05 — Fundamental Volume, Network & Debugging](05-volume-network-debug.md)**

> 🏗️ **Ingin referensi Dockerfile lanjutan** (`HEALTHCHECK`, `LABEL`, `STOPSIGNAL`, BuildKit `--mount=type=cache/secret`, Heredoc `<<EOF`, Multi-Stage, `cargo-chef`, Multi-Platform)? Buka **[Panduan Lengkap Dockerfile Lanjutan](../../03-advanced/MATERI-DOCKERFILE-LENGKAP.md)** saat masuk Level 3.
