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
import { config, services, realms } from "./lib/config.mjs";
import { reconcile } from "./lib/environment.mjs";
import { run } from "./lib/run.mjs";

const usage = `Usage: node scripts/stack.mjs doctor|up|down|restart|status|logs [service]|build|rebuild [web|accounts|realms]|db-status|db-backup|clean
Manage development Compose on the selected Docker context and COMPOSE_PROJECT_NAME.
Node 24+, Compose with reset support, .env from setup (except doctor and clean).
up waits, down preserves volumes, restart reuses containers, logs follows last 100.
build tags all application images. rebuild replaces selected apps (default all) and checks image IDs.
db-backup writes private backups/ SQL. clean removes only Cargo incremental caches.
Example: node scripts/stack.mjs rebuild realms`;
const [action, selected, ...rest] = process.argv.slice(2);
const names = ["db", "mailpit", "web", "caddy", ...services];
const groups = {
  web: ["web"],
  accounts: ["accounts"],
  realms: realms.map((r) => r.service),
};
const valid = [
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
  rest.length ||
  (selected !== undefined &&
    !(
      (action === "logs" && names.includes(selected)) ||
      (action === "rebuild" && Object.hasOwn(groups, selected))
    ))
)
  throw Error(usage);
const files = ["compose", "-f", "compose.yaml", "-f", "compose.dev.yaml"];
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
  for (const [cmd, args, optional] of [
    ["docker", ["info"], false],
    ["docker", ["compose", "version"], false],
    ["cargo", ["--version"], true],
    ["rustc", ["--version"], true],
    ["npm", ["--version"], true],
    ["python3", ["--version"], true],
    ["caddy", ["version"], true],
    ["watchexec", ["--version"], true],
  ]) {
    const result = spawnSync(cmd, args, {
      encoding: "utf8",
      shell: process.platform === "win32" && cmd === "npm",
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
  for (const file of [
    "compose.yaml",
    "compose.dev.yaml",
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
    reconcile({ check: true });
    report("development settings", true);
    const settings = config();
    report(
      "Compose reset support",
      spawnSync("docker", [...files, "config", "--quiet"]).status === 0,
    );
    for (const [service, ports] of [
      ["db", ["DB_PORT"]],
      ["mailpit", ["MAIL_UI_PORT", "MAIL_SMTP_PORT"]],
      ["caddy", ["HTTPS_PORT", "HTTP_PORT"]],
    ]) {
      for (const key of ports) {
        const bind = service === "caddy" ? settings.EDGE_BIND : "127.0.0.1";
        const port = Number(settings[key]);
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
    if (settings.TLS_ISSUER === "internal")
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
function update() {
  const targets = selected ? groups[selected] : Object.values(groups).flat();
  // Build the common realm image once, then update every configured instance.
  compose(
    "build",
    ...targets.filter((name) => !groups.realms.slice(1).includes(name)),
  );
  if (action === "build") return;
  compose(
    "up",
    "-d",
    "--no-deps",
    "--force-recreate",
    "--no-build",
    "--wait",
    ...targets,
  );
  const model = JSON.parse(read(...files, "config", "--format", "json"));
  for (const name of targets) {
    const tag = model.services[name].image ?? model.name + "-" + name;
    if (
      read("image", "inspect", "-f", "{{.Id}}", tag) !==
      read("inspect", "-f", "{{.Image}}", id(name))
    )
      throw Error("Image mismatch for " + name);
    console.log("Running updated image", name);
  }
}
if (action === "doctor") await doctor();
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
  reconcile({ check: true });
  switch (action) {
    case "up": {
      const model = JSON.parse(read(...files, "config", "--format", "json"));
      const missing = ["web", "accounts", groups.realms[0]].filter(
        (name) =>
          spawnSync("docker", [
            "image",
            "inspect",
            model.services[name].image ?? model.name + "-" + name,
          ]).status !== 0,
      );
      if (missing.length) compose("build", ...missing);
      compose("up", "-d", "--no-build", "--wait");
      break;
    }
    case "down":
      compose("down");
      break;
    case "restart":
      compose("restart");
      compose("ps", "--all");
      break;
    case "status":
      compose("ps", "--all");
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
      update();
  }
}
