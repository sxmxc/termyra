---
title: Networking and TLS
slug: networking
---

## Remote deployment

| Deployment | Address players use | What the host publishes |
| --- | --- | --- |
| Local | Default `https://localhost:8443` | Loopback only |
| LAN | Resolvable private HTTPS name and port | The intended LAN interface, with the verified gateway root trusted by clients |
| Direct public | Public HTTPS domain | Reachable gateway ports with public certificate issuance |
| Existing proxy | The outer proxy’s HTTPS origin | A gateway port reachable only by the proxy |

`PUBLIC_ORIGIN` is the address players see. `GATEWAY_BIND` is a local interface. A service name on a Docker network belongs to neither field.

For remote players use a resolvable public hostname and matching certificate. Keep GATEWAY_BIND separate from PUBLIC_ORIGIN. Use the operator email as TLS_ISSUER for bundled public ACME. Use authenticated STARTTLS for real email delivery. Test the public route from a client network with no private DNS or private trust. Use `just realm create frosthold normal_v1` to add a realm on the provisioner's engine. If a private CA issued the public endpoint’s certificate, supply its verified certificate to Node through NODE_EXTRA_CA_CERTS.

## One upstream behind a public proxy

Route the full site through bundled Caddy. Keep the existing project name, credentials, SMTP settings, CA pin and realm identities. The public certificate belongs to the outer proxy. In this example the proxy reaches Caddy at 172.30.0.22 on port 8443. Set GATEWAY_TRUSTED_PROXIES to the verified immediate peer, keeping the existing value when already configured.

```dotenv
PUBLIC_ORIGIN=https://termyra.voidmoose.net
HTTPS_PORT=443
GATEWAY_BIND=172.30.0.22
GATEWAY_HTTPS_PORT=8443
HTTP_PORT=off
TLS_ISSUER=internal
# Keep GATEWAY_TRUSTED_PROXIES set to the actual upstream peer seen by Caddy.
```

### Check the forwarding path

Remove duplicate assignments. HTTPS_PORT is the existing public port and in-container listener. Setup derives it when absent and rejects conflicts. GATEWAY_HTTPS_PORT overrides only the host publication. Require Host and TLS SNI termyra.voidmoose.net, certificate verification against the gateway root and a preserved Origin. Forward the entire site including /api/v1/ and WebSocket upgrades at /realms/SLUG/ws. Use the external HTTPS origin for accounts, links and browser access. Use wss://termyra.voidmoose.net/realms/normal/ws for a normal realm with the default route. Never expose the private service listeners.

### Establish proxy trust

Restrict the published port to the proxy in the host network firewall including Docker forwarding rules. Determine the actual source by correlating a controlled connection from the proxy with TCP peer metadata on the Gateway container network interface. Compare a direct test from another host. If NAT makes the peers indistinguishable, correct the routing or isolate ingress before enabling trust. Never trust a whole bridge or LAN to compensate. Default trust is empty. The outer proxy must replace untrusted forwarding data or append the observed source. Caddy uses [strict right-to-left parsing](https://caddyserver.com/docs/caddyfile/options#trusted-proxies-strict) and replaces the account forwarding header with a single resolved address. Accounts accepts the single address for public writes only from the Gateway service address on the private Docker network. Missing, duplicate and malformed addresses fail closed. Keep control of this bridge and its DNS limited to the operator. Native development trusts the local host.

### Verify both certificate chains

With internal TLS, Caddy issues and renews a leaf for the public hostname. Its local issuer lives in the persistent ca volume under /data/caddy/pki/authorities/local. Run `just ca` after startup to export only root.crt to .runtime/gateway-root.crt. Compare its fingerprint with the upstream trust copy. Ordinary restarts and leaf renewal preserve the root. Back up the whole volume securely, preserve the Compose project name and plan a coordinated trust update for CA rotation. The independent service PKI in .runtime/pki verifies Caddy's private HTTPS connections. Its trust/ca.crt cannot verify the gateway. Native clients connecting through the public certificate use platform trust. Local route verification can connect directly to the private publication using public SNI, Host and Origin and the internal gateway root.

### Test from outside

1. Verify the private leaf name, chain and renewal, the expected LAN publication and absence of public HTTP on the host.
2. From an independent client check HTTPS without a port, title and assets, registration links, cookie persistence, login, realm selection, WSS upgrade, reconnect and native play.
3. Check for internal names in redirects, CSP and the realm directory.
4. Confirm forwarding from distinct clients and rejection of spoofed sources in an isolated rehearsal. Local status alone cannot verify the public route.

## Private service routing

Caddy verifies Accounts, web and realm service certificates against the private trust bundle. Keep the service listeners private. Only public account API paths, static assets and validated realm WebSocket routes belong on the gateway.

### Connect a remote realm

1. Deploy the same realm image on its own network. Use its generated compose.json as a settings inventory.
2. Transfer only that service's selected identity, realm.json, password and public internal trust bundle over a protected channel.
3. Supply the remote database and account HTTPS addresses, require matching server names, and publish the private realm-SLUG DNS record for the proxy. Use private DNS aliases matching the provisioned SANs.

> **Private infrastructure.** Keep the provisioner, signing keys and Docker socket away from the public proxy.

Across hosts, use the operator's deployment system for placement and replacement. Local Compose lifecycle commands manage one Docker engine.

## Connecting players

Distribute the public HTTPS origin. For private ingress export the Caddy root with `just ca` and confirm its SHA-256 fingerprint with the player over a separate trusted channel. Never distribute issuer keys or the [private service CA](/termyra/certificates/).
