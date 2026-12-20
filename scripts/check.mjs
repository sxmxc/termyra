import { spawn } from "node:child_process";
import { run } from "./lib/run.mjs";
import {
  isolated,
  localDocker,
  testEnvironment,
} from "../tests/support/isolation.mjs";

const help = `Usage: node scripts/check.mjs [MODE [package [filter]]]
--fast  formatting, links, recipe references, syntax and generated contracts
--unit [engine|content|protocol|cli|accounts|transport [filter]]  service-free Rust including CLI previews and termyra-accounts
--tools  Node tooling, configuration and PKI tests
--lint  workspace and WASM Clippy
--wasm  platform syntax and WASM Clippy only
--integration [server|accounts [filter]]  disposable PostgreSQL and Mailpit
--gameplay | --characters | --auth | --social  focused real client or service journeys
--e2e  authenticated system journey including character lifecycle and gameplay
--review  system journey with captures under artifacts/review/journey
--deployment  Compose builds and outage probes
Default: static, tooling, lint, browser packaging and isolated Rust workspace.
--ci  default plus system, three-account social and deployment
Real clients need Docker, Python test dependencies, Chromium, Caddy and certutil on Linux.
Unset Docker/Compose and database overrides for isolated runs.`;
const [mode, pkg, filter, ...extra] = process.argv.slice(2);
const packages = new Map(
  Object.entries({
    engine: "termyra-engine",
    content: "termyra-content",
    cli: "termyra-client",
    protocol: "termyra-protocol",
    accounts: "termyra-accounts",
    transport: "termyra-transport",
  }),
);
const focused = ["--social", "--gameplay", "--characters", "--auth"];
const modes = [
  "--fast",
  "--unit",
  "--tools",
  "--wasm",
  "--lint",
  "--integration",
  "--e2e",
  "--review",
  ...focused,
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
    !(mode === "--unit" && packages.has(pkg)) &&
    !(mode === "--integration" && ["server", "accounts"].includes(pkg))) ||
  (filter !== undefined && !/^[a-zA-Z0-9_][a-zA-Z0-9_:.-]*$/.test(filter)) ||
  extra.length
)
  throw Error(help);

const full = !mode || mode === "--ci";
const journey = ["--e2e", "--review", ...focused, "--ci"].includes(mode);
const deploy = ["--deployment", "--ci"].includes(mode);
const env =
  full || journey || deploy || mode === "--integration"
    ? testEnvironment(process.env)
    : {};
if (full || mode === "--fast") {
  run("node", "--test", "tests/static.test.mjs");
  run("node", "scripts/lib/account-types.mjs", "--check");
  run("cargo", "fmt", "--all", "--check");
}
if (full || mode === "--fast" || mode === "--wasm")
  run("node", "--check", "apps/web/public/platform.js");
if (full || mode === "--tools")
  run(
    "node",
    "--test",
    "tests/config.test.mjs",
    "tests/tooling.test.mjs",
    "tests/release.test.mjs",
    "tests/pki.test.mjs",
  );
if (mode === "--unit") {
  const selected = pkg ? [packages.get(pkg)] : [...packages.values()];
  run(
    "cargo",
    "test",
    "--locked",
    ...selected.flatMap((name) => ["-p", name]),
    ...(selected.includes("termyra-client") ? ["--features", "termyra-client/preview"] : []),
    ...(filter ? [filter] : []),
    "--", "--skip", "canonical_identity", "--skip", "mailpit_accepts_both_purposes",
  );
}
if (full || mode === "--wasm" || mode === "--lint")
  run(
    "cargo",
    "clippy",
    "--locked",
    "-p",
    "termyra-client",
    "--target",
    "wasm32-unknown-unknown",
    "--lib",
    "--",
    "-D",
    "warnings",
  );
if (full || mode === "--lint")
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
if (full) run("node", "scripts/web.mjs", "build");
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
      await execute("target/debug/termyra-accounts", "migrate");
      delete env.ACCOUNT_DATABASE_URL;
      for (const name of ["normal", "hardcore", "normal"]) {
        env.DATABASE_URL = env[name.toUpperCase() + "_TEST_URL"];
        env.REALM_CONFIG = "config/realms/" + name + ".json";
        await execute("target/debug/termyra-server", "migrate");
      }
      delete env.REALM_CONFIG;
      env.DATABASE_URL = bootstrap;
    }
    if (full || mode === "--integration")
      await execute(
        "cargo",
        "test",
        "--locked",
        ...(pkg
          ? ["-p", "termyra-"+pkg, ...(filter ? [filter] : [])]
          : ["--workspace", "--features", "termyra-client/preview"]),
      );
    if (journey) {
      env.TERMYRA_CAPTURE = mode === "--review" ? "1" : "0";
      env.TERMYRA_JOURNEY = mode.slice(2);
      if (!focused.includes(mode))
        await execute("python3", "tests/e2e/system/lifecycle.py");
      delete env.DATABASE_URL;
      await execute("python3", "-m", "e2e.system");
    }
  });
}
if (mode === "--ci") {
  const social = testEnvironment(process.env);
  Object.assign(social, {
    PYTHONPATH: "tests",
    PYTHONDONTWRITEBYTECODE: "1",
    TERMYRA_JOURNEY: "social",
    TERMYRA_CAPTURE: "0",
    DBUS_SESSION_BUS_ADDRESS: "unix:path=/nonexistent",
  });
  await isolated(social, async (execute) => {
    delete social.DATABASE_URL;
    await execute("python3", "-m", "e2e.system");
  });
}
if (deploy) {
  const clean = testEnvironment(process.env);
  localDocker(clean);
  if (!full) run("cargo", "build", "--locked", "-p", "termyra-client");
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
