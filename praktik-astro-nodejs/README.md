# 🚀 Praktik Step-by-Step: Environment Astro (Node.js) dengan Docker (Untuk Pemula)

Di praktik sebelumnya kamu sudah membuat environment backend **Laravel + MySQL** (4 container). Sekarang mari naik level dengan membuat environment frontend modern **Astro (berbasis Node.js)** di Docker!

> 🎉 **Kabar baik:** Sama seperti praktik Laravel, kamu **TIDAK PERLU** menginstall Node.js, npm, ataupun NVM di laptopmu! Semuanya berjalan bersih di dalam container Docker.

---

## 🧠 Bagian 0: Bedanya Docker untuk Laravel vs Docker untuk Astro (Node.js)

Kenapa sangat bagus belajar 2 stack yang berbeda seperti ini? Karena kamu akan langsung paham **cara berpikir Docker** di dunia nyata!

| Aspek | Praktik 1: Laravel + MySQL | Praktik 2: Astro (Node.js) |
|---|---|---|
| **Jenis proyek** | Backend / Fullstack PHP + Database | Frontend / Web Modern (HTML, CSS, JS, Island Architecture) |
| **Jumlah container saat dev** | **4 container** (`web` Nginx, `app` PHP-FPM, `mysql`, `phpmyadmin`) | **Cukup 1 container** (`astro` dengan Node.js 22) |
| **Web server saat dev** | Butuh Nginx terpisah untuk melayani PHP-FPM | Astro sudah punya **dev server bawaan (Vite)** di port `4321` |
| **Cara update saat ngoding** | Edit PHP → save → **refresh browser manual** | Edit file `.astro` → save → **browser otomatis refresh sendiri (Hot Reload / HMR)!** |
| **Manajer paket** | `composer` (`vendor/`) | `npm` (`node_modules/`) |
| **Port browser** | `http://localhost:8000` | `http://localhost:4321` |

### Alur Kerja Environment Astro Kita

```
┌──────────────────────┐
│     Browser Kamu     │  ◀── Buka http://localhost:4321
└──────────┬───────────┘
           │  Port 4321 laptop -> Port 4321 container
           ▼
┌──────────────────────┐
│  Container: astro    │  ◀── Node.js 22 + Astro Dev Server (--host 0.0.0.0)
│    (/app:4321)       │      Otomatis mendeteksi perubahan file & refresh browser!
└──────────▲───────────┘
           │  Bind Mount (cermin real-time: ./src <-> /app)
┌──────────┴───────────┐
│  VS Code di Laptop   │  ◀── Kamu edit kode di folder ./src
└──────────────────────┘
```

### 🔥 1 Rahasia Paling Wajib Tahu di Docker + Node.js/Astro: `--host 0.0.0.0`!

Secara default, dev server Node.js (Astro, Vite, Next.js, Express) hanya mendengarkan di **`localhost` (`127.0.0.1`)**.
- Kalau dijalankan langsung di laptop → `localhost` bisa dibuka dari browser laptop.
- **Kalau dijalankan di dalam container Docker** → `127.0.0.1` artinya **"hanya boleh diakses dari DALAM container ini saja"**! Akibatnya browser laptopmu tidak akan bisa membukanya (`Empty reply from server` / `Connection reset`).
- **Solusinya:** wajib tambahkan **`--host 0.0.0.0`** (artinya *"terima koneksi dari luar container juga"*). Di `compose.yaml` ini sudah kita pasang otomatis!

---

## 📁 Isi Folder Praktik Ini

| File | Kegunaan |
|---|---|
| [`Dockerfile`](Dockerfile) | Resep membuat container Node.js 22 (Alpine) dengan user `node` yang cocok dengan `UID/GID` laptop |
| [`compose.yaml`](compose.yaml) | Mengatur container `astro`, port `4321`, bind mount `./src`, dan Hot Reload |
| [`.env.example`](.env.example) | Contoh pengaturan `UID`, `GID`, dan `ASTRO_PORT` |
| [`.dockerignore`](.dockerignore) | Mengabaikan `node_modules/` & `src/` saat proses build image |
| [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) | **Bedah baris per baris** semua file konfigurasi di atas |
| [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) | Solusi cepat kalau muncul error saat praktik Node.js/Astro di Docker |

---

## 🚀 Praktik Step-by-Step (Ikuti Urut dari Langkah 1!)

### Langkah 1 — Masuk ke Folder Praktik & Siapkan `.env`

Buka terminal, masuk ke folder `praktik-astro-nodejs`, lalu salin `.env.example` menjadi `.env`:

```bash
cd praktik-astro-nodejs
cp .env.example .env
```

Cek `UID` dan `GID` laptopmu (sama seperti di praktik Laravel):

```bash
id -u
id -g
```

