# ==============================================================================
# FILE: docker/frontend/Dockerfile (Container Node.js 22 untuk Frontend Astro)
# ==============================================================================
FROM node:22-alpine

ARG UID=1000
ARG GID=1000

RUN apk add --no-cache git shadow \
    && groupmod -o -g ${GID} node \
    && usermod -o -u ${UID} -g ${GID} node \
    && mkdir -p /app \
    && chown -R node:node /app

WORKDIR /app
USER node

EXPOSE 4321
CMD ["npm", "run", "dev", "--", "--host", "0.0.0.0", "--port", "4321"]
