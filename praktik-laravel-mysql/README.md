# 🐘 Praktik Step-by-Step: Environment Laravel + MySQL dengan Docker (Untuk Pemula)

Selamat datang! Panduan ini dibuat khusus untuk **orang awam / pemula** yang ingin belajar membuat environment **Laravel + MySQL** menggunakan Docker **dari nol sampai benar-benar jalan dan bisa simpan data ke database**.

> 🎉 **Kabar baik:** Kamu **TIDAK PERLU** menginstall XAMPP, Laragon, PHP, Composer, ataupun MySQL di laptopmu! Semuanya berjalan rapi di dalam container Docker dan tidak mengotori sistem laptopmu.

---

## 🧠 Bagian 0: Pahami Dulu Gambar Besarnya (Tanpa Bahasa Ribet)

Sebelum mengetik satu pun perintah, bayangkan aplikasi web kita seperti **sebuah Restoran**:

```
┌─────────────────┐
│  Browser Kamu   │  ◀── Pelanggan (Chrome / Firefox)
│ localhost:8000  │      membuka alamat website
└────────┬────────┘
         │  1. Minta halaman web
         ▼
┌─────────────────┐
│   web (Nginx)   │  ◀── Pelayan di depan kasir
│    port 80      │      • Kalau minta gambar/CSS -> langsung kasih
└────────┬────────┘      • Kalau minta kode PHP   -> oper ke Dapur (app)
         │  2. Oper request .php ke app:9000
         ▼
┌─────────────────┐
│  app (PHP-FPM)  │  ◀── Koki di Dapur (menjalankan kode Laravel)
│    port 9000    │      Membaca kode dari folder ./src di laptopmu
└────────┬────────┘
         │  3. Simpan/ambil data ke mysql:3306
         ▼
┌─────────────────┐
│ mysql (MySQL 8) │  ◀── Kulkas / Gudang Bahan (Database)
│    port 3306    │      Menyimpan tabel & data secara permanen
└────────▲────────┘
         │  4. Kamu bisa intip isi kulkas lewat browser
┌────────┴────────┐
│   phpmyadmin    │  ◀── Jendela Kaca (localhost:8080)
│    port 80      │      Tampilan visual untuk melihat & edit tabel MySQL
└─────────────────┘
```

### 4 Istilah Wajib Tahu Sebelum Praktik

| Istilah | Analogi Sederhana | Contoh di Proyek Ini |
|---|---|---|
| **Dockerfile** | **Resep masakan** untuk membuat sebuah "cetakan" (Image) | File `Dockerfile` berisi instruksi: ambil PHP 8.4, install ekstensi MySQL, install Composer |
| **Image** | **Cetakan kue** (belum hidup/berjalan, hanya template siap pakai) | `mysql:8.4`, `nginx:1.27-alpine`, dan image PHP buatan kita |
| **Container** | **Kue yang sudah jadi & hidup** (mesin mini yang sedang menyala) | 4 container yang akan kita nyalakan: `web`, `app`, `mysql`, `phpmyadmin` |
| **Docker Compose** | **Dirigen orkestra** — menyalakan & menghubungkan semua container sekaligus lewat 1 file (`compose.yaml`) | Cukup ketik `docker compose up -d`, langsung nyala 4 container sekaligus! |
| **Bind Mount** | **Cermin ajaib** antara folder laptop ↔ folder container | `./src:/var/www/html` → kamu edit kode di VS Code, di dalam container otomatis ikut berubah! |
| **Named Volume** | **Brankas permanen** milik Docker untuk data database | `mysql_data:/var/lib/mysql` → container dimatikan pun, isi database TIDAK hilang! |

### ⚠️ Paling Sering Bikin Bingung Pemula: ADA DUA FILE `.env`!

Di proyek ini nanti akan ada **2 file bernama `.env`** di lokasi yang berbeda. Jangan sampai tertukar!