Jika hasilnya `1000` dan `1000`, file `.env` sudah langsung pas. Jika angkanya berbeda, ubah `UID` dan `GID` di `.env` agar cocok dengan hasil tersebut.

---

### Langkah 2 — Buat Folder `src/` Kosong Lebih Dulu

```bash
mkdir -p src
```

*(Ingat pelajaran dari praktik Laravel: buat folder `src/` dulu agar pemiliknya adalah akun laptopmu sendiri, bukan `root`!)*

---

### Langkah 3 — Bangun & Nyalakan Container Node.js (`astro`)

```bash
docker compose up -d --build
```

Cek status dan log-nya:

```bash
docker compose ps
docker compose logs astro
```

**Output yang diharapkan di log:**
```text
==============================================================
Container Astro SIAP! Folder src/ masih kosong.
Jalankan: docker compose exec astro npm create astro@latest .
==============================================================
```

> 💡 **Kenapa container tetap hidup walau belum ada proyek Astro?**
> Karena di `compose.yaml` kita pasang perintah pintar (`if [ -f package.json ] ... else tail -f /dev/null`) agar container tetap menyala menunggu kita menjalankan installer Astro di Langkah 4!

---

### Langkah 4 — Install Proyek Astro di Dalam Container!

Sekarang jalankan installer resmi Astro **di dalam container `astro`** (tanpa butuh Node.js di laptop):

```bash
docker compose exec astro npm create astro@latest .
```

Nanti akan muncul wizard interaktif bergambar astronot **Houston** 🚀! Jawab pertanyaan-pertanyaannya seperti ini:
1. **`How would you like to start your new project?`** → Pilih **`A basic, minimal starter`** *(atau **`Include sample files`** — keduanya bagus!)*
2. **`Install dependencies?`** → Pilih **`Yes`**
3. **`Initialize a new git repository?`** → Pilih **`No`** *(karena kita sudah di dalam repo belajar Docker)*

> 💡 **Mau cara cepat 1 baris tanpa ditanya-tanya?** Bisa juga pakai:
> ```bash
> docker compose exec astro npm create astro@latest . -- --template basics --install --no-git --yes
> ```

⏳ *Tunggu sampai proses `npm install` selesai dan muncul ucapan **`Liftoff! Explore your project`**.*

Cek isi folder `src/` di laptopmu:

```bash
ls -la src
```

Kamu akan melihat `package.json`, `astro.config.mjs`, `node_modules/`, `public/`, dan `src/` (milik Astro) — semuanya sudah tercipta rapi dan bisa kamu edit di VS Code!

---

### Langkah 5 — Restart Container untuk Menyalakan Dev Server Astro!

Karena `package.json` sekarang sudah ada di dalam `src/`, cukup restart container `astro` agar perintah otomatis di `compose.yaml` menjalankan **`npm run dev -- --host 0.0.0.0 --port 4321`**:

```bash
docker compose restart astro
```

Pantau log-nya untuk melihat Astro menyala:

```bash
docker compose logs -f astro
```

**Output yang diharapkan:**
```text
 astro  v5.x.x ready in ... ms

 ┃ Local    http://localhost:4321/
 ┃ Network  http://172.x.x.x:4321/
```

*(Tekan **`Ctrl + C`** untuk keluar dari tampilan log — tenang, container tetap berjalan di belakang layar!)*

---

### Langkah 6 — Buka Website Astro di Browser!

Buka browser dan kunjungi 👉 **`http://localhost:4321`**

🎉 **SELAMAT!** Website Astro buatanmu sudah berjalan 100% dari dalam Docker!

> 🤓 **Coba perhatikan!** Kalau container Laravel (`praktik-laravel-mysql`) kamu juga sedang menyala, sekarang di laptopmu berjalan **2 proyek berbeda secara bersamaan**:
> - Laravel + MySQL → `http://localhost:8000`
> - Astro (Node.js) → `http://localhost:4321`
> Tanpa bentrok, dan tanpa install PHP, MySQL, maupun Node.js di laptop!

---

### Langkah 7 — Uji Keajaiban Hot Reload (Ubah Kode → Browser Refresh Sendiri!)

Biar makin terasa nikmatnya ngoding di Docker:
1. Buka file **`src/src/pages/index.astro`** di VS Code *(perhatikan ada 2 `src`: `src/` pertama adalah folder proyek kita, `src/src/` adalah folder kode milik Astro)*.
2. Letakkan jendela VS Code dan browser (`http://localhost:4321`) berdampingan.
3. Ubah judul atau teks apa saja di `src/src/pages/index.astro` (misalnya ganti menjadi `<h1>Halo dari Astro di dalam Docker! 🚀</h1>`), lalu tekan **Ctrl + S (Save)**.
4. **Lihat browsermu:** tanpa menekan tombol refresh (F5), tampilan halaman langsung berubah dalam sekejap!

