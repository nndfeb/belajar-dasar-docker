# syntax=docker/dockerfile:1
# ===== Production Dockerfile: Node.js =====
ARG NODE_VERSION=24

# ---- Stage 1: install dependency production saja ----
FROM node:${NODE_VERSION}-alpine AS deps
WORKDIR /app
COPY package.json package-lock.json ./
# Cache mount: folder cache npm dipakai ulang antar build (lebih cepat)
RUN --mount=type=cache,target=/root/.npm \
    npm ci --omit=dev

# ---- Stage 2: runtime minimal ----
FROM node:${NODE_VERSION}-alpine AS runtime
ENV NODE_ENV=production
WORKDIR /app

# Salin hanya yang dibutuhkan, dimiliki user non-root "node" (bawaan image)
COPY --from=deps --chown=node:node /app/node_modules ./node_modules
COPY --chown=node:node package.json ./
COPY --chown=node:node src ./src

# Jangan jalankan sebagai root!
USER node

EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
  CMD wget -qO- http://127.0.0.1:3000/health || exit 1

# Jalankan node langsung (bukan "npm start") agar SIGTERM diterima aplikasi
CMD ["node", "src/index.js"]
