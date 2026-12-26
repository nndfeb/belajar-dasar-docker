# ==============================================================================
# FILE: Dockerfile
# ==============================================================================
# Dockerfile adalah "RESEP" untuk membuat cetakan (Image) container PHP
# yang siap menjalankan Laravel + terhubung ke MySQL.
#
# Kita pakai PHP-FPM (FastCGI Process Manager) berbasis Alpine Linux:
#   - php:8.4-fpm-alpine -> PHP versi 8.4 + sistem operasi Linux super ringan
# ==============================================================================

# 1. Ambil bahan dasar: Image resmi PHP 8.4 (mode PHP-FPM) di atas Alpine Linux
FROM php:8.4-fpm-alpine

# 2. Install alat bantu dasar di sistem Linux container:
#    - git, unzip, curl: dibutuhkan oleh Composer saat download paket Laravel
RUN apk add --no-cache git unzip curl

# 3. Ambil alat praktis "install-php-extensions" dari image luar
#    Alat ini otomatis menginstall ekstensi PHP beserta library sistemnya
COPY --from=mlocati/php-extension-installer /usr/bin/install-php-extensions /usr/local/bin/

# 4. Install ekstensi PHP yang dibutuhkan oleh Laravel & MySQL:
#    - pdo_mysql : WAJIB! Jembatan agar PHP/Laravel bisa bicara dengan MySQL
#    - zip       : untuk ekstrak paket Composer & file zip
#    - intl      : format bahasa, tanggal, angka internasional
#    - bcmath    : perhitungan angka desimal presisi tinggi
#    - opcache   : mempercepat eksekusi kode PHP
RUN install-php-extensions pdo_mysql zip intl bcmath opcache

# 5. Ambil Composer (manajer paket PHP, seperti npm di JavaScript) versi 2
COPY --from=composer:2 /usr/bin/composer /usr/bin/composer

# 6. Buat user biasa bernama "laravel" di dalam container
#    UID dan GID disamakan dengan user laptopmu agar file hasil
#    "composer" atau "php artisan" bisa kamu edit dengan bebas di VS Code!
ARG UID=1000
ARG GID=1000
RUN addgroup -g ${GID} laravel \
    && adduser -D -u ${UID} -G laravel -s /bin/sh laravel \
    && sed -i "s/user = www-data/user = laravel/; s/group = www-data/group = laravel/" \
       /usr/local/etc/php-fpm.d/www.conf

# 7. Salin file pengaturan PHP khusus development (limit upload, tampilkan error)
COPY docker/php/php.ini /usr/local/etc/php/conf.d/99-dev.ini

# 8. Tentukan folder kerja utama di dalam container
#    Semua perintah yang kita jalankan di container otomatis berada di folder ini
WORKDIR /var/www/html

# 9. Jalankan container sebagai user "laravel" (bukan root) demi keamanan & izin file
USER laravel

# 10. Informasi bahwa PHP-FPM bekerja di port internal 9000 (untuk dihubungi Nginx)
EXPOSE 9000

# 11. Perintah utama saat container menyala: jalankan mesin PHP-FPM
CMD ["php-fpm"]
