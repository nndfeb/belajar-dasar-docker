# 🔍 Bedah Tuntas Baris per Baris: Penjelasan Setiap File

Dokumen ini menjelaskan **setiap baris** dari seluruh file konfigurasi di folder `praktik-laravel-mysql` menggunakan bahasa sehari-hari untuk pemula. Jangan hanya jalan—pahami juga **kenapa** baris itu ditulis!

---

## 1. Bedah `Dockerfile` (Resep Membuat Container PHP-FPM)

File: [`Dockerfile`](Dockerfile)

| Baris / Kode | Penjelasan untuk Pemula |
|---|---|
| `FROM php:8.4-fpm-alpine` | **Bahan dasar.** Kita tidak menginstall Linux & PHP dari nol. Kita ambil image resmi dari Docker Hub yang sudah berisi PHP 8.4 mode **FPM** (mode khusus untuk bekerja sama dengan Nginx) di atas sistem operasi **Alpine Linux** (Linux super kecil, ukuran hanya beberapa MB). |
| `RUN apk add --no-cache git unzip curl` | `apk` adalah "Play Store / apt" miliknya Alpine Linux. Kita install `git`, `unzip`, dan `curl` karena Composer membutuhkannya saat mengunduh & mengekstrak paket Laravel. `--no-cache` artinya jangan simpan file sampah installer supaya image tetap ramping. |
| `COPY --from=mlocati/php-extension-installer ...` | **Trik cerdas (Multi-stage copy).** Di Linux, menginstall ekstensi PHP secara manual sering ribet karena harus install banyak library C dulu. Kita meminjam 1 alat praktis bernama `install-php-extensions` dari image orang lain, lalu menaruhnya di `/usr/local/bin/` container kita. |
| `RUN install-php-extensions pdo_mysql zip intl bcmath opcache` | Menginstall 5 ekstensi PHP penting:<br>• **`pdo_mysql`**: WAJIB! Tanpa ini, Laravel akan error `could not find driver` saat konek ke MySQL.<br>• **`zip`**: untuk ekstrak paket Composer.<br>• **`intl`**: untuk format mata uang, bahasa, & tanggal.<br>• **`bcmath`**: untuk hitungan matematika presisi tinggi.<br>• **`opcache`**: mempercepat eksekusi PHP. |
| `COPY --from=composer:2 /usr/bin/composer /usr/bin/composer` | Menyalin program **Composer versi 2** langsung dari image resmi `composer:2` ke dalam container kita. Hasilnya, container kita langsung bisa menjalankan perintah `composer`. |
| `ARG UID=1000` & `ARG GID=1000` | Variabel yang hanya dipakai **saat proses build**. Nilai defaultnya `1000`, tapi bisa ditimpa oleh nilai dari `compose.yaml` (yang mengambil dari `.env`). |
| `RUN addgroup ... && adduser ... && sed ...` | Membuat user biasa bernama **`laravel`** dengan nomor ID yang **sama persis dengan akun laptopmu**, lalu mengubah pengaturan PHP-FPM agar berjalan sebagai user `laravel` (bukan `www-data` atau `root`).<br>**Manfaat:** setiap file yang dibuat lewat `php artisan make:...` bisa langsung kamu edit & simpan di VS Code tanpa terkunci *Permission Denied*! |
| `COPY docker/php/php.ini /usr/local/etc/php/conf.d/99-dev.ini` | Menyalin file konfigurasi PHP buatan kita ke dalam folder konfigurasi PHP container. PHP otomatis membaca semua file `.ini` di folder `conf.d/`. |
| `WORKDIR /var/www/html` | Menetapkan "folder kerja default". Setiap kali kamu mengetik `docker compose exec app ...`, terminal langsung berada di `/var/www/html` (tempat kode Laravel kita berada). |
| `USER laravel` | Berpindah dari user `root` ke user `laravel` untuk semua perintah selanjutnya dan saat container berjalan. |
| `EXPOSE 9000` | Catatan/dokumentasi bahwa layanan PHP-FPM di dalam container ini mendengarkan di port `9000`. |
| `CMD ["php-fpm"]` | **Perintah utama saat container menyala.** Container akan terus hidup selama proses `php-fpm` hidup dan menunggu permintaan dari Nginx. |

---

## 2. Bedah `compose.yaml` (Dirigen Orkestra 4 Container)