```
praktik-laravel-mysql/
├── .env          ◀── [1] MILIK DOCKER COMPOSE
│                     Fungsi: atur port laptop, password awal pembuatan MySQL, UID/GID
└── src/
    └── .env      ◀── [2] MILIK LARAVEL (otomatis dibuat saat install Laravel)
                      Fungsi: kasih tahu Laravel cara login ke MySQL (DB_HOST=mysql, dll.)
```

---

## 📁 Isi Folder Praktik Ini

Semua file konfigurasi sudah disiapkan agar kamu bisa langsung praktik tanpa stres karena salah ketik (typo). Untuk penjelasan **baris per baris** setiap file, baca [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md).

| File | Kegunaan |
|---|---|
| [`Dockerfile`](Dockerfile) | Resep membuat container PHP 8.4 + ekstensi `pdo_mysql` + Composer |
| [`compose.yaml`](compose.yaml) | Mengatur 4 container (`app`, `web`, `mysql`, `phpmyadmin`) dan jalurnya |
| [`.env.example`](.env.example) | Contoh pengaturan Docker (akan kita salin menjadi `.env`) |
| [`.dockerignore`](.dockerignore) | Daftar file yang diabaikan saat Docker melakukan build |
| [`docker/nginx/default.conf`](docker/nginx/default.conf) | Pengaturan Nginx supaya semua URL diteruskan ke `public/index.php` Laravel |
| [`docker/php/php.ini`](docker/php/php.ini) | Pengaturan PHP (batas upload 20MB, tampilkan error saat belajar) |
| [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) | **Bedah baris per baris** seluruh file di atas untuk orang awam |
| [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) | Solusi cepat kalau muncul error saat praktik |

---

## ✅ Prasyarat

1. **Docker** sudah terinstall dan sedang menyala.
2. **Terminal** (Linux / macOS / WSL2 di Windows).
3. **Browser** (Chrome / Firefox / Edge) dan **Text Editor** (VS Code sangat disarankan).

---

## 🚀 Praktik Step-by-Step (Ikuti Urut dari Langkah 1!)

### Langkah 1 — Masuk ke Folder Praktik & Cek Mesin Docker

Buka terminal, masuk ke folder `praktik-laravel-mysql`, lalu pastikan Docker aktif:

```bash
cd praktik-laravel-mysql
docker --version
docker compose version
docker info --format 'Docker Server: {{.ServerVersion}}'
```

**Output yang diharapkan:**
Muncul nomor versi Docker, Docker Compose, dan Docker Server (tidak ada pesan error).

> ❌ Jika muncul `Cannot connect to the Docker daemon`:
> - Di **Linux**: jalankan `sudo systemctl start docker`
> - Di **Windows / macOS**: buka aplikasi **Docker Desktop** dan tunggu sampai ikonnya hijau / *Running*.

---

### Langkah 2 — Siapkan File `.env` Milik Docker

Salin file contoh `.env.example` menjadi `.env`:

```bash
cp .env.example .env
```

Sekarang cek **UID** dan **GID** akun user laptopmu (penting di Linux/WSL2 agar file Laravel nanti bisa kamu edit di VS Code tanpa error *Permission Denied*):

```bash
id -u
id -g
```

- Jika hasilnya `1000` dan `1000` (paling umum), kamu **tidak perlu** mengubah apapun di `.env` karena nilainya sudah `UID=1000` dan `GID=1000`.
- Jika hasilnya angka lain (misalnya `1001`), buka file `.env` dan ubah `UID=...` serta `GID=...` sesuai hasil perintah di atas.

Kamu bisa mengintip isi `.env` dengan:

```bash
cat .env
```

Perhatikan 4 baris penting ini di `.env` (kita akan pakai nilai yang **sama persis** untuk Laravel di Langkah 6):
- `DB_DATABASE=laravel_belajar`
- `DB_USERNAME=laravel`
- `DB_PASSWORD=rahasia`
- `DB_ROOT_PASSWORD=rootrahasia`

