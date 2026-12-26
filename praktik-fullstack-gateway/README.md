# 🌐 Praktik Naik Level: Fullstack Astro + Laravel API + MySQL + Nginx Gateway (1 Pintu!)

Selamat datang di materi lanjutan! Di 2 praktik sebelumnya, kamu sudah bisa menjalankan:
- **Laravel + MySQL** secara terpisah di `http://localhost:8000`
- **Astro (Node.js)** secara terpisah di `http://localhost:4321`

Sekarang kita gabungkan keduanya menjadi **1 aplikasi Fullstack sungguhan** seperti di perusahaan teknologi — lengkap dengan **3 konsep penting Docker level menengah** yang dijelaskan dengan bahasa awam:

1. **Reverse Proxy / API Gateway (1 Pintu Masuk)** → User cukup buka **1 alamat saja (`http://localhost:8088`)** untuk mengakses Frontend Astro DAN API Laravel, **tanpa error CORS!**
2. **Keamanan Jaringan Internal** → `frontend`, `backend`, dan `mysql` **TIDAK membuka port ke laptop sama sekali** (tidak bisa bentrok port `3306` atau `4321` dengan proyek lain!).
3. **Docker Compose `profiles`** → Menyalakan `phpmyadmin` hanya saat dibutuhkan saja agar hemat RAM!

---

## 🧠 Bagian 0: Pahami Arsitektur "1 Pintu" (Analogi Gedung Perkantoran)

Bayangkan aplikasi kita seperti **sebuah Gedung Perkantoran modern**:

```
               Browser Kamu (Tamu)
               http://localhost:8088
                        │
                        ▼  (SATU-SATUNYA Pintu Depan Gedung!)
         ┌──────────────────────────────┐
         │       gateway (Nginx)        │  ◀── Resepsionis Gedung
         │   Satu-satunya yang buka     │      Melihat tujuan tamu dari URL:
         │      port 8088 ke laptop     │
         └──────┬────────────────┬──────┘
                │                │
    URL: /*     │                │   URL: /api/*
 (halaman web)  │                │  (data JSON)
                ▼                ▼
   ┌──────────────────┐    ┌──────────────────┐
   │ frontend (Astro) │    │ backend (Laravel)│  ◀── Keduanya TIDAK buka port
   │   internal:4321  │    │  internal:9000   │      ke luar (aman di dalam!)
   └──────────────────┘    └────────┬─────────┘
                                    │
                                    ▼
                           ┌──────────────────┐
                           │  mysql (MySQL 8) │  ◀── Ruang Brankas (internal:3306)
                           │  internal:3306   │      TIDAK bentrok port 3306 laptop!
                           └────────▲─────────┘
                                    │
                           ┌────────┴─────────┐
                           │   phpmyadmin     │  ◀── Opsional! Nyala HANYA jika pakai
                           │ --profile tools  │      "docker compose --profile tools up -d"
                           └──────────────────┘
```

### 🎉 Kenapa Arsitektur 1 Pintu Ini Sangat Disukai Developer?
- **Bebas Error CORS!** Karena halaman web (`http://localhost:8088/`) memanggil API di alamat yang **sama persis** (`http://localhost:8088/api/catatan`), browser menganggap keduanya "satu rumah" — tidak perlu pusing setting CORS!
- **Bebas Bentrok Port!** `mysql` tidak membuka port `3306` ke laptop, jadi proyek ini bisa menyala **bersamaan** dengan `praktik-laravel-mysql` tanpa error `port is already allocated`!
- **Lebih Aman!** Di server sungguhan, database MySQL dan mesin PHP-FPM memang **dilarang** dibuka langsung ke internet; hanya Nginx Gateway yang boleh bertemu publik.

---

## 📁 Isi Folder Praktik Ini

