import { existsSync, readFileSync } from "node:fs";
import { parseEnv } from "node:util";

export const realms = JSON.parse(readFileSync("config/directory.json", "utf8"));
const bindings = new Set(),
  paths = new Set();
if (!Array.isArray(realms) || !realms.length)
  throw new Error("Expected initial migration realms");
for (const entry of realms) {
  if (
    typeof entry.service !== "string" ||
    !/^[a-z][a-z0-9_]{0,31}$/.test(entry.service) ||
    entry.service === "accounts" ||
    !/^\/realms\/[a-z0-9_-]+\/ws$/.test(entry.path) ||
    paths.has(entry.path) ||
    !/^[ -~]{1,48}$/.test(entry.name) ||
    entry.name.trim() !== entry.name
  )
    throw new Error(
      "Invalid service, label or duplicate path in config/directory.json",
    );
  const { realm, ruleset } = JSON.parse(
    readFileSync("config/realms/" + entry.service + ".json"),
  );
  if (
    typeof realm !== "string" ||
    !/^[a-z0-9-]{1,48}$/.test(realm) ||
    bindings.has(realm) ||
    !["normal_v1", "hardcore_v1"].includes(ruleset)
  )
    throw new Error("Invalid or duplicate binding for " + entry.service);
  bindings.add(realm);
  paths.add(entry.path);
  Object.assign(entry, { realm, ruleset });
}
export const services = ["accounts", ...realms.map((r) => r.service)];
export const key = (name) => name.toUpperCase() + "_DB_PASSWORD";
export const serviceKey = (name) => name.toUpperCase() + "_SERVICE_KEY";
export const credentials = [
  "POSTGRES_PASSWORD",
  ...services.map(key),
  ...realms.map((r) => serviceKey(r.service)),
];
export function parse(text) {
  const values = Object.create(null);
  for (const [index, line] of text.split(/\r?\n/).entries()) {
    if (/^\s*(#|$)/.test(line)) continue;
    const match = /^\s*(?:export\s+)?([A-Za-z_][A-Za-z_0-9]*)\s*=\s*(.*)$/.exec(
      line,
    );
    if (!match)
      throw new Error("Invalid .env assignment on line " + (index + 1));
    const [, name, raw] = match;
    if (name in values) throw new Error("Duplicate setting " + name);
    if (
      !/^(?:'[^']*'|"[^"\\]*"|[^'"#]*)\s*(?:#.*)?$/.test(raw) ||
      (!raw.startsWith("'") && /[$]|[^\s]#/.test(raw))
    )
      throw new Error(
        "Use a single-line literal for " +
          name +
          " and single quotes for punctuation",
      );
    values[name] = parseEnv(line)[name];
    if (values[name] === undefined || /[\r\n]/.test(values[name]))
      throw new Error("Invalid " + name);
    if (process.env[name] !== undefined && process.env[name] !== values[name])
      throw new Error("Conflicting exported setting for " + name);
  }
  for (const name of [
    "EDGE_TRUSTED_PROXIES",
    "EDGE_HTTPS_PORT",
    "SMTP_MODE",
    "REGISTRATION_MODE",
  ])
    if (!(name in values) && process.env[name] !== undefined)
      throw new Error("Unset exported setting for " + name);
  return values;
}
export function config() {
  return parse(readFileSync(".env", "utf8"));
}

export function databaseUrl(
  name,
  values = config(),
  ca = process.env.INTERNAL_CA,
) {
  if (values.DB_PORT === "off")
    throw Error("Native database access requires a loopback DB_PORT");
  const password =
    values[key(name)] ??
    (name !== "accounts" &&
    /^[a-z][a-z0-9-]*$/.test(name) &&
    existsSync(".runtime/realms/" + name + "/password")
      ? readFileSync(".runtime/realms/" + name + "/password", "utf8")
      : null);
  if (!password || /[\r\n]/.test(password))
    throw new Error("Run setup for " + name);
  return `postgres://termyra_${name.replaceAll("-", "_")}:${encodeURIComponent(password)}@127.0.0.1:${values.DB_PORT || 55432}/termyra_${name.replaceAll("-", "_")}?sslmode=verify-full&sslrootcert=${encodeURIComponent(ca || ".runtime/pki/trust/ca.crt")}`;
}

export function cleanEnvironment() {
  for (const name of Object.keys(process.env))
    if (
      /^(?:PGPASSWORD$|SMTP_|POSTGRES_|ACCOUNT_DATABASE_URL$|DATABASE_URL$|.*_DB_PASSWORD$|.*_SERVICE_KEY$)/.test(
        name,
      )
    )
      delete process.env[name];
}
