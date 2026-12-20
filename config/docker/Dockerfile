FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS rust
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/accounts apps/accounts
COPY apps/server apps/server
COPY apps/client apps/client
COPY apps/build_info.rs apps/build_info.rs
COPY migrations migrations
ARG TERMYRA_REVISION=unknown
ARG TERMYRA_TAGS
ARG TERMYRA_SERVER_BUILD
ARG TERMYRA_ACCOUNTS_BUILD
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    cargo build --locked --release -p termyra-server -p termyra-accounts && \
    cp target/release/termyra-server target/release/termyra-accounts /usr/local/bin/

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS base
WORKDIR /srv
# Reqwest initializes platform trust even for the local TLS readiness probe.
COPY --from=rust /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
USER 65534:65534
STOPSIGNAL SIGINT
COPY LICENSE LICENSING.md LICENSE-CC-BY-SA-4.0.txt /usr/share/doc/termyra/
FROM base AS accounts
ARG TERMYRA_REVISION=unknown
ARG TERMYRA_ACCOUNTS_BUILD=unknown
LABEL org.opencontainers.image.title="termyra-accounts" \
      org.opencontainers.image.version="$TERMYRA_ACCOUNTS_BUILD" \
      org.opencontainers.image.revision="$TERMYRA_REVISION"
COPY --from=rust /usr/local/bin/termyra-accounts /usr/local/bin/
ENTRYPOINT ["termyra-accounts"]
FROM base AS realm
ARG TERMYRA_REVISION=unknown
ARG TERMYRA_SERVER_BUILD=unknown
LABEL org.opencontainers.image.title="termyra-server" \
      org.opencontainers.image.version="$TERMYRA_SERVER_BUILD" \
      org.opencontainers.image.revision="$TERMYRA_REVISION"
COPY content content
COPY --from=rust /usr/local/bin/termyra-server /usr/local/bin/
ENTRYPOINT ["termyra-server"]
