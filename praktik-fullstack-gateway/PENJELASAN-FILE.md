# 🔍 Bedah Arsitektur & File: Fullstack Gateway (Astro + Laravel + MySQL)

Dokumen ini membedah **konsep-konsep baru** yang dipakai di proyek `praktik-fullstack-gateway` agar kamu paham 100% apa yang terjadi di balik layar.

---

## 1. Bedanya `proxy_pass` vs `fastcgi_pass` di Nginx

Buka [`docker/nginx/default.conf`](docker/nginx/default.conf). Kamu akan melihat **2 cara berbeda** Nginx berkomunikasi dengan container di belakangnya:

| Jalur | Tujuan | Perintah Nginx | Kenapa Berbeda? |
|---|---|---|---|
| `location /` | Container `frontend` (Astro) | **`proxy_pass http://frontend:4321;`** | Astro/Node.js sudah punya server HTTP sendiri (`http://...`). Jadi Nginx cukup **meneruskan paket HTTP** mentah ke Astro (seperti menyambungkan telepon). |
| `location ^~ /api` → `/index.php` | Container `backend` (PHP-FPM) | **`fastcgi_pass backend:9000;`** | PHP-FPM **bukan** server HTTP; ia berbicara bahasa khusus bernama protokol **FastCGI** di port `9000`. Jadi Nginx harus menerjemahkan request HTTP menjadi FastCGI dulu! |

### Kenapa Ada `map $http_upgrade $connection_upgrade`?
Astro/Vite memakai **WebSocket** untuk fitur *Hot Reload (HMR)* supaya browser otomatis refresh saat kamu menyimpan kode di VS Code.
- Untuk request biasa (buka halaman HTML), koneksi memakai HTTP biasa.
- Untuk Hot Reload, browser mengirim header `Upgrade: websocket`.
- Blok `map` + `proxy_set_header Upgrade / Connection` memastikan Nginx **tidak memutus jalur WebSocket** itu, sehingga Hot Reload tetap berjalan mulus meskipun lewat Nginx Gateway!

### Kenapa Ada `internal;` di `location = /index.php`?
`internal;` adalah pagar keamanan Nginx:
- Pengunjung **tidak bisa** mengetik langsung `http://localhost:8088/index.php` dari browser.
- Hanya aturan `try_files` dari dalam `location ^~ /api` yang diizinkan memanggil `/index.php`.

---

## 2. Kenapa `frontend`, `backend`, dan `mysql` TIDAK Punya `ports:` di `compose.yaml`?

Bandingkan:
- Di `praktik-laravel-mysql`, `mysql` membuka `ports: "3306:3306"` ke laptop.
- Di `praktik-fullstack-gateway`, **hanya `gateway`** yang punya `ports: "8088:80"`.

**Apa untungnya?**
1. **Anti Bentrok Port!** Kamu bisa menyalakan 5 proyek sekaligus yang masing-masing punya MySQL (port `3306` internal) dan Astro (port `4321` internal) — semuanya **tidak pernah bentrok**, karena mereka hidup di "ruangan jaringan internal" masing-masing!
2. **Keamanan Tinggi!** Di dunia nyata (VPS/Cloud), MySQL dan PHP-FPM **tidak boleh** bisa dihubungi langsung dari internet. Hanya Nginx Gateway yang berhadapan dengan publik.

> 💡 **Catat:** Tanpa `ports:`, container-container di dalam 1 `compose.yaml` **TETAP bisa saling berkomunikasi** dengan bebas lewat nama service-nya (`gateway` → `frontend:4321`, `gateway` → `backend:9000`, `backend` → `mysql:3306`). `ports:` HANYA dibutuhkan jika kamu ingin mengakses container itu **dari luar Docker (dari laptopmu)**!

---

## 3. Cara Kerja `profiles: ["tools"]` pada `phpmyadmin`

Di [`compose.yaml`](compose.yaml):
```yaml
  phpmyadmin:
    image: phpmyadmin:latest
    profiles: ["tools"]
```
- Saat menjalankan `docker compose up -d` → Docker **melewati** semua service yang punya `profiles:`. Jadi `phpmyadmin` tidak makan RAM!
- Saat kamu butuh membuka phpMyAdmin → jalankan `docker compose --profile tools up -d`. Barulah `phpmyadmin` ikut menyala.
- Fitur `profiles` sangat sering dipakai tim developer untuk service tambahan seperti: `phpmyadmin`, `mailpit` (testing email), `redis-commander`, atau `seeder`.

---

## 4. Cara Kerja `dockerfile:` Custom di `compose.yaml`

Di proyek dengan 2 bahasa berbeda (PHP + Node.js), tidak mungkin menaruh 2 file bernama `Dockerfile` di folder yang sama. Maka kita rapikan ke dalam subfolder `docker/`:

```yaml
  frontend:
    build:
      context: .
      dockerfile: docker/frontend/Dockerfile

  backend:
    build:
      context: .
      dockerfile: docker/backend/Dockerfile
```
- **`context: .`**: Folder dasar untuk perintah `COPY` di dalam Dockerfile tetap folder root proyek (itu sebabnya di `docker/backend/Dockerfile` kita menulis `COPY docker/backend/php.ini ...`).
- **`dockerfile: ...`**: Menunjuk lokasi file Dockerfile spesifik untuk service tersebut.