| File | Kegunaan |
|---|---|
| [`compose.yaml`](compose.yaml) | Orkestra 4 service inti (`gateway`, `frontend`, `backend`, `mysql`) + 1 service opsional (`phpmyadmin`) |
| [`docker/nginx/default.conf`](docker/nginx/default.conf) | Aturan Resepsionis Gateway: `/api/*` → Laravel, `/*` → Astro (+ WebSocket Hot Reload) |
| [`docker/backend/Dockerfile`](docker/backend/Dockerfile) | Container PHP 8.4 FPM + `pdo_mysql` + Composer |
| [`docker/frontend/Dockerfile`](docker/frontend/Dockerfile) | Container Node.js 22 Alpine untuk Astro |
| [`.env.example`](.env.example) | Template konfigurasi port Gateway (`8088`), `UID/GID`, dan database |
| [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) | Bedah mendalam tentang Reverse Proxy, FastCGI, Internal Network, & `profiles` |
| [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) | Solusi cepat error Fullstack & Gateway |

---

## 🚀 Praktik Step-by-Step (Dari Nol Sampai Aplikasi Catatan Fullstack Jalan!)

### Langkah 1 — Siapkan `.env` dan Buat 2 Folder Kosong (`backend/` & `frontend/`)

```bash
cd praktik-fullstack-gateway
cp .env.example .env
mkdir -p backend frontend
```

*(Seperti biasa, cek `id -u` & `id -g`; jika bukan `1000`, sesuaikan `UID`/`GID` di `.env`.)*

---

### Langkah 2 — Bangun & Nyalakan Semua Container Inti

```bash
docker compose up -d --build
```

Cek statusnya:

```bash
docker compose ps
```

**Perhatikan 2 hal keren di output `docker compose ps`:**
1. Yang menyala ada **4 container**: `fullstack-gateway`, `fullstack-frontend`, `fullstack-backend`, `fullstack-mysql`. Container `phpmyadmin` **TIDAK ikut menyala** (hemat RAM!) karena memakai `profiles: ["tools"]`.
2. Hanya `fullstack-gateway` yang punya port terbuka ke laptop (`0.0.0.0:8088->80/tcp`). Yang lain **murni internal**!

---

### Langkah 3 — Install Backend Laravel di Folder `backend/`

Jalankan Composer di dalam container `backend`:

```bash
docker compose exec backend composer create-project laravel/laravel .
```

Setelah selesai, hubungkan Laravel ke MySQL dengan mengedit **`backend/.env`** (ubah bagian database dari `sqlite` ke `mysql`):

```env
DB_CONNECTION=mysql
DB_HOST=mysql
DB_PORT=3306
DB_DATABASE=fullstack_belajar
DB_USERNAME=laravel
DB_PASSWORD=rahasia
```

Bersihkan cache config & jalankan migrasi awal:

```bash
docker compose exec backend php artisan config:clear
docker compose exec backend php artisan migrate
```

---

### Langkah 4 — Buat API Catatan (`GET`, `POST`, `DELETE`) di Backend Laravel

#### 4.1 Buat Model + Migration `Catatan`
```bash
docker compose exec backend php artisan make:model Catatan -m
```

Edit file migration baru di **`backend/database/migrations/*_create_catatans_table.php`**:
```php
Schema::create('catatans', function (Blueprint $table) {
    $table->id();
    $table->string('judul'); // <-- tambahkan baris ini
    $table->timestamps();
});
```

Edit **`backend/app/Models/Catatan.php`**:
```php
<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class Catatan extends Model
{
    protected $fillable = ['judul'];
}
```

Jalankan migrasi:
```bash
docker compose exec backend php artisan migrate
```

#### 4.2 Aktifkan Route API (`/api/...`) di Laravel

Buka **`backend/bootstrap/app.php`**, tambahkan 1 baris `api: __DIR__.'/../routes/api.php',` di dalam `withRouting(...)`:

```php
    ->withRouting(
        web: __DIR__.'/../routes/web.php',
        api: __DIR__.'/../routes/api.php',   // <-- TAMBAHKAN BARIS INI
        commands: __DIR__.'/../routes/console.php',
        health: '/up',
    )
```

