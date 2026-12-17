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

const name = process.argv[2] ?? "cli";
const env = process.env;
if (name === "diagnostic") {
  const override = env.DATABASE_URL;
  cleanEnvironment();
  if (override) env.DATABASE_URL = override;
  database();
  run(
    "cargo",
    "run",
    "--locked",
    "-p",
    "server",
    "--",
    ...process.argv.slice(3),
  );
} else if (["cli", "ca"].includes(name)) {
  cleanEnvironment();
  const file = "target/development-root.crt";
  const args = process.argv.slice(3);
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
  if (!services.includes(name))
    throw new Error("Choose cli, ca, accounts, normal, hardcore or diagnostic");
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
    run(
      "cargo",
      "run",
      "--locked",
      "-p",
      "account-service",
      "--",
      ...process.argv.slice(3),
    );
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
    run(
      "cargo",
      "run",
      "--locked",
      "-p",
      "server",
      "--",
      ...process.argv.slice(3),
    );
  }
}
