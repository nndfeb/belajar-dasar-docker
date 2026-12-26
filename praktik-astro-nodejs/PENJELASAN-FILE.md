# 🔍 Bedah Tuntas Baris per Baris: File Konfigurasi Astro (Node.js)

Dokumen ini menjelaskan **setiap baris** isi `Dockerfile`, `compose.yaml`, `.env.example`, dan `.dockerignore` di folder `praktik-astro-nodejs` dengan bahasa yang mudah dipahami pemula.

---

## 1. Bedah `Dockerfile` (Resep Container Node.js 22)

File: [`Dockerfile`](Dockerfile)

| Baris / Kode | Penjelasan untuk Pemula |
|---|---|
| `FROM node:22-alpine` | **Bahan dasar.** Mengambil image resmi **Node.js versi 22 (LTS)** di atas **Alpine Linux** (super ringan). Di dalamnya otomatis sudah ada `node`, `npm`, dan `npx`. |
| `ARG UID=1000` & `ARG GID=1000` | Variabel saat proses build untuk menerima nomor ID user laptopmu dari `compose.yaml`. |
| `RUN apk add --no-cache git shadow ...` | Image resmi `node:22-alpine` sebenarnya **sudah punya** user bawaan bernama `node` (dengan UID `1000`, GID `1000`).<br>• Kita install `git` (dibutuhkan sebagian paket npm) dan `shadow` (menyediakan perintah `usermod`/`groupmod`).<br>• `groupmod -o -g ${GID} node` & `usermod -o -u ${UID} -g ${GID} node` mengubah UID/GID user `node` agar **sama persis** dengan akun laptopmu.<br>• `mkdir -p /app && chown -R node:node /app` memastikan folder kerja `/app` dimiliki oleh user `node` (bukan `root`). |
| `WORKDIR /app` | Menetapkan folder kerja default di dalam container adalah `/app`. |
| `USER node` | Menjalankan semua proses sebagai user `node` (bukan `root`), sehingga semua file yang dibuat `npm` di `./src` bisa kamu edit dengan bebas di VS Code! |
| `EXPOSE 4321` | Dokumentasi bahwa Astro dev server berjalan di port `4321`. |
| `CMD ["npm", "run", "dev", "--", "--host", "0.0.0.0"]` | Perintah default saat container menyala. Tanda `--` artinya *"parameter setelah ini (`--host 0.0.0.0`) tolong teruskan ke perintah `astro dev`, bukan ke `npm`"*. |

---

## 2. Bedah `compose.yaml`

File: [`compose.yaml`](compose.yaml)

```yaml
services:
  astro:
    build:
      context: .
      args:
        UID: ${UID:-1000}
        GID: ${GID:-1000}
    container_name: belajar-astro-dev
    ports:
      - "${ASTRO_PORT:-4321}:4321"
    volumes:
      - ./src:/app
    environment:
      CHOKIDAR_USEPOLLING: "true"
      ASTRO_TELEMETRY_DISABLED: "1"
```

### Penjelasan Setiap Bagian:

1. **`ports: - "${ASTRO_PORT:-4321}:4321"`**
   - Formatnya selalu **`PORT_LAPTOP:PORT_CONTAINER`**.
   - Browser kamu membuka `http://localhost:4321` → Docker meneruskannya ke port `4321` di dalam container `astro`.
   - Kalau port `4321` di laptop sudah terpakai, cukup ubah `ASTRO_PORT` di `.env` (tanpa mengubah port di dalam container).

2. **`volumes: - ./src:/app`**
   - **Bind Mount (Cermin Real-Time).** Folder `./src` di laptop terhubung langsung dengan `/app` di container.
   - Begitu kamu save file `.astro` di VS Code, Vite/Astro di dalam container langsung merasakannya dan me-refresh browser!
   - Bonus: karena `src/node_modules` juga ada di laptop, **autocomplete / IntelliSense di VS Code langsung bekerja** tanpa garis merah error import.

3. **`CHOKIDAR_USEPOLLING: "true"`**
   - Di balik layar, Astro/Vite memakai library bernama *Chokidar* untuk memantau apakah ada file yang kamu ubah.
   - Di beberapa sistem (terutama Windows WSL2 / Docker Desktop), sinyal "file berubah" dari OS laptop kadang tidak sampai ke dalam container.
   - Dengan `CHOKIDAR_USEPOLLING=true`, container akan rajin mengecek perubahan file secara berkala sehingga **Hot Reload selalu lancar**.

4. **Perintah Pintar (`command: ...`)**
   ```sh
   if [ -f package.json ]; then
     if [ ! -d node_modules ]; then npm install; fi;
     npm run dev -- --host 0.0.0.0 --port 4321;
   else
     echo '...';
     tail -f /dev/null;
   fi
   ```
   - **`if [ -f package.json ]`**: Cek apakah proyek Astro sudah diinstall di `./src`?
   - **`if [ ! -d node_modules ]; then npm install; fi`**: Kalau `package.json` ada tapi `node_modules` belum ada (misal baru clone dari Git), otomatis jalankan `npm install` dulu!
   - **`npm run dev -- --host 0.0.0.0 --port 4321`**: Jalankan dev server Astro dan terima koneksi dari luar container (`0.0.0.0`).
   - **`else ... tail -f /dev/null`**: Kalau folder `src/` masih kosong, container **tidak langsung mati/crash** — ia menunggu dengan tenang di background supaya kamu bisa menjalankan `docker compose exec astro npm create astro@latest .`!

---

## 3. Kenapa `--host 0.0.0.0` Itu Sangat Penting di Docker?

Bayangkan container itu seperti **sebuah rumah berkunci**:
- **`127.0.0.1` (`localhost`)** = *"Hanya berbicara dengan orang di dalam rumah sendiri."* Jadi browser di laptopmu (yang berada di luar rumah/container) **ditolak**!
- **`0.0.0.0`** = *"Dengarkan semua pintu jaringan, termasuk yang datang dari luar container (lewat port mapping `4321:4321`)."*

Aturan ini berlaku untuk **SEMUA** framework Node.js/JS di Docker: **Astro, Vite, React, Vue, Next.js, Nuxt, SvelteKit, Express, Fastify!**

---

## 4. Bedah `.dockerignore`

File: [`.dockerignore`](.dockerignore)

Di proyek JavaScript/Node.js, folder `node_modules/` bisa berisi **puluhan ribu file** berukuran ratusan MB!
Memasukkan `src/` dan `node_modules/` ke `.dockerignore` mencegah Docker mengirim ribuan file tersebut saat menjalankan `docker compose build`, sehingga proses build hanya butuh hitungan detik.
