import { exportRoot } from "./lib/caddy.mjs";
import { source, version, image, bundle } from "./lib/versions.mjs";
import { workspace } from "./lib/workspace.mjs";
import { bindings, checkSlug, prepare, runtimeEnv } from "./lib/runtime.mjs";
import {
  checkRunningRealms,
  verifyImage,
  composeRealm,
  start,
  provisionRealm,
  requireVacant,
} from "./lib/realm.mjs";
import {
  backup,
  container,
  project,
  provisionDatabase,
} from "./lib/provision.mjs";
// Explicit operator actions only. Verification owns a separate Compose project.
import { execFileSync, spawnSync } from "node:child_process";
import { readdirSync, lstatSync, existsSync, rmSync } from "node:fs";
import { devNull } from "node:os";
import { createServer, isIPv4 } from "node:net";
import { config } from "./lib/config.mjs";
import {
  composeFiles,
  endpoint,
  externalMail,
  gateway,
  reconcile,
} from "./lib/environment.mjs";
import { buildImages, run } from "./lib/run.mjs";

const usage = `Usage: node scripts/stack.mjs ca|invite|revoke ID|doctor|up|down|start SERVICE|stop SERVICE|restart [SERVICE]|status|logs [service]|build|rebuild [web|accounts|realms]|db-status|db-backup|clean|clean-build|clean-review|disk-usage|hygiene
Manage Termyra on the selected Docker context and COMPOSE_PROJECT_NAME.
Node 24+, Compose with reset support, use just setup before startup.
up waits, down preserves volumes, logs follows last 100.
invite prints a one-use secret. revoke takes its numeric ID. ca exports the public gateway root.
status lists container health, source versions and running image versions by service.
PUBLIC_ORIGIN sets the advertised origin. EDGE_HTTPS_PORT overrides host publication. HTTP_PORT=off omits HTTP. EDGE_TRUSTED_PROXIES lists trusted IPs or CIDRs.
build tags all application images. rebuild forces replacement of selected apps (default all) and verifies running images.
db-backup writes private backups/ SQL. clean removes only Cargo incremental caches.
Example: node scripts/stack.mjs rebuild realms`;
const [action, selected, ...rest] = process.argv.slice(2);
const names = ["db", "web", "accounts", "mailpit", "caddy"];
const groups = ["web", "accounts", "realms"];
const valid = [
  "ca",
  "invite",
  "revoke",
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
  (action === "revoke" && !selected) ||
  rest.length ||
  (selected !== undefined &&
    !(
      (["logs", "start", "stop", "restart"].includes(action) &&
        names.includes(selected)) ||
      (action === "revoke" && /^[1-9][0-9]*$/.test(selected)) ||
      (action === "rebuild" && groups.includes(selected))
    ))
)
  throw Error(usage);
let files;
function existing(...args) {
  // No creation here. Compose still interpolates required fields even for logs.
  execFileSync(
    "docker",
    [
      "compose",
      "-p",
      project(),
      "--env-file",
      devNull,
      "-f",
      "compose.yaml",
      "-f",
      "compose.mailpit.yaml",
      ...args,
    ],
    {
      stdio: "inherit",
      env: {
        ...process.env,
        POSTGRES_PASSWORD: "unused",
        ACCOUNTS_DB_PASSWORD: "unused",
      },
    },
  );
}
function gatewayStatus(core) {
  const actual = read(
    "ps",
    "--filter",
    "label=com.docker.compose.project=" + core,
    "--filter",
    "label=com.docker.compose.service=caddy",
    "--format",
    "{{.Ports}}",
  )
    .split(", ")
    .filter((p) => p.includes("->"))
    .join(", ");
  console.log("Published gateway  ", actual || "none");
  try {
    const settings = config();
    const origin = endpoint(settings.PUBLIC_ORIGIN, "https", "PUBLIC_ORIGIN");
    console.log("Configured origin  ", origin.origin);
    const { published } = gateway(settings);
    if (
      !isIPv4(settings.EDGE_BIND) ||
      !/^\d+$/.test(published) ||
      !/^(off|\d+)$/.test(settings.HTTP_PORT)
    )
      throw Error();
    const https = settings.EDGE_BIND + ":" + published;
    const http =
      settings.HTTP_PORT === "off"
        ? "off"
        : settings.EDGE_BIND + ":" + settings.HTTP_PORT;
    console.log("Configured gateway ", https, "HTTPS, HTTP", http);
    if (
      !actual.includes(https + "->" + (origin.port || "443") + "/tcp") ||
      (http === "off"
        ? actual.includes("->80/tcp")
        : !actual.includes(http + "->80/tcp"))
    )
      console.log("Gateway publication pending");
  } catch {
    console.log("Incomplete gateway settings. See just doctor.");
  }
}
const compose = (...args) => run("docker", ...files, ...args);
const read = (...args) =>
  execFileSync("docker", args, { encoding: "utf8" }).trim();
