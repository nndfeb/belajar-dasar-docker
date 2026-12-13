# 📖 Glosarium Istilah Docker (A–Z)

Kamus cepat istilah Docker yang paling sering kamu temui di dokumentasi,
error log, dan proyek sehari-hari. Tekan `Ctrl+F` untuk mencari istilah apa pun.

---

### A
- **Alpine (`-alpine`)** — Distro Linux super ringan (~5 MB) berbasis `musl libc` dan `apk`. Base image favorit untuk Node.js, PHP, Nginx, Postgres, dan Redis. *(Hati-hati: beberapa paket C/binary yang butuh `glibc` lebih cocok pakai `-slim`.)*
- **Anonymous Volume** — Volume tanpa nama yang dibuat Docker secara otomatis (misal `-v /app/node_modules`). Berguna untuk mencegah folder di dalam container tertimpa oleh Bind Mount dari laptop.

### B
- **Base Image** — Image fondasi pada instruksi `FROM` paling atas di Dockerfile (contoh: `node:24-alpine`, `php:8.4-fpm-alpine`, `rust:1-slim`).
- **Bind Mount** — Menghubungkan folder nyata di laptop langsung ke dalam container secara 2 arah (`-v "$PWD":/app`). Wajib dipakai untuk *hot reload* saat development. → [Modul 05](01-basic/materi/05-volume-network-debug.md)
- **Bridge Network** — Driver network default Docker. **Penting:** default `bridge` tidak punya DNS nama; selalu buat **user-defined bridge** (`docker network create` atau Compose) agar container bisa saling memanggil pakai nama.
- **Build Context** — Folder yang dikirim Docker CLI ke Docker Daemon saat `docker build .` (titik `.` adalah build context). Selalu filter dengan `.dockerignore`. → [Modul 02](01-basic/materi/02-flow-proses-docker.md#flow-3--apa-yang-terjadi-saat-docker-build--cara-kerja-cache)
- **BuildKit** — Mesin build modern Docker yang jauh lebih cepat, mendukung build paralel, dan fitur `--mount=type=cache` untuk caching `npm`/`composer`/`cargo`. → [Level 3](03-advanced/README.md)

### C
- **cgroups (Control Groups)** — Fitur Kernel Linux yang dipakai Docker untuk **membatasi resource** (CPU, RAM, disk I/O) setiap container.
- **Container** — Proses terisolasi yang sedang berjalan dari sebuah Image. Analogi: *Object* yang sedang hidup di RAM, atau hidangan yang sedang disajikan. → [Modul 01](01-basic/materi/01-arsitektur-dan-analogi.md)
- **Container Layer** — Satu lapisan tipis **read-write** paling atas milik masing-masing container. Hilang permanen saat `docker rm`.
- **Copy-on-Write (CoW)** — Mekanisme filesystem Docker: file dibaca langsung dari Image Layer read-only, dan baru disalin ke Container Layer jika container mencoba mengubahnya.

### D
- **Daemon (`dockerd`)** — Proses latar belakang (server) yang benar-benar membangun image, menyalakan/mematikan container, dan mengelola volume/network. Analogi: *Koki di dapur*.
- **Dangling Image (`<none>:<none>`)** — Image lama tak bertag sisa dari proses rebuild berulang. Aman dibersihkan dengan `docker image prune`.
- **Digest (`sha256:...`)** — Hash kriptografis unik dari sebuah image. Berbeda dengan tag yang bisa berubah, digest menjamin isi image 100% identik selamanya.
- **Distroless** — Base image buatan Google yang hanya berisi runtime minimal (tanpa OS, tanpa `sh`/`bash`, tanpa `apt`/`apk`). Sangat kecil dan aman, ideal untuk **Rust** di production. → [Level 3](03-advanced/01-production-images/rust/Dockerfile)
- **Docker Compose** — Alat untuk mendefinisikan dan menjalankan banyak container sekaligus dalam 1 file YAML (`compose.yaml`). → [Level 2](02-intermediate/README.md)
- **Dockerfile** — File resep berisi urutan instruksi (`FROM`, `COPY`, `RUN`, `CMD`, dll.) untuk membangun sebuah Image. → [Modul 04](01-basic/materi/04-bedah-dockerfile.md)
- **Docker Socket (`/var/run/docker.sock`)** — File Unix socket tempat Docker CLI berbicara dengan Docker Daemon. Memberikan akses socket ini ke container = memberi akses root ke host!

### E
- **Entrypoint (`ENTRYPOINT`)** — Perintah utama container yang tidak mudah ditimpa; argumen tambahan pada `docker run` akan ditempelkan di belakangnya.
- **Ephemeral** — Bersifat sementara. Filesystem container bersifat ephemeral (hilang saat container dihapus); untuk data permanen, gunakan **Volume**.
- **Exec Form** — Penulisan `CMD`/`ENTRYPOINT` sebagai array JSON (`["node", "src/index.js"]`). Menjadikan aplikasi langsung sebagai **PID 1** agar menerima `SIGTERM` dengan benar.
- **Exit Code** — Angka status ketika proses utama container berhenti (`0` = sukses, `1` = error app, `126` = tidak executable, `127` = command tidak ditemukan, `137` = SIGKILL/OOM, `143` = SIGTERM). → [Modul 02](01-basic/materi/02-flow-proses-docker.md#pahami-kode-keluar-exit-code-saat-docker-ps--a)

### G
- **Graceful Shutdown** — Kemampuan aplikasi menangkap sinyal `SIGTERM` (dari `docker stop`), menyelesaikan request yang sedang berjalan, menutup koneksi database, lalu keluar dengan rapi sebelum dipaksa mati oleh `SIGKILL`.

### H
- **Healthcheck** — Perintah periodik untuk menguji apakah aplikasi/database di dalam container benar-benar **siap melayani** (bukan sekadar prosesnya hidup). Dipadukan dengan `depends_on: condition: service_healthy`.

### I
- **Image** — Template **read-only** berlapis-lapis berisi OS minimal, runtime, library, dan kode aplikasi. Analogi: *Class* atau cetakan kue.
- **Internal Network (`internal: true`)** — Network Docker yang tidak punya rute ke/dari internet. Ideal untuk mengisolasi container database di production.

### L
- **Layer** — Satu lapisan filesystem read-only hasil dari 1 instruksi di Dockerfile. Layer di-cache dan dipakai bersama oleh banyak container/image. → [Modul 01](01-basic/materi/01-arsitektur-dan-analogi.md#4-cara-kerja-image-layer--copy-on-write-kunci-paham-disk--cache)
- **Loopback (`127.0.0.1` / `localhost`)** — Alamat jaringan internal ke diri sendiri. Di dalam container, `localhost` menunjuk ke **container itu sendiri**, bukan ke laptop dan bukan ke container lain!

### M
- **Multi-Stage Build** — Teknik menggunakan lebih dari satu `FROM` dalam 1 Dockerfile: stage awal untuk compile/install (dengan tools berat), stage akhir hanya menyalin hasil jadinya agar image production kecil dan aman. → [Level 3](03-advanced/README.md#modul-1--multi-stage-build--optimasi-image)

### N
- **Named Volume** — Volume yang diberi nama dan dikelola penuh oleh Docker (`-v pgdata:/var/lib/postgresql/data`). Pilihan utama untuk semua database.
- **Namespaces** — Fitur Kernel Linux yang dipakai Docker untuk **mengisolasi pandangan** setiap container (proses/PID, jaringan, filesystem, hostname, user).

### O
- **OCI (Open Container Initiative)** — Standar industri terbuka untuk format image dan runtime container. Image Docker mengikuti standar OCI sehingga bisa jalan di Podman, containerd, dan Kubernetes.
- **OOM Killed (Exit Code 137)** — Container dimatikan paksa oleh Kernel Linux karena pemakaian RAM melebihi batas (`Out Of Memory`).
- **OverlayFS (`overlay2`)** — Storage driver Linux yang menumpuk banyak Image Layer (read-only) + 1 Container Layer (read-write) agar terlihat seperti 1 filesystem tunggal.

### P
- **PID 1** — Proses utama (pertama) di dalam container. Jika PID 1 berhenti atau crash, **container langsung ikut berhenti**.
- **Port Mapping / Publishing (`-p HOST:CONTAINER`)** — Meneruskan lalu lintas jaringan dari port di laptop/server ke port di dalam container. Analogi: *Resepsionis hotel mengarahkan tamu ke nomor kamar*.
- **Profile (`profiles` di Compose)** — Menandai service opsional (misal `phpmyadmin`, `vite`, `mailpit`) agar hanya menyala saat dipanggil dengan `--profile`.

### R
- **Registry** — Layanan penyimpanan & distribusi Docker Image (contoh: Docker Hub `docker.io`, GitHub Container Registry `ghcr.io`).
- **Reverse Proxy** — Server di pintu depan (Nginx, Caddy, Traefik) yang menerima semua request dari luar (port 80/443) lalu meneruskannya ke container backend yang tepat.

### S
- **Secrets (Docker Secrets)** — Cara aman mengirim password/key ke container sebagai file sementara di `/run/secrets/...` (dipakai lewat env `*_FILE` seperti `POSTGRES_PASSWORD_FILE`), bukan teks biasa di environment variable.
- **SIGTERM (15) vs SIGKILL (9)** — `SIGTERM` adalah permintaan berhenti halus (`docker stop`); `SIGKILL` adalah pemutusan paksa seketika (`docker kill`).

### T
- **Tag** — Label versi di belakang nama image (`postgres:17-alpine`). Selalu pin versi spesifik, hindari `:latest` di proyek nyata.
- **tmpfs Mount** — Penyimpanan sementara yang hanya hidup di **RAM** (tidak pernah ditulis ke disk) dan langsung lenyap saat container berhenti.

### V
- **Volume** — Mekanisme penyimpanan data persisten yang hidup di host, di luar siklus hidup container. → [Modul 05](01-basic/materi/05-volume-network-debug.md)
- **Vulnerability Scanning** — Memindai image untuk menemukan celah keamanan (CVE) pada paket OS atau library menggunakan alat seperti **Trivy** atau **Docker Scout**.
