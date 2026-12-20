import { randomBytes, randomUUID } from "node:crypto";
import { execFileSync } from "node:child_process";
import {
  existsSync,
  readFileSync,
  writeFileSync,
  renameSync,
  chmodSync,
} from "node:fs";
import { isIPv4, isIP } from "node:net";
import { credentials, key, parse, realms, services } from "./config.mjs";

function requireSetting(ok, message) {
  if (!ok) throw new Error(message);
}
function port(value) {
  return /^[1-9][0-9]{0,4}$/.test(value) && Number(value) <= 65535;
}
export function endpoint(text, scheme, name) {
  let url;
  try {
    url = new URL(text);
  } catch {
    throw new Error("Invalid " + name);
  }
  requireSetting(
    url.protocol === scheme + ":" &&
      !url.username &&
      !url.password &&
      !url.hash &&
      !url.search &&
      port(url.port || "443") &&
      /^[a-z0-9.-]+$/.test(url.hostname) &&
      ![
        "0.0.0.0",
        "db",
        "edge",
        "web",
        "caddy",
        "mailpit",
        ...services,
      ].includes(url.hostname) &&
      (scheme === "https" ? url.origin : url.href) === text,
    "Expected canonical public " + scheme + " address in " + name,
  );
  return url;
}

export function gateway(values) {
  const port = new URL(values.PUBLIC_ORIGIN).port || "443";
  const published = values.EDGE_HTTPS_PORT ?? port;
  const proxies = values.EDGE_TRUSTED_PROXIES || "";
  const ranges = proxies ? proxies.split(" ") : [];
  requireSetting(
    ranges.length <= 32 &&
      ranges.every((range) => {
        const [ip, prefix, ...rest] = range.split("/");
        const family = isIP(ip);
        return (
          family &&
          !ip.includes("%") &&
          !rest.length &&
          (prefix === undefined ||
            (/^[1-9][0-9]{0,2}$/.test(prefix) &&
              Number(prefix) <= (family === 4 ? 32 : 128)))
        );
      }),
    "EDGE_TRUSTED_PROXIES expects up to 32 space-separated IPs or CIDRs with nonzero prefixes",
  );
  return { published, proxies, indirect: !!proxies || published !== port };
}

// Mailpit stays the default, including installations with dormant relay fields.
export function externalMail(values) {
  return values.SMTP_MODE === "starttls";
}

export function composeFiles(values) {
  const files = ["compose", "-f", "compose.yaml"];
  if (values.DB_PORT !== "off") files.push("-f", "compose.db.yaml");
  if (!externalMail(values)) files.push("-f", "compose.mailpit.yaml");
  if (values.HTTP_PORT !== "off") files.push("-f", "compose.http.yaml");
  return files;
}

