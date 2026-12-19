import { buildArgs, source, version } from "./lib/versions.mjs";
import { workspace } from "./lib/workspace.mjs";
import { bindings, prepare, runtimeEnv } from "./lib/runtime.mjs";
import {
  composeRealm,
  start,
  provisionRealm,
  requireVacant,
} from "./lib/realm.mjs";
import { provisionDatabase } from "./lib/provision.mjs";
// Explicit operator actions only. Verification owns a separate Compose project.
import { execFileSync, spawnSync } from "node:child_process";
import {
  mkdirSync,
  lstatSync,
  existsSync,
  openSync,
  closeSync,
  renameSync,
  rmSync,
} from "node:fs";
import { createServer } from "node:net";
import { config } from "./lib/config.mjs";
import { gateway, reconcile } from "./lib/environment.mjs";
import { run } from "./lib/run.mjs";

const usage = `Usage: node scripts/stack.mjs [--base] [--external] doctor|up|down|start SERVICE|stop SERVICE|restart [SERVICE]|status|logs [service]|build|rebuild [web|accounts|realms]|db-status|db-backup|clean|clean-build|clean-review|disk-usage|hygiene
Manage development Compose on the selected Docker context and COMPOSE_PROJECT_NAME.
Node 24+, Compose with reset support, .env from setup (except doctor and clean).
up waits, down preserves volumes, --base omits development overrides, --external omits bundled Caddy, logs follows last 100.
status lists container health, source versions and running image versions by service.
PUBLIC_ORIGIN sets the advertised origin. EDGE_HTTPS_PORT overrides host publication. HTTP_PORT=off omits HTTP. EDGE_TRUSTED_PROXIES lists trusted IPs or CIDRs.
build tags all application images. rebuild forces replacement of selected apps (default all) and verifies running images.
db-backup writes private backups/ SQL. clean removes only Cargo incremental caches.
Example: node scripts/stack.mjs rebuild realms`;
const args = process.argv.slice(2);
const base = args.includes("--base"),
  external = args.includes("--external");
const [action, selected, ...rest] = args.filter(
  (x) => !["--base", "--external"].includes(x),
);
const names = [
  "db",
  "web",
  "accounts",
  ...(base ? [] : ["mailpit"]),
  ...(external ? [] : ["caddy"]),
];
const groups = ["web", "accounts", "realms"];
const valid = [
  "start",
  "stop",
  "doctor",
  "up",
  "down",
  "restart",
  "status",
  "logs",
  "build",
  "rebuild",
  "db-status",
  "db-backup",
  "clean",
  "clean-build",
  "clean-review",
  "disk-usage",
  "hygiene",
];
if (
  (!selected && action === "--help") ||
  (valid.includes(action) && selected === "--help" && !rest.length)
) {
  console.log(usage);
  process.exit(0);
}
if (
  !valid.includes(action) ||
  (["start", "stop"].includes(action) && !selected) ||
  rest.length ||
  (selected !== undefined &&
    !(
      (["logs", "start", "stop", "restart"].includes(action) &&
        names.includes(selected)) ||
      (action === "rebuild" && groups.includes(selected))
    ))
)
  throw Error(usage);
const files = [
  "compose",
  "-f",
  "compose.yaml",
  ...(base ? [] : ["-f", "compose.dev.yaml"]),
  ...(external ? [] : ["-f", "compose.caddy.yaml"]),
];
function configureGateway(settings) {
  if (external) return;
  const { published, proxies } = gateway(settings);
  if (settings.HTTP_PORT !== "off") files.push("-f", "compose.http.yaml");
  if (["doctor", "status"].includes(action)) {
    console.log("Public origin      ", settings.PUBLIC_ORIGIN);
    console.log("Gateway listener   ", settings.EDGE_BIND + ":" + published);
    console.log("Gateway TLS        ", settings.TLS_ISSUER === "internal" ? "Internal" : "ACME");
    console.log("Trusted proxies    ", proxies || "none");
  }
}
const compose = (...args) => run("docker", ...files, ...args);
const read = (...args) =>
  execFileSync("docker", args, { encoding: "utf8" }).trim();
