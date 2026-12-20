import { bindings } from "./runtime.mjs";
// Local Compose only.
import { execFileSync } from "node:child_process";
import { randomBytes, createHash, createHmac, pbkdf2Sync } from "node:crypto";
import {
  closeSync,
  existsSync,
  fstatSync,
  fsyncSync,
  linkSync,
  lstatSync,
  mkdirSync,
  openSync,
  readFileSync,
  readSync,
  realpathSync,
  unlinkSync,
} from "node:fs";
import { config } from "./config.mjs";

// Resolve the same project as compose.yaml without interpreting pending
// service settings. Project overrides belong in the shell, never in .env.
export function project() {
  if (
    process.env.COMPOSE_FILE ||
    process.env.COMPOSE_PATH_SEPARATOR ||
    process.env.COMPOSE_ENV_FILES ||
    (existsSync(".env") &&
      /^\s*(?:export\s+)?COMPOSE_PROJECT_NAME\s*=/m.test(
        readFileSync(".env", "utf8"),
      ))
  )
    throw Error(
      "Unset Compose file selectors and use only a shell COMPOSE_PROJECT_NAME",
    );
  const name =
    process.env.COMPOSE_PROJECT_NAME ??
    readFileSync("compose.yaml", "utf8").match(
      /^name: ([a-z0-9_-]+)\s*$/m,
    )?.[1];
  if (!name || !/^[a-z0-9][a-z0-9_-]*$/.test(name))
    throw Error("Check the Compose project name");
  return name;
}

const docker = (...args) =>
  execFileSync("docker", args, { encoding: "utf8" }).trim();

let databaseContainer;
export function container({ refresh = false } = {}) {
  // A publication change can replace PostgreSQL after the vacancy check.
  if (databaseContainer && !refresh) return databaseContainer;
  const core = project();
  const id = docker(
    "ps",
    "--no-trunc",
    "-q",
    "--filter",
    "label=com.docker.compose.project=" + core,
    "--filter",
    "label=com.docker.compose.service=db",
  );
  if (!/^[a-f0-9]{64}$/.test(id))
    throw Error(
      "Expected one running database for " +
        core +
        ". Check Docker context and project.",
    );
  const [dir, volume] = docker(
    "inspect",
    "--format",
    '{{index .Config.Labels "com.docker.compose.project.working_dir"}}\n{{range .Mounts}}{{if eq .Destination "/var/lib/postgresql"}}{{.Name}}{{end}}{{end}}',
    id,
  ).split(/\r?\n/);
  if (
    !dir ||
    realpathSync(dir) !== realpathSync(".") ||
    volume !== core + "_data"
  )
    throw Error(
      "Database ownership mismatch. Check the checkout, Docker project and data volume.",
    );
  requireVolume(core);
  databaseContainer = id;
  return id;
}

export function requireVolume(core) {
  if (
    docker(
      "volume",
      "inspect",
      "--format",
      '{{index .Labels "com.docker.compose.project"}}/{{index .Labels "com.docker.compose.volume"}}',
      core + "_data",
    ) !==
    core + "/data"
  )
    throw Error("Expected the existing project data volume");
}

export function backup(realm) {
  const id = container();
  mkdirSync("backups", { recursive: true, mode: 0o700 });
  const dir = lstatSync("backups");
  if (
    !dir.isDirectory() ||
    (process.getuid && (dir.uid !== process.getuid() || dir.mode & 0o077))
  )
    throw Error("Use an operator-owned private backups directory (0700)");
  const path =
    "backups/" +
    (realm ? realm.slug + "-" : "") +
    Date.now() +
    (realm ? ".dump" : ".sql");
  const temp = path + ".partial";
  const fd = openSync(temp, "wx", 0o600);
  try {
    try {
      const dump = realm
        ? ["pg_dump", "-Fc", "-U", "game", realm.db]
        : ["pg_dumpall", "-U", "game"];
      execFileSync("docker", ["exec", id, ...dump], {
        stdio: ["ignore", fd, "inherit"],
      });
      fsyncSync(fd);
      if (!fstatSync(fd).size) throw Error("PostgreSQL returned an empty dump");
    } finally {
      closeSync(fd);
    }
    const input = openSync(temp, "r");
    try {
      if (realm) {
        execFileSync("docker", ["exec", "-i", id, "pg_restore", "--file=-"], {
          stdio: [input, "ignore", "inherit"],
        });
      } else {
        const size = fstatSync(input).size;
        const tail = Buffer.alloc(Math.min(size, 1024));
        readSync(input, tail, 0, tail.length, size - tail.length);
        if (
          !tail
            .toString()
            .includes("-- PostgreSQL database cluster dump complete")
        )
          throw Error("Incomplete PostgreSQL cluster dump");
      }
    } finally {
      closeSync(input);
    }
    // Publish only a complete file. Never overwrite an earlier backup.
    linkSync(temp, path);
  } finally {
    unlinkSync(temp);
  }
  console.log(realm ? "Protected backup" : "Private cluster dump", path);
  return path;
}

