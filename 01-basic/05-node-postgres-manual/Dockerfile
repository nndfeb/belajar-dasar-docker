FROM node:24-alpine

WORKDIR /app

# Salin daftar dependency dulu agar layer npm install ter-cache
COPY package*.json ./
RUN npm install

# Baru salin kode aplikasi
COPY src ./src

ENV PORT=3000
EXPOSE 3000

CMD ["node", "src/index.js"]
