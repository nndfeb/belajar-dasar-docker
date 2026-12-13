# 📋 Docker Cheatsheet

## Image
```bash
docker pull nginx:alpine            # unduh image
docker images                       # daftar image
docker build -t nama:tag .          # build dari Dockerfile di folder ini
docker build -t nama --target web . # build stage tertentu (multi-stage)
docker history nama:tag             # lihat layer & ukurannya
docker rmi nama:tag                 # hapus image
docker image prune                  # hapus image "dangling"
```

## Container
```bash
docker run -d --name web -p 8080:80 nginx:alpine   # jalankan di background
docker run --rm -it alpine sh                      # interaktif, auto-hapus
docker ps / docker ps -a                           # yang jalan / semua
docker logs -f web                                 # ikuti log
docker exec -it web sh                             # masuk ke container
docker stop web && docker rm web                   # hentikan & hapus
docker inspect web                                 # detail JSON
docker stats                                       # pemakaian CPU/RAM
docker cp web:/etc/nginx/nginx.conf .              # salin file keluar
```

## Volume & Network
```bash
docker volume ls | create | rm | inspect NAMA
docker network ls | create | rm | inspect NAMA
docker run -v data:/var/lib/postgresql/data ...    # named volume
docker run -v "$PWD":/app ...                      # bind mount
docker run --network netku ...                     # pakai network custom
```

## Docker Compose
```bash
docker compose up -d                # jalankan semua service
docker compose up -d --build        # rebuild image dulu
docker compose ps                   # status service
docker compose logs -f app          # log service tertentu
docker compose exec app sh          # masuk ke service yang jalan
docker compose run --rm app CMD     # jalankan perintah sekali pakai
docker compose down                 # stop + hapus container & network
docker compose down -v              # ...plus hapus volume (DATA HILANG!)
docker compose config               # tampilkan konfigurasi final (debug)
docker compose --profile tools up   # aktifkan service ber-profile
docker compose -f compose.yaml -f compose.prod.yaml up -d   # gabung file
```

## Bersih-bersih
```bash
docker system df                    # pemakaian disk
docker system prune                 # hapus semua yang tidak terpakai
docker system prune -a --volumes    # agresif (hati-hati!)
docker builder prune                # hapus build cache
```

## Perintah Khusus Stack
```bash
# Laravel
docker compose exec app php artisan migrate
docker compose exec app composer require laravel/sanctum
docker compose run --rm app php artisan tinker

# Node
docker compose exec api npm install express
docker compose exec api npm test

# Rust
docker compose exec api cargo add serde --features derive
docker compose exec api cargo test

# Database
docker compose exec postgres psql -U app -d appdb
docker compose exec mysql mysql -u app -p appdb
docker compose exec redis redis-cli
docker compose exec mongo mongosh -u root -p
```
