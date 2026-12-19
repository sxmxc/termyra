#!/bin/sh
# IP-literal TLS clients can omit SNI. Select the site's certificate even
# when the connection reaches a different address through Docker NAT.
set -eu
authority=${PUBLIC_ORIGIN#https://}
case "$authority" in
    ""|*[!a-z0-9.:-]*|*:*:*) echo "Expected a canonical HTTPS domain or IPv4 origin" >&2; exit 1 ;;
esac
EDGE_SNI=${authority%%:*}
export EDGE_SNI
expected=https://$EDGE_SNI
if [ "$HTTPS_PORT" != 443 ]; then expected=$expected:$HTTPS_PORT; fi
if [ -z "$EDGE_SNI" ] || [ "$PUBLIC_ORIGIN" != "$expected" ]; then
    echo "PUBLIC_ORIGIN must match HTTPS_PORT and omit the default port" >&2
    exit 1
fi
if [ -n "${EDGE_TRUSTED_PROXIES:-}" ]; then
    case "$EDGE_TRUSTED_PROXIES " in
        *[!0-9a-fA-F:./\ ]*|*/0*) echo "Invalid trusted proxy range" >&2; exit 1 ;;
    esac
    : "${EDGE_INGRESS_KEY:?Run setup for the private gateway credential}"
fi
exec caddy run --config /etc/caddy/Caddyfile
