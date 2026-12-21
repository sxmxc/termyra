FROM --platform=$BUILDPLATFORM node:25-bookworm-slim@sha256:81db02c4b671288a03915da9534dbd54f96d0e7c24d80ccc54f5b36b2e684370 AS node
FROM --platform=$BUILDPLATFORM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS chef
WORKDIR /src
RUN cargo install cargo-chef --locked --version 0.1.78

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/accounts apps/accounts
COPY apps/server apps/server
COPY apps/client apps/client
COPY apps/build_info.rs apps/build_info.rs
COPY scripts/web.mjs scripts/
COPY apps/web/public apps/web/public
RUN cargo chef prepare --recipe-path /recipe.json

FROM chef AS rust
RUN rustup target add wasm32-unknown-unknown
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo install wasm-bindgen-cli --locked --version 0.2.130 --root /tools --bin wasm-bindgen
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=planner /recipe.json /
RUN cargo chef cook --locked --profile browser --target wasm32-unknown-unknown -p termyra-client --recipe-path /recipe.json
COPY --from=planner /src/ ./
ARG TERMYRA_REVISION=unknown
ARG TERMYRA_TAGS
ARG TERMYRA_CLIENT_BUILD
RUN WASM_BINDGEN=/tools/bin/wasm-bindgen node scripts/web.mjs build && \
    printf "https://github.com/sxmxc/termyra/tree/%s\n" "$TERMYRA_REVISION" > apps/web/dist/SOURCE.txt

FROM nginx:alpine@sha256:25a0ee122bb000ec1286aa01f6dd34c8e01fb1a2c730e723398c513093cdc2c8
ARG TERMYRA_REVISION=unknown
ARG TERMYRA_CLIENT_BUILD=unknown
LABEL org.opencontainers.image.title="termyra-client" \
      org.opencontainers.image.version="$TERMYRA_CLIENT_BUILD" \
      org.opencontainers.image.revision="$TERMYRA_REVISION"
COPY LICENSE LICENSING.md LICENSE-CC-BY-SA-4.0.txt /srv/web/
COPY apps/web/nginx.conf /etc/nginx/nginx.conf
COPY --from=rust /src/apps/web/dist /srv/web
USER nginx
ENTRYPOINT ["nginx"]
CMD ["-g", "daemon off;"]
