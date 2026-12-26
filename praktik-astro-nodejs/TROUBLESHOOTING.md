# 🩺 Troubleshooting: Error Umum Astro / Node.js di Docker

Kalau muncul masalah saat praktik Astro di Docker, cek daftar solusi cepat di bawah ini.

---

### 1. Error: `Bind for 0.0.0.0:4321 failed: port is already allocated`

**Penyebab:**
Port `4321` di laptopmu sudah dipakai oleh aplikasi atau container lain.

**Solusi:**
Buka `.env` di folder `praktik-astro-nodejs/`, lalu ganti `ASTRO_PORT`:
```env
ASTRO_PORT=4322
```
Jalankan ulang:
```bash
docker compose up -d
```
Lalu buka **`http://localhost:4322`** di browser!

---

### 2. Browser gagal membuka `http://localhost:4321` (`This site can't be reached` / `Empty reply from server`)

**Penyebab paling sering:**
1. Kamu belum menjalankan **`docker compose restart astro`** setelah selesai install Astro (Langkah 5), sehingga container masih dalam mode menunggu (`tail -f /dev/null`).
2. Atau kamu menjalankan perintah `npm run dev` secara manual **tanpa `--host 0.0.0.0`**.

**Solusi:**
Cek log container `astro` untuk melihat apakah Astro dev server sudah menyala:
```bash
docker compose logs --tail=30 astro
```
Jika masih tertulis `Folder src/ masih kosong`, jalankan:
```bash
docker compose restart astro
```
Pastikan di log muncul `Local http://localhost:4321/` dan `Network http://172.x.x.x:4321/`.

---

### 3. Error saat install Astro: `Directory is not empty`

**Penyebab:**
Folder `src/` sudah berisi file sebelumnya sehingga `npm create astro@latest .` menolak menimpa folder yang tidak kosong.

**Solusi:**
Cek isi `src/` (`ls -la src`). Jika memang mau mulai dari nol yang bersih:
```bash
rm -rf src/* src/.* 2>/dev/null || true
docker compose exec astro npm create astro@latest .
```

---

### 4. Edit file di VS Code, tapi browser TIDAK otomatis refresh (Hot Reload tidak jalan)

**Penyebab:**
Di sebagian sistem (terutama Windows dengan folder di `/mnt/c/...`), file watcher sangat lambat atau tidak mengirim event ke container.

**Solusi:**
1. Pastikan file proyek berada di filesystem Linux (misalnya `/home/...`), bukan `/mnt/c/...` (untuk pengguna WSL2).
2. Pastikan di `compose.yaml` sudah ada `CHOKIDAR_USEPOLLING: "true"`.
3. Cek apakah container `astro` masih menyala dengan `docker compose ps` dan cek error sintaks di `docker compose logs -f astro` (jika ada error sintaks HTML/JS, Astro akan menampilkan pesan error-nya di terminal & layar browser).

---

### 5. Error `EACCES: permission denied` saat `npm install` atau saat edit file di VS Code

**Penyebab:**
Folder `src/` dibuat oleh Docker sebagai milik `root` (karena lupa `mkdir -p src` sebelumnya), atau `UID/GID` di `.env` tidak cocok dengan akun laptopmu.

**Solusi (Linux / WSL2):**
```bash
sudo chown -R $(id -u):$(id -g) src
```
Lalu pastikan `UID` dan `GID` di `.env` sama dengan hasil `id -u` & `id -g`, kemudian rebuild:
```bash
docker compose up -d --build
```

---

### 6. Error aneh di `node_modules` setelah ganti sistem operasi / error dependency

**Penyebab:**
Kadang paket npm memiliki binary khusus OS (misal `esbuild` atau `rollup`) yang rusak jika sempat terinstall dari luar container (Windows/macOS) lalu dijalankan di Linux container.

**Solusi:**
Selalu jalankan `npm install` **dari dalam container** (bukan dari laptop), dan jika sudah terlanjur rusak, hapus `node_modules` lalu install ulang lewat container:
```bash
rm -rf src/node_modules
docker compose exec astro npm install
docker compose restart astro
```

---

### 💡 3 Perintah Detektif Saat Error

```bash
# 1. Cek apakah container astro hidup (Up) atau mati (Exited)?
docker compose ps

# 2. Lihat pesan error lengkap dari Astro/Vite
docker compose logs --tail=50 astro

# 3. Coba masuk ke dalam container untuk cek manual
docker compose exec astro sh
```
