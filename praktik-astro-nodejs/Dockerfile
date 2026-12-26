# ==============================================================================
# FILE: Dockerfile
# ==============================================================================
# Resep untuk membuat container Node.js 22 (Alpine Linux) yang siap dipakai
# membuat dan menjalankan proyek Astro tanpa perlu install Node.js di laptop!
# ==============================================================================

# 1. Ambil bahan dasar: Image resmi Node.js versi 22 (LTS) berbasis Alpine Linux
#    Image ini sudah berisi: node, npm, dan npx siap pakai.
FROM node:22-alpine

# 2. Terima UID & GID dari compose.yaml (default 1000)
ARG UID=1000
ARG GID=1000

# 3. Install git & shadow (alat untuk mengubah UID/GID user bawaan "node")
#    Image resmi node sudah punya user bernama "node" (UID 1000).
#    Perintah groupmod/usermod memastikan ID user "node" cocok dengan akun laptopmu!
RUN apk add --no-cache git shadow \
    && groupmod -o -g ${GID} node \
    && usermod -o -u ${UID} -g ${GID} node \
    && mkdir -p /app \
    && chown -R node:node /app

# 4. Tetapkan folder kerja utama di dalam container
WORKDIR /app

# 5. Jalankan semua perintah sebagai user biasa "node" (bukan root)
USER node

# 6. Dokumentasi port default dev server Astro (4321)
EXPOSE 4321

# 7. Perintah default (di compose.yaml akan kita atur lebih pintar agar bisa
#    menunggu jika proyek Astro belum diinstall di folder src/)
CMD ["npm", "run", "dev", "--", "--host", "0.0.0.0"]
