.PHONY: help up build down reset ps logs shell test check add psql backup

.DEFAULT_GOAL := help

help: ## Tampilkan daftar perintah yang tersedia
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

up: ## Jalankan Rust API (cargo-watch) + PostgreSQL
	docker compose up -d

build: ## Rebuild image Rust dev lalu jalankan
	docker compose up -d --build

down: ## Hentikan & hapus container (volume DB & cache cargo tetap aman)
	docker compose down

reset: ## Hentikan & HAPUS semua volume (termasuk DB & cache cargo!)
	docker compose down -v

ps: ## Cek status & health container
	docker compose ps

logs: ## Ikuti log compile & runtime Rust API
	docker compose logs -f api

shell: ## Masuk ke shell container Rust
	docker compose exec api bash

test: ## Jalankan cargo test di dalam container
	docker compose exec api cargo test

check: ## Jalankan cargo check di dalam container
	docker compose exec api cargo check

add: ## Tambah crate baru (contoh: make add crate=chrono)
	@test -n "$(crate)" || (echo "Pemakaian: make add crate=nama-crate" && exit 1)
	docker compose exec api cargo add $(crate)

psql: ## Masuk ke CLI PostgreSQL
	docker compose exec postgres sh -c 'psql -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"'

backup: ## Backup database PostgreSQL ke file backup-notes.sql
	docker compose exec -T postgres sh -c 'pg_dump -U "$$POSTGRES_USER" "$$POSTGRES_DB"' > backup-notes.sql
	@echo "Backup tersimpan di backup-notes.sql"