File: [`compose.yaml`](compose.yaml)

Docker Compose otomatis membuat **1 jaringan pribadi (private network)** untuk semua service di dalam 1 file `compose.yaml`. Artinya `web`, `app`, `mysql`, dan `phpmyadmin` otomatis bisa saling memanggil menggunakan **nama service-nya**!

### A. Service `app` (PHP-FPM)
```yaml
app:
  build:
    context: .
    args:
      UID: ${UID:-1000}
      GID: ${GID:-1000}
  container_name: belajar-laravel-app
  volumes:
    - ./src:/var/www/html
  depends_on:
    mysql:
      condition: service_healthy
```
- **`build.context: .`**: Bangun image dari `Dockerfile` yang ada di folder saat ini (`.`).
- **`${UID:-1000}`**: Ambil nilai `UID` dari file `.env` Docker. Kalau di `.env` tidak ada, pakai nilai cadangan `1000`.
- **`volumes: - ./src:/var/www/html`**: **Bind Mount.** Formatnya selalu `LOKASI_DI_LAPTOP:LOKASI_DI_CONTAINER`. Semua file di folder `./src` laptopmu langsung terlihat secara real-time di `/var/www/html` dalam container!
- **`depends_on` + `condition: service_healthy`**: Jangan nyalakan `app` dulu sebelum `mysql` selesai booting DAN lulus tes kesehatan (*healthcheck*).

### B. Service `web` (Nginx)
```yaml
web:
  image: nginx:1.27-alpine
  container_name: belajar-laravel-web
  ports:
    - "${APP_PORT:-8000}:80"
  volumes:
    - ./src:/var/www/html:ro
    - ./docker/nginx/default.conf:/etc/nginx/conf.d/default.conf:ro
  depends_on:
    - app
```
- **`image: nginx:1.27-alpine`**: Tidak perlu `Dockerfile` sendiri, langsung pakai image resmi Nginx.
- **`ports: - "${APP_PORT:-8000}:80"`**: Formatnya selalu **`PORT_LAPTOP:PORT_CONTAINER`**. Ketika kamu membuka `http://localhost:8000` di browser laptop, Docker meneruskannya ke port `80` di dalam container Nginx.
- **`:ro` (Read-Only)**: Nginx hanya boleh **membaca** file kode & konfigurasi, tidak boleh mengubahnya. Lebih aman!

### C. Service `mysql` (Database MySQL 8.4)
```yaml
mysql:
  image: mysql:8.4
  container_name: belajar-laravel-mysql
  environment:
    MYSQL_DATABASE: ${DB_DATABASE:-laravel_belajar}
    MYSQL_USER: ${DB_USERNAME:-laravel}
    MYSQL_PASSWORD: ${DB_PASSWORD:-rahasia}
    MYSQL_ROOT_PASSWORD: ${DB_ROOT_PASSWORD:-rootrahasia}
  ports:
    - "${MYSQL_PORT:-3306}:3306"
  volumes:
    - mysql_data:/var/lib/mysql
  healthcheck:
    test: ["CMD-SHELL", "mysqladmin ping -h 127.0.0.1 -uroot -p$$MYSQL_ROOT_PASSWORD --silent"]
    interval: 5s
    timeout: 3s
    retries: 20
```
- **`environment`**: Variabel khusus yang dibaca image resmi MySQL **HANYA SAAT PERTAMA KALI** folder data `/var/lib/mysql` masih kosong. MySQL otomatis membuatkan database `laravel_belajar` dan user `laravel` dengan password `rahasia`.
  > ⚠️ **Catatan Penting:** Jika nanti kamu mengubah `DB_PASSWORD` di `.env` padahal volume `mysql_data` sudah terisi data, MySQL **tidak akan mengubah password lama** kecuali kamu reset volume dengan `docker compose down -v`.
- **`volumes: - mysql_data:/var/lib/mysql`**: **Named Volume.** Data tabel MySQL disimpan di tempat khusus milik Docker bernama `mysql_data` (yang didaftarkan di bagian paling bawah `volumes:`). Jadi meski container dihapus, data tidak hilang.
- **`healthcheck`**: MySQL butuh waktu 10–30 detik saat pertama kali menyala untuk inisialisasi. `healthcheck` rutin menjalankan `mysqladmin ping` tiap 5 detik (maksimal 20 kali coba). Baru setelah MySQL menjawab "Oke, saya siap!", statusnya berubah jadi `healthy`.
  *(Tanda `$$` ganda adalah cara menulis `$` agar tidak dievaluasi oleh Docker Compose di laptop, melainkan dievaluasi di dalam container MySQL).*

