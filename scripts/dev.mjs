import { gateway } from "./lib/environment.mjs";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { bindings, readRealm, realmPath, runtimeEnv } from "./lib/runtime.mjs";
import { listener, nativeEdge } from "./lib/native.mjs";
import { register } from "./lib/realm.mjs";
const records =
  !["cli", "ca", "--help", undefined].includes(process.argv[2]) &&
  existsSync(".runtime/realms")
    ? bindings()
    : [];
const services = records.length
  ? ["accounts", ...records.map((r) => r.slug)]
  : initial;
runtimeEnv();
// Launch one native service or the terminal with only the selected credentials.
import { execFileSync } from "node:child_process";
import { X509Certificate } from "node:crypto";
import { mkdirSync, lstatSync, readFileSync, writeFileSync } from "node:fs";
import {
  cleanEnvironment,
  databaseUrl,
  config,
  services as initial,
} from "./lib/config.mjs";
import { run } from "./lib/run.mjs";

const realmOnly = process.argv[2] === "--realm";
const name = realmOnly ? process.argv[3] : (process.argv[2] ?? "cli");
const env = process.env;
const args = process.argv.slice(realmOnly ? 4 : 3);
const usage = `Usage: node scripts/dev.mjs [cli [--server HTTPS] [--ca PEM] [--save-server] | ca | accounts | ${services.slice(1).join(" | ")} | proxy | web | migrate | --realm SERVICE]
Run one foreground process from the root. Default cli uses .env and copies the public Compose CA to .runtime/caddy-root.crt unless ACCOUNT_ORIGIN or explicit options select a server.
Set TERMYRA_CREDENTIAL_STORE to auto, system, file (Linux with consent) or disabled for native login. TERMYRA_REDUCED_MOTION=1 skips combat highlights.
ca copies only that public certificate. Rust services require setup and migrate on startup. Append migrate to a service for migration only.
proxy runs Caddy 2.11 with PUBLIC_ORIGIN, EDGE_BIND and configured upstreams. web runs private static HTTPS on WEB_UPSTREAM (127.0.0.1:8091).
Requires Node 24+, Cargo for native programs, Docker for ca, node scripts/web.mjs setup for web.
Example: node scripts/dev.mjs normal migrate`;
if (
  realmOnly &&
  (!services.includes(name) || name === "accounts") &&
  name !== "--help"
)
  throw Error(usage);
if (
  (name === "--help" && !args.length) ||
  (["cli", "ca", "proxy", "web", "migrate", ...services].includes(name) &&
    args.length === 1 &&
    args[0] === "--help")
) {
  console.log(usage);
  process.exit(0);
}
if (name === "cli") {
  const seen = new Set();
  for (let i = 0; i < args.length; i++) {
    const flag = args[i];
    if (!["--server", "--ca", "--save-server"].includes(flag) || seen.has(flag))
      throw Error(usage);
    seen.add(flag);
    if (flag !== "--save-server" && (!args[++i] || args[i].startsWith("-")))
      throw Error(usage);
  }
  if (args.length && !seen.has("--server") && !env.ACCOUNT_ORIGIN)
    throw Error(usage);
} else if (
  args.length &&
  !(args.length === 1 && args[0] === "migrate" && services.includes(name))
)
  throw Error(usage);
