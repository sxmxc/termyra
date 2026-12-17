#!/bin/sh
# Copy only PostgreSQL's own key into its private runtime filesystem.
set -eu
install -o postgres -g postgres -m 0600 /identity/tls.key /run/db-tls/server.key
install -o postgres -g postgres -m 0644 /identity/tls.crt /run/db-tls/server.crt
exec docker-entrypoint.sh postgres \
  -c ssl=on -c ssl_min_protocol_version=TLSv1.2 \
  -c ssl_key_file=/run/db-tls/server.key -c ssl_cert_file=/run/db-tls/server.crt \
  -c hba_file=/etc/postgresql/realm-hba.conf
