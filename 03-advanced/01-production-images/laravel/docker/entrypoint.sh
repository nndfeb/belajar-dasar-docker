#!/bin/sh
# Entrypoint production Laravel.
# Dijalankan SETIAP container start, sebelum CMD (php-fpm / queue:work / schedule:work).
set -e

# Cache konfigurasi di runtime (bukan saat build) karena env baru tersedia di sini
php artisan config:cache
php artisan route:cache
php artisan view:cache
php artisan event:cache

# Migrasi otomatis hanya bila diminta (aktifkan di SATU service saja, misal "app")
if [ "${RUN_MIGRATIONS:-false}" = "true" ]; then
  php artisan migrate --force
fi

# exec: CMD menggantikan proses shell -> menerima sinyal SIGTERM dengan benar
exec "$@"
