import { image } from "./versions.mjs";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { devNull } from "node:os";
import { resolve, join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { sql, provisionDatabase, project } from "./provision.mjs";
import { composeFiles } from "./environment.mjs";
import { config } from "./config.mjs";
import { selectIdentity, realmPath } from "./runtime.mjs";
const quote = (s) => "'" + s.replaceAll("'", "''") + "'";
const query = (input) => sql("termyra_accounts", input);
const docker = (args, options = {}) =>
  execFileSync("docker", args, { encoding: "utf8", ...options });
export { project, backup } from "./provision.mjs";
export function inventory(slug) {
  return query(
    "SELECT slug,ruleset,availability,coalesce(CASE WHEN deadline>now() THEN population::text END,'-')||'/'||capacity,coalesce(version,'-') FROM realm_directory " +
      (slug ? "WHERE slug=" + quote(slug) : "") +
      " ORDER BY slug",
  );
}
export function register(r, previous = null) {
  const fingerprint = selectIdentity("realm-" + r.slug);
  const fields = [r.id, r.slug, r.name, r.ruleset, "realm-" + r.slug]
    .map(quote)
    .join(",");
  const endpoint = r.endpoint === null ? "NULL" : quote(r.endpoint);
  const value =
    query(`INSERT INTO realm_registry AS r(id,slug,display_name,ruleset,service_dns,slots,capacity,public_url,fingerprint,status)
 VALUES(${fields},${r.slots},${r.capacity},${endpoint},decode('${fingerprint}','hex'),'enabled')
 ON CONFLICT(id) DO UPDATE SET fingerprint=excluded.fingerprint,modified_at=now()
 WHERE r.display_name=excluded.display_name AND r.slug=excluded.slug AND r.ruleset=excluded.ruleset AND r.slots=excluded.slots AND r.service_dns=excluded.service_dns
 AND r.public_url IS NOT DISTINCT FROM excluded.public_url AND r.capacity=excluded.capacity
 AND (r.fingerprint=excluded.fingerprint OR r.fingerprint=decode(${previous ? quote(previous) : "NULL"},'hex')) RETURNING id`);
  if (value !== r.id) throw Error("Conflicting permanent registry binding");
}
export function state(slug, status) {
  if (!["enabled", "disabled", "draining", "maintenance"].includes(status))
    throw Error("Invalid state");
  if (
    !query(
      `UPDATE realm_registry SET status=${quote(status)},modified_at=now() WHERE slug=${quote(slug)} RETURNING id`,
    )
  )
    throw Error("Unknown realm");
}
function realmService(r, core) {
  const service = "realm-" + r.slug;
  const dir = resolve(realmPath(r.slug));
  const origin = config().PUBLIC_ORIGIN;
  return {
    services: {
      [service]: {
        image: image(core, "realm"),
        pull_policy: "never",
        user: process.env.SERVICE_UID,
        read_only: true,
        cap_drop: ["ALL"],
        security_opt: ["no-new-privileges:true"],
        environment: {
          DATABASE_URL: "postgres://" + r.db + "@db/" + r.db,
          PGPASSWORD: "${REALM_DATABASE_PASSWORD:?Missing realm credential}",
          REALM_CONFIG: "/binding.json",
          LISTEN_ADDR: "0.0.0.0:8080",
          PRIVATE_BRIDGE: "1",
          ALLOWED_ORIGINS: origin,
          ACCOUNT_INTERNAL_URL: "https://accounts:8090",
          SERVICE_TLS_DIR: "/identity",
          SERVICE_DNS: service,
          INTERNAL_CA: "/trust/ca.crt",
          PLAYER_CAPACITY: String(r.capacity),
          SUPPORT_CONTACT: config().SUPPORT_CONTACT || "",
        },
        volumes: [
          [join(dir, "realm.json"), "/binding.json"],
          [resolve(".runtime/services", service), "/identity"],
          [resolve(".runtime/pki/trust"), "/trust"],
        ].map(([source, target]) => ({
          type: "bind",
          source,
          target,
          read_only: true,
          bind: { create_host_path: false },
        })),
        healthcheck: {
          test: ["CMD", "termyra-server", "healthcheck"],
          interval: "3s",
          timeout: "4s",
          retries: 15,
        },
      },
    },
    networks: { default: { external: true, name: core + "_default" } },
  };
}

export function manifest(r, core) {
  const file = join(realmPath(r.slug), "compose.json");
  writeFileSync(file, JSON.stringify(realmService(r, core), null, 2), {
    mode: 0o600,
  });
  return file;
}
export function composeRealm(r, ...args) {
  const core = project();
  // Existing containers retain the settings and secrets they started with.
  // Read the last manifest without rewriting it or interpreting a pending .env.
  const existing = ["down", "stop", "logs", "restart", "start"].includes(
    args[0],
  );
  const transient = args[0] === "run";
  const file = transient
    ? "-"
    : existing
      ? join(realmPath(r.slug), "compose.json")
      : manifest(r, core);
  if (existing && !existsSync(file) && args[0] !== "logs") return;
  const env = {
    ...process.env,
    REALM_DATABASE_PASSWORD: existing
      ? "unused"
      : readFileSync(join(realmPath(r.slug), "password"), "utf8"),
  };
  docker(
    [
      "compose",
      "--env-file",
      devNull,
      "-p",
      core + "-r-" + r.slug,
      "-f",
      file,
      ...args,
    ],
    {
      env,
      stdio: transient ? ["pipe", "inherit", "inherit"] : "inherit",
      input: transient ? JSON.stringify(realmService(r, core)) : undefined,
    },
  );
}
export function migrateDatabase(record) {
  const args = ["run", "--rm", "--no-deps", "-T"];
  if (record.slug === "accounts")
    docker([...composeFiles(config()), ...args, "accounts", "migrate"], {
      stdio: "inherit",
    });
  else composeRealm(record, ...args, "realm-" + record.slug, "migrate");
}

export function checkRunningRealms(core, records) {
  for (const r of records) {
    if (
      docker([
        "ps",
        "-q",
        "--filter",
        "label=com.docker.compose.project=" + core + "-r-" + r.slug,
        "--filter",
        "label=com.docker.compose.service=realm-" + r.slug,
      ]).trim()
    )
      requireVacant(r);
  }
}
export function requireVacant(r) {
  const row = inventory(r.slug).split("|");
  if (Number(row[3]?.split("/")[0]) > 0)
    throw Error(
      "Players connected to " + r.slug + ". Drain first and wait for logout.",
    );
}
export function verifyRealmImage(core, slug, inspect = docker) {
  return verifyImage(
    core + "-r-" + slug,
    "realm-" + slug,
    image(core, "realm"),
    inspect,
  );
}
function serviceFilters(project, service) {
  return [
    "--filter",
    "label=com.docker.compose.project=" + project,
    "--filter",
    "label=com.docker.compose.service=" + service,
  ];
}

export function runningBuild(project, service, inspect = docker) {
  // Containers retain their creation labels even when Docker no longer
  // resolves the original image index. Read both fields in one snapshot.
  const row = inspect([
    "ps",
    ...serviceFilters(project, service),
    "--format",
    '[{{json (.Label "org.opencontainers.image.version")}},{{json (.Label "org.opencontainers.image.revision")}}]',
  ]).trim();
  const [version, revision] = row && !row.includes("\n") ? JSON.parse(row) : [];
  // A 128-byte image tag plus .dev+g, a full revision and -dirty.
  const field = (value) =>
    typeof value === "string" && /^[A-Za-z0-9.+-]{1,180}$/.test(value)
      ? value
      : "unknown";
  return { version: field(version), revision: field(revision) };
}

export function verifyImage(project, service, tag, inspect = docker) {
  const id = inspect([
    "ps",
    "-q",
    "--no-trunc",
    ...serviceFilters(project, service),
  ]).trim();
  if (!/^[0-9a-f]{64}$/.test(id))
    throw Error("Expected exactly one running container for " + service);

  const expected = inspect(["image", "inspect", "-f", "{{.Id}}", tag]).trim();
  const actual = inspect([
    "container",
    "inspect",
    "-f",
    "{{.Image}}",
    id,
  ]).trim();
  const digest = /^sha256:[0-9a-f]{64}$/;
  if (!digest.test(expected) || !digest.test(actual))
    throw Error("Invalid Docker image ID for " + service);
  if (actual === expected) return;

  // Compose can retain a container when only the build attestation changed.
  // Compare the engine's actual platform manifest against the pinned index.
  const descriptor = JSON.parse(
    inspect([
      "container",
      "inspect",
      "-f",
      "{{json .ImageManifestDescriptor}}",
      id,
    ]),
  );
  const { os, architecture, variant } = descriptor?.platform ?? {};
  if (os && architecture && digest.test(descriptor.digest)) {
    const platform = [os, architecture, variant].filter(Boolean).join("/");
    const selected = inspect([
      "image",
      "inspect",
      "--platform",
      platform,
      "-f",
      "{{.Id}}",
      expected,
    ]).trim();
    if (selected === descriptor.digest) return;
  }
  throw Error(
    `Image mismatch for ${service}: expected ${tag} (${expected}), running ${actual}`,
  );
}

export async function start(r, { previous = null, recreate = false } = {}) {
  register(r, previous);
  composeRealm(
    r,
    "up",
    "-d",
    "--no-build",
    "--wait",
    ...(previous || recreate ? ["--force-recreate"] : []),
  );
  verifyRealmImage(project(), r.slug);
  for (let i = 0; i < 90; i++) {
    const row = inventory(r.slug);
    if (
      ["online", "full", "disabled", "maintenance", "draining"].includes(
        row.split("|")[2],
      )
    ) {
      console.log(row);
      return;
    }
    await wait(1000);
  }
  throw Error("Realm registration did not become ready. Inspect realm logs.");
}
export function provisionRealm(r) {
  const password = readFileSync(join(realmPath(r.slug), "password"), "utf8");
  provisionDatabase(r.db, password);
  if (
    sql(
      "game",
      `SELECT 1 FROM pg_database d JOIN pg_roles owner ON owner.oid=d.datdba
 WHERE d.datname LIKE 'termyra\\_%' AND d.datname<>'${r.db}' AND
 (has_database_privilege('${r.db}',d.oid,'CONNECT') OR has_database_privilege(owner.oid,'${r.db}','CONNECT')) LIMIT 1`,
    )
  )
    throw Error("Realm database isolation failure");
  if (
    sql(r.db, "SELECT to_regclass('public.realms')") &&
    sql(
      r.db,
      `SELECT 1 FROM realms WHERE id<>${quote(r.id)} OR ruleset<>${quote(r.ruleset)} LIMIT 1`,
    )
  )
    throw Error("Existing database belongs to a different realm or ruleset");
}

// A scheduled stop survives a container restart. Only the installation's
// explicit start or enable command clears the durable stop.
export function prepareStart(r, enable = false) {
  if (!sql(r.db, "SELECT to_regclass('public.realm_maintenance')")) return;
  sql(r.db, `UPDATE realm_maintenance SET stopped=false,
    shutdown_at=CASE WHEN stopped THEN NULL ELSE shutdown_at END,
    reason=CASE WHEN stopped THEN NULL ELSE reason END
    ${enable ? ",draining=false" : ""}
    WHERE realm=${quote(r.id)} AND (stopped OR ${enable ? "true" : "false"})`);
}

async function maskedCredential() {
  const input = process.stdin;
  if (!input.isTTY || !process.stderr.isTTY)
    throw Error("A private terminal is required for administrator credentials");
  const { emitKeypressEvents } = await import("node:readline");
  emitKeypressEvents(input);
  const read = (prompt) => new Promise((resolve, reject) => {
    let value = "";
    process.stderr.write(prompt);
    function keypress(ch, key) {
      if (key?.ctrl || key?.name === "escape" || key?.name === "return") {
        input.off("keypress", keypress);
        process.stderr.write("\n");
        if (key?.name === "return") resolve(value);
        else reject(Error("Cancelled"));
      } else if (key?.name === "backspace" && value) {
        value = [...value].slice(0, -1).join("");
        process.stderr.write("\b \b");
      } else if (ch && !/\p{Cc}/u.test(ch) && [...value].length < 129) {
        value += ch;
        process.stderr.write("*");
      }
    }
    input.on("keypress", keypress);
  });
  const raw = input.isRaw;
  input.setRawMode(true);
  input.resume();
  try {
    const first = await read("Administrator credential (15–128 characters) ");
    if ([...first].length < 15 || [...first].length > 128 ||
        first !== await read("Repeat credential "))
      throw Error("Invalid credential or mismatch");
    return first;
  } finally {
    input.setRawMode(raw);
    input.pause();
  }
}

export async function staff(r, action, options) {
  const core = project();
  const directory = realmPath(r.slug);
  const file = join(directory, "compose.json");
  if (!existsSync(file)) throw Error("Start this realm once to initialize it");
  const request = { realm: r.id, operation: action };
  if (["grant", "revoke", "admin-password"].includes(action)) {
    const [user, rank, ...extra] = options.split(/\s+/);
    const credential = action === "admin-password";
    if (
      !/^[A-Za-z][A-Za-z0-9_]{2,23}$/.test(user) ||
      extra.length ||
      (credential ? rank !== undefined : !["moderator", "administrator"].includes(rank))
    )
      throw Error("Supply a username and, only for grant or revoke, a role");
    const [owner, name] = query(
      `SELECT id,username FROM accounts WHERE username_key=lower(${quote(user)})`,
    ).split("|");
    if (!owner || !name) throw Error("Unknown account");
    Object.assign(request, { owner, name, rank });
    if (credential) request.credential = await maskedCredential();
  } else {
    const target = ["silence", "unsilence", "warn", "ban", "unban", "kick"].includes(action);
    const args = target && !/^[@#"]/.test(options) ? "@" + options : options;
    request.operation = [action, args].join(" ").trim();
  }
  const env = {
    ...process.env,
    REALM_DATABASE_PASSWORD: readFileSync(join(directory, "password"), "utf8"),
  };
  try {
    docker(
      [
        "compose", "--env-file", devNull, "-p", core + "-r-" + r.slug, "-f", file,
        "run", "--rm", "--no-deps", "-T", "realm-" + r.slug, "operator",
      ],
      { env, input: JSON.stringify(request), stdio: ["pipe", "inherit", "inherit"] },
    );
  } catch {
    throw Error("Realm operation failed");
  }
}