Sekarang buat file baru **`backend/routes/api.php`** dengan isi berikut:

```php
<?php

use App\Models\Catatan;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;

// GET /api/catatan -> Ambil semua catatan dari MySQL
Route::get('/catatan', function () {
    return response()->json([
        'data' => Catatan::latest()->get(),
    ]);
});

// POST /api/catatan -> Simpan catatan baru ke MySQL
Route::post('/catatan', function (Request $request) {
    $validated = $request->validate([
        'judul' => ['required', 'string', 'max:255'],
    ]);

    $catatan = Catatan::create($validated);

    return response()->json(['data' => $catatan], 201);
});

// DELETE /api/catatan/{catatan} -> Hapus catatan dari MySQL
Route::delete('/catatan/{catatan}', function (Catatan $catatan) {
    $catatan->delete();

    return response()->json(['deleted' => true]);
});
```

#### 4.3 Tes API Laravel Lewat Pintu Gateway!

```bash
curl http://localhost:8088/api/catatan
```

**Output yang diharapkan:** `{"data":[]}` — artinya **Nginx Gateway sudah sukses meneruskan `/api/catatan` ke Laravel → MySQL!**

---

### Langkah 5 — Install Frontend Astro di Folder `frontend/`

Jalankan installer Astro di dalam container `frontend`:

```bash
docker compose exec frontend npm create astro@latest . -- --template basics --install --no-git --yes
```

*(Atau tanpa flag `-- --template ...` jika ingin mode tanya-jawab interaktif.)*

Setelah selesai, restart container `frontend` agar Astro dev server menyala:

```bash
docker compose restart frontend
```

Cek log-nya untuk memastikan Astro sudah siap (`http://localhost:4321/` di dalam container):

```bash
docker compose logs --tail=20 frontend
```

Sekarang buka **`http://localhost:8088`** di browser — halaman Astro muncul lewat pintu **Nginx Gateway**!

---

### Langkah 6 — Hubungkan UI Astro ke API Laravel (Fullstack Hidup!)

Ganti seluruh isi file **`frontend/src/pages/index.astro`** dengan kode aplikasi Catatan Fullstack ini:

```astro
---
// Halaman Frontend Astro -> berbicara dengan Backend Laravel di "/api/catatan"
// Lewat 1 pintu yang sama (http://localhost:8088) -> ZERO CORS ERROR!
---

<html lang="id">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width" />
    <title>Fullstack Docker: Astro + Laravel + MySQL</title>
    <style>
      body { font-family: system-ui, sans-serif; max-width: 620px; margin: 2.5rem auto; padding: 0 1rem; background: #f8fafc; color: #0f172a; }
      h1 { margin-bottom: 0.25rem; }
      .sub { color: #64748b; margin-top: 0; font-size: 0.95rem; }
      form { display: flex; gap: 0.5rem; margin: 1.5rem 0; }
      input { flex: 1; padding: 0.7rem 0.9rem; border: 1px solid #cbd5e1; border-radius: 8px; font-size: 1rem; }
      button { padding: 0.7rem 1.2rem; border: none; border-radius: 8px; background: #2563eb; color: white; font-weight: 600; cursor: pointer; }
      button:hover { background: #1d4ed8; }
      ul { list-style: none; padding: 0; display: grid; gap: 0.6rem; }
      li { background: white; padding: 0.85rem 1rem; border-radius: 8px; border: 1px solid #e2e8f0; display: flex; justify-content: space-between; align-items: center; }
      .hapus { background: #ef4444; padding: 0.35rem 0.7rem; font-size: 0.85rem; }
      .hapus:hover { background: #dc2626; }
      .kosong { color: #94a3b8; text-align: center; padding: 1.5rem; }
    </style>
  </head>
  <body>
    <h1>📝 Catatan Fullstack Docker</h1>
    <p class="sub">
      Frontend: <strong>Astro</strong> · Backend: <strong>Laravel API</strong> · Database: <strong>MySQL</strong> · Pintu: <strong>Nginx Gateway</strong>
    </p>

    <form id="form-catatan">
      <input id="input-judul" type="text" placeholder="Tulis catatan baru..." required />
      <button type="submit">Simpan</button>
    </form>

    <ul id="daftar-catatan">
      <li class="kosong">Memuat data dari Laravel + MySQL...</li>
    </ul>

    <script>
      const form = document.getElementById('form-catatan');
      const input = document.getElementById('input-judul');
      const daftar = document.getElementById('daftar-catatan');

      async function muatCatatan() {
        const res = await fetch('/api/catatan');
        const json = await res.json();

        if (!json.data || json.data.length === 0) {
          daftar.innerHTML = '<li class="kosong">Belum ada catatan. Yuk tambah yang pertama!</li>';
          return;
        }

        daftar.innerHTML = '';
        for (const item of json.data) {
          const li = document.createElement('li');
          const span = document.createElement('span');
          span.textContent = item.judul;

          const btn = document.createElement('button');
          btn.className = 'hapus';
          btn.textContent = 'Hapus';
          btn.onclick = async () => {
            await fetch(`/api/catatan/${item.id}`, { method: 'DELETE' });
            muatCatatan();
          };

          li.append(span, btn);
          daftar.appendChild(li);
        }
      }

      form.addEventListener('submit', async (e) => {
        e.preventDefault();
        const judul = input.value.trim();
        if (!judul) return;

        await fetch('/api/catatan', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', 'Accept': 'application/json' },
          body: JSON.stringify({ judul }),
        });

        input.value = '';
        muatCatatan();
      });

      muatCatatan();
    </script>
  </body>
</html>
```

