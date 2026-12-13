# 01 — Arsitektur Docker, Analogi, dan Mental Model

Sebelum menghafal perintah, bangun dulu **gambaran mental (mental model)** yang benar.
Kalau kamu paham *cara kerja* dan *alasan* di balik setiap komponen Docker, perintah
apa pun akan terasa masuk akal—bukan sekadar hafalan.

---

## 1. Masalah Apa yang Diselesaikan Docker?

Bayangkan kamu mengerjakan 3 proyek di satu laptop:
- Proyek A: **Laravel 10** butuh PHP 8.1 + MySQL 8.0
- Proyek B: **Laravel 12** butuh PHP 8.4 + PostgreSQL 17 + Redis 7
- Proyek C: **Node.js** butuh Node 20 + MongoDB, plus service **Rust** 1.85

Tanpa Docker:
1. Laptop cepat berantakan (konflik versi PHP/Node/ekstensi/port).
2. Teman satu tim butuh setengah hari hanya untuk setup environment.
3. Saat deploy ke server: *"Di laptop saya jalan, kenapa di server error?"*

Dengan Docker:
Setiap proyek hidup di **"ruangan terisolasi"** miliknya sendiri, lengkap dengan
versi runtime dan database yang tepat, **tanpa saling mengganggu** dan **tanpa
mengotori sistem laptop kamu**.

---

## 2. Analogi Utama Docker (Paling Mudah Diingat)

### Analogi A — Restoran & Resep Masakan (Alur Pembuatan Aplikasi)

| Komponen Docker | Analogi Restoran | Penjelasan Teknis |
|---|---|---|
| **Dockerfile** | **Resep masakan** tertulis | File teks berisi instruksi langkah demi langkah membuat environment |
| **Docker Image** | **Makanan beku siap saji / Cetakan** | Hasil build dari Dockerfile. Sifatnya **read-only** (tidak bisa diubah langsung) |
| **Docker Container** | **Hidangan yang sedang disajikan di meja** | Instance yang **sedang berjalan** dari sebuah Image. Dari 1 Image bisa dibuat banyak Container |
| **Docker Registry** | **Supermarket / Gudang pusat** (Docker Hub, GHCR) | Tempat menyimpan & mengunduh Image buatan sendiri atau resmi |
| **Docker Volume** | **Kotak bekal / Kulkas luar** | Tempat menyimpan data penting (database) agar tidak ikut dibuang saat piring (container) dicuci |
| **Docker Network** | **Interkom antar dapur** | Jalur komunikasi internal antar container menggunakan nama |

> **Analogi untuk Programmer:**
> - `Dockerfile` = Source code
> - `Image` = `Class` / Binary hasil compile (diam, blueprint)
> - `Container` = `Object` / Proses yang sedang berjalan di RAM (hidup, punya state)

---

### Analogi B — Container vs Virtual Machine (Rumah Pribadi vs Apartemen)

Banyak pemula mengira Container = Virtual Machine (seperti VirtualBox/VMware).
**Bukan!** Ini perbedaannya:

- **Virtual Machine (VM) = Kompleks Rumah Pribadi.**
  Setiap rumah harus membangun fondasi sendiri, pipa air sendiri, listrik sendiri,
  garasi sendiri (masing-masing membawa **Guest OS utuh**: Linux/Windows sendiri).
  Akibatnya: **berat (GB-an RAM)** dan **lama menyala (menit)**.

- **Container = Apartemen dalam Satu Gedung.**
  Semua unit berbagi fondasi, listrik utama, dan pipa gedung (**berbagi Kernel OS Host**),
  tetapi tiap penghuni tetap punya ruangan sendiri, kunci sendiri, perabotan sendiri
  (proses, filesystem, dan jaringan terisolasi).
  Akibatnya: **sangat ringan (MB-an)** dan **menyala dalam milidetik**.

