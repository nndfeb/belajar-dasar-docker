# ==============================================================================
# FILE: docker/backend/Dockerfile (Container PHP 8.4 FPM + Composer untuk Laravel)
# ==============================================================================
FROM php:8.4-fpm-alpine

RUN apk add --no-cache git unzip curl

COPY --from=mlocati/php-extension-installer /usr/bin/install-php-extensions /usr/local/bin/
RUN install-php-extensions pdo_mysql zip intl bcmath opcache

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer

ARG UID=1000
ARG GID=1000
RUN addgroup -g ${GID} laravel \
    && adduser -D -u ${UID} -G laravel -s /bin/sh laravel \
    && sed -i "s/user = www-data/user = laravel/; s/group = www-data/group = laravel/" \
       /usr/local/etc/php-fpm.d/www.conf

COPY docker/backend/php.ini /usr/local/etc/php/conf.d/99-dev.ini

WORKDIR /var/www/html
USER laravel

EXPOSE 9000
CMD ["php-fpm"]
