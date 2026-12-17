// Start one isolated service with only its own local credentials.
import { parseEnv } from "node:util";
import { readFileSync } from "node:fs";
import { run } from "./run.mjs";

const name = process.argv[2];
if (!["normal", "hardcore", "accounts"].includes(name))
  throw new Error("Choose accounts, normal or hardcore");
const env = process.env;
for (const key of Object.keys(env))
  if (/^(SMTP_|POSTGRES_|ACCOUNT_DATABASE_URL$|DATABASE_URL$)/.test(key)) delete env[key];
const config = parseEnv(readFileSync(".env." + name, "utf8"));
const origin = "https://" + (env.PUBLIC_HOST ?? "localhost:8443");
if (name === "accounts") {
  Object.assign(env, {
    ACCOUNT_DATABASE_URL: config.ACCOUNT_DATABASE_URL,
    ACCOUNT_ORIGIN: origin,
    SMTP_MODE: "local", SMTP_HOST: "127.0.0.1", SMTP_PORT: "1025",
    SMTP_FROM: "game@example.test",
  });
  run("cargo", "run", "--locked", "-p", "account-service");
} else {
  env.DATABASE_URL = config.DATABASE_URL;
  env.REALM_CONFIG = "config/realms/" + name + ".json";
  env.ALLOWED_ORIGINS = origin;
  env.LISTEN_ADDR = name === "normal" ? env.NORMAL_LISTEN ?? "127.0.0.1:8080" :
    env.HARDCORE_LISTEN ?? "127.0.0.1:8081";
  run("cargo", "run", "--locked", "-p", "server");
}
