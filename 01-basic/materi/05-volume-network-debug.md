# 05 — Fundamental Volume, Network & Debugging

Di dunia nyata, aplikasi tidak pernah berdiri sendiri: ia **menyimpan data**
(kode, upload, database) dan **berkomunikasi** (web ↔ API ↔ database ↔ cache).
Kalau kamu menguasai penyimpanan, jaringan, dan cara debug di modul ini, kamu
sudah menguasai **90% fondasi Docker sehari-hari**.

---

## Bagian 1 — Fundamental Penyimpanan (Volume & Mount)

Ingat Modul 01: filesystem di dalam container itu **sementara (ephemeral)**.
Begitu container dihapus (`docker rm`), semua data di Container Layer ikut lenyap.

Docker menyediakan **3 cara mount** agar data bisa keluar dari siklus hidup container:

```
  ┌─────────────────────────────────────────────────────────────────────┐
  │                        LAPTOP (HOST)                                │
  │                                                                     │
  │  [1] Named Volume          [2] Bind Mount          [3] tmpfs        │
  │  /var/lib/docker/volumes/  ~/dev/proyek/src/       (di dalam RAM)   │
  │  (dikelola Docker)         (folder pilihanmu)      (hilang saat     │
  │        │                         │                  stop)           │
  └────────┼─────────────────────────┼────────────────────┼─────────────┘
           ▼                         ▼                    ▼
  ┌────────┴─────────────────────────┴────────────────────┴─────────────┐
  │                       DI DALAM CONTAINER                            │
  │  /var/lib/postgresql/data      /app/src             /tmp            │
  └─────────────────────────────────────────────────────────────────────┘
```

### Analogi & Perbandingan

| Jenis Mount | Analogi | Sintaks `-v` | Kapan Dipakai |
|---|---|---|---|
| **Named Volume** | **Brankas / Hardisk eksternal** yang dikelola resepsionis (Docker). Kamu cukup sebut namanya (`pgdata`), tidak perlu pusing lokasi foldernya | `-v pgdata:/var/lib/postgresql/data` | **Database** (PostgreSQL, MySQL, MongoDB, Redis), cache `cargo-target`, file upload |
| **Bind Mount** | **Jendela kaca 2 arah** ke folder proyek di laptop. Edit di VS Code → langsung terlihat di container, dan sebaliknya | `-v "$PWD/src":/app/src` | **Source code saat development** (hot reload Node, Laravel, Rust), file config Nginx/PHP |
| **tmpfs** | **Kertas coretan di RAM**. Super cepat, langsung hilang begitu container mati | `--tmpfs /tmp` | File sementara, session/token sensitif yang tidak boleh menyentuh disk |

> 💡 **Cara cepat membedakan Named Volume vs Bind Mount di flag `-v`:**
> - **Tanpa slash / path** di sebelah kiri → **Named Volume** (`-v pgdata:/data`)
> - **Ada path** (`/`, `./`, `$PWD`) di sebelah kiri → **Bind Mount** (`-v ./src:/app/src`)

### 2 Catatan Penting Saat Pakai Bind Mount

1. **Bind Mount MENIMPA isi folder tujuan di container!**
   Jika di image ada `/app/node_modules`, lalu kamu mount `-v "$PWD":/app` (dan di
   laptop tidak ada `node_modules`), maka `/app/node_modules` di container akan
   **tertutup dan tampak kosong!**
   *(Di Level 2 kita atasi dengan trik anonymous volume `-v /app/node_modules`.)*

2. **Masalah Permission File di Linux (`root` vs user laptop):**
   Secara default, proses di container berjalan sebagai `root` (UID `0`).
   Jika kamu menjalankan `composer create-project` atau `cargo build` lewat Bind Mount
   tanpa flag `-u`, file yang terbentuk di laptop akan **dimiliki `root`** sehingga
   VS Code tidak bisa menyimpannya!
   **Solusi:** tambahkan `-u "$(id -u):$(id -g)"` saat menjalankan tool CLI di container,
   atau samakan UID/GID user di Dockerfile (dipraktikkan di Level 2 Laravel).

