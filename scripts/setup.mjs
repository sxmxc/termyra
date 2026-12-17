import { randomBytes } from "node:crypto";
import { existsSync, writeFileSync } from "node:fs";
import { config } from "./lib/config.mjs";
import { provision } from "./lib/provision.mjs";
import { run } from "./lib/run.mjs";

if (!existsSync(".env"))
  writeFileSync(".env", "POSTGRES_PASSWORD="+randomBytes(24).toString("hex")+"\n",{flag:"wx",mode:0o600});
if (!config().POSTGRES_PASSWORD) throw new Error("Restore POSTGRES_PASSWORD before starting Compose");
run("docker","compose","up","-d","--wait","db","mailpit");
provision();
if (!process.argv.includes("--database-only")) run("npm","--prefix","apps/web","ci");