```
      VIRTUAL MACHINE (VM)                        DOCKER CONTAINER
┌──────────┐  ┌──────────┐  ┌──────────┐    ┌────────┐ ┌────────┐ ┌────────┐
│ Laravel  │  │  Node.js │  │   Rust   │    │Laravel │ │Node.js │ │  Rust  │
├──────────┤  ├──────────┤  ├──────────┤    ├────────┤ ├────────┤ ├────────┤
│ Bin/Libs │  │ Bin/Libs │  │ Bin/Libs │    │Bin/Libs│ │Bin/Libs│ │Bin/Libs│
├──────────┤  ├──────────┤  ├──────────┤    └────────┴─┴────────┴─┴────────┘
│ Guest OS │  │ Guest OS │  │ Guest OS │    ┌──────────────────────────────┐
│  (Linux) │  │  (Linux) │  │  (Linux) │    │        Docker Engine         │
├──────────┴──┴──────────┴──┴──────────┤    ├──────────────────────────────┤
│              Hypervisor              │    │      Host OS (Kernel Linux)  │
├──────────────────────────────────────┤    ├──────────────────────────────┤
│               Host OS                │    │           Hardware           │
├──────────────────────────────────────┤    └──────────────────────────────┘
│               Hardware               │
└──────────────────────────────────────┘
  Berat, boot 30–60 detik                     Ringan, start < 1 detik!
```

> 💡 **Kenapa di Linux Docker sangat cepat?** Karena Docker memang memakai fitur asli
> Kernel Linux:
> - **Namespaces** → mengisolasi *apa yang bisa dilihat* container (proses/PID,
>   jaringan, filesystem, user). Container merasa seolah ia satu-satunya mesin.
> - **cgroups (Control Groups)** → membatasi *seberapa banyak resource* (CPU, RAM)
>   yang boleh dipakai container agar satu container tidak bikin laptop hang.

---

## 3. Arsitektur Docker (Client — Daemon — Registry)

Saat kamu mengetik perintah `docker ...`, sebenarnya kamu **tidak menjalankan container
langsung di terminal**. Docker bekerja dengan arsitektur **Client-Server**:

### Analogi: Pelayan — Koki — Supplier
- **Docker CLI (Client)** = **Pelayan** yang mencatat pesananmu (`docker run`, `docker build`).
- **Docker Daemon (`dockerd`)** = **Koki di dapur** yang benar-benar memasak, membuat image, menyalakan/mematikan container.
- **Docker Socket (`/var/run/docker.sock`)** = **Jendela pemesanan** tempat pelayan menyerahkan pesanan ke koki.
- **Docker Registry** = **Supplier bahan baku** (Docker Hub) tempat koki mengambil bahan (image) jika stok di dapur (lokal) habis.

```
┌───────────────────┐       REST API via         ┌──────────────────────────────┐
│   Docker Client   │     docker.sock / HTTP     │     Docker Host (Laptop)     │
│    (Terminal)     │ ─────────────────────────▶ │  ┌────────────────────────┐  │
│                   │                            │  │   Docker Daemon        │  │
│  $ docker build   │                            │  │      (dockerd)         │  │
│  $ docker pull    │                            │  └────┬──────┬───────┬────┘  │
│  $ docker run     │                            │       │      │       │       │
└───────────────────┘                            │       ▼      ▼       ▼       │
                                                 │   [Images] [Containers]      │
                                                 │   [Volumes] [Networks]       │
                                                 └──────────────┬───────────────┘
                                                                │ pull / push
                                                                ▼
                                                 ┌──────────────────────────────┐
                                                 │       Docker Registry        │
                                                 │   (Docker Hub / GHCR / dll)  │
                                                 └──────────────────────────────┘
```

> 💡 **Pelajaran penting untuk troubleshooting:**
> Kalau muncul error `Cannot connect to the Docker daemon at unix:///var/run/docker.sock`,
> artinya **pelayannya (CLI) ada, tapi kokinya (`dockerd`) belum bangun/dinyalakan!**
> Solusi di Linux: `sudo systemctl start docker` (atau buka Docker Desktop).

---

## 4. Cara Kerja Image Layer & Copy-on-Write (Kunci Paham Disk & Cache)

Ini konsep fundamental yang sering dilewatkan pemula, padahal sangat penting.

### Analogi: Tumpukan Kertas Mika Transparan (Overlay)
Bayangkan Image Docker bukan satu file raksasa, melainkan **tumpukan kertas mika
transparan** (disebut **Layer**). Setiap baris instruksi di Dockerfile menambah
satu lembar mika di atasnya:

```
┌──────────────────────────────────────────────────────┐
│  Container Layer  (READ-WRITE)  ◀── coretan sementara│  Milik 1 container saja!
╞══════════════════════════════════════════════════════╡  (Hilang saat `docker rm`)
│  Layer 4: COPY . .              (READ-ONLY)          │
│  Layer 3: RUN npm install       (READ-ONLY)          │  Image Layers
│  Layer 2: COPY package.json ./  (READ-ONLY)          │  (Dibagi bersama oleh
│  Layer 1: FROM node:24-alpine   (READ-ONLY)          │   semua container!)
└──────────────────────────────────────────────────────┘
          │
          ▼  (Dilihat dari atas oleh aplikasi = 1 filesystem utuh!)
```

