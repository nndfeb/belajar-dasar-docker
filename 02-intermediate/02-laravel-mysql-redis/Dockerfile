# Dockerfile DEVELOPMENT untuk Laravel (PHP-FPM)
FROM php:8.4-fpm-alpine

# Installer ekstensi PHP yang praktis (menangani dependency sistem otomatis)
COPY --from=mlocati/php-extension-installer /usr/bin/install-php-extensions /usr/local/bin/
RUN install-php-extensions pdo_mysql pdo_pgsql redis zip intl bcmath pcntl opcache

# Composer
COPY --from=composer:2 /usr/bin/composer /usr/bin/composer

# Buat user dengan UID/GID sama seperti user di laptop
# -> file yang dibuat artisan/composer tidak dimiliki root
ARG UID=1000
ARG GID=1000
RUN addgroup -g ${GID} laravel \
    && adduser -D -u ${UID} -G laravel -s /bin/sh laravel \
    && sed -i "s/user = www-data/user = laravel/; s/group = www-data/group = laravel/" \
       /usr/local/etc/php-fpm.d/www.conf

COPY docker/php/php.ini /usr/local/etc/php/conf.d/99-dev.ini

WORKDIR /var/www/html
USER laravel

EXPOSE 9000
CMD ["php-fpm"]
