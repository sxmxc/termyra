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
# Only explicitly passed realm URLs contribute to the browser allowlist.
REALM_CONNECT_SOURCES=
for key in $(env | sed -n 's/^\([A-Z][A-Z0-9_]*_PUBLIC_URL\)=.*/\1/p'); do
    endpoint=$(printenv "$key")
    host=${endpoint#wss://}
    host=${host%%/*}
    case "$host" in
        ""|*[!a-z0-9.:-]*|*:*:*) echo "Invalid WSS origin in $key" >&2; exit 1 ;;
    esac
    case "$endpoint" in
        wss://*/*) REALM_CONNECT_SOURCES="$REALM_CONNECT_SOURCES wss://$host" ;;
        *) echo "Expected a WSS URL with path in $key" >&2; exit 1 ;;
    esac
done
export REALM_CONNECT_SOURCES
exec caddy run --config /etc/caddy/Caddyfile
