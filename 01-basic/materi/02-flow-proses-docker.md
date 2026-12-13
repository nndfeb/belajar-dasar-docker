# 02 — Flow Proses di Balik Layar Docker

Supaya fundamentalmu benar-benar kuat, kamu perlu tahu **urutan kejadian (flow)**
setiap kali mengetik perintah Docker. Saat terjadi error nanti, kamu langsung tahu
**di langkah mana prosesnya macet**.

---

## Flow 1 — Apa yang Terjadi Saat `docker run`?

Misalkan kamu menjalankan:
```bash
docker run -d --name web -p 8080:80 nginx:alpine
```

Ini 7 langkah yang terjadi di balik layar dalam hitungan detik:

```
  Kamu ketik: docker run -d --name web -p 8080:80 nginx:alpine
        │
        ▼
  [1] Docker CLI kirim perintah ke Docker Daemon (via docker.sock)
        │
        ▼
  [2] Daemon cek: Apakah image "nginx:alpine" ada di cache lokal?
        │
        ├── TIDAK ADA ──▶ [2a] Pull (unduh) semua layer dari Docker Hub
        │                      simpan ke local image cache
        ▼
      (ADA)
        │
        ▼
  [3] Buat container baru:
      - Tambah 1 Container Layer (read-write) tipis di atas Image Layer
      - Beri ID unik + nama "web"
        │
        ▼
  [4] Siapkan jaringan:
      - Pasang virtual network interface di network (default: bridge)
      - Beri IP internal (misal 172.17.0.2)
      - Pasang aturan port forwarding: Host :8080 ──▶ Container :80
        │
        ▼
  [5] Pasang mount/volume (jika ada flag -v) & inject ENV (jika ada flag -e)
        │
        ▼
  [6] Jalankan proses utama (ENTRYPOINT + CMD dari image, misal `nginx`)
      sebagai PID 1 di dalam container
        │
        ▼
  [7] Karena ada `-d`, terminal langsung kembali; container tetap jalan di background.
      (Jika proses utama PID 1 berhenti/crash ──▶ CONTAINER OTOMATIS BERHENTI!)
```

> 💡 **Kunci penting dari langkah [6] dan [7]:**
> **Container = Proses utamanya (PID 1).**
> Container bukan "komputer kosong yang terus menyala". Begitu proses utamanya selesai
> (misalnya script `echo "halo"` selesai berjalan, atau server PHP/Node/Rust crash),
> container **langsung mati (Exited)**.
> Itulah kenapa saat menjalankan `docker run alpine` tanpa perintah interaktif,
> container langsung berhenti dalam 0,1 detik!

---

## Flow 2 — Siklus Hidup Container (Container Lifecycle)

Container tidak cuma "nyala" dan "mati". Ada **5 status (state)** yang penting:

```
                    docker create
                         │
                         ▼
                    ┌─────────┐
                    │ CREATED │  (container sudah dibuat, belum jalan)
                    └────┬────┘
                         │ docker start
    docker run           ▼
  (create + start) ─▶┌─────────┐   docker pause    ┌────────┐
                     │ RUNNING │ ────────────────▶ │ PAUSED │ (proses dibekukan)
                     └──┬───▲──┘ ◀──────────────── └────────┘
                        │   │     docker unpause
       docker stop /    │   │
       docker kill /    │   │ docker start /
       proses selesai / │   │ docker restart
       aplikasi crash   │   │
                        ▼   │
                    ┌─────────┐
                    │ EXITED  │  (berhenti, TAPI filesystem & log masih ada!)
                    └────┬────┘
                         │ docker rm (atau otomatis jika pakai --rm)
                         ▼
                    ┌─────────┐
                    │ REMOVED │  (dihapus permanen, Container Layer musnah!)
                    └─────────┘
```

### Pahami Kode Keluar (`Exit Code`) saat `docker ps -a`

Saat melihat `Exited (XXX)` di `docker ps -a`, angka itu adalah **petunjuk emas**:

| Exit Code | Arti | Penyebab Umum |
|---|---|---|
| `Exited (0)` | Selesai normal (sukses) | Script/perintah selesai tanpa error |
| `Exited (1)` | Error dari aplikasi | Bug kode, syntax error, gagal konek DB, env kurang |
| `Exited (126)` | File tidak bisa dieksekusi | Lupa `chmod +x` pada `entrypoint.sh` |
| `Exited (127)` | Perintah tidak ditemukan | Salah ketik command di `CMD`, atau binary tidak terinstall |
| `Exited (137)` | Dimatikan paksa (`SIGKILL`) | `docker kill`, atau **OOM Killed** (kehabisan RAM!) |
| `Exited (143)` | Dimatikan halus (`SIGTERM`) | Dihentikan lewat `docker stop` |

---

## Flow 3 — Apa yang Terjadi Saat `docker build` & Cara Kerja Cache?

Misalkan kamu menjalankan:
```bash
docker build -t node-hello:1.0 .
```
Perhatikan titik (`.`) di ujung! Titik itu disebut **Build Context** (folder yang
dikirim dari laptop ke Docker Daemon).