export function plan(text) {
  const values = parse(text);

  const updates = {},
    removed = new Set();
  function set(name, value) {
    if (!(name in values)) updates[name] = values[name] = value;
    else requireSetting(values[name] === value, "Conflict in " + name);
  }
  for (const [name, allowed] of Object.entries({
    COMPOSE_FILE: [
      "compose.yaml",
      "compose.yaml:compose.dev.yaml",
      "compose.yaml;compose.dev.yaml",
    ],
    COMPOSE_PATH_SEPARATOR: [":", ";"],
  })) {
    if (name in values) {
      requireSetting(
        allowed.includes(values[name]),
        "Custom " + name + " must be migrated manually",
      );
      removed.add(name);
    }
  }
  for (const [old, name] of Object.entries({
    PUBLIC_HOST: "PUBLIC_ORIGIN",
    PUBLIC_BIND: "EDGE_BIND",
    VITE_GAME_TITLE: "GAME_TITLE",
  })) {
    if (old in values) {
      set(name, old === "PUBLIC_HOST" ? "https://" + values[old] : values[old]);
      removed.add(old);
    }
  }
  if (!values.PUBLIC_ORIGIN && !("PUBLIC_ORIGIN" in values)) {
    const p = values.HTTPS_PORT ?? "8443";
    set("PUBLIC_ORIGIN", "https://localhost" + (p === "443" ? "" : ":" + p));
  }
  const origin = endpoint(values.PUBLIC_ORIGIN, "https", "PUBLIC_ORIGIN");
  set("HTTPS_PORT", origin.port || "443");
  for (const [k, v] of Object.entries({
    EDGE_BIND: "127.0.0.1",
    HTTP_PORT: "8088",
    TLS_ISSUER: "internal",
    DB_PORT: "55432",
    MAIL_SMTP_PORT: "1025",
    MAIL_UI_PORT: "8025",
  }))
    if (!(k in values)) set(k, v);
  requireSetting(
    isIPv4(values.EDGE_BIND),
    "EDGE_BIND must be a host IPv4 address",
  );
  const { published } = gateway(values);
  const ports = [
    ...(values.HTTP_PORT === "off" ? [] : ["HTTP_PORT"]),
    ...(values.DB_PORT === "off" ? [] : ["DB_PORT"]),
    ...(externalMail(values) ? [] : ["MAIL_UI_PORT", "MAIL_SMTP_PORT"]),
  ].map((k) => values[k]);
  ports.push(published);
  requireSetting(
    ports.every(port) &&
      new Set(ports).size === ports.length &&
      !["80", "2018"].includes(values.HTTPS_PORT),
    "Invalid or conflicting published ports",
  );
  const mail = /^[A-Za-z0-9._+-]+@[A-Za-z0-9.-]+$/;
  requireSetting(
    values.TLS_ISSUER === "internal" ||
      (mail.test(values.TLS_ISSUER) &&
        origin.hostname.includes(".") &&
        !isIPv4(origin.hostname)),
    "TLS_ISSUER requires internal or a contact email and public domain",
  );
  requireSetting(
    ["open", "invite", "closed"].includes(values.REGISTRATION_MODE ?? "open"),
    "Invalid REGISTRATION_MODE",
  );
  if ("GAME_ABBR" in values)
    requireSetting(
      /^[A-Za-z0-9]{1,6}$/.test(values.GAME_ABBR),
      "Invalid GAME_ABBR",
    );
  if ("GAME_TITLE" in values)
    requireSetting(
      /^[ -~]{1,48}$/.test(values.GAME_TITLE) &&
        values.GAME_TITLE.trim() === values.GAME_TITLE,
      "Invalid GAME_TITLE",
    );
  requireSetting(
    ["mailpit", "starttls"].includes(values.SMTP_MODE ?? "mailpit"),
    "Invalid SMTP_MODE",
  );
  if (externalMail(values)) {
    for (const k of [
      "SMTP_HOST",
      "SMTP_FROM",
      "SMTP_USERNAME",
      "SMTP_PASSWORD",
    ])
      requireSetting(values[k]?.trim(), "SMTP_MODE=starttls requires " + k);
    requireSetting(
      mail.test(values.SMTP_FROM) &&
        port(values.SMTP_PORT ?? "587") &&
        /^[a-zA-Z0-9.-]+$/.test(values.SMTP_HOST),
      "Invalid SMTP settings",
    );
  }
  const sources = new Set(),
    urls = new Set();
  for (const realm of realms) {
    const k = realm.service.toUpperCase() + "_PUBLIC_URL";
    const url = endpoint(
      values[k] ?? "wss://" + origin.host + realm.path,
      "wss",
      k,
    );
    requireSetting(
      !urls.has(url.href) &&
        (url.host !== origin.host || url.pathname === realm.path),
      "Duplicate or unrouted " + k,
    );
    urls.add(url.href);
    if (values[k]) sources.add(url.origin);
  }
  if ("REALM_CONNECT_SOURCES" in values) {
    requireSetting(
      values.REALM_CONNECT_SOURCES.split(/\s+/).every((v) => sources.has(v)),
      "Review deprecated REALM_CONNECT_SOURCES against configured public URLs",
    );
    removed.add("REALM_CONNECT_SOURCES");
  }
  if ("INTERNAL_CA_SHA256" in values)
    requireSetting(
      /^(?:[A-F0-9]{2}:){31}[A-F0-9]{2}$/.test(values.INTERNAL_CA_SHA256),
      "Invalid private CA fingerprint",
    );
  const allowed = new Set([
    "INTERNAL_CA_SHA256",
    "EDGE_HTTPS_PORT",
    "EDGE_TRUSTED_PROXIES",
    "EDGE_INGRESS_KEY",
    ...credentials,
    ...Object.keys(updates),
    ...removed,
    "PUBLIC_ORIGIN",
    "HTTPS_PORT",
    "HTTP_PORT",
    "EDGE_BIND",
    "TLS_ISSUER",
    "REGISTRATION_MODE",
    "GAME_TITLE",
    "GAME_ABBR",
    "DB_PORT",
    "MAIL_UI_PORT",
    "MAIL_SMTP_PORT",
    "SMTP_MODE",
    "SMTP_HOST",
    "SMTP_FROM",
    "SMTP_PORT",
    "SMTP_USERNAME",
    "SMTP_PASSWORD",
    ...realms.map((r) => r.service.toUpperCase() + "_PUBLIC_URL"),
  ]);
  for (const k of Object.keys(values))
    requireSetting(allowed.has(k), "Unknown or deprecated .env setting " + k);
  const missing = ["POSTGRES_PASSWORD", "ACCOUNTS_DB_PASSWORD"].filter(
    (k) => !(k in values),
  );
  // Retire the short-lived proxy setting through the protected backup path.
  if ("EDGE_INGRESS_KEY" in values) removed.add("EDGE_INGRESS_KEY");
  const unique = new Set();
  for (const k of credentials) {
    if (!(k in values)) continue;
    requireSetting(
      values[k].trim() &&
        (!k.endsWith("_KEY") || /^[a-f0-9]{64}$/i.test(values[k])),
      "Invalid or empty " + k,
    );
    requireSetting(
      !unique.has(values[k]),
      "Credentials must be distinct for " + k,
    );
    unique.add(values[k]);
  }
  return { updates, removed, missing, values };
}

