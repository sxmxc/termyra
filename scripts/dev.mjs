// Start one isolated service with only its own local credentials.
import {cleanEnvironment, databaseUrl} from "./lib/config.mjs";
import { database,run } from "./lib/run.mjs";

const name = process.argv[2] ?? "cli";
if(name==="diagnostic"){const override=process.env.DATABASE_URL;cleanEnvironment();if(override)process.env.DATABASE_URL=override;database();run("cargo","run","--locked","-p","server","--",...process.argv.slice(3));process.exit(0);}
if(name==="cli"){
 cleanEnvironment();
 process.env.ACCOUNT_ORIGIN??="https://localhost:8443";
 process.env.ACCOUNT_CA??="target/pki/caddy/pki/authorities/local/root.crt";
 run("cargo","run","--locked","-p","cli");process.exit(0);
}
if (!["normal", "hardcore", "accounts"].includes(name))
  throw new Error("Choose accounts, normal or hardcore");
const env = process.env;
const url=databaseUrl(name);
cleanEnvironment();
const origin = "https://" + (env.PUBLIC_HOST ?? "localhost:8443");
if (name === "accounts") {
  Object.assign(env, {
    ACCOUNT_DATABASE_URL: url,
    ACCOUNT_ORIGIN: origin,
    SMTP_MODE: "local", SMTP_HOST: "127.0.0.1", SMTP_PORT: "1025",
    SMTP_FROM: "game@example.test",
  });
  run("cargo", "run", "--locked", "-p", "account-service");
} else {
  env.DATABASE_URL = url;
  env.REALM_CONFIG = "config/realms/" + name + ".json";
  env.ALLOWED_ORIGINS = origin;
  env.LISTEN_ADDR = name === "normal" ? env.NORMAL_LISTEN ?? "127.0.0.1:8080" :
    env.HARDCORE_LISTEN ?? "127.0.0.1:8081";
  run("cargo", "run", "--locked", "-p", "server","--",...process.argv.slice(3));
}
