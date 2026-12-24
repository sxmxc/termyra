// Confirm the public WebSocket upgrade over verified TLS, without requesting a
// player ticket or putting any account credentials on the wire.
import { request } from "node:https";
import { createHash, randomBytes } from "node:crypto";
import { execFileSync } from "node:child_process";
import { gateway } from "./environment.mjs";
import { config } from "./config.mjs";

export async function verifyRoute(r) {
  const settings = config();
  const url = new URL(
    r.endpoint ??
      "wss://" +
        new URL(settings.PUBLIC_ORIGIN).host +
        "/realms/" +
        r.slug +
        "/ws",
  );
  let ca;
  if (
    settings.TLS_ISSUER === "internal" &&
    !r.endpoint &&
    !process.env.NODE_EXTRA_CA_CERTS
  ) {
    const compose = ["compose", "-f", "compose.yaml"];
    if (
      execFileSync("docker", [...compose, "ps", "-q", "gateway"], {
        encoding: "utf8",
      }).trim()
    )
      ca = execFileSync("docker", [
        ...compose,
        "exec",
        "-T",
        "gateway",
        "cat",
        "/data/caddy/pki/authorities/local/root.crt",
      ]);
  }
  const key = randomBytes(16).toString("base64");
  const accept = createHash("sha1")
    .update(key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11")
    .digest("base64");
  url.protocol = "https:";
  await new Promise((resolve, reject) => {
    const req = request(url, {
      ca,
      agent: false,
      ...(ca && gateway(settings).indirect
        ? {
            hostname:
              settings.GATEWAY_BIND === "0.0.0.0"
                ? "127.0.0.1"
                : settings.GATEWAY_BIND,
            port: gateway(settings).published,
            servername: url.hostname,
          }
        : {}),
      signal: AbortSignal.timeout(10000),
      headers: {
        Host: url.host,
        Origin: settings.PUBLIC_ORIGIN,
        Connection: "Upgrade",
        Upgrade: "websocket",
        "Sec-WebSocket-Version": "13",
        "Sec-WebSocket-Key": key,
      },
    });
    req.on("error", reject);
    req.on("response", (res) => {
      res.resume();
      reject(Error("Realm route rejected upgrade: " + res.statusCode));
    });
    req.on("upgrade", (res, socket) => {
      socket.destroy();
      if (
        res.statusCode === 101 &&
        res.headers["sec-websocket-accept"] === accept
      )
        resolve();
      else reject(Error("Invalid WebSocket response"));
    });
    req.end();
  });
  console.log("Verified WSS route", r.slug);
}