### D. Service `phpmyadmin`
```yaml
phpmyadmin:
  image: phpmyadmin:latest
  container_name: belajar-laravel-pma
  ports:
    - "${PMA_PORT:-8080}:80"
  environment:
    PMA_HOST: mysql
    PMA_PORT: 3306
  depends_on:
    mysql:
      condition: service_healthy
```
- **`PMA_HOST: mysql`**: Memberi tahu phpMyAdmin agar terhubung ke container bernama `mysql`.
- **`ports: "${PMA_PORT:-8080}:80"`**: Membuka phpMyAdmin di `http://localhost:8080`.

---

## 3. Bedah `docker/nginx/default.conf` (Aturan Web Server Nginx)

File: [`docker/nginx/default.conf`](docker/nginx/default.conf)

| Bagian | Penjelasan Sederhana |
|---|---|
| `listen 80;` | Nginx menunggu pengunjung masuk lewat port 80 di dalam container. |
| `root /var/www/html/public;` | **PENTING di Laravel!** Folder yang boleh diakses publik hanyalah folder `public/`. Folder lain (`app/`, `config/`, `.env`) tersembunyi di luar `public/` agar aman dari hacker. |
| `client_max_body_size 20M;` | Batas maksimal ukuran file upload di sisi Nginx (20 MB). Kalau ini tidak diatur, default Nginx cuma 1 MB dan upload foto akan gagal error `413 Request Entity Too Large`. |
| `try_files $uri $uri/ /index.php?$query_string;` | Urutan kerja saat ada pengunjung buka URL (misal `/tes-db` atau `/logo.png`):<br>1. Cek ada file asli `/public/tes-db`? Kalau ada (misal `/logo.png`), kirim langsung.<br>2. Cek ada folder `/public/tes-db/`? Kalau ada, buka.<br>3. Kalau tidak ada keduanya, serahkan ke `/index.php` (pintu masuk sistem Routing Laravel!). |
| `location ~ \.php$ { fastcgi_pass app:9000; ... }` | Kalau file yang diminta berakhiran `.php`, Nginx tidak bisa menjalankannya sendiri. Nginx mengirim tugasnya lewat jaringan internal Docker ke **container `app` di port `9000`** (PHP-FPM). |
| `location ~ /\.(?!well-known).* { deny all; }` | Tolak siapapun yang mencoba mengakses file tersembunyi berawalan titik (seperti `.env` atau `.git`). |

---

## 4. Bedah `docker/php/php.ini` (Pengaturan PHP Development)

File: [`docker/php/php.ini`](docker/php/php.ini)

| Pengaturan | Penjelasan |
|---|---|
| `memory_limit = 512M` | Batas RAM maksimal per proses PHP (default PHP biasanya 128M, kadang kurang saat menjalankan Composer atau memproses file besar). |
| `upload_max_filesize = 20M` & `post_max_size = 20M` | Mengizinkan upload file sampai 20 MB (harus cocok dengan `client_max_body_size` di Nginx). |
| `display_errors = On` & `error_reporting = E_ALL` | Saat belajar/development, tampilkan semua error PHP dengan jelas agar mudah diperbaiki. *(Di server production nanti wajib diubah ke `Off`!)* |
| `opcache.revalidate_freq = 0` | Memastikan setiap kali kamu save kode PHP di VS Code, PHP langsung memakai kode terbaru tanpa menyimpan versi lama di cache. |

---

## 5. Bedah `.dockerignore`

File: [`.dockerignore`](.dockerignore)

Sama seperti `.gitignore`, file ini memberi tahu Docker: *"Saat menjalankan `docker build`, jangan kirim folder `src/`, `.git`, atau `.env` ke mesin build Docker!"*
- Kenapa `src/` diabaikan saat build? Karena kita **tidak menanam kode Laravel ke dalam image** saat development; kita menghubungkannya lewat **Bind Mount** (`./src:/var/www/html`) di `compose.yaml`.
- Kenapa `.env` diabaikan? Agar password di laptop tidak pernah tidak sengaja masuk ke dalam image Docker.
