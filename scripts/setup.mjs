import { bindings, prepare } from "./lib/runtime.mjs";
import { register } from "./lib/realm.mjs";
import { reconcile } from "./lib/environment.mjs";
import { provision } from "./lib/provision.mjs";
import { run } from "./lib/run.mjs";

const flags = process.argv.slice(2);
const usage = `Usage: node scripts/setup.mjs [--base | --database-only] [--check]
Reconcile .env and provision PostgreSQL with Docker Compose (Node 24+).
Default development starts Mailpit, migrates via Cargo and installs web dependencies via rustup and cargo.
--database-only skips migrations and WASM tools. --base provisions only db with external SMTP settings.
--check validates without writes or Docker. Unset COMPOSE_FILE and conflicting exports.
Set EDGE_HTTPS_PORT for an independent host port and HTTP_PORT=off to omit HTTP publication. EDGE_TRUSTED_PROXIES enables a private gateway credential.
Preserves existing secrets and writes protected backups on change.
Example: node scripts/setup.mjs --base --check`;
if (
  flags.includes("--help") &&
  new Set(flags).size === flags.length &&
  flags.length <= 2 &&
  flags.every((f) =>
    ["--help", "--base", "--database-only", "--check"].includes(f),
  )
) {
  console.log(usage);
  process.exit(0);
}
if (
  new Set(flags).size !== flags.length ||
  (flags.includes("--check") && flags.includes("--database-only")) ||
  (flags.includes("--base") && flags.includes("--database-only")) ||
  flags.some((flag) => !["--database-only", "--base", "--check"].includes(flag))
)
  throw new Error(usage);
const base = flags.includes("--base"),
  check = flags.includes("--check");
const legacy = reconcile({ base, check });
console.log(
  base
    ? "Base configuration uses authenticated STARTTLS"
    : "Development configuration uses Mailpit",
);
if (!check) {
  prepare();
  const files = [
    "-f",
    "compose.yaml",
    ...(base ? [] : ["-f", "compose.dev.yaml"]),
  ];
  run(
    "docker",
    "compose",
    ...files,
    "up",
    "-d",
    "--wait",
    "db",
    ...(base ? [] : ["mailpit"]),
  );
  provision(legacy);
  if (!base && !flags.includes("--database-only")) {
    for (const r of bindings()) register(r);
    run("node", "scripts/web.mjs", "setup");
  }
}