if (name === "migrate") {
  for (const service of services)
    run(process.execPath, "scripts/dev.mjs", service, "migrate");
  process.exit(0);
}
if (name === "web" || name === "proxy") {
  const settings = config();
  cleanEnvironment();
  const origin = new URL(settings.PUBLIC_ORIGIN);
  const address = env.WEB_UPSTREAM || "127.0.0.1:8091";
  if (
    !/^127\.0\.0\.1:[1-9]\d{0,4}$/.test(address) ||
    Number(address.split(":")[1]) > 65535
  )
    throw Error("Use loopback WEB_UPSTREAM with a valid port");
  if (name === "web") {
    run("node", "scripts/web.mjs", "build");
    run("node", "scripts/lib/static.mjs", address.split(":")[1]);
  } else {
    Object.assign(env, {
      PUBLIC_ORIGIN:
        "https://" + origin.hostname + ":" + gateway(settings).published,
      EDGE_TRUSTED_PROXIES: gateway(settings).proxies,
      EDGE_REDIRECT_POLICY:
        settings.HTTP_PORT === "off" ? "auto_https disable_redirects" : "",
      EDGE_SNI: origin.hostname,
      EDGE_LISTEN: settings.EDGE_BIND,
      EDGE_HTTP_PORT: settings.HTTP_PORT === "off" ? "80" : settings.HTTP_PORT,
      TLS_ISSUER: settings.TLS_ISSUER,
      WEB_UPSTREAM: address,
      ACCOUNT_UPSTREAM:
        env.ACCOUNT_UPSTREAM || env.ACCOUNT_LISTEN || "127.0.0.1:8090",
      REALM_CONNECT_SOURCES: records
        .filter((r) => r.endpoint)
        .map((r) => new URL(r.endpoint).origin)
        .join(" "),
    });
    run("caddy", "run", "--adapter", "caddyfile", "--config", nativeEdge());
  }
  process.exit(0);
}
if (["cli", "ca"].includes(name)) {
  cleanEnvironment();
  const file = ".runtime/caddy-root.crt";
  const local = !args.length && !env.ACCOUNT_ORIGIN;
  if (
    name === "ca" ||
    (local &&
      !env.ACCOUNT_CA &&
      !gateway(config()).indirect &&
      (config().TLS_ISSUER || "internal") === "internal")
  ) {
    mkdirSync(".runtime", { recursive: true, mode: 0o700 });
    if (!lstatSync(".runtime").isDirectory())
      throw Error("Expected a private .runtime directory");
    const pem = execFileSync("docker", [
      "compose",
      "-f",
      "compose.yaml",
      "exec",
      "-T",
      "caddy",
      "cat",
      "/data/caddy/pki/authorities/local/root.crt",
    ]);
    const root = new X509Certificate(pem);
    if (!root.ca || !root.verify(root.publicKey))
      throw Error("Invalid Caddy root");
    // Leave older exports intact for explicit overrides and saved connections.
    const current = lstatSync(file, { throwIfNoEntry: false });
    if (!current)
      writeFileSync(file, root.toString(), { flag: "wx", mode: 0o600 });
    else if (
      !current.isFile() ||
      new X509Certificate(readFileSync(file)).fingerprint256 !==
        root.fingerprint256
    )
      throw Error(
        "Existing Caddy export differs. Check the project and verify the CA before replacing it.",
      );
    console.log("Caddy public root verified at " + file);
    if (local) env.ACCOUNT_CA = file;
  }
  if (name === "cli") {
    if (local) {
      env.ACCOUNT_ORIGIN = config().PUBLIC_ORIGIN || "https://localhost:8443";
      if (config().GAME_ABBR) env.GAME_ABBR ??= config().GAME_ABBR;
      env.GAME_TITLE ??= config().GAME_TITLE || "Termyra";
    }
    run("cargo", "run", "--locked", "-p", "termyra-client", "--", ...args);
  }
} else {
  if (!services.includes(name)) throw new Error(usage);
  const values = config();
  const url = databaseUrl(name, values);
  cleanEnvironment();
  const origin =
    env.PUBLIC_ORIGIN || values.PUBLIC_ORIGIN || "https://localhost:8443";
  env.SERVICE_DNS = name === "accounts" ? name : "realm-" + name;
  env.SERVICE_TLS_DIR = resolve(".runtime/services", env.SERVICE_DNS);
  if (name === "accounts") {
    if (values.GAME_ABBR) env.GAME_ABBR = values.GAME_ABBR;
    if (values.GAME_TITLE) env.GAME_TITLE = values.GAME_TITLE;
    Object.assign(env, {
      ACCOUNT_DATABASE_URL: url,
      PUBLIC_ORIGIN: origin,
      ...(values.SMTP_MODE === "starttls"
        ? {
            SMTP_PORT: "587",
            ...Object.fromEntries(
              Object.entries(values).filter(([k]) => k.startsWith("SMTP_")),
            ),
          }
        : {
            SMTP_MODE: "local",
            SMTP_HOST: "127.0.0.1",
            SMTP_PORT: values.MAIL_SMTP_PORT,
            SMTP_FROM: "game@example.test",
          }),
    });
    run("cargo", "run", "--locked", "-p", "termyra-accounts", "--", ...args);
  } else {
    env.DATABASE_URL = url;
    const r = readRealm(name);
    if (!args.length) register(r);
    if (!env.ACCOUNT_INTERNAL_URL) {
      env.ACCOUNT_CONNECT = env.ACCOUNT_LISTEN || "127.0.0.1:8090";
      env.ACCOUNT_INTERNAL_URL =
        "https://accounts:" + env.ACCOUNT_CONNECT.split(":")[1];
    }
    env.PLAYER_CAPACITY = String(r.capacity);
    env.REALM_CONFIG = realmPath(name) + "/realm.json";
    env.ALLOWED_ORIGINS = origin;
    env.LISTEN_ADDR = listener(name);
    run("cargo", "run", "--locked", "-p", "termyra-server", "--", ...args);
  }
}