---

### Langkah 3 — Buat Folder `src/` Kosong Lebih Dulu

Ketik perintah ini:

```bash
mkdir -p src
```

> 🤔 **Kenapa kita wajib buat folder `src/` dulu sebelum menyalakan Docker?**
> Di `compose.yaml` ada baris `./src:/var/www/html`. Kalau folder `src/` belum ada saat Docker menyala, **Docker akan membuatkannya otomatis sebagai milik `root`**. Akibatnya nanti kamu tidak bisa membuat/mengedit file di dalamnya! Dengan menjalankan `mkdir -p src` sendiri, pemilik foldernya adalah akun laptopmu sendiri.

---

### Langkah 4 — Bangun & Nyalakan Semua Container!

Saatnya menyalakan seluruh mesin (Nginx, PHP-FPM, MySQL, phpMyAdmin) hanya dengan **1 perintah**:

```bash
docker compose up -d --build
```

**Arti setiap kata pada perintah itu:**
- `docker compose up` → baca `compose.yaml`, buat jaringan internal, buat volume, lalu jalankan semua service.
- `-d` (*detached*) → jalankan di belakang layar (*background*) supaya terminal tidak terkunci dan masih bisa dipakai mengetik perintah lain.
- `--build` → bangun ulang image `app` dari `Dockerfile` (wajib saat pertama kali atau saat kamu mengubah `Dockerfile`).

⏳ *Tunggu 1–3 menit pada pertama kali jalan karena Docker sedang mengunduh image PHP, Nginx, MySQL, phpMyAdmin, dan menginstall ekstensi PHP. Untuk seterusnya hanya butuh beberapa detik!*

Setelah selesai, cek status semua container:

```bash
docker compose ps
```

**Output yang diharapkan:**
Keempat container harus berstatus **`Up`**, dan khusus `mysql` harus berstatus **`Up ... (healthy)`**:

```text
NAME                    IMAGE                         STATUS
belajar-laravel-app     praktik-laravel-mysql-app     Up ...
belajar-laravel-mysql   mysql:8.4                     Up ... (healthy)
belajar-laravel-pma     phpmyadmin:latest             Up ...
belajar-laravel-web     nginx:1.27-alpine             Up ...
```

> 💡 Jika `mysql` masih tertulis `(health: starting)`, tunggu 10–15 detik lalu ketik `docker compose ps` lagi sampai berubah menjadi `(healthy)`.

---

### Langkah 5 — Install Laravel ke Dalam Folder `src/`

Ingat, laptop kita **tidak punya PHP maupun Composer**. Jadi kita jalankan Composer **di dalam container `app`** yang sudah kita bangun!

```bash
docker compose exec app composer create-project laravel/laravel .
```

**Arti perintah ini:**
- `docker compose exec app` → *"Hai Docker, tolong masuk ke container yang sedang berjalan bernama `app` dan jalankan perintah berikut di dalamnya..."*
- `composer create-project laravel/laravel .` → *"Download framework Laravel terbaru langsung ke folder kerja saat ini (`/var/www/html`)"*.
- Karena `/var/www/html` terhubung (*bind mount*) dengan `./src` di laptopmu, **semua file Laravel otomatis muncul di folder `src/` di laptopmu!**

⏳ *Tunggu proses download paket Laravel sampai muncul tulisan `Application key set successfully.`*

Cek hasilnya di laptopmu:

```bash
ls -la src
```

Kamu akan melihat folder-folder khas Laravel: `app/`, `bootstrap/`, `config/`, `database/`, `public/`, `routes/`, `vendor/`, dan file `.env` milik Laravel!

---

### Langkah 6 — Hubungkan Laravel ke MySQL (Edit `src/.env`)

Secara default, Laravel versi terbaru memakai **SQLite** (bukan MySQL). Sekarang kita arahkan Laravel agar terhubung ke container **MySQL** kita.

