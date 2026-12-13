# 03 — Panduan Lengkap Perintah Dasar CLI & Fungsinya

Jangan cuma menghafal mantra. Di sini kita bedah **pola (anatomi)** perintah
Docker, arti setiap flag, fungsi tiap perintah, serta perbedaan perintah yang
sering tertukar oleh pemula.

---

## 1. Anatomi Perintah Docker

Docker punya **2 gaya penulisan** (keduanya valid dan sering kamu temui):
- **Gaya ringkas (klasik):** `docker ps`, `docker images`, `docker rm`
- **Gaya modern (objek + aksi):** `docker container ls`, `docker image ls`, `docker container rm`

Polanya sangat teratur:
```
  docker  [OBJEK]     [AKSI]  [OPSI / FLAGS]            [TARGET]      [PERINTAH OVERRIDE]
  ──────  ─────────   ──────  ────────────────────────  ────────────  ───────────────────
  docker  container   run     -d --name web -p 8080:80  nginx:alpine
  docker  container   exec    -it                       web           sh
  docker  image       build   -t app:1.0                .
  docker  volume      create                            pgdata
  docker  network     create                            toko-net
```

> ⚠️ **Urutan argumen di `docker run` SANGAT PENTING!**
> Semua flag untuk Docker (`-d`, `-p`, `-e`, `-v`, `--rm`) **WAJIB ditaruh SEBELUM nama image**.
> Apa pun yang ditulis **SETELAH nama image** dianggap perintah untuk dijalankan **di dalam container** (menimpa `CMD`).
>
> ```bash
> # ✅ BENAR: -e dibaca oleh Docker
> docker run --rm -e NAMA=Anoa alpine sh -c 'echo $NAMA'
>
> # ❌ SALAH: -e dianggap perintah di dalam alpine -> error!
> docker run --rm alpine -e NAMA=Anoa
> ```

---

## 2. Bedah Tuntas `docker run` (Perintah Paling Sering Dipakai)

`docker run` sebenarnya gabungan 3 hal sekaligus: `pull` (jika belum ada) + `create` + `start`.

```bash
docker run -d --name api -p 3000:3000 -e PORT=3000 -v "$PWD":/app --network devnet node:24-alpine
```

| Flag | Kepanjangan | Analogi / Fungsi | Contoh |
|---|---|---|---|
| `-d` | `--detach` | Jalan di **background** (terminal bebas) | `docker run -d nginx` |
| `-i` | `--interactive` | Buka saluran input (stdin) agar bisa mengetik | Biasanya digabung `-it` |
| `-t` | `--tty` | Pasang terminal virtual (warna, prompt, Ctrl+C) | `docker run -it alpine sh` |
| `--name` | `--name` | Beri nama mudah diingat (kalau tidak, diberi nama acak seperti `jolly_tesla`) | `--name my-postgres` |
| `--rm` | `--rm` | **Auto-hapus container** begitu selesai berhenti (sangat cocok untuk tool sekali pakai) | `docker run --rm php:8.4-cli-alpine php -v` |
| `-p` | `--publish` | Hubungkan port **`HOST:CONTAINER`** | `-p 8080:80` |
| `-P` | `--publish-all` | Publish semua port `EXPOSE` ke port host acak | `docker run -d -P nginx` |
| `-e` | `--env` | Kirim 1 environment variable ke container | `-e DB_HOST=mysql` |
| `--env-file` | `--env-file` | Kirim banyak env sekaligus dari file `.env` | `--env-file .env` |
| `-v` | `--volume` | Pasang **Named Volume** atau **Bind Mount** (`SUMBER:TUJUAN`) | `-v pgdata:/var/lib/postgresql/data` |
| `--network` | `--network` | Masukkan container ke network tertentu | `--network db-net` |
| `-w` | `--workdir` | Tentukan folder kerja awal saat perintah dijalankan | `-w /app` |
| `-u` | `--user` | Jalankan proses sebagai user/UID tertentu (hindari file milik root) | `-u "$(id -u):$(id -g)"` |
| `--restart` | `--restart` | Kebijakan restart otomatis (`no`, `always`, `unless-stopped`, `on-failure`) | `--restart unless-stopped` |
| `--memory` | `--memory` | Batasi pemakaian RAM maksimal container | `--memory 512m` |
| `--cpus` | `--cpus` | Batasi pemakaian CPU maksimal container | `--cpus 1.0` |

