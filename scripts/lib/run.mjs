import { spawnSync } from "node:child_process";
import { config } from "./config.mjs";

export function run(command, ...args) {
  const result = spawnSync(command, args, {
    stdio: "inherit",
    shell: process.platform === "win32" && command === "npm",
  });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

export function database() {
  if (process.env.DATABASE_URL) return;
  const password = config().POSTGRES_PASSWORD;
  if (!password) throw new Error("Missing POSTGRES_PASSWORD");
  process.env.DATABASE_URL =
    `postgres://game:${encodeURIComponent(password)}@127.0.0.1:${config().DB_PORT || 55432}/game`;
}