Buka file **`src/.env`** di editor (VS Code / nano / vim). Cari bagian konfigurasi database (biasanya sekitar baris 22–28).

**SEBELUM (bawaan Laravel — masih pakai SQLite & baris MySQL masih dikomentari `#`):**

```env
DB_CONNECTION=sqlite
# DB_HOST=127.0.0.1
# DB_PORT=3306
# DB_DATABASE=laravel
# DB_USERNAME=root
# DB_PASSWORD=
```

**SESUDAH (ubah menjadi persis seperti ini — HAPUS tanda `#` di depan setiap baris!):**

```env
DB_CONNECTION=mysql
DB_HOST=mysql
DB_PORT=3306
DB_DATABASE=laravel_belajar
DB_USERNAME=laravel
DB_PASSWORD=rahasia
```

> 🔥 **MATERI PALING PENTING — KENAPA `DB_HOST=mysql`, BUKAN `127.0.0.1` ATAU `localhost`?**
> - Di luar Docker (seperti XAMPP), PHP dan MySQL ada di 1 komputer yang sama → alamatnya `127.0.0.1`.
> - Di dalam Docker, `app` (PHP) dan `mysql` adalah **2 komputer mini yang terpisah** dalam 1 jaringan lokal!
> - Kalau Laravel menulis `DB_HOST=127.0.0.1`, artinya Laravel mencari MySQL **di dalam container `app` sendiri** — padahal di sana tidak ada MySQL! Hasilnya pasti error `Connection refused`.
> - Docker Compose otomatis memberi "nama DNS" sesuai nama service di `compose.yaml`. Karena di `compose.yaml` nama service database kita adalah **`mysql`**, maka `DB_HOST=mysql` akan langsung mengantarkan Laravel ke container MySQL!

Setelah mengubah `src/.env`, simpan filenya, lalu bersihkan cache konfigurasi Laravel (kebiasaan baik tiap kali edit `.env`):

```bash
docker compose exec app php artisan config:clear
```

---

### Langkah 7 — Jalankan Migrasi Database (`php artisan migrate`)

Sekarang kita tes apakah Laravel benar-benar sudah bisa berbicara dengan MySQL dengan membuat tabel bawaan Laravel (`users`, `cache`, `jobs`, `sessions`):

```bash
docker compose exec app php artisan migrate
```

**Output yang diharapkan:**

```text
   INFO  Preparing database.

  Creating migration table .................................. 45ms DONE

   INFO  Running migrations.

  0001_01_01_000000_create_users_table ...................... 82ms DONE
  0001_01_01_000001_create_cache_table ...................... 31ms DONE
  0001_01_01_000002_create_jobs_table ....................... 68ms DONE
```

🎉 **SELAMAT!** Jika semua tertulis **`DONE`**, artinya **Laravel dan MySQL di Docker sudah resmi terhubung 100%!**

> ❌ Kalau muncul error di langkah ini, langsung cek [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) — solusinya sudah dibahas lengkap di sana.

---

### Langkah 8 — Buka di Browser (Laravel & phpMyAdmin)

1. **Buka Laravel:**
   Kunjungi 👉 **`http://localhost:8000`**
   Kamu akan melihat halaman sambutan resmi Laravel!

2. **Buka phpMyAdmin (Melihat isi MySQL secara visual):**
   Kunjungi 👉 **`http://localhost:8080`**
   Login menggunakan akun dari `.env`:
   - **Username:** `laravel`
   - **Password:** `rahasia`
   - Klik **Log in**

   Di panel sebelah kiri, klik database **`laravel_belajar`**. Kamu akan melihat tabel-tabel buatan Laravel (`users`, `sessions`, `migrations`, `cache`, `jobs`) sudah rapi tersimpan di MySQL!