```
  Folder Proyek di Laptop (Build Context ".")
        │
        ▼
  [1] Filter pakai `.dockerignore`
      (node_modules, vendor, target, .git, .env DIBUANG — tidak ikut dikirim!)
        │
        ▼
  [2] Kirim sisa file + Dockerfile ke Docker Daemon
        │
        ▼
  [3] Daemon baca Dockerfile DARI ATAS KE BAWAH, satu instruksi = satu layer:
      ┌──────────────────────────────────────────────────────────┐
      │ Untuk tiap baris instruksi:                              │
      │  Apakah instruksi & file yang disalin SAMA dengan cache? │
      │   ├── YA (dan layer sebelumnya juga CACHED)              │
      │   │     ──▶ PAKAI CACHE (instan, 0 detik! ⚡)            │
      │   └── TIDAK (berubah!)                                   │
      │         ──▶ JALANKAN instruksi, buat layer baru          │
      │         ──▶ SEMUA LAYER DI BAWAHNYA WAJIB REBUILD!       │
      └──────────────────────────────────────────────────────────┘
        │
        ▼
  [4] Semua layer digabung & diberi tag `node-hello:1.0` di lokal
```

### Efek Urutan Dockerfile terhadap Kecepatan Build

Bayangkan kamu baru mengubah 1 baris di `src/index.js` lalu `docker build` lagi:

```
❌ URUTAN BURUK (Lambat!)                 ✅ URUTAN BENAR (Cepat!)
──────────────────────────────            ──────────────────────────────
1. FROM node:24-alpine    [CACHED]        1. FROM node:24-alpine    [CACHED]
2. WORKDIR /app           [CACHED]        2. WORKDIR /app           [CACHED]
3. COPY . .               [BERUBAH! ❌]   3. COPY package*.json ./  [CACHED ⚡]
4. RUN npm install        [REBUILD! 🐢]   4. RUN npm install        [CACHED ⚡]
   (download ulang 30 dtk!)               5. COPY . .               [BERUBAH]
                                             (hanya salin 0,1 dtk! 🚀)
```

> **Analogi:** Seperti membangun rumah bertingkat. Kalau kamu mengubah cat di
> **lantai 3** (baris bawah), lantai 1 dan 2 tidak perlu dibongkar. Tapi kalau kamu
> membongkar **fondasi di lantai 1** (baris atas), seluruh lantai di atasnya harus
> dibangun ulang!
> **Aturan emas:** taruh yang *paling jarang berubah* di atas, yang *paling sering berubah* (source code) di bawah.

---

## Flow 4 — Alur Request Masuk Lewat Port Mapping (`-p`)

### Analogi: Resepsionis Hotel
Container itu seperti **kamar hotel** di dalam gedung tertutup. Tamu dari luar (browser di laptop)
tidak bisa langsung masuk ke kamar. Harus lewat **Resepsionis** (port di Host/Laptop)
yang meneruskan tamu ke nomor kamar (port di Container).

```
  Browser di Laptop
  http://localhost:8080
         │
         ▼
  ┌─────────────── LAPTOP (HOST) ───────────────┐
  │                                             │
  │  Port 8080 (Resepsionis / Host Port)        │
  │      │                                      │
  │      │  -p 8080:3000                        │
  │      │  (FORWARDING)                        │
  │      ▼                                      │
  │  ┌────────── CONTAINER (node-app) ────────┐ │
  │  │  IP internal: 172.17.0.2               │ │
  │  │  Port 3000 (Aplikasi Express listen)   │ │
  │  │                                        │ │
  │  │  ✅ listen 0.0.0.0:3000  -> BISA MASUK │ │
  │  │  ❌ listen 127.0.0.1:3000 -> DITOLAK!  │ │
  │  └────────────────────────────────────────┘ │
  └─────────────────────────────────────────────┘
```

### Kenapa Bisa Menjalankan 2 Container dengan Port Internal Sama?
Kamu boleh menjalankan **dua** aplikasi Node yang sama-sama listen di port `3000`:
- Container A: `-p 3001:3000` (tamu ke `localhost:3001` masuk ke kamar A port 3000)
- Container B: `-p 3002:3000` (tamu ke `localhost:3002` masuk ke kamar B port 3000)

Port **di sebelah kiri** (Host) harus unik. Port **di sebelah kanan** (Container) boleh sama,
karena masing-masing container punya ruang jaringan (network namespace) sendiri!

---

## Flow 5 — Alur Koneksi Antar Container (Network & DNS)

Misalkan kamu punya container `laravel-app` yang mau konek ke container `mysql`
dalam network `toko-net`:

