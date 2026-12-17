// Launch one native service or the terminal with only the selected credentials.
import { mkdirSync } from "node:fs";
import {
  cleanEnvironment,
  databaseUrl,
  config,
  realms,
  services,
  serviceKey,
} from "./lib/config.mjs";
import { database, run } from "./lib/run.mjs";

const realmOnly = process.argv[2] === "--realm";
const name = realmOnly ? process.argv[3] : (process.argv[2] ?? "cli");
const env = process.env;
const args = process.argv.slice(realmOnly ? 4 : 3);
const usage = `Usage: node scripts/dev.mjs [cli [--server HTTPS] [--ca PEM] [--save-server] | ca | accounts | ${services.slice(1).join(" | ")} | diagnostic | proxy | web | migrate | --realm SERVICE]
Run one foreground process from the root. Default cli uses .env and copies the public Compose CA to target/development-root.crt unless ACCOUNT_ORIGIN or explicit options select a server.
ca copies only that public certificate. Rust services require setup and migrate on startup. Append migrate to a service for migration only.
diagnostic uses DATABASE_URL or the bootstrap DB and grants no access.
proxy runs Caddy 2.11 with PUBLIC_ORIGIN, EDGE_BIND and configured upstreams. web runs private Vite on WEB_UPSTREAM (127.0.0.1:8091).
Requires Node 24+, Cargo for native programs, Docker for ca, npm ci for web.
Example: node scripts/dev.mjs normal migrate`;
if (realmOnly && !realms.some((r) => r.service === name) && name !== "--help")
  throw Error(usage);
if (
  (name === "--help" && !args.length) ||
  (["cli", "ca", "proxy", "web", "diagnostic", "migrate", ...services].includes(
    name,
  ) &&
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
  !(
    args.length === 1 &&
    args[0] === "migrate" &&
    [...services, "diagnostic"].includes(name)
  )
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
    env.__VITE_ADDITIONAL_SERVER_ALLOWED_HOSTS = origin.hostname;
    run(
      "node",
      "apps/web/node_modules/vite/bin/vite.js",
      "apps/web",
      "--host",
      "127.0.0.1",
      "--strictPort",
      "--port",
      address.split(":")[1],
    );
  } else {
    Object.assign(env, {
      PUBLIC_ORIGIN: origin.origin,
      EDGE_SNI: origin.hostname,
      EDGE_LISTEN: settings.EDGE_BIND,
      EDGE_HTTP_PORT: settings.HTTP_PORT,
      TLS_ISSUER: settings.TLS_ISSUER,
      WEB_UPSTREAM: address,
      ACCOUNT_UPSTREAM:
        env.ACCOUNT_UPSTREAM || env.ACCOUNT_LISTEN || "127.0.0.1:8090",
      REALM_CONNECT_SOURCES: realms
        .map(({ service }) => settings[service.toUpperCase() + "_PUBLIC_URL"])
        .filter(Boolean)
        .map((url) => new URL(url).origin)
        .join(" "),
    });
    for (const [i, { service }] of realms.entries()) {
      const prefix = service.toUpperCase();
      env[prefix + "_UPSTREAM"] ??=
        env[prefix + "_LISTEN"] || "127.0.0.1:" + (8080 + i);
    }
    run("caddy", "run", "--config", "Caddyfile");
  }
  process.exit(0);
}
if (name === "diagnostic") {
  const override = env.DATABASE_URL;
  cleanEnvironment();
  if (override) env.DATABASE_URL = override;
  database();
  run("cargo", "run", "--locked", "-p", "server", "--", ...args);
} else if (["cli", "ca"].includes(name)) {
  cleanEnvironment();
  const file = "target/development-root.crt";
  const local = !args.length && !env.ACCOUNT_ORIGIN;
  if (
    name === "ca" ||
    (local &&
      !env.ACCOUNT_CA &&
      (config().TLS_ISSUER || "internal") === "internal")
  ) {
    mkdirSync("target", { recursive: true });
    run(
      "docker",
      "compose",
      "-f",
      "compose.yaml",
      "-f",
      "compose.dev.yaml",
      "cp",
      "caddy:/data/caddy/pki/authorities/local/root.crt",
      file,
    );
    console.log("Development CA copied to " + file);
    if (local) env.ACCOUNT_CA = file;
  }
  if (name === "cli") {
    if (local) {
      env.ACCOUNT_ORIGIN = config().PUBLIC_ORIGIN || "https://localhost:8443";
      if (config().GAME_ABBR) env.GAME_ABBR ??= config().GAME_ABBR;
      env.GAME_TITLE ??= config().GAME_TITLE || "Adventurer's Gate";
    }
    run("cargo", "run", "--locked", "-p", "cli", "--", ...args);
  }
} else {
  if (!services.includes(name)) throw new Error(usage);
  const values = config();
  const url = databaseUrl(name, values);
  cleanEnvironment();
  const origin =
    env.PUBLIC_ORIGIN || values.PUBLIC_ORIGIN || "https://localhost:8443";
  const listener = (service, index) =>
    env[service.toUpperCase() + "_LISTEN"] || "127.0.0.1:" + (8080 + index);
  if (name === "accounts") {
    if (values.GAME_ABBR) env.GAME_ABBR = values.GAME_ABBR;
    if (values.GAME_TITLE) env.GAME_TITLE = values.GAME_TITLE;
    for (const [index, { service }] of realms.entries()) {
      const prefix = service.toUpperCase();
      env[prefix + "_INTERNAL_URL"] ??= "http://" + listener(service, index);
      env[serviceKey(service)] = values[serviceKey(service)];
      if (values[prefix + "_PUBLIC_URL"])
        env[prefix + "_PUBLIC_URL"] = values[prefix + "_PUBLIC_URL"];
    }
    Object.assign(env, {
      ACCOUNT_DATABASE_URL: url,
      PUBLIC_ORIGIN: origin,
      SMTP_MODE: "local",
      SMTP_HOST: "127.0.0.1",
      SMTP_PORT: values.MAIL_SMTP_PORT,
      SMTP_FROM: "game@example.test",
    });
    run("cargo", "run", "--locked", "-p", "account-service", "--", ...args);
  } else {
    env.DATABASE_URL = url;
    env.ACCOUNT_INTERNAL_URL ??=
      "http://" + (env.ACCOUNT_LISTEN || "127.0.0.1:8090");
    env.REALM_SERVICE_KEY = values[name.toUpperCase() + "_SERVICE_KEY"];
    env.REALM_CONFIG = "config/realms/" + name + ".json";
    env.ALLOWED_ORIGINS = origin;
    env.LISTEN_ADDR = listener(
      name,
      realms.findIndex((r) => r.service === name),
    );
    run("cargo", "run", "--locked", "-p", "server", "--", ...args);
  }
}
