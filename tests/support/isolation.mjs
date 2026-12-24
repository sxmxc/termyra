import { execFileSync, spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { cpSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  credentials,
  databaseUrl,
  services,
} from "../../scripts/lib/config.mjs";

export function testEnvironment(source) {
  if (
    Object.keys(source).some((k) =>
      /^(DOCKER_(HOST|CONTEXT|TLS.*)|COMPOSE_.*|DATABASE_URL|ACCOUNT_DATABASE_URL|PG(?:HOST.*|USER|DATABASE|PORT|PASSWORD|SERVICE.*|OPTIONS|PASSFILE|SSL.*)|.*_TEST_URL)$/i.test(
        k,
      ),
    )
  )
    throw Error(
      "Unset Docker/Compose selectors and database overrides for disposable tests",
    );
  return Object.fromEntries(
    Object.entries(source).filter(
      ([key]) =>
        !/^(ACCOUNT_|SERVER_|PUBLIC_|NORMAL_|HARDCORE_|REALM_|GATEWAY_|WEB_|GAME_|SMTP_|MAIL_|DB_|POSTGRES_|PRIVATE_BRIDGE|TLS_|HTTPS?_PORT|LISTEN_ADDR|ALLOWED_ORIGINS|BROWSER_ORIGIN|.*_SERVICE_KEY|.*_DB_PASSWORD|.*_PROXY|PYTHONOPTIMIZE)/i.test(
          key,
        ),
    ),
  );
}

export function localDocker(env) {
  const context = execFileSync("docker", ["context", "show"], {
    env,
    encoding: "utf8",
  }).trim();
  env.DOCKER_CONTEXT = context;
  const endpoint = execFileSync(
    "docker",
    ["context", "inspect", "--format", "{{.Endpoints.docker.Host}}"],
    { env, encoding: "utf8" },
  ).trim();
  if (!/^(unix:\/\/\/|npipe:\/\/\/?\.\/pipe\/)/.test(endpoint))
    throw Error("Tests require local Docker");
}

export function validate(model, project, dir) {
  if (!/^termyratest[a-f0-9]{24}$/.test(project) || model.name !== project)
    throw Error("Unexpected test project");
  for (const group of ["volumes", "networks"])
    for (const [key, value] of Object.entries(model[group]))
      if (
        value.external ||
        value.driver_opts ||
        value.name !== project + "_" + key
      )
        throw Error("Shared " + group);
  for (const [name, s] of Object.entries(model.services)) {
    if (
      s.container_name ||
      s.network_mode ||
      s.volumes_from ||
      s.external_links ||
      s.build ||
      (["web", "accounts"].includes(name) &&
        s.image !== project + "-" + name + ":infra") ||
      s.ports?.some((p) => p.host_ip !== "127.0.0.1")
    )
      throw Error("Unsafe service " + name);
    for (const v of s.volumes ?? []) {
      if (v.type === "volume" && Object.hasOwn(model.volumes, v.source))
        continue;
      const mounts = {
        gateway: {
          "./Caddyfile": "/etc/caddy/Caddyfile",
          "config/docker/gateway.sh": "/etc/caddy/gateway.sh",
        },
        db: {
          "config/docker/postgres.sh": "/etc/postgresql/secure.sh",
          "config/docker/realm-hba.conf": "/etc/postgresql/realm-hba.conf",
        },
        accounts: {},
        web: {},
      };
      if (Object.hasOwn(mounts, name)) {
        if (name !== "gateway")
          mounts[name][".runtime/services/" + name] = "/identity";
        mounts[name][".runtime/pki/trust"] = "/trust";
        if (
          v.type === "bind" &&
          v.read_only &&
          Object.entries(mounts[name]).some(
            ([path, target]) =>
              v.source === join(dir, path) && v.target === target,
          )
        )
          continue;
      }
      if (name === "db" && v.type === "tmpfs" && v.target === "/run/db-tls")
        continue;
      throw Error("Unsafe mount");
    }
  }
}

async function port() {
  const s = createServer();
  await new Promise((resolve, reject) =>
    s.once("error", reject).listen(0, "127.0.0.1", resolve),
  );
  const number = s.address().port;
  s.close();
  return String(number);
}

// Keep finally reachable on nonzero exits and forward termination to the active child.
export async function isolated(env, work) {
  localDocker(env);
  const dir = mkdtempSync(join(tmpdir(), "termyra-"));
  const project = "termyratest" + randomBytes(12).toString("hex");
  console.log("Disposable project", project, "in", dir);
  const opts = { env: { ...env, COMPOSE_PROJECT_NAME: project }, cwd: dir };
  const compose = [
    "compose",
    "-p",
    project,
    "-f",
    "compose.yaml",
    "-f",
    "compose.mailpit.yaml",
    "-f",
    "compose.db.yaml",
  ];
  const read = (...args) =>
    execFileSync("docker", args, { ...opts, encoding: "utf8" }).trim();
  let owned = false,
    child,
    interrupted = false;
  const stop = () => {
    interrupted = true;
    child?.kill("SIGTERM");
  };
  for (const sig of ["SIGINT", "SIGTERM"]) process.on(sig, stop);
  async function run(command, ...args) {
    if (interrupted) throw Error("Interrupted");
    await new Promise((resolve, reject) => {
      child = spawn(command, args, { env, stdio: "inherit" });
      child.once("error", reject);
      child.once("exit", (code) =>
        code === 0 ? resolve() : reject(Error(command + " failed")),
      );
    });
    child = undefined;
  }
  try {
    for (const path of [
      "scripts",
      "config",
      "compose.yaml",
      "compose.mailpit.yaml",
      "compose.db.yaml",
      "compose.http.yaml",
      ".env.example",
      "Caddyfile",
    ])
      cpSync(path, join(dir, path), { recursive: true });
    const values = Object.fromEntries(
      credentials.map((k) => [k, randomBytes(32).toString("hex")]),
    );
    const used = new Set(["8443", "8088"]);
    for (const key of ["DB_PORT", "MAIL_SMTP_PORT", "MAIL_UI_PORT"]) {
      do {
        values[key] = await port();
      } while (used.has(values[key]));
      used.add(values[key]);
    }
    writeFileSync(
      join(dir, ".env"),
      Object.entries(values)
        .map(([k, v]) => k + "=" + v + "\n")
        .join(""),
      { mode: 0o600 },
    );
    validate(
      JSON.parse(read(...compose, "config", "--format", "json")),
      project,
      dir,
    );
    for (const kind of ["volume", "network", "container"])
      if (
        read(
          kind,
          "ls",
          ...(kind === "container" ? ["-a"] : []),
          "--filter",
          "name=" + project,
          "-q",
        )
      )
        throw Error("Test name collision");
    owned = true;
    // Complete provisioning before cleanup even if the parent receives SIGTERM.
    try {
      execFileSync(process.execPath, ["scripts/setup.mjs", "--database-only"], {
        ...opts,
        stdio: ["ignore", "pipe", "inherit"],
      });
    } catch (error) {
      if (error.stdout) process.stderr.write(error.stdout);
      throw error;
    }
    const id = read(...compose, "ps", "-q", "db");
    if (!/^[a-f0-9]{64}$/.test(id)) throw Error("Missing disposable database");
    Object.assign(env, {
      TERMYRA_TEST_DB: id,
      INTERNAL_CA: join(dir, ".runtime/pki/trust/ca.crt"),
      MAIL_SMTP_PORT: values.MAIL_SMTP_PORT,
      MAIL_UI_PORT: values.MAIL_UI_PORT,
      DB_PORT: values.DB_PORT,
      DATABASE_URL:
        "postgres://game:" +
        values.POSTGRES_PASSWORD +
        "@127.0.0.1:" +
        values.DB_PORT +
        "/game?sslmode=verify-full&sslrootcert=" +
        encodeURIComponent(join(dir, ".runtime/pki/trust/ca.crt")),
      XDG_CONFIG_HOME: dir,
      XDG_DATA_HOME: dir,
    });
    for (const name of services)
      env[name.toUpperCase() + "_TEST_URL"] = databaseUrl(
        name,
        values,
        env.INTERNAL_CA,
        join(dir, ".runtime"),
      );
    await work(run, env);
  } finally {
    try {
      if (owned)
        execFileSync("docker", [...compose, "down", "--volumes"], {
          ...opts,
          stdio: "inherit",
        });
    } catch (error) {
      console.error("Could not remove disposable project", project, "at", dir);
      throw error;
    } finally {
      for (const sig of ["SIGINT", "SIGTERM"]) process.off(sig, stop);
    }
    rmSync(dir, { recursive: true, force: true });
  }
}
