// Local Compose only. Keep the original registry as a rollback source.
import { execFileSync } from "node:child_process";
import { randomBytes, createHash, createHmac, pbkdf2Sync } from "node:crypto";
import { appendFileSync, existsSync, readFileSync, unlinkSync } from "node:fs";
import {config,key,services,databaseUrl,cleanEnvironment} from "./config.mjs";
import {run} from "./run.mjs";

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

export function provision() {
  const values = config();
  const legacy = new Map();
  const additions = {};
  // Inspect all old inputs before changing credentials or the local configuration.
  for (const name of services) {
    const file = ".env." + name;
    const db = "sud_" + name;
    const field = key(name);
    if (existsSync(file)) {
      const raw = readFileSync(file,"utf8");
      const prefix = (name==="accounts"?"ACCOUNT_DATABASE_URL":"DATABASE_URL")+"=postgres://"+db+":";
      const password = raw.trim().slice(prefix.length,prefix.length+64);
      if (raw.trim() !== prefix + password + "@127.0.0.1:55432/" + db ||
          !/^[a-f0-9]{64}$/.test(password) || (values[field] && values[field] !== password))
        throw new Error("Conflicting or nonstandard settings in " + file);
      legacy.set(file,raw);
      if (!values[field]) additions[field]=password;
    }
    if (!values[field] && !additions[field]) {
      if (sql("game", `SELECT 1 FROM pg_roles WHERE rolname='${db}'`))
        throw new Error("Restore the existing password for " + name);
      additions[field]=randomBytes(32).toString("hex");
    }
    databaseUrl(name,{...values,...additions});
    if(name!=="accounts"){
      const {realm,ruleset}=JSON.parse(readFileSync("config/realms/"+name+".json"));
      if(realm!=="local-"+name || ruleset!==name+"_v1") throw new Error("Unexpected example binding");
      if(sql("game","SELECT to_regclass('public.realms')")){
        const original=sql("game",`SELECT ruleset FROM realms WHERE id='${realm}'`);
        if(original && original!==ruleset) throw new Error("Legacy binding conflict for "+name);
      }
    }
  }
  for (const name of ["NORMAL_SERVICE_KEY","HARDCORE_SERVICE_KEY"]) {
    if (!(name in values)) additions[name]=randomBytes(32).toString("hex");
    else if(!/^[a-f0-9]{64}$/.test(values[name]))throw new Error("Restore " + name);
  }
  if (Object.keys(additions).length)
    appendFileSync(".env","\n"+Object.entries(additions).map(([k,v])=>k+"="+v+"\n").join(""));
  const saved=config();
  cleanEnvironment();
  for (const name of services) {
    const db="sud_"+name;
    const password=saved[key(name)];
    if(!sql("game",`SELECT 1 FROM pg_roles WHERE rolname='${db}'`))
      sql("game",`CREATE ROLE ${db} LOGIN PASSWORD '${verifier(password)}'`);
    if(!sql("game",`SELECT 1 FROM pg_database WHERE datname='${db}'`))
      sql("game",`CREATE DATABASE ${db} OWNER ${db}`);
    if(sql("game",`SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname='${db}'`)!==db)
      throw new Error("Unexpected database owner");
    sql("game",`REVOKE CONNECT ON DATABASE ${db} FROM PUBLIC`);
    // Force TCP (not socket trust) and pass the password only through stdin.
    execFileSync("docker",["compose","exec","-T","db","sh","-ec",
      'IFS= read -r PGPASSWORD; export PGPASSWORD; psql -X -h db -U "$1" -d "$1" -c "SELECT 1"',
      "verify",db],{input:password+"\n",stdio:["pipe","ignore","inherit"]});
    if(process.argv.includes("--base") || process.argv.includes("--database-only"))continue;
    const variable=name==="accounts"?"ACCOUNT_DATABASE_URL":"DATABASE_URL";
    process.env[variable]=databaseUrl(name,saved);
    process.env.REALM_CONFIG="config/realms/"+name+".json";
    run("cargo","run","--locked","-p",name==="accounts"?"account-service":"server","--","migrate");
    delete process.env[variable];
    if(name!=="accounts"){
      const id="local-"+name;
      if(sql("game","SELECT to_regclass('public.realms')") && sql("game",`SELECT 1 FROM realms WHERE id='${id}'`))
        sql(db,`SET ROLE ${db}; INSERT INTO realms VALUES ('${id}','${name}_v1') ON CONFLICT DO NOTHING;`);
      if(sql(db,`SELECT count(*) FROM realms WHERE id<>'${id}' OR ruleset<>'${name}_v1'`)!=="0")
        throw new Error("Unexpected realm binding in "+db);
    }
  }
  if(sql("game",`SELECT count(*) FROM pg_roles r CROSS JOIN pg_database d
      WHERE r.rolname IN ('sud_accounts','sud_normal','sud_hardcore')
      AND d.datname IN ('sud_accounts','sud_normal','sud_hardcore')
      AND has_database_privilege(r.rolname,d.datname,'CONNECT')<>(r.rolname=d.datname)`)!=="0")
    throw new Error("Cross-service database permissions");
  for(const [file,original] of legacy) {
    if(readFileSync(file,"utf8")!==original)throw new Error("Configuration changed during setup");
    unlinkSync(file);
  }
}
