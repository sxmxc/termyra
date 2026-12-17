import { readFileSync } from "node:fs";
import { parseEnv } from "node:util";

export const services = ["accounts","normal","hardcore"];
export const key = name => name.toUpperCase() + "_DB_PASSWORD";
export function config() {
  const text = readFileSync(".env","utf8");
  const values = parseEnv(text);
  for (const name of ["POSTGRES_PASSWORD",...services.map(key),"NORMAL_SERVICE_KEY","HARDCORE_SERVICE_KEY"]) {
    if (text.match(new RegExp("^\\s*(?:export\\s+)?" + name + "\\s*=", "gm"))?.length > 1 ||
        (process.env[name] && process.env[name] !== values[name]))
      throw new Error("Conflicting setting for " + name);
  }
  return values;
}
export function databaseUrl(name, values = config()) {
  const password = values[key(name)];
  if (!password || /[\r\n]/.test(password)) throw new Error("Run setup for " + name);
  return `postgres://sud_${name}:${encodeURIComponent(password)}@127.0.0.1:${values.DB_PORT || 55432}/sud_${name}`;
}

export function cleanEnvironment() {
  for (const name of Object.keys(process.env))
    if (/^(?:PGPASSWORD$|SMTP_|POSTGRES_|ACCOUNT_DATABASE_URL$|DATABASE_URL$|.*_DB_PASSWORD$|.*_SERVICE_KEY$)/.test(name))
      delete process.env[name];
}
