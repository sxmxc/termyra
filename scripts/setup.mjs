import { reconcile } from "./lib/environment.mjs";
import { provision } from "./lib/provision.mjs";
import { run } from "./lib/run.mjs";

const flags = process.argv.slice(2);
if (
  flags.some((flag) => !["--database-only", "--base", "--check"].includes(flag))
)
  throw new Error("Use --check, --database-only or --base");
const base = flags.includes("--base"),
  check = flags.includes("--check");
const legacy = reconcile({ base, check });
console.log(
  base
    ? "Base configuration uses authenticated STARTTLS"
    : "Development configuration uses Mailpit",
);
if (!check) {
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
  if (!base && !flags.includes("--database-only"))
    run("npm", "--prefix", "apps/web", "ci");
}