const id = (name) => read(...files, "ps", "-q", name);
const sql = [
  "exec",
  "-T",
  "db",
  "psql",
  "-X",
  "-U",
  "game",
  "-d",
  "game",
  "-v",
  "ON_ERROR_STOP=1",
];
async function doctor() {
  let failed = false;
  function report(label, ok, optional = false) {
    console.log(
      label,
      ok ? "OK" : optional ? "optional / unavailable" : "needs attention",
    );
    if (!ok && !optional) failed = true;
  }
  report(
    "Node >=24 (" + process.version + ")",
    Number(process.versions.node.split(".")[0]) >= 24,
  );
  report(
    "certutil (libnss3-tools)",
    !spawnSync("certutil", ["-H"]).error,
    true,
  );
  for (const [cmd, args, optional] of [
    ["docker", ["info"], false],
    ["docker", ["compose", "version"], false],
    ["openssl", ["version"], false],
    ["cargo", ["--version"], true],
    ["rustc", ["--version"], true],
    ["python3", ["--version"], true],
    ["caddy", ["version"], true],
    [
      "python3",
      [
        "-c",
        "import pyte, websockets; from playwright.sync_api import sync_playwright; p=sync_playwright().start(); b=p.chromium.launch(); b.close(); p.stop(); print('Python journey modules and Chromium')",
      ],
      true,
    ],
    ["watchexec", ["--version"], true],
  ]) {
    const result = spawnSync(cmd, args, {
      encoding: "utf8",
      timeout: 15000,
    });
    report(
      cmd +
        " " +
        args[0] +
        (result.status === 0 && args[0] !== "info"
          ? " " + result.stdout.trim().split("\n")[0]
          : ""),
      result.status === 0,
      optional,
    );
  }
  report(
    "WASM tools (install with node scripts/web.mjs setup)",
    spawnSync(process.execPath, ["scripts/web.mjs", "check"], {
      stdio: "ignore",
    }).status === 0,
    true,
  );
  console.log(
    "For Linux journeys activate .venv, install tests/requirements.txt, Chromium with dependencies, libnss3-tools and Caddy 2.11. See docs/development.md.",
  );
  for (const file of [
    "compose.yaml",
    "compose.dev.yaml",
    "compose.caddy.yaml",
    "Caddyfile",
    "config/docker/edge.sh",
    ".env.example",
    ".env",
  ])
    report(file, existsSync(file));
  for (const key of Object.keys(process.env))
    if (
      /^(COMPOSE_|DOCKER_|DATABASE_URL|ACCOUNT_|PUBLIC_|.*_PUBLIC_URL|PGPASSWORD|SMTP_|.*_SERVICE_KEY|.*_DB_PASSWORD|POSTGRES_|EDGE_|MAIL_|DB_PORT)/.test(
        key,
      )
    )
      console.log("Exported override", key);
  try {
    reconcile({ check: true, base });
    report("development settings", true);
    const settings = config();
    configureGateway(settings);
    report(
      "Compose reset support",
      spawnSync("docker", [...files, "config", "--quiet"]).status === 0,
    );
    for (const [service, ports] of [
      ["db", ["DB_PORT"]],
      ["mailpit", ["MAIL_UI_PORT", "MAIL_SMTP_PORT"]],
      ["caddy", ["EDGE_HTTPS_PORT", "HTTP_PORT"]],
    ]) {
      for (const key of ports) {
        if (!names.includes(service)) continue;
        const bind = service === "caddy" ? settings.EDGE_BIND : "127.0.0.1";
        if (settings[key] === "off") continue;
        const port = Number(key === "EDGE_HTTPS_PORT" ? gateway(settings).published : settings[key]);
        const available = await new Promise((resolve) => {
          const socket = createServer();
          socket
            .once("error", () => resolve(false))
            .listen(port, bind, () => socket.close(() => resolve(true)));
        });
        const active = spawnSync(
          "docker",
          [...files, "ps", "--format", "{{.Ports}}", service],
          { encoding: "utf8" },
        );
        report(
          key + " " + port,
          available || active.stdout?.includes(bind + ":" + port + "->"),
        );
      }
    }
    report(
      "running database",
      spawnSync("docker", [...files, ...sql, "-c", "SELECT 1"]).status === 0,
      true,
    );
    if (!external && settings.TLS_ISSUER === "internal")
      report(
        "running Caddy public root",
        spawnSync("docker", [
          ...files,
          "exec",
          "-T",
          "caddy",
          "test",
          "-s",
          "/data/caddy/pki/authorities/local/root.crt",
        ]).status === 0,
        true,
      );
  } catch {
    report("configuration (run setup --check)", false);
  }
  if (failed) process.exitCode = 1;
}
function backup() {
  mkdirSync("backups", { mode: 0o700, recursive: true });
  const path = "backups/" + Date.now() + ".sql";
  const fd = openSync(path + ".partial", "wx", 0o600);
  try {
    execFileSync(
      "docker",
      [...files, "exec", "-T", "db", "pg_dumpall", "-U", "game"],
      { stdio: ["ignore", fd, "inherit"] },
    );
  } finally {
    closeSync(fd);
  }
  renameSync(path + ".partial", path);
  console.log("Private cluster dump", path);
}
function build(core, targets) {
  if (!targets.length) return;
  const metadata = buildArgs();
  const apps = targets.filter((t) => t !== "realms");
  if (apps.length) compose("build", ...metadata, ...apps);
  if (targets.includes("realms"))
    run(
      "docker",
      "build",
      "-f",
      "config/docker/Dockerfile",
      "--target",
      "realm",
      ...metadata,
      "-t",
      core + "-realm:infra",
      ".",
    );
}
function showVersions(core, records) {
  console.log(
    "\nSource",
    source(),
    "client",
    version("client"),
    "server",
    version("server"),
    "accounts",
    version("accounts"),
  );
  console.log(
    "Running applications".padEnd(32),
    "Version".padEnd(40),
    "Revision",
  );
  for (const [name, project, service] of [
    ["Accounts", core, "accounts"],
    ["Web client", core, "web"],
    ...records.map((r) => [r.name, core + "-r-" + r.slug, "realm-" + r.slug]),
  ]) {
    const ids = read(
      "ps",
      "-q",
      "--no-trunc",
      "--filter",
      "label=com.docker.compose.project=" + project,
      "--filter",
      "label=com.docker.compose.service=" + service,
    );
    // Container image IDs are immutable even if the development tag moved.
    const labels = /^[a-f0-9]{64}$/.test(ids)
      ? JSON.parse(
          read(
            "image",
            "inspect",
            "--format",
            "{{json .Config.Labels}}",
            read("inspect", "--format", "{{.Image}}", ids),
          ),
        )
      : null;
    const field = (key) => {
      const value = labels?.["org.opencontainers.image." + key];
      return /^[A-Za-z0-9.+-]{1,96}$/.test(value ?? "") ? value : "unknown";
    };
    console.log(
      (name ?? service).padEnd(32),
      field("version").padEnd(40),
      field("revision"),
    );
  }
}
function imageId(tag) {
  return read("image", "inspect", "-f", "{{.Id}}", tag);
}
async function launch(core, records) {
  const missing = groups.filter(
    (name) =>
      spawnSync("docker", [
        "image",
        "inspect",
        core + "-" + (name === "realms" ? "realm" : name) + ":infra",
      ]).status !== 0,
  );
  build(core, missing);
  compose("up", "-d", "--wait", "db", ...(base ? [] : ["mailpit"]));
  provisionDatabase("termyra_accounts", config().ACCOUNTS_DB_PASSWORD);
  for (const r of records) provisionRealm(r);
  compose("up", "-d", "--no-build", "--wait");
  for (const r of records) await start(r);
}
if (action === "doctor") await doctor();
else if (
  ["clean-build", "clean-review", "disk-usage", "hygiene"].includes(action)
)
  workspace(action);