---

## 3. Kamus Perintah Dasar per Kategori

### A. Mengelola Container (Siklus Hidup)

| Perintah | Fungsi | Kapan Dipakai |
|---|---|---|
| `docker run [opsi] IMAGE` | Buat **container baru** & langsung jalankan | Pertama kali menyalakan container dari image |
| `docker ps` | Lihat container yang **sedang berjalan** | Cek container apa saja yang aktif + port-nya |
| `docker ps -a` | Lihat **SEMUA** container (termasuk yang `Exited`) | Cek container yang mati/crash + lihat Exit Code |
| `docker stop NAMA` | Hentikan container **dengan halus** (`SIGTERM` → tunggu 10 dtk → `SIGKILL`) | Mematikan database/aplikasi dengan aman |
| `docker start NAMA` | Nyalakan kembali container yang sedang `Exited` | Melanjutkan container lama (konfigurasi & data lama tetap) |
| `docker restart NAMA` | `stop` lalu `start` | Setelah ubah file config yang di-mount |
| `docker kill NAMA` | Matikan **paksa seketika** (`SIGKILL`) | Container hang dan tidak merespons `stop` |
| `docker pause` / `unpause` | Bekukan / cairkan proses di RAM sementara | Jeda sementara tanpa mematikan aplikasi |
| `docker rm NAMA` | Hapus container yang **sudah berhenti** | Membersihkan container bekas |
| `docker rm -f NAMA` | Paksa stop **sekaligus** hapus container yang masih jalan | Cepat saat eksperimen/belajar |

### B. Melihat Isi, Log, dan Debugging Container

| Perintah | Fungsi | Contoh & Catatan |
|---|---|---|
| `docker logs NAMA` | Lihat output `stdout`/`stderr` container | Wajib cek pertama kali saat container gagal start! |
| `docker logs -f --tail 50 NAMA` | Ikuti log secara live (`-f`), mulai 50 baris terakhir | Mirip `tail -f`, keluar pakai `Ctrl+C` (container tidak ikut mati) |
| `docker exec -it NAMA sh` | Masuk ke shell container yang **sedang jalan** | Jalankan `php artisan`, `psql`, `mysql`, `redis-cli`, cek file |
| `docker inspect NAMA` | Tampilkan metadata lengkap JSON (IP, env, mount, health) | Debug IP / volume / env yang terpasang |
| `docker stats` | Monitor CPU, RAM, Network, Disk I/O secara realtime | Cek container mana yang boros RAM/CPU |
| `docker top NAMA` | Lihat daftar proses yang sedang jalan di dalam container | Cek PID 1 & proses anak |
| `docker cp SRC DST` | Salin file antara Laptop ↔ Container | `docker cp web:/etc/nginx/nginx.conf .` |
| `docker port NAMA` | Lihat daftar port mapping milik container | Cepat cek port host yang terbuka |
| `docker diff NAMA` | Lihat file apa saja yang berubah di Container Layer | Belajar langsung efek Copy-on-Write! |

### C. Mengelola Image

