# BUG SENGAJA: ada 3 kesalahan best practice di Dockerfile ini!
# Tugasmu: temukan & perbaiki ketiganya (urutan cache, tag :latest, dan buat .dockerignore).
FROM node:latest
WORKDIR /app
COPY . .
RUN npm install
EXPOSE 3000
CMD node index.js
