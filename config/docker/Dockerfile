FROM node:24-bookworm-slim@sha256:115c0283a4266dd3efe6c0cd3841738842d8fd66fb8b4fd2eebbaee2ff7d27b8 AS web
WORKDIR /src/apps/web
COPY apps/web/package*.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY apps/web ./
RUN npm run build

FROM caddy:2.11@sha256:ba5419d52b77fc3e52d78418342ed27f009d9d36dbae790d12a5dfbbde1b4ab7 AS edge
WORKDIR /srv
COPY Caddyfile /etc/caddy/Caddyfile
COPY config/docker/edge.sh /usr/local/bin/edge.sh
CMD ["sh", "/usr/local/bin/edge.sh"]
COPY --from=web /src/apps/web/dist apps/web/dist

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS rust
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps apps
COPY migrations migrations
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    cargo build --locked --release -p server -p account-service && \
    cp target/release/server target/release/account-service /usr/local/bin/

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS base
WORKDIR /srv
USER 65534:65534
STOPSIGNAL SIGINT
FROM base AS accounts
COPY config/directory.json config/directory.json
COPY config/realms config/realms
COPY --from=rust /usr/local/bin/account-service /usr/local/bin/
ENTRYPOINT ["account-service"]
FROM base AS realm
COPY content/creation-v1.json content/creation-v1.json
COPY config/realms config/realms
COPY --from=rust /usr/local/bin/server /usr/local/bin/
ENTRYPOINT ["server"]
