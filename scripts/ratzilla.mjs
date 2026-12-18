import { randomBytes } from "node:crypto";
import { execFileSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { resolve } from "node:path";

const usage = "Usage: node scripts/ratzilla.mjs build|up|cli|down";
const [action, ...extra] = process.argv.slice(2);
if (action === "--help" && !extra.length) {
  console.log(usage);
  process.exit(0);
}
if (!["up", "down", "build", "cli"].includes(action) || extra.length)
  throw Error(usage);
const root = resolve(".evaluation"),
  site = resolve(root, "site");
const run = (cmd, args, cwd = process.cwd(), env = process.env) =>
  execFileSync(cmd, args, { cwd, env, stdio: "inherit" });
const read = (path) => readFileSync(path, "utf8");
const origin = "https://127.0.0.1:9443";
const target = "wasm32-unknown-unknown";
const bindgen = resolve(
  "target/wasm-tools/bin/wasm-bindgen" +
    (process.platform === "win32" ? ".exe" : ""),
);
if (action === "cli") {
  run(process.execPath, [
    "scripts/dev.mjs",
    "cli",
    "--server",
    origin,
    "--ca",
    resolve(root, "target/development-root.crt"),
  ]);
  process.exit(0);
}
if (action !== "down") {
  mkdirSync(root, { recursive: true, mode: 0o700 });
  if (
    !execFileSync("rustup", ["target", "list", "--installed"], {
      encoding: "utf8",
    })
      .split(/\s+/)
      .includes(target)
  )
    run("rustup", ["target", "add", target]);
  if (
    !existsSync(bindgen) ||
    execFileSync(bindgen, ["--version"], { encoding: "utf8" }).trim() !==
      "wasm-bindgen 0.2.130"
  )
    run("cargo", [
      "install",
      "wasm-bindgen-cli",
      "--version",
      "0.2.130",
      "--locked",
      "--root",
      "target/wasm-tools",
    ]);
  run("cargo", [
    "build",
    "--manifest-path",
    "apps/cli/evaluation/Cargo.toml",
    "--locked",
    "--release",
    "--target",
    target,
    "--target-dir",
    "target/ratzilla",
  ]);
  run(process.execPath, ["node_modules/typescript/bin/tsc"], "apps/web");
  run(
    process.execPath,
    [
      "node_modules/vite/bin/vite.js",
      "build",
      "--mode",
      "ratzilla",
      "--outDir",
      site,
      "--emptyOutDir",
    ],
    "apps/web",
  );
  run(bindgen, [
    "--target",
    "web",
    "--remove-name-section",
    "--remove-producers-section",
    "--out-name",
    "tavern",
    "--out-dir",
    resolve(site, "ratzilla"),
    `target/ratzilla/${target}/release/tavern_web.wasm`,
  ]);
  cpSync(resolve(site, "index.html"), resolve(site, "ratzilla/index.html"));
  if (action === "build") process.exit(0);
}
const marker = resolve(root, "project");
if (!existsSync(marker) && action === "up") {
  writeFileSync(marker, "sudeval" + randomBytes(12).toString("hex"), {
    flag: "wx",
    mode: 0o600,
  });
}
const project = read(marker);
if (!/^sudeval[a-f0-9]{24}$/.test(project) || process.env.COMPOSE_FILE)
  throw Error("Invalid evaluation project or Compose override");
const env = { ...process.env, COMPOSE_PROJECT_NAME: project };
const tool = (file, ...args) =>
  run(process.execPath, ["scripts/" + file + ".mjs", ...args], root, env);
if (action === "down") {
  tool("stack", "down");
  process.exit(0);
}
for (const path of [
  "scripts",
  "config",
  ".env.example",
  "compose.dev.yaml",
  "compose.caddy.yaml",
])
  cpSync(path, resolve(root, path), { recursive: true });
const file = resolve(root, ".env");
if (!existsSync(file))
  writeFileSync(
    file,
    `PUBLIC_ORIGIN=${origin}
EDGE_BIND=127.0.0.1
HTTPS_PORT=9443
HTTP_PORT=9088
DB_PORT=59432
MAIL_UI_PORT=9025
MAIL_SMTP_PORT=9125
TLS_ISSUER=internal
`,
    { flag: "wx", mode: 0o600 },
  );
writeFileSync(
  resolve(root, "compose.yaml"),
  read("compose.yaml").replace(
    "      - ./.runtime/services/web:/identity:ro",
    "$&\n      - ./site:/srv/web:ro",
  ),
);
const csp = read("Caddyfile").match(/Content-Security-Policy "[^"]+"/)[0];
writeFileSync(
  resolve(root, "Caddyfile"),
  read("Caddyfile").replace(
    "handle /api/v1/*",
    `@evaluation path /ratzilla/*
  header @evaluation >${csp.replace("default-src 'self';", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval';")}
  handle /api/v1/*`,
  ),
);
for (const name of ["web", "accounts", "realm"]) {
  const tag = project + "-" + name + ":infra";
  if (
    !execFileSync("docker", ["image", "ls", "-q", tag], {
      encoding: "utf8",
    }).trim()
  )
    run("docker", [
      "build",
      "-f",
      ...(name === "web"
        ? ["apps/web/Dockerfile"]
        : ["config/docker/Dockerfile", "--target", name]),
      "-t",
      tag,
      ".",
    ]);
}
tool("setup", "--database-only");
tool("stack", "up");
tool("dev", "ca");
console.log(origin + "/  " + origin + "/ratzilla/  http://127.0.0.1:9025");