| Perintah | Fungsi | Contoh |
|---|---|---|
| `docker pull IMAGE:TAG` | Unduh image dari registry ke lokal | `docker pull postgres:17-alpine` |
| `docker images` | Daftar semua image lokal + ukurannya | Cek ukuran image hasil build |
| `docker build -t NAMA:TAG .` | Bangun image baru dari `Dockerfile` di folder `.` | `docker build -t node-hello:1.0 .` |
| `docker build --no-cache -t ... .` | Build ulang dari nol tanpa memakai cache layer | Jika ingin memaksa download paket terbaru |
| `docker tag LAMA BARU` | Beri nama/tag tambahan ke image yang sama | `docker tag app:1.0 username/app:1.0` |
| `docker history IMAGE` | Lihat setiap layer penyusun image & ukuran masing-masing | Investigasi kenapa image membengkak |
| `docker rmi IMAGE` | Hapus image lokal (tidak bisa jika masih dipakai container) | `docker rmi node-hello:1.0` |
| `docker search KATA` | Cari image di Docker Hub lewat terminal | `docker search postgres` |

### D. Mengelola Volume & Network

| Perintah | Fungsi | Contoh |
|---|---|---|
| `docker volume ls` | Daftar semua named volume | Cek volume database yang ada |
| `docker volume create NAMA` | Buat named volume secara manual | `docker volume create pgdata` |
| `docker volume inspect NAMA` | Lihat lokasi asli folder volume di host | `docker volume inspect pgdata` |
| `docker volume rm NAMA` | Hapus volume (data hilang permanen!) | `docker volume rm pgdata` |
| `docker network ls` | Daftar semua network Docker | Default ada `bridge`, `host`, `none` |
| `docker network create NAMA` | Buat network baru (punya DNS internal otomatis!) | `docker network create belajar-net` |
| `docker network inspect NAMA` | Lihat container apa saja yang terhubung & IP-nya | `docker network inspect belajar-net` |
| `docker network connect NET CTR` | Hubungkan container yang sudah jalan ke network lain | `docker network connect db-net api` |
| `docker network rm NAMA` | Hapus network yang sudah kosong | `docker network rm belajar-net` |

### E. Bersih-bersih & Cek Ruang Disk

| Perintah | Fungsi | Hati-hati! |
|---|---|---|
| `docker system df` | Ringkasan pemakaian disk (Images, Containers, Volumes, Build Cache) | Aman (read-only) |
| `docker container prune` | Hapus semua container berstatus `Exited` | Cek dulu `docker ps -a` |
| `docker image prune` | Hapus image "dangling" (`<none>`, sisa rebuild) | Aman |
| `docker builder prune` | Hapus cache hasil `docker build` | Build berikutnya akan lebih lama |
| `docker system prune` | Gabungan prune container berhenti + network tak terpakai + dangling image | Tidak menghapus volume |
| `docker system prune -a --volumes` | Hapus SEMUA yang tidak sedang dipakai container aktif **termasuk volume!** | ⚠️ **DATA DB BISA HILANG!** |

---

## 4. Perbandingan Perintah yang Sering Bikin Bingung

### 1) `docker run` vs `docker start` vs `docker exec`
Analogi **Mobil**:
- **`docker run`** = **Beli/rakit mobil baru** dari pabrik (Image) lalu nyalakan mesinnya. (Membuat container BARU setiap kali dipanggil!)
- **`docker start`** = **Nyalakan kembali mobil lama** yang sedang parkir (container `Exited`).
- **`docker exec`** = **Masuk ke dalam mobil yang mesinnya SUDAH menyala** untuk melakukan sesuatu di dalamnya (jalankan perintah tambahan di container `Running`).

```
  Image ──docker run──▶ Container baru (Running)
                              │         ▲
                         docker stop  docker start
                              ▼         │
                        Container (Exited)

  Container (Running) ◀── docker exec -it NAMA sh (masuk saat sedang jalan)
```

### 2) `docker stop` vs `docker kill`
- **`docker stop`** = **Menutup pintu baik-baik (`SIGTERM`)**. Aplikasi/Database diberi waktu (default 10 detik) untuk menyimpan data ke disk dan menutup koneksi dengan bersih. **Selalu pakai ini sebagai default.**
- **`docker kill`** = **Cabut kabel listrik langsung (`SIGKILL`)**. Instan, tapi berisiko merusak transaksi yang sedang ditulis.

