# 🩺 Troubleshooting: Solusi Error Paling Sering Dialami Pemula

Kalau kamu menemukan error saat praktik, **jangan panik!** Error adalah bagian normal saat belajar Docker. Cari pesan error yang mirip di bawah ini dan ikuti solusinya.

---

### 1. Error: `Bind for 0.0.0.0:3306 failed: port is already allocated` (atau port `8000` / `8080`)

**Penyebab:**
Port tersebut sudah dipakai oleh aplikasi lain di laptopmu (misalnya kamu sudah punya MySQL/XAMPP/Laragon yang sedang menyala di port `3306`, atau ada proyek lain di port `8000`).

**Solusi:**
Buka file **`.env` milik Docker** (di root folder `praktik-laravel-mysql/.env`), lalu ganti angka port-nya ke angka lain yang kosong:
```env
APP_PORT=8001
PMA_PORT=8081
MYSQL_PORT=3307
```
Lalu jalankan ulang:
```bash
docker compose up -d
```
*(Ingat: `DB_PORT` di `src/.env` milik Laravel **TETAP `3306`**, karena Laravel berkomunikasi lewat jaringan internal Docker, bukan port laptop!)*

---

### 2. Error saat `php artisan migrate`: `SQLSTATE[HY000] [2002] Connection refused`

**Penyebab (99% kasus pemula):**
Di file **`src/.env`** milik Laravel, kamu masih menulis `DB_HOST=127.0.0.1` atau `DB_HOST=localhost`!

**Solusi:**
1. Buka `src/.env`, pastikan tertulis:
   ```env
   DB_CONNECTION=mysql
   DB_HOST=mysql
   DB_PORT=3306
   ```
2. Bersihkan cache config Laravel:
   ```bash
   docker compose exec app php artisan config:clear
   ```
3. Cek apakah container `mysql` sudah berstatus `(healthy)`:
   ```bash
   docker compose ps
   ```
4. Jalankan ulang:
   ```bash
   docker compose exec app php artisan migrate
   ```

---

### 3. Error: `SQLSTATE[HY000] [1045] Access denied for user 'laravel'@'...'`

**Penyebab:**
1. Username atau password di `src/.env` (Laravel) **tidak sama** dengan `.env` (Docker).
2. Atau kamu sempat mengubah `DB_PASSWORD` di `.env` Docker **setelah** MySQL pernah menyala sebelumnya (volume `mysql_data` masih menyimpan password lama!).

**Solusi:**
- Pastikan nilai `DB_DATABASE`, `DB_USERNAME`, dan `DB_PASSWORD` di `.env` Docker **sama persis** dengan `src/.env` Laravel.
- Jika kamu baru saja mengubah password di `.env` Docker dan ingin menerapkan password baru dari awal (⚠️ menghapus semua isi tabel):
  ```bash
  docker compose down -v
  docker compose up -d
  docker compose exec app php artisan migrate
  ```

---

### 4. Error di Browser: `SQLSTATE[42S02]: Base table or view not found: 1146 Table 'laravel_belajar.sessions' doesn't exist`

**Penyebab:**
Laravel versi terbaru menyimpan session login di tabel `sessions` milik database, tapi kamu belum menjalankan migrasi setelah mengganti `DB_CONNECTION` ke `mysql`.

**Solusi:**
Jalankan migrasi:
```bash
docker compose exec app php artisan migrate
```
Lalu refresh browser!

---

### 5. Error: `could not find driver (Connection: mysql)`

**Penyebab:**
Ekstensi `pdo_mysql` belum terinstall di image PHP (biasanya terjadi kalau kamu membuat `Dockerfile` sendiri dan lupa baris `install-php-extensions pdo_mysql`, atau belum `--build` ulang).

**Solusi:**
Pastikan `pdo_mysql` ada di `Dockerfile`, lalu rebuild:
```bash
docker compose up -d --build
```
Kamu bisa memastikan ekstensi `pdo_mysql` sudah aktif dengan:
```bash
docker compose exec app php -m | grep pdo_mysql
```
*(Harus muncul tulisan `pdo_mysql`)*

---

### 6. Error saat edit/simpan file di VS Code: `EACCES: permission denied`

**Penyebab:**
1. Kamu lupa menjalankan `mkdir -p src` sebelum `docker compose up`, sehingga folder `src/` dibuat oleh Docker sebagai milik `root`.
2. Atau `UID`/`GID` di `.env` Docker tidak sama dengan hasil perintah `id -u` / `id -g` di laptopmu.

**Solusi (Linux / WSL2):**
1. Kembalikan kepemilikan folder `src/` ke akun laptopmu:
   ```bash
   sudo chown -R $(id -u):$(id -g) src
   ```
2. Pastikan `UID` dan `GID` di `.env` Docker sesuai hasil `id -u` dan `id -g`, lalu rebuild:
   ```bash
   docker compose up -d --build
   ```

---

### 7. Error di Browser: `403 Forbidden` atau `404 Not Found` (tampilan hitam-putih Nginx)

**Penyebab:**
Folder `src/` masih kosong (kamu belum menjalankan Langkah 5: `composer create-project laravel/laravel .`), sehingga file `src/public/index.php` belum ada.

**Solusi:**
Cek apakah `src/public/index.php` sudah ada:
```bash
ls -la src/public/index.php
```
Jika belum ada, jalankan Langkah 5 dari `README.md`.

---

### 8. Error di Browser: `502 Bad Gateway`

**Penyebab:**
Container `web` (Nginx) tidak bisa menghubungi container `app` (PHP-FPM) — biasanya karena container `app` sedang mati/crash atau baru restart.

**Solusi:**
Cek status dan log container `app`:
```bash
docker compose ps
docker compose logs app
```
Jika `app` mati (`Exited`), jalankan ulang:
```bash
docker compose up -d
```

---

### 9. Error saat Laravel menulis log/cache: `The stream or file "/var/www/html/storage/logs/laravel.log" could not be opened: Permission denied`

**Penyebab:**
Folder `storage/` dan `bootstrap/cache/` belum punya izin tulis untuk user `laravel` di container.

**Solusi:**
```bash
chmod -R 775 src/storage src/bootstrap/cache
```

---

### 10. Error: `permission denied while trying to connect to the Docker daemon socket` (Linux)

**Penyebab:**
User Linux kamu belum dimasukkan ke grup `docker`.

**Solusi:**
```bash
sudo usermod -aG docker $USER
newgrp docker
```
*(Atau logout lalu login kembali ke laptopmu).*

---

### 💡 Jurus Pamungkas Debugging (Kalau Muncul Error Lain)

Kalau error tidak ada di daftar atas, selalu jalankan **3 perintah detektif** ini:

```bash
# 1. Cek semua container hidup & healthy?
docker compose ps

# 2. Baca log error dari container terkait (tekan Ctrl+C untuk keluar)
docker compose logs --tail=50 app web mysql

# 3. Cek log error milik Laravel sendiri
tail -n 50 src/storage/logs/laravel.log
```
