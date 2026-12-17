import { randomBytes } from "node:crypto";
import { appendFileSync, existsSync, writeFileSync } from "node:fs";
import { config, services, key } from "./lib/config.mjs";
import { provision } from "./lib/provision.mjs";
import { run } from "./lib/run.mjs";

const base = process.argv.includes("--base");
if (!existsSync(".env"))
  writeFileSync(".env", "POSTGRES_PASSWORD="+randomBytes(24).toString("hex")+"\n",{flag:"wx",mode:0o600});
const settings=config();
if (!settings.POSTGRES_PASSWORD) throw new Error("Restore POSTGRES_PASSWORD before starting Compose");
if (!base && !settings.COMPOSE_FILE)
  appendFileSync(".env","\nCOMPOSE_PATH_SEPARATOR=:\nCOMPOSE_FILE=compose.yaml:compose.dev.yaml\n");
if (base && settings.COMPOSE_FILE) throw new Error("Remove development COMPOSE_FILE before base setup");

// Compose interpolates even inactive services. Supply one-use random values only
// for parsing while bootstrapping db. Provision checks existing roles and legacy
// files before saving any application credentials.
const missing = [...services.map(key),"NORMAL_SERVICE_KEY","HARDCORE_SERVICE_KEY"].filter(name=>!(name in settings));
for(const name of missing) process.env[name]=randomBytes(32).toString("hex");
run("docker","compose","up","-d","--wait","db",...(base?[]:["mailpit"]));
for(const name of missing) delete process.env[name];
provision();
if (!base && !process.argv.includes("--database-only")) run("npm","--prefix","apps/web","ci");
