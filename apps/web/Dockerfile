FROM node:24-bookworm-slim@sha256:115c0283a4266dd3efe6c0cd3841738842d8fd66fb8b4fd2eebbaee2ff7d27b8 AS web
WORKDIR /src/apps/web
COPY apps/web/package*.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY apps/web ./
RUN npm run build

FROM nginx:alpine@sha256:25a0ee122bb000ec1286aa01f6dd34c8e01fb1a2c730e723398c513093cdc2c8
COPY apps/web/nginx.conf /etc/nginx/nginx.conf
COPY --from=web /src/apps/web/dist /srv/web
USER nginx
ENTRYPOINT ["nginx"]
CMD ["-g", "daemon off;"]