const psql = [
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
    if (bundle && optional) continue;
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
  if (!bundle) report(
    "WASM tools (install with node scripts/web.mjs setup)",
    spawnSync(process.execPath, ["scripts/web.mjs", "check"], {
      stdio: "ignore",
    }).status === 0,
    true,
  );
  if (!bundle) console.log(
    "For Linux journeys activate .venv, install tests/requirements.txt, Chromium with dependencies, libnss3-tools and Caddy 2.11. See docs/development.md.",
  );
  for (const file of [
    "compose.yaml",
    "compose.db.yaml",
    "compose.mailpit.yaml",
    "compose.http.yaml",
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
    const { values: settings } = reconcile({ check: true });
    report("installation settings", true);
    files = composeFiles(settings);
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
        if (service === "mailpit" && externalMail(settings)) continue;
        const bind = service === "caddy" ? settings.EDGE_BIND : "127.0.0.1";
        if (settings[key] === "off") continue;
        const port = Number(
          key === "EDGE_HTTPS_PORT"
            ? gateway(settings).published
            : settings[key],
        );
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
  } catch (error) {
    report("configuration: " + (error.code || error.message), false);
  }
  try {
    report(
      "running database",
      spawnSync("docker", ["exec", container(), ...psql, "-c", "SELECT 1"])
        .status === 0,
      true,
    );
  } catch {
    report("running database", false, true);
  }
  try {
    gatewayStatus(project());
    if (config().TLS_ISSUER === "internal")
      report(
        "running Caddy public root",
        spawnSync("docker", [
          "exec",
          read(
            "ps",
            "-q",
            "--filter",
            "label=com.docker.compose.project=" + project(),
            "--filter",
            "label=com.docker.compose.service=caddy",
          ),
          "test",
          "-s",
          "/data/caddy/pki/authorities/local/root.crt",
        ]).status === 0,
        true,
      );
  } catch {
    report("running gateway", false, true);
  }
  if (failed) process.exitCode = 1;
}
function showVersions(core, records) {
  console.log(
    bundle ? "\nPackage" : "\nSource",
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
    // Container image IDs are immutable even if the application tag moved.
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
async function launch(core, records, settings) {
  buildImages(core, groups, true);
  checkRunningRealms(core, records);
  if (externalMail(settings)) existing("rm", "--stop", "--force", "mailpit");
  compose(
    "up",
    "-d",
    "--wait",
    "db",
    ...(externalMail(settings) ? [] : ["mailpit"]),
  );
  container({ refresh: true });
  provisionDatabase("termyra_accounts", settings.ACCOUNTS_DB_PASSWORD);
  for (const r of records) provisionRealm(r);
  compose("up", "-d", "--no-build", "--wait");
  for (const name of ["web", "accounts"])
    verifyImage(core, name, image(core, name));
  for (const r of records) await start(r);
}
if (action === "ca") exportRoot();
else if (action === "db-backup") backup();
else if (action === "db-status")
  run(
    "docker",
    "exec",
    container(),
    ...psql,
    "-c",
    "SELECT datname, numbackends FROM pg_stat_database WHERE datname IS NOT NULL",
  );
else if (action === "doctor") await doctor();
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
  const core = project();
  if (action === "build") {
    buildImages(core, groups);
    process.exit(0);
  }
  const creating = ["up", "start", "rebuild"].includes(action);
  let settings;
  if (creating) {
    settings = reconcile({ check: true }).values;
    files = composeFiles(settings);
    runtimeEnv();
    if (action === "up") prepare();
  }
  const records = !existsSync(".runtime/realms")
    ? []
    : creating
      ? bindings()
      : readdirSync(".runtime/realms").map((slug) => ({
          slug: checkSlug(slug),
        }));
  process.env.REALM_CONNECT_SOURCES = [
    ...new Set(
      records.filter((r) => r.endpoint).map((r) => new URL(r.endpoint).origin),
    ),
  ].join(" ");
  switch (action) {
    case "invite":
    case "revoke":
      existing("exec", "-T", "accounts", "termyra-accounts", action, ...(selected ? [selected] : []));
      break;
    case "up":
      await launch(core, records, settings);
      break;
    case "down":
      for (const r of records) composeRealm(r, "down");
      existing("down");
      break;
    case "start":
      compose("up", "-d", "--wait", "--no-deps", selected);
      break;
    case "stop":
      existing("stop", selected);
      break;
    case "restart":
      if (selected) existing("restart", "--no-deps", selected);
      else {
        checkRunningRealms(core, records);
        for (const r of records) composeRealm(r, "stop");
        // Accounts connects on boot. Give PostgreSQL time to accept TLS
        // connections before restarting applications, then resume realms.
        existing("stop", "accounts");
        existing("restart", "--no-deps", "db");
        existing("start", "--wait", "db");
        const apps = ["accounts", "web", "caddy"];
        if (
          read(
            "ps",
            "-aq",
            "--filter",
            "label=com.docker.compose.project=" + core,
            "--filter",
            "label=com.docker.compose.service=mailpit",
          )
        )
          apps.push("mailpit");
        existing("restart", "--no-deps", ...apps);
        existing("start", "--wait", ...apps);
        for (const r of records) composeRealm(r, "start", "--wait");
      }
      break;
    case "status":
      gatewayStatus(core);
      existing(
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
      existing(
        "logs",
        "--tail",
        "100",
        "--follow",
        ...(selected ? [selected] : []),
      );
      break;
    default:
      const targets = selected ? [selected] : groups;
      if (action === "rebuild" && targets.includes("realms"))
        for (const r of records) requireVacant(r);
      buildImages(core, targets);
      if (targets.includes("realms")) checkRunningRealms(core, records);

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
        verifyImage(core, target, image(core, target));
      }
  }
}
