# 🩺 Lab Debugging Docker — 6 Kasus "Proyek Sengaja Rusak"

Membaca teori saja tidak cukup—cara tercepat menguasai fundamental Docker adalah
**menghadapi error sungguhan, membacanya dengan tenang, lalu memperbaikinya sendiri**.

Di sini ada **6 kasus nyata** yang paling sering dialami developer pemula hingga
menengah. Gunakan **SOP Debugging** dari [Modul 05](../materi/05-volume-network-debug.md#bagian-3--sop-debugging-container-alur-5-langkah):
1. `docker ps -a` (cek status & Exit Code)
2. `docker logs NAMA` (baca pesan error)
3. `docker inspect NAMA` / `docker port NAMA` (cek env, port, mount, network)
4. `docker exec -it NAMA sh` (cek langsung dari dalam)

> ⚠️ **Aturan main:** coba diagnosis & perbaiki sendiri dulu minimal 3 menit
> sebelum membuka kotak `🔑 Kunci Jawaban`!

---

## Lab 01 — Container `Up`, Tidak Ada Error, Tapi Tidak Bisa Diakses!

📁 [`lab-01-bind-localhost/`](lab-01-bind-localhost/)

### Jalankan kasus rusaknya:
```bash
cd lab-01-bind-localhost
docker build -t lab01 .
docker run -d --name lab01 -p 3101:3000 lab01
docker ps                  # status: Up!
docker logs lab01          # output: "Server berjalan di port 3000" (terlihat normal!)
curl http://localhost:3101 # 💥 GAGAL! Empty reply from server / Connection reset!
```

### Misi kamu:
Temukan kenapa `curl http://localhost:3101` gagal padahal container `Up`, lalu
perbaiki hingga `curl http://localhost:3101` mengembalikan JSON `{"status":"fixed",...}`.

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

- **Penyebab:** Di `index.js`, server listen di `'127.0.0.1'` (loopback internal container), sehingga koneksi yang masuk dari port forwarding `-p 3101:3000` ditolak di pintu container.
- **Cara cek dari dalam container:** `docker exec lab01 wget -qO- http://127.0.0.1:3000` akan berhasil—ini membuktikan aplikasinya hidup, tapi cuma mau menerima dari dalam dirinya sendiri!
- **Solusi:** Ubah `'127.0.0.1'` di `index.js` menjadi `'0.0.0.0'`, lalu rebuild & run ulang:
  ```bash
  docker rm -f lab01
  docker build -t lab01 .
  docker run -d --name lab01 -p 3101:3000 lab01
  curl http://localhost:3101
  ```

</details>

Bersihkan: `docker rm -f lab01`

---

## Lab 02 — Misteri `Exited (126)` (Permission Denied)

📁 [`lab-02-exit-126/`](lab-02-exit-126/)

### Jalankan kasus rusaknya:
```bash
cd ../lab-02-exit-126
docker build -t lab02 .
docker run --name lab02 lab02
```
Cek statusnya: `docker ps -a` (lihat Exit Code-nya!).

### Misi kamu:
Pahami arti Exit Code tersebut dan perbaiki `Dockerfile` agar container berjalan
normal tanpa error.

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

- **Penyebab:** `Exit Code 126` = file ditemukan, tetapi **tidak punya izin eksekusi (`+x`)** (`permission denied`). Ini super sering terjadi saat membuat `entrypoint.sh` untuk Laravel/Node!
- **Solusi:** Tambahkan `RUN chmod +x /app/start.sh` di `Dockerfile` setelah `COPY`, lalu rebuild & jalankan ulang:
  ```dockerfile
  FROM alpine:3.21
  WORKDIR /app
  COPY start.sh /app/start.sh
  RUN chmod +x /app/start.sh
  CMD ["/app/start.sh"]
  ```
  ```bash
  docker rm -f lab02
  docker build -t lab02 .
  docker run -d --name lab02 lab02
  docker logs lab02
  ```

</details>

Bersihkan: `docker rm -f lab02`

---

## Lab 03 — Misteri `Exited (127)` (Command Not Found)

📁 [`lab-03-exit-127/`](lab-03-exit-127/)

### Jalankan kasus rusaknya:
```bash
cd ../lab-03-exit-127
docker build -t lab03 .
docker run --name lab03 lab03
docker ps -a
```

### Misi kamu:
Cari tahu kenapa `lab03` gagal menyala (Exit Code `127`) dan perbaiki `Dockerfile`
dengan cara yang paling ringan!

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

- **Penyebab:** `Exit Code 127` = perintah tidak ditemukan. Image **`alpine` minimal tidak menyertakan `bash`**—hanya punya **`sh`**!
- **Solusi paling ringan:** Ganti `"bash"` menjadi `"sh"` di `CMD`:
  ```dockerfile
  CMD ["sh", "-c", "echo Halo dari Lab 03 && sleep 60"]
  ```
  *(Alternatif jika memang wajib butuh fitur khusus bash: install lewat `RUN apk add --no-cache bash`.)*

</details>

Bersihkan: `docker rm -f lab03`

---

## Lab 04 — Audit & Perbaiki Dockerfile yang Buruk

📁 [`lab-04-bad-cache/`](lab-04-bad-cache/)

### Uji masalahnya:
```bash
cd ../lab-04-bad-cache
# Buat file palsu untuk mensimulasikan proyek nyata yang punya .env
echo "SECRET=jangan_bocor" > .env

docker build -t lab04:buruk .
# Ubah version: 1 menjadi version: 2 di index.js, lalu build ulang:
docker build -t lab04:buruk2 .
# Perhatikan: `RUN npm install` TIDAK CACHED (jalan ulang dari nol)!
# Cek juga: apakah file .env ikut masuk ke dalam image?
docker run --rm lab04:buruk ls -la /app
```

### Misi kamu:
Temukan dan perbaiki **4 kesalahan** di `lab-04-bad-cache/`:
1. Tag base image berbahaya
2. Urutan layer merusak cache `npm install`
3. Format `CMD` masih Shell Form
4. File rahasia `.env` (dan `node_modules`) ikut masuk ke image!

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

1. Buat file `.dockerignore`:
   ```
   node_modules
   .env
   Dockerfile
   .dockerignore
   ```
2. Perbaiki `Dockerfile`:
   ```dockerfile
   FROM node:24-alpine          # 1. Pin versi & pakai alpine (bukan :latest)
   WORKDIR /app
   COPY package*.json ./        # 2. Salin manifest dependency DULU
   RUN npm install              #    agar ter-cache!
   COPY index.js ./             #    baru salin source code
   EXPOSE 3000
   CMD ["node", "index.js"]     # 3. Pakai Exec Form (PID 1 = node langsung)
   ```
3. Verifikasi ulang:
   - Edit `index.js` → `docker build -t lab04:baik .` → `npm install` sekarang **`CACHED`**!
   - `docker run --rm lab04:baik ls -la /app` → `.env` sudah **tidak ada** di image! ✅

</details>

Bersihkan: `rm -f .env`

---

## Lab 05 — Aplikasi Crash Langsung (`Exited (1)`) karena ENV Kurang

📁 [`lab-05-env-missing/`](lab-05-env-missing/)

### Jalankan kasus rusaknya:
```bash
cd ../lab-05-env-missing
docker build -t lab05 .
docker run -d --name lab05 -p 3105:3000 lab05
docker ps         # kosong! container sudah mati
```

### Misi kamu:
Gunakan SOP Debugging untuk mencari penyebab crash, lalu jalankan container
**tanpa mengubah kode/Dockerfile** sampai `curl http://localhost:3105` sukses!

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

1. Diagnosis:
   ```bash
   docker ps -a          # terlihat Exited (1)
   docker logs lab05     # tertulis jelas: "FATAL: Environment variable API_SECRET wajib diisi (minimal 8 karakter)!"
   ```
2. Perbaikan (kirim lewat `-e` saat `docker run`, JANGAN hardcode di Dockerfile!):
   ```bash
   docker rm -f lab05
   docker run -d --name lab05 -p 3105:3000 -e API_SECRET=rahasia12345 lab05
   curl http://localhost:3105
   # Output: {"ok":true,"secretLength":12}
   ```

</details>

Bersihkan: `docker rm -f lab05`

---

## Lab 06 — Container Tidak Bisa Saling Panggil Pakai Nama

Tidak perlu folder kode—langsung praktik dengan 2 container!

### Jalankan kasus rusaknya:
```bash
docker run -d --name server-web nginx:alpine
docker run --rm alpine wget -qO- http://server-web
# 💥 GAGAL: wget: bad address 'server-web'
```

### Misi kamu:
Cari tahu kenapa `alpine` tidak mengenali nama `server-web`, lalu perbaiki
sehingga `wget -qO- http://server-web` menampilkan HTML Nginx!

<details>
<summary>🔑 Petunjuk & Kunci Jawaban</summary>

- **Penyebab:** Kedua container dijalankan tanpa `--network`, sehingga masuk ke **default `bridge`** yang **tidak memiliki DNS internal** untuk resolve nama container.
- **Solusi:** Buat user-defined network (`docker network create`) dan masukkan keduanya ke sana:
  ```bash
  docker rm -f server-web
  docker network create lab06-net
  docker run -d --name server-web --network lab06-net nginx:alpine
  docker run --rm --network lab06-net alpine wget -qO- http://server-web | head -n 5
  ```
- **Bersih-bersih:**
  ```bash
  docker rm -f server-web && docker network rm lab06-net
  ```

</details>

---

## 🎉 Selesai 6 Lab?
Kalau kamu sudah bisa mendiagnosis dan memperbaiki keenam kasus di atas,
selamat—kamu sudah kebal terhadap **80% error Docker paling umum di dunia nyata**!