### 3 Implikasi Penting dari Sistem Layer ini:

1. **Hemat Disk & RAM (Layer Sharing):**
   Kalau kamu punya 5 proyek yang semuanya memakai `FROM node:24-alpine`, Layer 1
   hanya disimpan **SATU KALI** di disk, lalu dipakai bersama oleh kelima proyek.
   Kalau kamu menjalankan 10 container dari image yang sama, semuanya membaca
   Image Layer read-only yang sama, hanya masing-masing mendapat **1 lembar
   Container Layer tipis** di atasnya.

2. **Copy-on-Write (CoW):**
   Saat container hanya *membaca* file, ia membaca langsung dari Image Layer.
   Saat container *mengubah* file (misal mengedit `index.html`), Docker menyalin
   file itu ke **Container Layer** lalu mengubah salinannya. Image asli **tidak
   pernah berubah**.

3. **Kenapa data hilang saat `docker rm`?**
   Karena yang dihapus adalah **Container Layer** (lembaran kertas coretan paling atas).
   Saat kamu `docker run` lagi, Docker meletakkan **lembaran kosong baru** di atas Image.
   Itulah mengapa data database wajib disimpan di **Volume** (di luar tumpukan mika ini).

---

## 5. Cara Membaca Nama & Tag Image

Format lengkap nama image sebenarnya punya 4 bagian:

```
  docker.io  /  library  /  postgres  :  17-alpine
  ─────────     ───────     ────────     ─────────
  Registry      Namespace   Repository      Tag
  (default)     (resmi)     (nama app)    (versi/varian)
```

Karena `docker.io` dan `library` adalah default, kamu cukup menulis `postgres:17-alpine`.

### Mengenal Varian Tag (Pilih yang Tepat!)

| Akhiran Tag | Isi OS Dasar | Ukuran | Kapan Dipakai |
|---|---|---|---|
| `:24` / `:latest` (default) | Debian penuh + banyak tools | Besar (~300 MB–1 GB) | Hindari untuk production, berat |
| `:-slim` / `:-bookworm-slim` | Debian minimal | Sedang (~80–200 MB) | Aman untuk **Rust / PHP / Node** jika butuh glibc standar |
| `:-alpine` | Alpine Linux (musl libc) | Sangat kecil (~5–150 MB) | Favorit untuk **Node, PHP, Nginx, Postgres, Redis** |
| `distroless` | Tanpa OS, tanpa shell (`sh`) | Super kecil (~20–40 MB) | Production **Rust** (Level 3) |

> ⚠️ **Hindari memakai `:latest` di proyek nyata!**
> `:latest` hari ini bisa berarti Node 22, bulan depan bisa berubah jadi Node 24
> dan merusak proyekmu. Selalu tulis versi jelas, misal `postgres:17-alpine`,
> `node:24-alpine`, `php:8.4-fpm-alpine`.

---

## 6. Cek Pemahaman

Jawab dulu di kepala sebelum membuka kunci jawaban:

1. Kenapa container bisa menyala dalam < 1 detik sementara VM butuh puluhan detik?
2. Jika kamu menjalankan 3 container dari image `nginx:alpine`, apakah ukuran disk yang terpakai jadi 3x lipat?
3. Saat `docker exec` lalu kamu membuat file baru di dalam container, di layer mana file itu tersimpan?
4. Mengapa kita tetap bisa menjalankan PHP 8.4 dan Node 24 di container walaupun tidak terinstall di laptop?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. Karena container **tidak mem-boot Guest OS baru**—ia langsung berbagi kernel Linux dari host dan hanya menjalankan proses terisolasi.
2. **Tidak.** Ketiga container berbagi Image Layer yang sama (read-only). Masing-masing hanya menambah Container Layer tipis untuk perubahan baru.
3. Di **Container Layer (read-write)** paling atas. Image aslinya tetap utuh/read-only.
4. Karena runtime (PHP, Node, library, binary) sudah dibungkus di dalam **Image Layer** (`Bin/Libs`) milik container tersebut.

</details>

---

➡️ Lanjut ke **[02 — Flow Proses di Balik Layar Docker](02-flow-proses-docker.md)**
