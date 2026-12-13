# syntax=docker/dockerfile:1
# ===== Production Dockerfile: Laravel =====
# Satu Dockerfile, beberapa TARGET:
#   --target app  -> PHP-FPM berisi kode + vendor (dipakai juga untuk queue & scheduler)
#   --target web  -> Nginx berisi folder public/ (asset hasil build Vite)

ARG PHP_VERSION=8.4

# ---- Stage: base (PHP + ekstensi) ----
FROM php:${PHP_VERSION}-fpm-alpine AS base
COPY --from=mlocati/php-extension-installer /usr/bin/install-php-extensions /usr/local/bin/
RUN install-php-extensions pdo_mysql pdo_pgsql redis zip intl bcmath pcntl opcache
WORKDIR /var/www/html

# ---- Stage: vendor (composer install tanpa dev dependency) ----
FROM base AS vendor
COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
ENV COMPOSER_CACHE_DIR=/tmp/composer-cache
COPY src/composer.json src/composer.lock ./
RUN --mount=type=cache,target=/tmp/composer-cache \
    composer install --no-dev --no-scripts --no-autoloader --prefer-dist --no-interaction
COPY src/ .
RUN composer dump-autoload --optimize --no-dev

# ---- Stage: assets (build frontend dengan Vite) ----
FROM node:24-alpine AS assets
WORKDIR /app
COPY src/package.json src/package-lock.json* ./
RUN --mount=type=cache,target=/root/.npm \
    if [ -f package-lock.json ]; then npm ci; else npm install; fi
COPY src/ .
RUN npm run build

# ---- Target: app (PHP-FPM production) ----
FROM base AS app
COPY docker/php.ini /usr/local/etc/php/conf.d/99-production.ini
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
RUN chmod +x /usr/local/bin/entrypoint

COPY --from=vendor --chown=www-data:www-data /var/www/html /var/www/html
COPY --from=assets --chown=www-data:www-data /app/public/build /var/www/html/public/build

USER www-data
EXPOSE 9000
HEALTHCHECK --interval=15s --timeout=3s --start-period=20s --retries=3 \
  CMD php-fpm -t || exit 1
ENTRYPOINT ["entrypoint"]
CMD ["php-fpm"]

# ---- Target: web (Nginx + file statis) ----
FROM nginx:1.27-alpine AS web
COPY docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=app /var/www/html/public /var/www/html/public
HEALTHCHECK --interval=15s --timeout=3s --retries=3 \
  CMD wget -qO- http://127.0.0.1/up >/dev/null || exit 1