---

## Bagian 2 — Fundamental Jaringan (Docker Network)

### 4 Jenis Driver Network Dasar

| Jenis Network | Analogi | Karakteristik & Kapan Dipakai |
|---|---|---|
| **Default `bridge`** | Ruangan **tanpa buku telepon** | Network bawaan bila tidak pakai `--network`. Container hanya bisa saling panggil lewat **IP** (`172.17.0.2`), **TIDAK BISA** lewat nama! |
| **User-defined `bridge`** ✅ | Ruangan **dengan buku telepon (DNS) otomatis** | Dibuat dengan `docker network create`. Container bisa saling panggil **pakai nama** (`mysql`, `postgres`, `redis`) dan terisolasi dari network lain. **Selalu pakai ini!** |
| **`host`** | **Tanpa sekat ruangan** | Container memakai jaringan laptop langsung (tidak perlu `-p`). Isolasi port hilang. Jarang dipakai kecuali kasus khusus di Linux |
| **`none`** | **Ruangan tanpa kabel internet** | Terisolasi total dari jaringan. Untuk batch job sensitif tanpa akses keluar |

### Kenapa `0.0.0.0` Wajib di Dalam Container? (Bukan `127.0.0.1`)

Ini analogi yang akan membuatmu **tidak pernah lupa seumur hidup**:

- **`127.0.0.1` (loopback / localhost)** = **Interkom di dalam kamar saja.**
  Hanya orang yang *sudah ada di dalam kamar (container)* yang bisa menelepon.
  Tamu dari resepsionis (`-p 8080:8000`) atau container lain **ditolak di depan pintu**!
- **`0.0.0.0`** = **Buka semua pintu kamar** (mendengarkan di semua network interface container).
  Tamu dari port mapping laptop maupun container lain **bisa masuk**!

Itulah mengapa:
- **Laravel:** `php artisan serve --host=0.0.0.0 --port=8000`
- **Node/Express:** `app.listen(3000, '0.0.0.0')`
- **Rust:** `TcpListener::bind("0.0.0.0:8080")`
- **Vite:** `npm run dev -- --host 0.0.0.0`

### Ringkasan Alamat Koneksi (Anti Bingung!)

| Dari mana → Ke mana | Alamat yang dipakai |
|---|---|
| Browser / DBeaver di **Laptop** → **Container** | `localhost:<HOST_PORT>` (port sebelah kiri `-p`) |
| **Container A** → **Container B** (di network custom sama) | `<NAMA_CONTAINER_B>:<CONTAINER_PORT>` (port asli app, BUKAN port host!) |
| **Container** → Service yang berjalan langsung di **Laptop** | `host.docker.internal:<PORT_LAPTOP>` *(di Linux tambahkan `--add-host=host.docker.internal:host-gateway`)* |

---

## Bagian 3 — SOP Debugging Container (Alur 5 Langkah)

Kalau container gagal jalan atau tidak bisa diakses, **jangan panik dan jangan asal hapus-buat ulang**.
Ikuti alur diagnostik ini secara berurutan:

```
  Masalah terjadi (web tidak bisa dibuka / container mati)
        │
        ▼
  [Langkah 1] Cek status & Exit Code:
              $ docker ps -a
              • Masih "Up"? ──▶ lanjut ke Langkah 3 (cek port/network)
              • "Exited (X)"? ──▶ lanjut ke Langkah 2!
        │
        ▼
  [Langkah 2] Baca log error dari aplikasi:
              $ docker logs --tail 50 NAMA_CONTAINER
              (90% penyebab error langsung tertulis jelas di sini!)
        │
        ▼
  [Langkah 3] Cek port mapping, env, mount, dan network yang terpasang:
              $ docker port NAMA_CONTAINER
              $ docker inspect NAMA_CONTAINER
        │
        ▼
  [Langkah 4] Masuk ke dalam container untuk cek langsung:
              $ docker exec -it NAMA_CONTAINER sh
              (Di dalam: cek `env`, `ls -la`, `ping postgres`, `wget -qO- http://127.0.0.1:3000`)
        │
        ▼
  [Langkah 5] Jika container langsung mati sehingga tidak bisa `docker exec`:
              Jalankan container sementara dengan menimpa CMD menjadi shell:
              $ docker run --rm -it --entrypoint sh NAMA_IMAGE
              (Lalu jalankan perintah start secara manual di dalam untuk melihat error aslinya!)