Simpan file tersebut, lalu buka **`http://localhost:8088`**!
1. Ketik beberapa catatan lalu klik **Simpan**.
2. Refresh halaman → catatan tetap muncul (tersimpan di **MySQL** via **Laravel API**!).
3. Klik **Hapus** → catatan langsung terhapus dari MySQL!

---

### Langkah 7 — Pelajari Fitur Baru: Menyalakan Service Opsional dengan `--profile`!

Ingat tadi `phpmyadmin` tidak ikut menyala biar hemat RAM?
Kalau sekarang kamu ingin mengintip tabel `catatans` di MySQL lewat phpMyAdmin, cukup nyalakan profil `tools`:

```bash
docker compose --profile tools up -d
```

Buka **`http://localhost:8089`** (login: `laravel` / `rahasia`), lalu lihat database `fullstack_belajar` → tabel `catatans`!

Kalau sudah selesai mengecek database, kamu bisa mematikan phpMyAdmin saja tanpa mengganggu aplikasi:

```bash
docker compose stop phpmyadmin
```

---

### Langkah 8 — Mematikan Seluruh Stack Fullstack

```bash
docker compose --profile tools down
```
*(Pakai `--profile tools` saat `down` agar container opsional `phpmyadmin` juga ikut dibersihkan jika sempat dinyalakan. Data MySQL di volume `fullstack_mysql_data` tetap 100% aman!)*

---

## 🎯 Apa yang Baru Saja Kamu Kuasai?

Di modul ini kamu baru saja mempraktikkan **arsitektur production-style yang dipakai oleh perusahaan IT sungguhan**:
- ✅ **1 Pintu Nginx Reverse Proxy / Gateway** (`/` → Frontend, `/api` → Backend)
- ✅ **Zero CORS** karena frontend dan backend dilayani dari origin yang sama
- ✅ **Keamanan Network Internal** (`mysql`, `backend`, `frontend` tersembunyi tanpa port publik)
- ✅ **Multi-Dockerfile dalam 1 Compose** (`docker/backend/Dockerfile` & `docker/frontend/Dockerfile`)
- ✅ **Docker Compose `profiles`** untuk menghemat RAM laptop

Baca [`PENJELASAN-FILE.md`](PENJELASAN-FILE.md) untuk memahami cara kerja `proxy_pass` vs `fastcgi_pass` dan WebSocket Hot Reload di balik layar!
