import { bindings, realmPath } from "./runtime.mjs";
// Local Compose only. Keep the original registry as a rollback source.
import { execFileSync } from "node:child_process";
import { randomBytes, createHash, createHmac, pbkdf2Sync } from "node:crypto";
import { readFileSync, unlinkSync } from "node:fs";
import { config, realms, databaseUrl, cleanEnvironment } from "./config.mjs";
import { run } from "./run.mjs";

let databaseContainer;
function container() {
  databaseContainer ??= execFileSync("docker", ["compose", "ps", "-q", "db"], {
    encoding: "utf8",
  }).trim();
  if (!/^[a-f0-9]{64}$/.test(databaseContainer))
    throw Error("Start the core database first");
  return databaseContainer;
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

export function provision(legacy) {
  for (const { realm, ruleset } of realms) {
    if (sql("game", "SELECT to_regclass('public.realms')")) {
      const original = sql(
        "game",
        `SELECT ruleset FROM realms WHERE id='${realm}'`,
      );
      if (original && original !== ruleset)
        throw new Error("Legacy binding conflict for " + realm);
    }
  }
  const saved = config();
  cleanEnvironment();
  const records = [{ slug: "accounts", db: "termyra_accounts" }, ...bindings()];
  for (const { slug: name, db, id, ruleset } of records) {
    const password =
      name === "accounts"
        ? saved.ACCOUNTS_DB_PASSWORD
        : readFileSync(".runtime/realms/" + name + "/password", "utf8");
    provisionDatabase(db, password);
    if (
      process.argv.includes("--base") ||
      process.argv.includes("--database-only")
    )
      continue;
    const variable =
      name === "accounts" ? "ACCOUNT_DATABASE_URL" : "DATABASE_URL";
    process.env[variable] = databaseUrl(name, saved);
    if (id) process.env.REALM_CONFIG = realmPath(name) + "/realm.json";
    run(
      "cargo",
      "run",
      "--locked",
      "-p",
      name === "accounts" ? "termyra-accounts" : "termyra-server",
      "--",
      "migrate",
    );
    delete process.env[variable];
    if (name !== "accounts") {
      if (
        sql("game", "SELECT to_regclass('public.realms')") &&
        sql("game", `SELECT 1 FROM realms WHERE id='${id}'`)
      )
        sql(
          db,
          `SET ROLE ${db}; INSERT INTO realms VALUES ('${id}','${ruleset}') ON CONFLICT DO NOTHING;`,
        );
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
  for (const [file, original] of legacy) {
    if (readFileSync(file, "utf8") !== original)
      throw new Error("Configuration changed during setup");
    unlinkSync(file);
  }
}

export function provisionDatabase(db, password) {
  if (!/^termyra_[a-z0-9_]{1,48}$/.test(db) || !password || /[\r\n]/.test(password))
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
  sql("game", `REVOKE CONNECT ON DATABASE ${db} FROM PUBLIC`);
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