3. **Bonus — Intip MySQL lewat Terminal (cara pro):**
   ```bash
   docker compose exec mysql mysql -ularavel -prahasia laravel_belajar -e "SHOW TABLES;"
   ```
   Akan tampil daftar tabel yang sama persis seperti di phpMyAdmin!

---

### Langkah 9 — Uji Coba Nyata: Simpan & Baca Data dari MySQL!

Supaya kamu benar-benar merasakan alur kerja nyata sebagai developer Laravel di Docker (mengedit kode di laptop → simpan ke MySQL → tampil di browser **tanpa restart/rebuild**), mari buat fitur mini **Daftar Catatan**.

#### 9.1 Buat Model + Migration `Catatan` lewat Artisan di dalam container

```bash
docker compose exec app php artisan make:model Catatan -m
```

Perintah ini akan membuat 2 file baru di laptopmu:
- `src/app/Models/Catatan.php`
- `src/database/migrations/xxxx_xx_xx_xxxxxx_create_catatans_table.php`

#### 9.2 Tambahkan kolom `judul` di file migration

Buka file migration terbaru di `src/database/migrations/*_create_catatans_table.php` di editor laptopmu, lalu tambahkan `$table->string('judul');` di dalam `Schema::create`:

```php
Schema::create('catatans', function (Blueprint $table) {
    $table->id();
    $table->string('judul');   // <-- TAMBAHKAN BARIS INI
    $table->timestamps();
});
```

Lalu buka `src/app/Models/Catatan.php` dan izinkan kolom `judul` diisi massal:

```php
<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class Catatan extends Model
{
    protected $fillable = ['judul']; // <-- TAMBAHKAN BARIS INI
}
```

#### 9.3 Jalankan migrasi untuk membuat tabel `catatans` di MySQL

```bash
docker compose exec app php artisan migrate
```

#### 9.4 Tambahkan 2 Route sederhana untuk uji simpan & baca data

Buka file **`src/routes/web.php`** dan tambahkan kode berikut di bagian paling bawah:

```php
use App\Models\Catatan;

// Setiap kali buka /tes-db, tambahkan 1 catatan baru ke MySQL lalu tampilkan semua isinya
Route::get('/tes-db', function () {
    Catatan::create([
        'judul' => 'Halo dari Laravel + MySQL di Docker! (' . now()->format('H:i:s') . ')',
    ]);

    return response()->json([
        'status' => 'Berhasil terhubung & menulis ke MySQL!',
        'total_catatan' => Catatan::count(),
        'data' => Catatan::latest()->get(),
    ]);
});
```

#### 9.5 Tes di Browser!

Buka **`http://localhost:8000/tes-db`** lalu **refresh browser 2–3 kali**!

Kamu akan melihat JSON dengan `total_catatan` yang bertambah setiap kali di-refresh (`1`, `2`, `3`, ...), dan kalau kamu cek tabel `catatans` di **phpMyAdmin** (`http://localhost:8080`), semua datanya benar-benar tersimpan di MySQL!

> ✨ **Perhatikan:** Kamu tadi mengedit file PHP di laptop, lalu langsung refresh browser **TANPA** menjalankan `docker compose build` atau restart container! Itulah keajaiban **Bind Mount** (`./src:/var/www/html`).

---

### Langkah 10 — Cara Mematikan & Menyalakan Ulang (Bukti Data Aman!)

Saat selesai ngoding / belajar dan ingin mematikan semua container agar tidak memakan RAM laptop:

```bash
docker compose down
```

**Apa yang terjadi saat `docker compose down`?**
- Semua container (`web`, `app`, `mysql`, `phpmyadmin`) **dimatikan dan dihapus**.
- Folder kode `src/` di laptopmu **TETAP AMAN**.
- Data MySQL di Named Volume `mysql_data` **TETAP AMAN**!

**Buktikan sendiri!** Nyalakan lagi semuanya (tidak perlu `--build` lagi):

```bash
docker compose up -d
```

