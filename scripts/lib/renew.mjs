// Persist the previous authenticated fingerprint until activation is verified.
// A retry can finish either side of a stopped/replaced container boundary.
import {
  existsSync,
  readFileSync,
  writeFileSync,
  unlinkSync,
  readdirSync,
} from "node:fs";
import { X509Certificate } from "node:crypto";
import { execFileSync, spawnSync } from "node:child_process";
import { join } from "node:path";
import { generation, pki } from "./pki.mjs";
import { config } from "./config.mjs";
import { readRealm, runtimeEnv, selectIdentity } from "./runtime.mjs";
import { composeRealm, requireVacant, start } from "./realm.mjs";

export async function renew(service, force) {
  runtimeEnv();
  const root = ".runtime/pki";
  const rows = [];
  for (const name of service
    ? [service]
    : readdirSync(join(root, "services"))) {
    const dir = generation(root, name);
    const cert = new X509Certificate(readFileSync(join(dir, "tls.crt")));
    const journal = join(root, "services", name, "activating");
    if (
      !existsSync(journal) &&
      !force &&
      cert.validToDate.getTime() > Date.now() + 30 * 86400000
    ) {
      rows.push(...pki("verify", { service: name }));
      continue;
    }
    const record = name.startsWith("realm-") ? readRealm(name.slice(6)) : null;
    if (record) requireVacant(record);
    const current = cert.fingerprint256.replaceAll(":", "").toLowerCase();
    if (!existsSync(journal))
      writeFileSync(journal, current, { flag: "wx", mode: 0o600 });
    const previous = readFileSync(journal, "utf8");
    if (!/^[0-9a-f]{64}$/.test(previous))
      throw Error("Invalid pending activation for " + name);
    if (previous === current) pki("renew", { service: name, force: true });
    pki("verify", { service: name });
    if (record) {
      composeRealm(record, "stop", "-t", "15");
      await start(record, { previous });
    } else {
      selectIdentity(name);
      const files = ["compose", "-f", "compose.yaml"];
      if (
        (config().SMTP_MODE ??
          (config().SMTP_HOST ? "starttls" : "mailpit")) !== "starttls"
      )
        files.push("-f", "compose.dev.yaml");
      execFileSync(
        "docker",
        [
          ...files,
          "up",
          "-d",
          "--force-recreate",
          "--no-deps",
          "--no-build",
          "--wait",
          name,
        ],
        { stdio: "inherit" },
      );
    }
    verifyListener(name);
    const [result] = pki("verify", { service: name });
    rows.push({ ...result, changed: true });
    unlinkSync(journal);
  }
  return rows;
}

// Probe from the private Compose network without publishing a host listener.
// Keep the TLS transcript private. Only the certificate fingerprint is needed.
export function verifyListener(name) {
  const dir = generation(".runtime/pki", name);
  const cert = new X509Certificate(readFileSync(join(dir, "tls.crt")));
  const port = name === "db" ? 5432 : name === "accounts" ? 8090 : 8080;
  const result = spawnSync(
    "docker",
    [
      "compose",
      "exec",
      "-T",
      "db",
      "openssl",
      "s_client",
      "-connect",
      name + ":" + port,
      "-servername",
      name,
      "-verify_hostname",
      name,
      "-verify_return_error",
      "-CAfile",
      "/trust/ca.crt",
      "-no-CApath",
      "-no-CAstore",
      "-showcerts",
      ...(name === "db" ? ["-starttls", "postgres"] : []),
    ],
    { input: "", encoding: "utf8", timeout: 12000 },
  );
  const leaf = result.stdout?.match(
    /-----BEGIN CERTIFICATE-----[\s\S]*?-----END CERTIFICATE-----/,
  );
  if (
    result.status !== 0 ||
    !leaf ||
    new X509Certificate(leaf[0]).fingerprint256 !== cert.fingerprint256
  )
    throw Error(
      "Live TLS verification failed for " +
        name +
        ". Check DNS, listener, trust and active generation.",
    );
  return true;
}
