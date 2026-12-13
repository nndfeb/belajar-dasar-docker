# 1. Base image: Node.js 24 LTS di atas Alpine Linux (kecil)
FROM node:24-alpine

# 2. Folder kerja di dalam container
WORKDIR /app

# 3. Salin file dependency DULU (agar layer npm install bisa di-cache)
COPY package*.json ./

# 4. Install dependency
RUN npm install

# 5. Baru salin source code
COPY . .

# 6. Nilai default environment variable
ENV PORT=3000

# 7. Dokumentasi port yang dipakai aplikasi
EXPOSE 3000

# 8. Perintah saat container dijalankan
CMD ["node", "src/index.js"]