export function sql(database, input) {
  return execFileSync(
    "docker",
    [
      "exec",
      "-i",
      container(),
      "psql",
      "-XqAt",
      "-v",
      "ON_ERROR_STOP=1",
      "-U",
      "game",
      "-d",
      database,
    ],
    { input, encoding: "utf8", stdio: ["pipe", "pipe", "inherit"] },
  ).trim();
}

// Provision only a SCRAM verifier in SQL, never a plaintext password.
export function verifier(password) {
  const salt = randomBytes(16);
  const key = pbkdf2Sync(password, salt, 4096, 32, "sha256");
  const derive = (label) => createHmac("sha256", key).update(label).digest();
  const stored = createHash("sha256")
    .update(derive("Client Key"))
    .digest("base64");
  return `SCRAM-SHA-256$4096:${salt.toString("base64")}$${stored}:${derive("Server Key").toString("base64")}`;
}

export function passwordFor({ slug }) {
  return slug === "accounts"
    ? config().ACCOUNTS_DB_PASSWORD
    : readFileSync(".runtime/realms/" + slug + "/password", "utf8");
}

export function provision(migrate) {
  const records = [{ slug: "accounts", db: "termyra_accounts" }, ...bindings()];
  for (const record of records) {
    const { slug: name, db, id, ruleset } = record;
    provisionDatabase(db, passwordFor(record));
    if (!migrate) continue;
    migrate(record);
    if (name !== "accounts") {
      if (
        sql(
          db,
          `SELECT count(*) FROM realms WHERE id<>'${id}' OR ruleset<>'${ruleset}'`,
        ) !== "0"
      )
        throw new Error("Unexpected realm binding in " + db);
    }
  }
  const names = records.map(({ db }) => `'${db}'`).join(",");
  if (
    sql(
      "game",
      `SELECT count(*) FROM pg_roles r CROSS JOIN pg_database d
      WHERE r.rolname IN (${names})
      AND d.datname IN (${names})
      AND has_database_privilege(r.rolname,d.datname,'CONNECT')<>(r.rolname=d.datname)`,
    ) !== "0"
  )
    throw new Error("Cross-service database permissions");
}

export function provisionDatabase(db, password) {
  if (
    !/^termyra_[a-z0-9_]{1,48}$/.test(db) ||
    !password ||
    /[\r\n]/.test(password)
  )
    throw Error("Invalid database binding");
  if (!sql("game", `SELECT 1 FROM pg_roles WHERE rolname='${db}'`))
    sql("game", `CREATE ROLE ${db} LOGIN PASSWORD '${verifier(password)}'`);
  if (!sql("game", `SELECT 1 FROM pg_database WHERE datname='${db}'`))
    sql("game", `CREATE DATABASE ${db} OWNER ${db}`);
  if (
    sql(
      "game",
      `SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname='${db}'`,
    ) !== db
  )
    throw new Error("Unexpected database owner");
  if (
    sql(
      "game",
      `SELECT 1 FROM pg_database, aclexplode(coalesce(datacl,acldefault('d',datdba)))
    WHERE datname='${db}' AND grantee=0 AND privilege_type='CONNECT'`,
    )
  )
    sql("game", `REVOKE CONNECT ON DATABASE ${db} FROM PUBLIC`);
  verifyRole(db, password);
}

export function verifyRole(db, password) {
  // Force TCP (not socket trust) and pass the password only through stdin.
  execFileSync(
    "docker",
    [
      "exec",
      "-i",
      container(),
      "sh",
      "-ec",
      'IFS= read -r PGPASSWORD; export PGPASSWORD; PGSSLMODE=verify-full PGSSLROOTCERT=/trust/ca.crt psql -X -h db -U "$1" -d "$1" -c "SELECT 1"',
      "verify",
      db,
    ],
    { input: password + "\n", stdio: ["pipe", "ignore", "inherit"] },
  );
  if (
    sql(
      "game",
      `SELECT 1 FROM pg_roles WHERE rolname='${db}' AND (rolsuper OR rolcreaterole OR rolcreatedb OR rolreplication OR rolbypassrls)`,
    )
  )
    throw Error("Unsafe database role");
}