---

### Langkah 8 — Uji Coba Nyata: Buat Halaman Baru & Komponen Astro

Di Astro, setiap file `.astro` di dalam folder `src/src/pages/` **otomatis menjadi alamat URL** (*file-based routing*)!

Buat file baru bernama **`src/src/pages/tentang.astro`** di editor laptopmu, lalu isi dengan:

```astro
---
// Bagian antara tanda --- ini berjalan di server (Node.js di dalam container!)
const nama = "Pembelajar Docker";
const versiNode = process.version;
const waktuServer = new Date().toLocaleTimeString('id-ID');
---

<html lang="id">
  <head>
    <meta charset="utf-8" />
    <title>Tentang Proyek Astro + Docker</title>
    <style>
      body { font-family: system-ui, sans-serif; max-width: 640px; margin: 3rem auto; padding: 0 1rem; line-height: 1.6; }
      .kartu { background: #f4f4f8; padding: 1.25rem; border-radius: 10px; }
      a { color: #4f46e5; }
    </style>
  </head>
  <body>
    <h1>Halo, {nama}! 👋</h1>
    <div class="kartu">
      <p>Halaman ini dirender oleh <strong>Astro</strong> di dalam container Docker.</p>
      <ul>
        <li>Versi Node.js container: <strong>{versiNode}</strong></li>
        <li>Waktu di container: <strong>{waktuServer}</strong></li>
      </ul>
    </div>
    <p><a href="/">← Kembali ke Beranda</a></p>
  </body>
</html>
```

Simpan file tersebut, lalu buka 👉 **`http://localhost:4321/tentang`** di browser!
Kamu akan melihat versi Node.js milik container (`v22.x.x`) tampil langsung di halaman web!

---

### Langkah 9 — Coba Build Production & Matikan Container

Di dunia nyata, saat website Astro mau di-upload ke server, kode `.astro` di-*compile* menjadi file HTML/CSS/JS statis super cepat ke folder `dist/`. Coba jalankan build-nya lewat container:

```bash
docker compose exec astro npm run build
```

Cek hasilnya di `src/dist/`:

```bash
ls -la src/dist
```

Kamu akan melihat file `index.html` dan `tentang/index.html` siap deploy!

Kalau sudah selesai belajar dan ingin mematikan container:

```bash
docker compose down
```

Kapanpun kamu ingin lanjut ngoding lagi besok, cukup ketik:

```bash
docker compose up -d
```

Karena `package.json` dan `node_modules` sudah ada, Astro langsung otomatis menyala kembali di `http://localhost:4321`!

---

## 📋 Kamus Perintah Sehari-hari (Astro + Docker)

| Kebutuhan | Perintah |
|---|---|
| Nyalakan Astro dev server | `docker compose up -d` |
| Matikan Astro dev server | `docker compose down` |
| Lihat log & status Astro (real-time) | `docker compose logs -f astro` |
| Install paket npm baru (misal Tailwind / icon) | `docker compose exec astro npm install <nama-paket>` |
| Tambah integrasi resmi Astro (misal Tailwind/React) | `docker compose exec astro npx astro add tailwind` |
| Build hasil production ke folder `src/dist/` | `docker compose exec astro npm run build` |
| Masuk ke shell container Node.js | `docker compose exec astro sh` *(ketik `exit` untuk keluar)* |
| Rebuild jika kamu mengubah `Dockerfile` | `docker compose up -d --build` |

---

## 🎯 Latihan Mandiri

1. **Cek Pemahaman:**
   - Kenapa Astro di Docker cukup 1 container, sedangkan Laravel + MySQL butuh 4 container?
   - Apa yang terjadi kalau kamu lupa menulis `--host 0.0.0.0` saat menjalankan `npm run dev` di dalam Docker?
   - Kenapa kita menambahkan `CHOKIDAR_USEPOLLING=true` di `compose.yaml`?
2. **Tantangan Praktik:**
   - Coba tambahkan **Tailwind CSS** ke proyek Astro kamu lewat container:
     `docker compose exec astro npx astro add tailwind`
   - Ubah `ASTRO_PORT=4321` di `.env` menjadi `ASTRO_PORT=3000`, jalankan `docker compose up -d`, dan akses `http://localhost:3000`!

---

## 📚 Baca Lanjutan

- Bedah baris per baris seluruh file konfigurasi di [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md).
- Cek solusi error umum Node.js/Astro di [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md).
- Bandingkan dengan proyek Node.js Express + PostgreSQL di [`../02-intermediate/01-node-postgres/`](../02-intermediate/01-node-postgres/) atau Rust di [`../02-intermediate/03-rust-postgres/`](../02-intermediate/03-rust-postgres/)!
