# Versi BASIC: Laravel + SQLite dalam SATU container,
# dijalankan dengan server bawaan `php artisan serve` (hanya untuk belajar/dev).
FROM php:8.4-cli-alpine

# Composer diambil langsung dari image resminya (trik COPY --from)
COPY --from=composer:2 /usr/bin/composer /usr/bin/composer

# pdo_sqlite sudah ada di image php resmi. Kita tambah ekstensi zip untuk composer.
RUN apk add --no-cache libzip-dev unzip \
    && docker-php-ext-install zip

WORKDIR /var/www/html

# Salin source Laravel (dibuat dengan composer create-project, lihat README)
COPY src/ .

RUN composer install --no-interaction --prefer-dist \
    && touch database/database.sqlite \
    && php artisan migrate --force

EXPOSE 8000

CMD ["php", "artisan", "serve", "--host=0.0.0.0", "--port=8000"]