// Compose resolves the actual project and volume name, including project overrides.
// Never log its model or pass credentials as arguments.
function initialized(candidates) {
  const opts = {
    env: { ...process.env, ...candidates },
    stdio: ["ignore", "pipe", "pipe"],
    encoding: "utf8",
  };
  try {
    const model = JSON.parse(
      execFileSync(
        "docker",
        ["compose", "-f", "compose.yaml", "config", "--format", "json"],
        opts,
      ),
    );
    return execFileSync(
      "docker",
      ["volume", "ls", "--format", "{{.Name}}"],
      opts,
    )
      .split(/\r?\n/)
      .includes(model.volumes.data.name);
  } catch {
    throw new Error(
      "Cannot establish database volume state. Check Docker and Compose configuration.",
    );
  }
}

// The operator template is also the layout for generated files. Keep raw
// assignments (including quotes and inline comments) and retain local notes.
const template = readFileSync(
  new URL("../../.env.example", import.meta.url),
  "utf8",
);
const divider = "# " + "-".repeat(60);
function sectioned(original, updates, removed) {
  const assignments = new Map();
  const sections = template
    .trimEnd()
    .split(/\n(?=# -{60}\n# [^\n]+\n# -{60}\n)/);
  const headings = sections.slice(1).map((s) => s.split("\n")[1].slice(2));
  const notes = new Map();
  let heading = "";
  for (const line of original.split(/\r?\n/)) {
    const name = /^\s*(?:export\s+)?(\w+)\s*=/.exec(line)?.[1];
    if (name) {
      if (!removed.has(name)) assignments.set(name, line);
    } else if (headings.includes(line.slice(2))) heading = line.slice(2);
    else if (
      line.trim() &&
      !/^#[- =]+$/.test(line) &&
      !template.split("\n").includes(line)
    ) {
      if (!notes.has(heading)) notes.set(heading, []);
      notes.get(heading).push(line);
    }
  }
  for (const [name, value] of Object.entries(updates)) {
    const quoted = value.includes("'") ? '"' + value + '"' : "'" + value + "'";
    assignments.set(name, name + "=" + quoted);
  }
  const rendered = sections.map((section, i) => {
    const label = headings[i - 1] ?? "";
    const lines = section
      .trimEnd()
      .split("\n")
      .map((line) => {
        if (label === "Deployment examples") return line;
        const name = /^(?:# )?([A-Z][A-Z0-9_]*)=/.exec(line)?.[1];
        if (!assignments.has(name)) return line;
        const raw = assignments.get(name);
        assignments.delete(name);
        return raw;
      });
    const suffix = {
      "Database credentials": "_DB_PASSWORD",
      "Internal service credentials": "_SERVICE_KEY",
      "Realm endpoints": "_PUBLIC_URL",
    }[label];
    if (suffix)
      for (const [name, raw] of assignments)
        if (name.endsWith(suffix)) {
          lines.push(raw);
          assignments.delete(name);
        }
    if (notes.has(label)) lines.push("", ...notes.get(label));
    return lines.join("\n");
  });
  requireSetting(
    !assignments.size,
    "Unplaced configuration keys. Update .env.example.",
  );
  return rendered.join("\n\n") + "\n";
}

export function reconcile({ check }) {
  requireSetting(
    !process.env.COMPOSE_FILE && !process.env.COMPOSE_PATH_SEPARATOR,
    "Unset exported Compose file selectors",
  );
  const exists = existsSync(".env");
  const original = exists ? readFileSync(".env", "utf8") : "";
  const planned = plan(original);
  const { updates, removed, missing, values } = planned;
  const legacy = new Map();
  for (const name of services) {
    const file = ".env." + name;
    if (!existsSync(file)) continue;
    const raw = readFileSync(file, "utf8"),
      db = "termyra_" + name;
    const prefix =
      (name === "accounts" ? "ACCOUNT_DATABASE_URL" : "DATABASE_URL") +
      "=postgres://" +
      db +
      ":";
    const password = raw.trim().slice(prefix.length, prefix.length + 64);
    requireSetting(
      raw.trim() === prefix + password + "@127.0.0.1:55432/" + db &&
        /^[a-f0-9]{64}$/.test(password) &&
        (!values[key(name)] || values[key(name)] === password),
      "Conflicting legacy " + file,
    );
    legacy.set(file, raw);
    if (!values[key(name)]) updates[key(name)] = password;
  }
  const changes = [
    ...removed,
    ...Object.keys(updates),
    ...missing,
    ...legacy.keys(),
  ];
  if (check) {
    requireSetting(
      !changes.length,
      "Reconcile settings with just setup: " + changes.join(", "),
    );
    return { values };
  }
  if (missing.length) {
    const fresh = {};
    for (const k of missing)
      fresh[k] = updates[k] ?? randomBytes(32).toString("hex");
    if (initialized(fresh))
      for (const k of missing)
        requireSetting(
          updates[k],
          "Existing volume detected. Restore " + k + " from backup.",
        );
    Object.assign(updates, fresh);
  }
  const needsLayout = !["Loopback ports", "Development services"].some(
    (title) => original.includes(divider + "\n# " + title + "\n" + divider),
  );
  if (changes.length || needsLayout) {
    const next = sectioned(original, updates, removed);
    const result = plan(next);
    requireSetting(!result.missing.length, "Incomplete configuration");
    const id = randomUUID();
    const write = (file, data) =>
      writeFileSync(file, data, { flag: "wx", mode: 0o600 });
    if (exists) {
      requireSetting(
        readFileSync(".env", "utf8") === original,
        "Configuration changed during setup",
      );
      write(".env.backup-" + id, original);
      console.log("Protected backup .env.backup-" + id);
    }
    for (const [file, data] of legacy)
      write(".env.backup-" + id + "-" + file.slice(5), data);
    write(".env.next-" + id, next);
    renameSync(".env.next-" + id, ".env");
    console.log(
      "Reconciled",
      changes.length ? changes.join(", ") : "section layout",
    );
  }
  if (process.platform !== "win32") chmodSync(".env", 0o600);
  return { values, legacy };
}
