// Local Compose only. Keep the original registry as a rollback source.
import { execFileSync } from "node:child_process";
import { randomBytes, createHash, createHmac, pbkdf2Sync } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { run } from "./run.mjs";

function sql(database, input) {
  return execFileSync("docker", ["compose", "exec", "-T", "db", "psql",
    "-XqAt", "-v", "ON_ERROR_STOP=1", "-U", "game", "-d", database],
    {input, encoding:"utf8", stdio:["pipe","pipe","inherit"]}).trim();
}

// Provision only a SCRAM verifier in SQL, never a plaintext password.
function verifier(password) {
  const salt = randomBytes(16);
  const key = pbkdf2Sync(password, salt, 4096, 32, "sha256");
  const derive = label => createHmac("sha256", key).update(label).digest();
  const stored = createHash("sha256").update(derive("Client Key")).digest("base64");
  return `SCRAM-SHA-256$4096:${salt.toString("base64")}$${stored}:${derive("Server Key").toString("base64")}`;
}

const bindings = sql("game", "SELECT to_regclass('public.realms')") ?
  new Map(sql("game", "SELECT id, ruleset FROM realms").split("\n").map(row => row.split("|"))) : new Map();
const realms = ["normal", "hardcore"].map(name => {
  const {realm, ruleset} = JSON.parse(readFileSync(`config/realms/${name}.json`));
  if (realm !== "local-" + name || ruleset !== name + "_v1" ||
      (bindings.has(realm) && bindings.get(realm) !== ruleset))
    throw new Error("Unexpected binding for " + name);
  return name;
});

for (const name of ["accounts", ...realms]) {
  const db = "sud_" + name;
  const file = ".env." + name;
  const variable = name === "accounts" ? "ACCOUNT_DATABASE_URL" : "DATABASE_URL";
  const target = "@127.0.0.1:55432/" + db;
  const prefix = variable + "=postgres://" + db + ":";
  try {
    writeFileSync(file, prefix + randomBytes(32).toString("hex") + target + "\n",
      { flag:"wx", mode:0o600 });
  } catch (error) {
    if (error.code !== "EEXIST") throw error;
  }
  const line = readFileSync(file,"utf8").trim();
  const password = line.slice(prefix.length, -target.length);
  if (!/^[a-f0-9]{64}$/.test(password) || line !== prefix + password + target)
    throw new Error("Unexpected configuration in " + file);
  if (!sql("game", `SELECT 1 FROM pg_roles WHERE rolname='${db}'`))
    sql("game", `CREATE ROLE ${db} LOGIN PASSWORD '${verifier(password)}'`);
  if (!sql("game", `SELECT 1 FROM pg_database WHERE datname='${db}'`))
    sql("game", `CREATE DATABASE ${db} OWNER ${db}`);
  if (sql("game", `SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname='${db}'`) !== db)
    throw new Error("Unexpected database owner");
  sql("game", `REVOKE CONNECT ON DATABASE ${db} FROM PUBLIC`);
  process.env[variable] = line.slice(variable.length + 1);
  if (name === "accounts") {
    run("cargo","run","--locked","-p","account-service","--","migrate");
    delete process.env.ACCOUNT_DATABASE_URL;
  } else {
    process.env.REALM_CONFIG = `config/realms/${name}.json`;
    run("cargo","run","--locked","-p","server","--","migrate");
    const id = "local-" + name;
    if (bindings.has(id)) {
      sql(db, `SET ROLE ${db}; INSERT INTO realms VALUES ('${id}','${name}_v1') ON CONFLICT DO NOTHING;`);
      if (sql(db, `SELECT ruleset FROM realms WHERE id='${id}'`) !== bindings.get(id))
        throw new Error("Existing target conflicts with " + id);
    }
  }
}
