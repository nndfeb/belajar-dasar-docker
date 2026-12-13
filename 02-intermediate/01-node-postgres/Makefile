.PHONY: help up build down reset ps logs shell psql install backup

.DEFAULT_GOAL := help

help: ## Tampilkan daftar perintah yang tersedia
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

up: ## Jalankan semua service di background
	docker compose up -d

build: ## Rebuild image lalu jalankan semua service
	docker compose up -d --build

down: ## Hentikan & hapus container (data volume tetap aman)
	docker compose down

reset: ## Hentikan & HAPUS volume database (reset dari nol!)
	docker compose down -v

ps: ## Cek status & health semua container
	docker compose ps

logs: ## Ikuti log service API secara realtime
	docker compose logs -f api

shell: ## Masuk ke shell container API
	docker compose exec api sh

psql: ## Masuk ke CLI PostgreSQL
	docker compose exec postgres sh -c 'psql -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"'

install: ## Install paket npm (contoh: make install pkg=dayjs)
	@test -n "$(pkg)" || (echo "Pemakaian: make install pkg=nama-paket" && exit 1)
	docker compose exec api npm install $(pkg)

backup: ## Backup database PostgreSQL ke file backup-todos.sql
	docker compose exec -T postgres sh -c 'pg_dump -U "$$POSTGRES_USER" "$$POSTGRES_DB"' > backup-todos.sql
	@echo "Backup tersimpan di backup-todos.sql"
