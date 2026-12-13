.PHONY: help up build down reset ps logs shell artisan migrate tinker composer mysql redis tools frontend backup

.DEFAULT_GOAL := help

help: ## Tampilkan daftar perintah yang tersedia
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

up: ## Jalankan stack utama (Nginx + PHP-FPM + Queue + MySQL + Redis)
	docker compose up -d

build: ## Rebuild image PHP-FPM lalu jalankan semua service
	docker compose up -d --build

down: ## Hentikan & hapus container (data MySQL & Redis tetap aman)
	docker compose down

reset: ## Hentikan & HAPUS volume database (reset dari nol!)
	docker compose down -v

ps: ## Cek status & health semua service
	docker compose ps

logs: ## Ikuti log app, web, dan queue
	docker compose logs -f app web queue

shell: ## Masuk ke shell container Laravel (app)
	docker compose exec app sh

artisan: ## Jalankan perintah artisan (contoh: make artisan cmd="route:list")
	@test -n "$(cmd)" || (echo 'Pemakaian: make artisan cmd="route:list"' && exit 1)
	docker compose exec app php artisan $(cmd)

migrate: ## Jalankan php artisan migrate
	docker compose exec app php artisan migrate

tinker: ## Buka Laravel Tinker
	docker compose exec app php artisan tinker

composer: ## Jalankan composer (contoh: make composer cmd="require laravel/sanctum")
	@test -n "$(cmd)" || (echo 'Pemakaian: make composer cmd="require paket"' && exit 1)
	docker compose exec app composer $(cmd)

mysql: ## Masuk ke CLI MySQL
	docker compose exec mysql sh -c 'mysql -u"$$MYSQL_USER" -p"$$MYSQL_PASSWORD" "$$MYSQL_DATABASE"'

redis: ## Masuk ke redis-cli
	docker compose exec redis redis-cli

tools: ## Nyalakan phpMyAdmin (profile tools, port 8082)
	docker compose --profile tools up -d

frontend: ## Nyalakan Vite dev server (profile frontend, port 5173)
	docker compose --profile frontend up -d

backup: ## Backup database MySQL ke file backup-laravel.sql
	docker compose exec -T mysql sh -c 'mysqldump -u"$$MYSQL_USER" -p"$$MYSQL_PASSWORD" "$$MYSQL_DATABASE"' > backup-laravel.sql
	@echo "Backup tersimpan di backup-laravel.sql"
