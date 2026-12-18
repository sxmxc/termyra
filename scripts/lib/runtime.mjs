// Operator-owned state. Keep signing material outside every service mount.
import { randomBytes, randomUUID, X509Certificate } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  readFileSync,
  readdirSync,
  renameSync,
  writeFileSync,
  symlinkSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { config, key, realms } from "./config.mjs";
import { endpoint } from "./environment.mjs";
import { generation, pki } from "./pki.mjs";
export const root = ".runtime";
const read = (file) => readFileSync(file, "utf8");
const make = (path) => mkdirSync(path, { recursive: true, mode: 0o700 });
function publish(file, value) {
  const stage = file + "." + randomUUID();
  writeFileSync(stage, value, { flag: "wx", mode: 0o600 });
  renameSync(stage, file);
}
export function checkSlug(slug) {
  if (
    typeof slug !== "string" ||
    !/^[a-z](?:[a-z0-9-]{0,46}[a-z0-9])?$/.test(slug) ||
    [
      "accounts",
      "internal",
      "admin",
      "api",
      "web",
      "db",
      "edge",
      "localhost",
      "caddy",
      "mailpit",
      "postgres",
      "default",
    ].includes(slug)
  )
    throw Error("Invalid or reserved realm slug");
  return slug;
}
export function selectIdentity(service) {
  const path = generation(join(root, "pki"), service);
  make(join(root, "services"));
  const live = join(root, "services", service);
  const tmp = live + "-" + randomUUID();
  symlinkSync(resolve(path), tmp, "junction");
  renameSync(tmp, live);
  return new X509Certificate(read(join(path, "tls.crt"))).fingerprint256
    .replaceAll(":", "")
    .toLowerCase();
}
export function runtimeEnv() {
  process.env.SERVICE_UID = String(process.getuid?.() || 65534);
  process.env.INTERNAL_CA = resolve(root, "pki/trust/ca.crt");
}
export function realmPath(slug) {
  return join(root, "realms", checkSlug(slug));
}
export function readRealm(slug) {
  const r = JSON.parse(read(join(realmPath(slug), "binding.json")));
  if (
    r.slug !== slug ||
    !/^termyra_[a-z0-9_]{1,48}$/.test(r.db) ||
    !/^[-a-z0-9]{1,48}$/.test(r.id) ||
    !["normal_v1", "hardcore_v1"].includes(r.ruleset) ||
    !Number.isInteger(r.slots) ||
    r.slots < 1 ||
    r.slots > 255 ||
    !Number.isInteger(r.capacity) ||
    r.capacity < 1 ||
    r.capacity > 65535 ||
    !/^[ -~]{1,48}$/.test(r.name)
  )
    throw Error("Invalid permanent binding");
  if (
    typeof r.name !== "string" ||
    r.name.trim() !== r.name ||
    typeof r.id !== "string" ||
    typeof r.db !== "string" ||
    r.db !== "termyra_" + slug.replaceAll("-", "_") ||
    r.db === "termyra_accounts"
  )
    throw Error("Unexpected realm database");
  if (r.endpoint !== null) {
    if (typeof r.endpoint !== "string") throw Error("Invalid endpoint");
    const url = endpoint(r.endpoint, "wss", slug);
    if (
      r.endpoint.length > 240 ||
      (url.host === new URL(config().PUBLIC_ORIGIN).host &&
        url.pathname !== "/realms/" + slug + "/ws")
    )
      throw Error("Invalid realm endpoint");
  }
  const def = JSON.parse(read(join(realmPath(slug), "realm.json")));
  if (def.realm !== r.id || def.slots !== r.slots || def.ruleset !== r.ruleset)
    throw Error("Conflicting realm definition");
  return r;
}
export function bindings() {
  return readdirSync(join(root, "realms")).map(readRealm);
}
export function provisionFiles(slug, ruleset, original) {
  const dir = realmPath(slug);
  if (!["normal_v1", "hardcore_v1"].includes(ruleset))
    throw Error("Unknown ruleset");
  const db = "termyra_" + slug.replaceAll("-", "_");
  const id = original?.realm ?? slug;
  const saved = config();
  const legacy = original ? saved[key(slug)] : undefined;
  const file = join(dir, "binding.json");
  const password = join(dir, "password");
  if (!existsSync(file)) {
    const def = original
      ? JSON.parse(read("config/realms/" + slug + ".json"))
      : { realm: id, title: slug, ruleset, slots: 5 };
    const binding = {
      slug,
      db,
      id,
      name: original?.name ?? slug[0].toUpperCase() + slug.slice(1),
      ruleset,
      slots: def.slots,
      capacity: 64,
      endpoint: saved[slug.toUpperCase() + "_PUBLIC_URL"] ?? null,
    };
    // A crash or concurrent creator must never replace a published password.
    // Stage the complete directory outside the enumerated deployment set.
    const stage = mkdtempSync(join(root, "pending-" + slug + "-"));
    try {
      publish(
        join(stage, "password"),
        legacy ?? randomBytes(32).toString("hex"),
      );
      publish(join(stage, "realm.json"), JSON.stringify(def));
      publish(join(stage, "binding.json"), JSON.stringify(binding));
      renameSync(stage, dir);
    } finally {
      rmSync(stage, { recursive: true, force: true });
    }
  }
  const r = readRealm(slug);
  if (
    r.id !== id ||
    r.db !== db ||
    r.ruleset !== ruleset ||
    !existsSync(password) ||
    (legacy && read(password) !== legacy)
  )
    throw Error("Conflicting existing realm credentials or ruleset");
  pki("enroll", { service: "realm-" + slug });
  selectIdentity("realm-" + slug);
  return r;
}
export function checkAuthority() {
  const expected = config().INTERNAL_CA_SHA256;
  const pin = join(root, "pki/root.sha256");
  if (expected && (!existsSync(pin) || read(pin) !== expected))
    throw Error("Restore the pinned internal authority from backup");
  return expected;
}
export function initializeAuthority() {
  const expected = checkAuthority();
  const pin = join(root, "pki/root.sha256");
  const rows = pki("init", { initial: ["accounts", "db", "web"] });
  if (!expected) {
    const original = read(".env");
    writeFileSync(".env.backup-" + randomUUID(), original, {
      flag: "wx",
      mode: 0o600,
    });
    publish(
      ".env",
      original.trimEnd() + "\nINTERNAL_CA_SHA256=" + read(pin) + "\n",
    );
  }
  return rows;
}
export function prepare() {
  runtimeEnv();
  initializeAuthority();
  for (const name of ["accounts", "db", "web"]) selectIdentity(name);
  make(join(root, "realms"));
  if (!existsSync(join(root, "initialized"))) {
    for (const r of realms) provisionFiles(r.service, r.ruleset, r);
    publish(join(root, "initialized"), "1");
  }
  for (const r of bindings()) selectIdentity("realm-" + r.slug);
}