### 3) `docker rm` vs `docker rmi`
- **`docker rm`** = Hapus **Container** (instance/objeknya).
- **`docker rmi`** (*remove image*) = Hapus **Image** (cetakannya).

### 4) `docker exec` vs `docker attach`
- **`docker exec -it web sh`** = Membuka **proses shell baru** di dalam container. Jika kamu ketik `exit`, yang tutup hanya shell tambahan—**container tetap hidup!** ✅
- **`docker attach web`** = Menempel langsung ke **PID 1 (proses utama)** container. Jika kamu tekan `Ctrl+C`, proses utama ikut mati → **container mati!** ❌ (Jarang dipakai; gunakan `docker logs -f` untuk melihat output, dan `docker exec` untuk masuk.)

---

## 5. Lab Latihan CLI (15 Menit — Langsung Praktik!)

Kerjakan berurutan untuk melatih otot tangan dan membuktikan semua teori di atas:

```bash
# 1. Jalankan nginx di background
docker run -d --name lat-web -p 8080:80 nginx:alpine

# 2. Cek status, port, dan proses di dalamnya
docker ps
docker port lat-web
docker top lat-web

# 3. Akses lalu lihat log request-nya muncul
curl -I http://localhost:8080
docker logs lat-web

# 4. Masuk ke dalam container dan ubah file
docker exec -it lat-web sh -c 'echo "Halo dari dalam container" > /usr/share/nginx/html/index.html'
curl http://localhost:8080

# 5. BUKTIKAN Copy-on-Write! Lihat file apa saja yang berubah di Container Layer:
docker diff lat-web
# (C = Changed, A = Added, D = Deleted — kamu akan melihat index.html tercatat!)

# 6. Lihat detail metadata (IP internal container)
docker inspect --format '{{.NetworkSettings.IPAddress}}' lat-web

# 7. Tes siklus hidup: stop -> cek ps & ps -a -> start -> cek lagi
docker stop lat-web
docker ps                 # kosong!
docker ps -a              # terlihat Exited (0)
docker start lat-web
curl http://localhost:8080   # perubahan MASIH ADA karena container yang sama!

# 8. Cek pemakaian disk & bersihkan
docker system df
docker rm -f lat-web
```

---

## 6. Cek Pemahaman

1. Kamu sudah pernah menjalankan `docker run -d --name db postgres:17-alpine`, lalu kamu `docker stop db`. Besoknya kamu mau menyalakan `db` lagi. Perintah mana yang benar: `docker run` atau `docker start`?
2. Kamu mau menjalankan `php artisan migrate` di dalam container Laravel bernama `my-app` yang sedang berjalan. Perintah lengkapnya apa?
3. Kenapa perintah `docker run alpine -e APP=test env` akan error? Perbaiki perintahnya!
4. Apa efek jika kamu keluar dari `docker exec -it lat-web sh` dengan mengetik `exit`? Apakah `lat-web` ikut berhenti?

<details>
<summary>🔑 Kunci Jawaban</summary>

1. **`docker start db`**. Kalau pakai `docker run --name db ...` akan error karena nama `db` sudah dipakai (atau jika beda nama, malah membuat container baru yang kosong).
2. `docker exec -it my-app php artisan migrate`
3. Karena flag `-e APP=test` ditaruh **setelah** nama image `alpine`, sehingga dianggap argumen untuk container. Perbaikan: `docker run --rm -e APP=test alpine env`.
4. **Tidak ikut berhenti.** `docker exec` hanya membuat proses shell sementara di samping proses utama (`nginx`). Saat `exit`, shell ditutup tetapi PID 1 (`nginx`) tetap berjalan.

</details>

---

➡️ Lanjut ke **[04 — Bedah Fundamental Dockerfile](04-bedah-dockerfile.md)**