```
  ┌───────────────────────── network: toko-net ─────────────────────────┐
  │                                                                     │
  │  ┌────────────────┐     1. "Siapa IP mysql?"     ┌───────────────┐  │
  │  │  laravel-app   │ ───────────────────────────▶ │  Docker DNS   │  │
  │  │  (172.18.0.3)  │ ◀─────────────────────────── │  (127.0.0.11) │  │
  │  └───────┬────────┘     2. "IP-nya 172.18.0.2"   └───────────────┘  │
  │          │                                                          │
  │          │ 3. Koneksi TCP langsung ke 172.18.0.2:3306               │
  │          │    (TIDAK PERLU `-p 3306:3306` di Host!)                 │
  │          ▼                                                          │
  │  ┌────────────────┐                                                 │
  │  │     mysql      │                                                 │
  │  │  (172.18.0.2)  │                                                 │
  │  │  listen :3306  │                                                 │
  │  └────────────────┘                                                 │
  └─────────────────────────────────────────────────────────────────────┘
```

### Perhatikan 2 Hal Penting dari Flow di Atas:
1. **Antar container TIDAK lewat port Host (`-p`)!**
   Walaupun kamu memetakan `-p 3307:3306` untuk laptop, dari container `laravel-app`
   port MySQL tetap **`mysql:3306`** (port internal container, bukan 3307!).
2. **Jangan pakai `localhost` untuk konek antar container!**
   Di dalam container `laravel-app`, `localhost` menunjuk ke **dirinya sendiri**
   (`172.18.0.3`), bukan ke laptop dan bukan ke `mysql`.

---

## Flow 6 — Alur Penyimpanan Data (Tanpa Volume vs Pakai Volume)

### A. Tanpa Volume (Data Hilang saat Container Dihapus)
```
  Aplikasi Postgres ─▶ tulis ke /var/lib/postgresql/data
                             │
                             ▼
                     [Container Layer] ── docker rm ──▶ 💥 DATA HILANG!
```

### B. Pakai Named Volume (Data Selamat!)
```
  Aplikasi Postgres ─▶ tulis ke /var/lib/postgresql/data
                             │
                             ▼ (mount -v pgdata:/var/lib/postgresql/data)
                   ┌───────────────────┐
                   │  Volume: pgdata   │  (Hidup di Host, DI LUAR container)
                   │  /var/lib/docker/ │
                   │   volumes/pgdata  │
                   └───────────────────┘
                             ▲
  Container lama: docker rm ─┘ (Volume TETAP ADA!)
  Container baru: docker run -v pgdata:... ─▶ langsung membaca data lama! ✅
```

### C. Pakai Bind Mount (Sinkron 2 Arah dengan Folder Laptop — Untuk Development)
```
  Editor VS Code di Laptop ◀═══ folder sama secara realtime ═══▶ Container
  ~/proyek/src/index.js          -v "$PWD/src":/app/src          /app/src/index.js
  (Edit & simpan di laptop)                                      (Langsung berubah!)
```

---

## Flow 7 — Gambaran Utuh: Dari Coding Sampai Jalan di Docker

Inilah alur kerja lengkap yang akan kamu lakukan berulang kali sebagai developer
Laravel / Node.js / Rust:

```
  [1] Tulis Kode          [2] Tulis Resep        [3] Build Image
  (PHP / JS / Rust) ────▶ (Dockerfile +          ────▶ `docker build`
                           .dockerignore)               (hasil: Image)
                                                              │
                                                              ▼
  [6] Develop / Debug     [5] Hubungkan          [4] Jalankan Container
  `docker logs`     ◀──── Volume + Network ◀──── `docker run`
  `docker exec`           (DB, Redis, Hot        (Container hidup)
                           Reload)
```

---

## Cek Pemahaman

1. Jika kamu menjalankan `docker run -d -p 5433:5432 --name pg --network appnet postgres:17-alpine`, port berapa yang dipakai:
   - a) Aplikasi **di laptop** (DBeaver)?
   - b) Container **Node.js** yang ada di `appnet`?
2. Container kamu langsung muncul `Exited (137)` di `docker ps -a`. Apa dugaan pertama kamu?
3. Kenapa kita selalu menaruh `COPY composer.json composer.lock ./` + `RUN composer install` **sebelum** `COPY . .`?
4. Mengapa container `alpine` tanpa perintah tambahan langsung berhenti setelah `docker run alpine`?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. a) Dari laptop pakai `localhost:5433` (Host Port). b) Dari container Node di `appnet` pakai `pg:5432` (nama container + port internal container).
2. Container dimatikan paksa dengan `SIGKILL`—biasanya karena `docker kill` atau **kehabisan RAM (OOM Killed)**.
3. Supaya saat hanya kode PHP yang berubah (bukan dependency), layer `composer install` tetap **CACHED** dan tidak perlu download ulang semua vendor!
4. Karena perintah default image `alpine` adalah `/bin/sh`. Tanpa `-it` (input terminal), `sh` langsung selesai (EOF), PID 1 berakhir, dan container otomatis berhenti (`Exited (0)`).

</details>

---

➡️ Lanjut ke **[03 — Panduan Lengkap Perintah Dasar CLI & Fungsinya](03-panduan-perintah-dasar.md)**