Tunggu sebentar sampai `mysql` statusnya `healthy`, lalu buka lagi **`http://localhost:8000/tes-db`** atau cek di phpMyAdmin. Semua data catatanmu sebelumnya **MASIH ADA**!

> 🚨 **PERINGATAN KERAS — BEDA `down` vs `down -v`!**
> ```bash
> docker compose down      # ✅ AMAN: matikan container, data MySQL TETAP ADA
> docker compose down -v   # 💣 BAHAYA: matikan container DAN HAPUS SEMUA DATA MYSQL (reset dari nol!)
> ```
> Gunakan `docker compose down -v` **HANYA** jika kamu memang sengaja ingin menghapus seluruh isi database MySQL dan memulai dari nol (misalnya kalau kamu mengubah `DB_PASSWORD` di `.env` Docker).

---

## 📋 Kamus Perintah Sehari-hari (Contekan)

Simpan perintah-perintah ini untuk aktivitas ngoding Laravel sehari-hari di dalam folder `praktik-laravel-mysql`:

| Kebutuhan | Perintah |
|---|---|
| Menyalakan environment | `docker compose up -d` |
| Mematikan environment (data aman) | `docker compose down` |
| Cek container mana saja yang jalan | `docker compose ps` |
| Lihat log error semua container (real-time) | `docker compose logs -f` |
| Lihat log khusus Nginx atau PHP | `docker compose logs -f web app` |
| Jalankan perintah `artisan` apapun | `docker compose exec app php artisan <perintah>` |
| Contoh: buat controller | `docker compose exec app php artisan make:controller ProdukController` |
| Contoh: buka Tinker | `docker compose exec app php artisan tinker` |
| Install paket lewat Composer | `docker compose exec app composer require <nama/paket>` |
| Masuk ke terminal di dalam container PHP | `docker compose exec app sh` *(ketik `exit` untuk keluar)* |
| Masuk ke terminal MySQL | `docker compose exec mysql mysql -ularavel -prahasia laravel_belajar` |
| Rebuild kalau kamu ubah `Dockerfile` | `docker compose up -d --build` |
| Reset total database dari nol | `docker compose down -v && docker compose up -d` |

---

## 🎯 Latihan Mandiri (Uji Pemahamanmu!)

Kalau semua langkah di atas sudah berhasil, coba jawab & lakukan tantangan ini untuk mengunci pemahamanmu:

1. **Cek Pemahaman (Jawab sendiri tanpa melihat contekan):**
   - Kenapa kita butuh container `web` (Nginx) DAN `app` (PHP-FPM)? Apa tugas masing-masing?
   - Kenapa di `src/.env` kita menulis `DB_HOST=mysql` bukan `127.0.0.1`?
   - Apa perbedaan file `.env` di root folder dengan `src/.env`?
   - Apa yang terjadi kalau kamu menjalankan `docker compose down` vs `docker compose down -v`?
2. **Tantangan Praktik 1:**
   Ubah `APP_PORT=8000` di `.env` Docker menjadi `APP_PORT=9000`, lalu jalankan `docker compose up -d`. Coba akses Laravel di `http://localhost:9000`. Berhasil?
3. **Tantangan Praktik 2 (Tingkat Dewa Pemula):**
   Setelah selesai, baca [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) untuk memahami **setiap baris** isi `Dockerfile`, `compose.yaml`, `default.conf`, dan `php.ini`. Lalu coba buat folder baru di luar dan **ketik ulang** semuanya sendiri!

---

## 📚 Lanjut Belajar ke Mana Setelah Ini?

- Baca [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) — pahami setiap baris konfigurasi yang baru saja kamu jalankan.
- Baca [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) — pelajari error-error umum dan cara membacanya.
- Jika sudah lancar Laravel + MySQL di sini, lanjut ke [`../02-intermediate/02-laravel-mysql-redis/`](../02-intermediate/02-laravel-mysql-redis/) untuk menambah **Redis, Queue Worker, Vite/Node, dan Makefile**!
