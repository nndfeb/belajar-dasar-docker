# 🩺 Troubleshooting: Fullstack Gateway (Astro + Laravel + MySQL)

---

### 1. Buka `http://localhost:8088` muncul **`502 Bad Gateway`**

**Penyebab:**
Container `frontend` (Astro) belum menjalankan dev server (masih menunggu karena belum install Astro atau lupa `docker compose restart frontend`).

**Solusi:**
Cek log container `frontend`:
```bash
docker compose logs --tail=30 frontend
```
Jika `frontend/package.json` sudah ada, jalankan:
```bash
docker compose restart frontend
```

---

### 2. Buka `http://localhost:8088/api/catatan` muncul **`404 Not Found`** (format JSON Laravel)

**Penyebab:**
1. Kamu lupa menambahkan baris `api: __DIR__.'/../routes/api.php',` di `backend/bootstrap/app.php`.
2. Atau file `backend/routes/api.php` belum dibuat / salah nama.

**Solusi:**
1. Cek `backend/bootstrap/app.php` dan pastikan baris `api:` sudah ada.
2. Cek daftar route yang terdaftar di Laravel:
   ```bash
   docker compose exec backend php artisan route:list --path=api
   ```
   Harus muncul `GET api/catatan`, `POST api/catatan`, dan `DELETE api/catatan/{catatan}`.

---

### 3. Buka `http://localhost:8088/api/catatan` muncul **`File not found.`** (teks putih polos)

**Penyebab:**
Laravel belum terinstall di folder `backend/`, sehingga file `backend/public/index.php` belum ada.

**Solusi:**
Jalankan Langkah 3 di `README.md`:
```bash
docker compose exec backend composer create-project laravel/laravel .
```

---

### 4. Klik "Simpan" di halaman Astro tapi tidak tersimpan / error `500`

**Penyebab paling sering:**
1. Belum menjalankan `docker compose exec backend php artisan migrate` (tabel `catatans` belum ada di MySQL).
2. `backend/.env` masih memakai `sqlite` atau `DB_DATABASE` belum diubah ke `fullstack_belajar`.

**Solusi:**
Cek log Laravel untuk melihat error pastinya:
```bash
tail -n 40 backend/storage/logs/laravel.log
```
Pastikan `backend/.env` cocok dengan `.env` Docker, lalu jalankan:
```bash
docker compose exec backend php artisan config:clear
docker compose exec backend php artisan migrate
```

---

### 5. Error `port is already allocated` untuk port `8088` atau `8089`

**Solusi:**
Ubah `GATEWAY_PORT` atau `PMA_PORT` di `.env` (root folder `praktik-fullstack-gateway/`), lalu jalankan `docker compose up -d`.

---

### 6. Menjalankan `docker compose down`, tapi `phpmyadmin` masih nyala

**Penyebab:**
`phpmyadmin` punya `profiles: ["tools"]`. Perintah `docker compose down` tanpa `--profile` terkadang tidak mengikutsertakan service ber-profile.

**Solusi:**
```bash
docker compose --profile tools down
```
