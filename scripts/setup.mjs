import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { run } from "./run.mjs";

try {
  writeFileSync(".env", `POSTGRES_PASSWORD=${randomBytes(24).toString("hex")}\n`, { flag: "wx", mode: 0o600 });
} catch (error) {
  if (error.code !== "EEXIST") throw error;
}
run("docker", "compose", "up", "-d", "--wait");
run("npm", "--prefix", "apps/web", "ci");
