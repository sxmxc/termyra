# Diagnostic v1

## Getting started with diagnostic connections

Run `just verify e2e` with the [Linux test prerequisites](checks.md). The [lifecycle harness](../../tests/e2e/system/lifecycle.py) starts the v1 terminal and static WASM clients on disposable loopback ports. It checks negotiation, malformed replies, cancellation, keyboard focus, restoration, server shutdown and failure isolation. A test-only loopback proxy verifies each realm's private TLS certificate. The application listeners always use TLS.

The v1 hello grants no account or character access. Keep credentials out of diagnostic sessions. The ordinary supported entry points are `just cli` and your configured HTTPS origin. For operator checks use `just realm status normal`, `just realm logs normal` and `just pki verify realm-normal`. See the [command reference](../../scripts/README.md).

The browser handshake is available on an explicit HTTP loopback test page such as `http://127.0.0.1:8091/#probe=127.0.0.1:8080` served from apps/web/dist. Use only an uncredentialed diagnostic listener. The HTTPS application always uses the normal account and realm flow.
