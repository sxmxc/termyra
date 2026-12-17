import { spawnSync } from "node:child_process";
import { loadEnvFile } from "node:process";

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
  loadEnvFile(".env");
  const password = process.env.POSTGRES_PASSWORD;
  if (!password) throw new Error("Missing POSTGRES_PASSWORD");
  process.env.DATABASE_URL =
    `postgres://game:${encodeURIComponent(password)}@127.0.0.1:55432/game`;
}