else if (action === "clean") {
  for (const profile of ["debug", "release"]) {
    for (const path of ["target", "target/" + profile])
      if (lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink())
        throw Error("Refusing to clean through a symlink");
    rmSync("target/" + profile + "/incremental", {
      recursive: true,
      force: true,
    });
  }
} else {
  reconcile({ check: true, base });
  configureGateway(config());
  runtimeEnv();
  const core = JSON.parse(read(...files, "config", "--format", "json")).name;
  if (action === "up") prepare();
  const records = existsSync(".runtime/realms") ? bindings() : [];
  process.env.REALM_CONNECT_SOURCES = [
    ...new Set(
      records.filter((r) => r.endpoint).map((r) => new URL(r.endpoint).origin),
    ),
  ].join(" ");
  switch (action) {
    case "up":
      await launch(core, records);
      break;
    case "down":
      for (const r of records) composeRealm(r, "down");
      compose("down");
      break;
    case "start":
      compose("up", "-d", "--wait", "--no-deps", selected);
      break;
    case "stop":
      compose("stop", selected);
      break;
    case "restart":
      if (selected) compose("restart", "--no-deps", selected);
      else {
        for (const r of records) composeRealm(r, "stop");
        compose("restart");
        await launch(core, records);
      }
      break;
    case "status":
      compose(
        "ps",
        "--all",
        "--format",
        "table {{.Name}}\t{{.Status}}\t{{.Image}}\t{{.Ports}}",
      );
      for (const r of records)
        run(
          "docker",
          "ps",
          "--all",
          "--filter",
          "label=com.docker.compose.project=" + core + "-r-" + r.slug,
          "--filter",
          "label=com.docker.compose.service=realm-" + r.slug,
          "--format",
          "table {{.Names}}\t{{.Status}}\t{{.Image}}",
        );
      showVersions(core, records);
      break;
    case "logs":
      compose(
        "logs",
        "--tail",
        "100",
        "--follow",
        ...(selected ? [selected] : []),
      );
      break;
    case "db-status":
      compose(
        ...sql,
        "-c",
        "SELECT datname, numbackends FROM pg_stat_database WHERE datname IS NOT NULL",
      );
      break;
    case "db-backup":
      backup();
      break;
    default:
      const targets = selected ? [selected] : groups;
      if (action === "rebuild" && targets.includes("realms"))
        for (const r of records) requireVacant(r);
      build(core, targets);
      if (action === "build") break;
      for (const target of targets) {
        if (target === "realms") {
          for (const r of records) await start(r, { recreate: true });
          continue;
        }
        compose(
          "up",
          "-d",
          "--no-deps",
          "--force-recreate",
          "--no-build",
          "--wait",
          target,
        );
        if (
          imageId(core + "-" + target + ":infra") !==
          read("inspect", "-f", "{{.Image}}", id(target))
        )
          throw Error("Image mismatch for " + target);
      }
  }
}
