import { spawn } from "node:child_process";
import { run } from "./lib/run.mjs";
import {
  isolated,
  localDocker,
  testEnvironment,
} from "../tests/support/isolation.mjs";

const help = `Usage: node scripts/check.mjs [--fast|--unit|--integration [server|accounts [filter]]|--e2e|--review|--gameplay|--social|--deployment|--ci]
Default: static checks, web build/tests and Rust workspace with disposable PostgreSQL and Mailpit.
--fast  formatting and contract drift only (Node 24+, stable Rust)
--unit  static checks, web and service-free Rust packages
--integration  Rust workspace or selected package and optional test name (local Docker Compose)
--e2e  Linux browser and PTY journeys (Docker, Python test dependencies, Chromium, certutil, Caddy)
--review  same with artifacts/review/journey captures
--gameplay  focused character and settlement journey (same prerequisites as --e2e)
--social  paired Termyra checks with three accounts (same prerequisites as --e2e)
--deployment  Linux Compose builds and outage probes (Docker, Python test dependencies, Chromium, certutil)
--ci  default plus e2e and deployment, reuse builds
Unset Docker/Compose and database overrides. Builds write target and apps/web/dist.
Example: node scripts/check.mjs --integration accounts mailpit`;
const [mode, pkg, filter, ...extra] = process.argv.slice(2);
const modes = [
  "--fast",
  "--unit",
  "--integration",
  "--e2e",
  "--review",
  "--social",
  "--gameplay",
  "--deployment",
  "--ci",
];
if (
  (mode === "--help" && pkg === undefined) ||
  (modes.includes(mode) && pkg === "--help" && filter === undefined)
) {
  console.log(help);
  process.exit(0);
}
if (
  (mode !== undefined && !modes.includes(mode)) ||
  (pkg !== undefined &&
    (mode !== "--integration" || !["server", "accounts"].includes(pkg))) ||
  filter?.startsWith("-") ||
  extra.length
)
  throw Error(help);

const full = !mode || mode === "--ci";
const journey = [
  "--e2e",
  "--review",
  "--social",
  "--gameplay",
  "--ci",
].includes(mode);
const deploy = ["--deployment", "--ci"].includes(mode);
const env =
  full || journey || deploy || mode === "--integration"
    ? testEnvironment(process.env)
    : {};
if (full || mode === "--unit" || mode === "--fast") {
  run(
    "node",
    "--test",
    "tests/config.test.mjs",
    "tests/tooling.test.mjs",
    "tests/pki.test.mjs",
  );
  run("node", "scripts/lib/account-types.mjs", "--check");
  run("cargo", "fmt", "--all", "--check");
  run("node", "--check", "apps/web/public/platform.js");
  if (mode === "--fast") process.exit(0);
  run(
    "cargo",
    "test",
    "--locked",
    "-p",
    "cli",
    "--features",
    "preview",
    "preview::tests",
  );
  run(
    "cargo",
    "clippy",
    "--locked",
    "-p",
    "cli",
    "--target",
    "wasm32-unknown-unknown",
    "--lib",
    "--",
    "-D",
    "warnings",
  );
  run(
    "cargo",
    "clippy",
    "--workspace",
    "--all-targets",
    "--locked",
    "--",
    "-D",
    "warnings",
  );
  run("node", "scripts/web.mjs", "build");
  if (!full)
    run(
      "cargo",
      "test",
      "--locked",
      "-p",
      "engine",
      "-p",
      "game-content",
      "-p",
      "protocol",
      "-p",
      "cli",
      "-p",
      "account-service",
    );
}
Object.assign(env, { PYTHONPATH: "tests", PYTHONDONTWRITEBYTECODE: "1" });
if (env.TEST_KEYRING !== "1")
  env.DBUS_SESSION_BUS_ADDRESS = "unix:path=/nonexistent";
if (full || journey) run("cargo", "build", "--workspace", "--locked");
if (journey && !full) run("node", "scripts/web.mjs", "build");
if (full || journey || mode === "--integration") {
  await isolated(env, async (execute) => {
    if (mode === "--ci") {
      const bootstrap = env.DATABASE_URL;
      env.ACCOUNT_DATABASE_URL = env.ACCOUNTS_TEST_URL;
      await execute("target/debug/account-service", "migrate");
      delete env.ACCOUNT_DATABASE_URL;
      for (const name of ["normal", "hardcore", "normal"]) {
        env.DATABASE_URL = env[name.toUpperCase() + "_TEST_URL"];
        env.REALM_CONFIG = "config/realms/" + name + ".json";
        await execute("target/debug/server", "migrate");
      }
      delete env.REALM_CONFIG;
      env.DATABASE_URL = bootstrap;
    }
    if (full || mode === "--integration")
      await execute(
        "cargo",
        "test",
        "--locked",
        ...(pkg ? ["-p", pkg, ...(filter ? [filter] : [])] : ["--workspace"]),
      );
    if (journey) {
      env.SUD_CAPTURE = mode === "--review" ? "1" : "0";
      env.TERMYRA_REVIEW = mode === "--social" ? "1" : "0";
      env.TERMYRA_GAMEPLAY = mode === "--gameplay" ? "1" : "0";
      if (mode !== "--social" && mode !== "--gameplay")
        await execute("python3", "tests/e2e/system/lifecycle.py");
      delete env.DATABASE_URL;
      await execute("python3", "-m", "e2e.system");
    }
  });
}
if (deploy) {
  const clean = testEnvironment(process.env);
  localDocker(clean);
  if (!full) run("cargo", "build", "--locked", "-p", "cli");
  const python = {
    ...clean,
    PYTHONPATH: "tests",
    PYTHONDONTWRITEBYTECODE: "1",
    DBUS_SESSION_BUS_ADDRESS: "unix:path=/nonexistent",
  };
  const child = spawn("python3", ["-m", "e2e.system.deployment"], {
    env: python,
    stdio: "inherit",
  });
  process.once("SIGTERM", () => child.kill("SIGTERM"));
  process.once("SIGINT", () => child.kill("SIGINT"));
  child.once("exit", (code) => {
    process.exitCode = code ?? 1;
  });
}
