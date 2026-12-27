import { appendFileSync } from "node:fs";
import { hostedChanges, localChanges, selectChecks } from "./lib/verification.mjs";
import { spawn } from "node:child_process";
import { run } from "./lib/run.mjs";
import {
  isolated,
  localDocker,
  testEnvironment,
} from "../tests/support/isolation.mjs";

const help = `Usage: node scripts/check.mjs [MODE [package [filter]]]
--changed [revision] [--dry-run]  verify committed and local changes
--fast  formatting, links, recipe references, syntax and generated contracts
--unit [rpg|dungeon-master|game|content|protocol|cli|accounts|transport [filter]]  service-free Rust including CLI previews and termyra-accounts
--tools  Node tooling, configuration and PKI tests
--lint  workspace and WASM Clippy
--wasm  platform syntax and WASM Clippy only
--integration [server|accounts [filter]]  disposable PostgreSQL and Mailpit
--story | --people | --gameplay | --characters | --auth | --social  focused real client or service journeys
--e2e  authenticated system journey including character lifecycle and gameplay
--review  system journey with captures under artifacts/review/journey
--deployment  Compose builds and outage probes
Default: static, tooling, lint, browser packaging, migrations and isolated Rust workspace.
--ci  static checks and workspace and WASM Clippy
--test-all  workspace, migrations, docs, live journeys, deployment and hygiene
Real clients need Docker, Python test dependencies, Chromium, Caddy and certutil on Linux.
Unset Docker/Compose and database overrides for isolated runs.`;
const [mode, pkg, filter, ...extra] = process.argv.slice(2);
if (mode === "--changed" || mode === "--plan") {
  if (pkg === "--help" && filter === undefined) {
    console.log(help);
    process.exit(0);
  }
  if ((pkg?.startsWith("-") && pkg !== "--dry-run") ||
      (filter !== undefined && (pkg === "--dry-run" || filter !== "--dry-run")) ||
      extra.length) throw Error(help);
  const hosted = mode === "--plan";
  const env = process.env;
  const comparison = hosted ? await hostedChanges({
    event: env.GITHUB_EVENT_NAME, repository: env.GITHUB_REPOSITORY,
    token: env.GH_TOKEN, branch: env.GITHUB_REF_NAME, base: env.PR_BASE,
  }) : localChanges(pkg === "--dry-run" ? undefined : pkg);
  const { checks, reason } = selectChecks(comparison.paths, comparison.reason);
  console.log("TERMYRA   Change verification");
  if (comparison.base) console.log("Compared with", comparison.base);
  if (reason) console.log("Verification —", reason);
  if (!checks.length) console.log("No changes to verify.");
  else {
    const components = new Set(comparison.paths.map(path => {
      const match = path.match(/^(?:(?:apps|crates)\/)?([.\w-]+)\//);
      return match?.[1] ?? "repository";
    }));
    if (components.size) console.log("Affected:", [...components].join(", "));
    console.log("Selected checks:", checks.join(", "));
  }
  if (hosted) {
    const rust = checks.includes("ci");
    appendFileSync(env.GITHUB_OUTPUT, `checks=${JSON.stringify(checks)}\nrust=${rust}\n`);
  } else if (checks.length && !process.argv.includes("--dry-run"))
    run("node", "scripts/check.mjs", "--selected", JSON.stringify(checks));
  process.exit(0);
}
const checks = mode === "--selected" ? JSON.parse(pkg) : [];
const supported = ["fast", "ci", "agents"];
if (mode === "--selected" && (!Array.isArray(checks) || !checks.length ||
    checks.some(name => !supported.includes(name)))) throw Error(help);
const packages = new Map(
  Object.entries({
    rpg: "rpg",
    "dungeon-master": "dungeon-master",
    game: "termyra-game",
    content: "termyra-content",
    cli: "termyra-client",
    protocol: "termyra-protocol",
    accounts: "termyra-accounts",
    transport: "termyra-transport",
  }),
);
const focused = ["--story", "--people", "--social", "--gameplay", "--characters", "--auth"];
const modes = [
  "--selected",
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
  "--test-all",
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
  (pkg !== undefined && mode !== "--selected" &&
    !(mode === "--unit" && packages.has(pkg)) &&
    !(mode === "--integration" && ["server", "accounts"].includes(pkg))) ||
  (filter !== undefined && !/^[a-zA-Z0-9_][a-zA-Z0-9_:.-]*$/.test(filter)) ||
  extra.length
)
  throw Error(help);

const allTests = mode === "--test-all";
const full = !mode || allTests;
const ci = mode === "--ci" || checks.includes("ci");
const staticChecks = full || ci || checks.includes("fast") || mode === "--fast";
const journey = ["--e2e", "--review", ...focused].includes(mode);
const deploy = mode === "--deployment";
const env =
  full || journey || deploy || mode === "--integration"
    ? testEnvironment(process.env)
    : {};
if (staticChecks) {
  run("node", "--test", "tests/static.test.mjs");
  run("node", "scripts/lib/account-types.mjs", "--check");
  run("cargo", "fmt", "--all", "--check");
}
if (staticChecks || mode === "--wasm")
  run("node", "--check", "apps/web/public/platform.js");
if (allTests || checks.includes("agents"))
  run(process.platform === "win32" ? "python" : "python3", "-B", "tests/agents.py");
// Version rehearsals use Cargo offline in a temporary workspace. Prime the
// locked dependency graph even when the runner has no registry cache.
if (full) run("cargo", "tree", "--locked", "--workspace", "--depth", "0");
if (full || mode === "--tools")
  run(
    "node",
    "--test",
    "tests/verification.test.mjs",
    ...(full ? ["tests/versions.test.mjs"] : []),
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
if (full || ci || mode === "--wasm" || mode === "--lint")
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
if (full || ci || mode === "--lint")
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
function stage(name) {
  if (process.env.GITHUB_ACTIONS === "true") console.log("::notice::" + name);
}
if (full || journey) {
  stage("Package browser");
  run("node", "scripts/web.mjs", "build");
  stage("Build native binaries");
  run("cargo", "build", "--locked", "--workspace");
}
Object.assign(env, { PYTHONPATH: "tests", PYTHONDONTWRITEBYTECODE: "1" });
if (env.TEST_KEYRING !== "1")
  env.DBUS_SESSION_BUS_ADDRESS = "unix:path=/nonexistent";
if (full || mode === "--integration") {
  const testArgs = pkg
    ? ["-p", "termyra-" + pkg, ...(filter ? [filter] : [])]
    : ["--workspace", "--features", "termyra-client/preview"];
  stage("Disposable services, migrations and workspace tests");
  await isolated(env, async (execute) => {
    if (full) {
      env.ACCOUNT_DATABASE_URL = env.ACCOUNTS_TEST_URL;
      await execute("target/debug/termyra-accounts", "migrate");
      delete env.ACCOUNT_DATABASE_URL;

      const bootstrap = env.DATABASE_URL;
      for (const name of ["normal", "hardcore", "normal"]) {
        env.DATABASE_URL = env[name.toUpperCase() + "_TEST_URL"];
        env.REALM_CONFIG = "config/realms/" + name + ".json";
        await execute("target/debug/termyra-server", "migrate");
      }
      delete env.REALM_CONFIG;
      env.DATABASE_URL = bootstrap;
    }
    await execute("cargo", "test", "--locked", ...testArgs);
  });
}
if (allTests) run("npm", "--prefix", "docs", "run", "build");
// Each scenario needs fresh databases but can reuse the native and browser builds.
const scenarios = allTests ? ["--e2e", "--gameplay", "--story", "--people", "--social"]
  : journey ? [mode] : [];
for (const scenario of scenarios) {
  stage(scenario);
  const clean = testEnvironment(process.env);
  clean.PYTHONPATH = "tests";
  clean.PYTHONDONTWRITEBYTECODE = "1";
  if (clean.TEST_KEYRING !== "1") clean.DBUS_SESSION_BUS_ADDRESS = "unix:path=/nonexistent";
  clean.TERMYRA_CAPTURE = allTests ? "temporary" : scenario === "--review" ? "1" : "0";
  clean.TERMYRA_JOURNEY = scenario.slice(2);
  await isolated(clean, async (execute) => {
    if (!focused.includes(scenario)) await execute("python3", "tests/e2e/system/lifecycle.py");
    delete clean.DATABASE_URL;
    await execute("python3", "-m", "e2e.system");
  });
}
if (allTests) run("node", "scripts/check.mjs", "--deployment");
if (allTests) run("node", "scripts/stack.mjs", "hygiene");
if (checks.length) console.log("Verification passed.");
if (deploy) {
  const clean = testEnvironment(process.env);
  localDocker(clean);
  run("cargo", "build", "--locked", "-p", "termyra-client");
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