```

### Tabel 7 Error Paling Sering Dialami Pemula

| Gejala / Error | Penyebab Utama | Solusi |
|---|---|---|
| `Cannot connect to the Docker daemon` | Service Docker belum berjalan | Linux: `sudo systemctl start docker` · Mac/Win: buka Docker Desktop |
| `permission denied ... docker.sock` | User Linux belum masuk grup `docker` | `sudo usermod -aG docker $USER`, lalu logout & login ulang |
| `Bind for 0.0.0.0:8080 failed: port is already allocated` | Port 8080 di laptop sudah dipakai proses/container lain | Ganti port host (misal `-p 8081:80`) atau stop proses yang memakai 8080 |
| `Connection refused` saat app konek ke DB | Pakai `localhost` sebagai `DB_HOST`, atau DB belum selesai booting | Ganti `DB_HOST` ke nama container DB; tunggu DB siap (`docker logs`) |
| `Empty reply from server` / timeout saat `curl localhost:8000` | Aplikasi di container listen di `127.0.0.1`, bukan `0.0.0.0` | Ubah host bind aplikasi menjadi `0.0.0.0` |
| `Conflict. The container name "/web" is already in use` | Ada container lama (bahkan yang `Exited`) dengan nama `web` | `docker rm -f web` lalu jalankan ulang |
| File hasil `composer`/`npm` di laptop tidak bisa diedit | Container berjalan sebagai `root` saat menulis ke Bind Mount | Gunakan `-u "$(id -u):$(id -g)"` atau `sudo chown -R $USER: .` |

---

## Cek Pemahaman

1. Kamu menjalankan 2 container (`app` dan `postgres`) **tanpa** flag `--network`. Kenapa `app` gagal saat mencoba konek ke hostname `postgres`?
2. Untuk proyek Laravel di Docker, mana yang harus memakai **Bind Mount** dan mana yang harus memakai **Named Volume**:
   - a) Folder source code Laravel (`app/`, `routes/`, `resources/`) saat development
   - b) Folder data MySQL (`/var/lib/mysql`)
3. Container Rust-mu langsung `Exited (1)` satu detik setelah `docker run`. Kamu mau cek penyebabnya—perintah apa yang pertama kali kamu ketik?
4. Kamu sudah menjalankan `docker run -d -p 8000:8000` untuk Laravel dengan `php artisan serve` (tanpa `--host`), tapi `curl localhost:8000` gagal. Kenapa?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. Karena tanpa `--network`, keduanya masuk ke **default `bridge`** yang **tidak memiliki DNS internal** untuk resolve nama container. Buat dulu `docker network create mynet` lalu masukkan keduanya dengan `--network mynet`.
2. a) **Bind Mount** (agar perubahan kode di editor langsung terlihat di container). b) **Named Volume** (agar data database dikelola Docker secara aman, cepat, dan persisten).
3. `docker logs NAMA_CONTAINER` untuk melihat pesan error terakhir sebelum container keluar.
4. Default `php artisan serve` listen di `127.0.0.1` (hanya bisa diakses dari dalam container). Wajib tambahkan `--host=0.0.0.0`.

</details>

---

✅ **Fundamental selesai!** Sekarang kembali ke **[README Level 1](../README.md)** untuk mempraktikkan langsung Dockerfile **Node.js, Rust, Laravel**, serta **4 Database**.
