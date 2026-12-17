// Operator-only PKI. A generation is immutable once published. Only mount the
// selected generation of an individual service and the public trust directory.
import { execFileSync } from "node:child_process";
import { randomBytes, X509Certificate, createPrivateKey } from "node:crypto";
import {
  mkdirSync,
  readFileSync,
  writeFileSync,
  renameSync,
  existsSync,
  readdirSync,
  lstatSync,
  mkdtempSync,
  unlinkSync,
  openSync,
  closeSync,
} from "node:fs";
import { isIP } from "node:net";
import { join } from "node:path";

const day = 86400000;
const read = (file) => readFileSync(file, "utf8");
const id = () => randomBytes(16).toString("hex");
const write = (file, value) =>
  writeFileSync(file, value, { mode: 0o600, flag: "wx" });
function directory(path) {
  mkdirSync(path, { recursive: true, mode: 0o700 });
  const st = lstatSync(path);
  if (!st.isDirectory() || (process.platform !== "win32" && st.mode & 0o077))
    throw Error("Require an owner-only directory at " + path);
}
function openssl(...args) {
  try {
    return execFileSync("openssl", args, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
      timeout: 15000,
    }).trim();
  } catch {
    throw Error(
      "OpenSSL " +
        args[0] +
        " failed. Check OpenSSL 3, certificate identity, lifetime and file permissions.",
    );
  }
}
function validate(name) {
  if (
    !/^(accounts|db|web|realm-[a-z][a-z0-9-]{0,46}[a-z0-9]|realm-[a-z])$/.test(
      name,
    )
  )
    throw Error("Invalid service identity");
}
function san(name, aliases) {
  validate(name);
  if (!Array.isArray(aliases) || aliases.length > 16)
    throw Error("Invalid aliases");
  return [name, ...aliases]
    .map((host) => {
      if (typeof host !== "string" || host.length > 253)
        throw Error("Invalid certificate name");
      if (isIP(host)) return "IP:" + host;
      if (
        !host
          .split(".")
          .every((s) => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(s))
      )
        throw Error("Invalid certificate DNS name");
      return "DNS:" + host;
    })
    .join(",");
}
function keyPair(dir) {
  const key = join(dir, "tls.key");
  openssl(
    "genpkey",
    "-algorithm",
    "EC",
    "-pkeyopt",
    "ec_paramgen_curve:P-256",
    "-out",
    key,
  );
  return key;
}
function inspect(cert, key) {
  const st = lstatSync(key);
  if (!st.isFile() || (process.platform !== "win32" && st.mode & 0o077))
    throw Error("Unsafe or missing private key");
  const x = new X509Certificate(read(cert));
  if (!x.checkPrivateKey(createPrivateKey(read(key))))
    throw Error("Private key mismatch");
  return x;
}
function rootAt(dir) {
  const ca = join(dir, "trust/ca.crt"),
    key = join(dir, "issuer/tls.key");
  const x = inspect(ca, key);
  if (
    !x.ca ||
    !x.verify(x.publicKey) ||
    x.fingerprint256 !== read(join(dir, "root.sha256"))
  )
    throw Error("Internal authority mismatch. Restore protected state.");
  openssl("verify", "-trusted", ca, "-check_ss_sig", "-x509_strict", ca);
  return { ca, key, x };
}
function bootstrap(dir) {
  const stage = mkdtempSync(dir + "-init-");
  for (const path of ["issuer", "trust", "services"])
    directory(join(stage, path));
  const key = keyPair(join(stage, "issuer")),
    ca = join(stage, "trust/ca.crt");
  openssl(
    "req",
    "-new",
    "-x509",
    "-key",
    key,
    "-sha256",
    "-days",
    "3650",
    "-set_serial",
    "0x" + id(),
    "-subj",
    "/CN=Realm internal CA " + id(),
    "-addext",
    "basicConstraints=critical,CA:TRUE,pathlen:0",
    "-addext",
    "keyUsage=critical,keyCertSign,cRLSign",
    "-out",
    ca,
  );
  write(
    join(stage, "root.sha256"),
    new X509Certificate(read(ca)).fingerprint256,
  );
  rootAt(stage);
  renameSync(stage, dir);
}
export function generation(dir, name) {
  validate(name);
  const base = join(dir, "services", name);
  const code = read(join(base, "active"));
  if (!/^[a-f0-9]{32}$/.test(code))
    throw Error("Invalid certificate generation");
  return join(base, code);
}
function verify(root, name, path, aliases) {
  const cert = join(path, "tls.crt");
  const x = inspect(cert, join(path, "tls.key"));
  const client = name.startsWith("realm-") || name === "accounts";
  if (
    x.ca ||
    !x.checkHost(name, { subject: "never", wildcards: false }) ||
    !x.verify(root.x.publicKey)
  )
    throw Error("Invalid service certificate for " + name);
  const expected = san(name, aliases).split(",");
  if (x.subjectAltName.split(", ").length !== expected.length)
    throw Error("Unexpected service certificate names");
  for (const host of [name, ...aliases]) {
    if (
      !(isIP(host)
        ? x.checkIP(host)
        : x.checkHost(host, { subject: "never", wildcards: false }))
    )
      throw Error("Missing service name");
  }
  for (const purpose of client ? ["sslserver", "sslclient"] : ["sslserver"]) {
    openssl(
      "verify",
      "-trusted",
      root.ca,
      "-x509_strict",
      "-verify_hostname",
      name,
      "-purpose",
      purpose,
      cert,
    );
  }
  if (
    x.keyUsage?.length !== (client ? 2 : 1) ||
    !x.keyUsage.includes("1.3.6.1.5.5.7.3.1") ||
    (client && !x.keyUsage.includes("1.3.6.1.5.5.7.3.2"))
  )
    throw Error("Invalid extended key usage");
  return x;
}
function issue(dir, root, name, aliases) {
  const subject = san(name, aliases);
  if (root.x.validToDate.getTime() < Date.now() + 91 * day)
    throw Error("Plan root rotation before issuing more certificates");
  const base = join(dir, "services", name),
    code = id(),
    stage = join(base, code);
  directory(base);
  directory(stage);
  const key = keyPair(stage);
  const ext = join(stage, "extensions");
  write(
    ext,
    [
      "basicConstraints=critical,CA:FALSE",
      "keyUsage=critical,digitalSignature",
      "extendedKeyUsage=serverAuth" +
        (name === "accounts" || name.startsWith("realm-") ? ",clientAuth" : ""),
      "subjectAltName=" + subject,
      "authorityKeyIdentifier=keyid",
      "subjectKeyIdentifier=hash",
      "",
    ].join("\n"),
  );
  openssl(
    "x509",
    "-new",
    "-force_pubkey",
    publicKey(key, stage),
    "-subj",
    "/CN=" + name,
    "-CA",
    root.ca,
    "-CAkey",
    root.key,
    "-set_serial",
    "0x" + id(),
    "-days",
    "90",
    "-sha256",
    "-extfile",
    ext,
    "-out",
    join(stage, "tls.crt"),
  );
  write(join(stage, "aliases.json"), JSON.stringify(aliases));
  const x = verify(root, name, stage, aliases);
  const pending = join(base, "pending-" + code);
  write(pending, code);
  renameSync(pending, join(base, "active"));
  return x;
}
function publicKey(key, stage) {
  const file = join(stage, "public.pem");
  openssl("pkey", "-in", key, "-pubout", "-out", file);
  return file;
}
export function pki(
  action,
  {
    home = ".runtime",
    service,
    initial = [],
    aliases = [],
    force = false,
  } = {},
) {
  if (
    !["init", "status", "verify", "renew", "export-ca", "enroll"].includes(
      action,
    )
  )
    throw Error("Unknown PKI operation");
  if (service) validate(service);
  const dir = join(home, "pki");
  const mutate = ["init", "renew", "enroll"].includes(action);
  if (action === "init") directory(home);
  const lock = join(home, "pki.lock");
  if (mutate) closeSync(openSync(lock, "wx", 0o600));
  try {
    if (action === "init" && !existsSync(dir)) {
      if (readdirSync(home).some((f) => f !== "pki.lock"))
        throw Error(
          "Existing deployment without PKI. Restore the signing state.",
        );
      bootstrap(dir);
    }
    const root = rootAt(dir);
    if (action === "export-ca") return read(root.ca);
    const services = join(dir, "services");
    const names = new Set(readdirSync(services));
    if (action === "init") for (const name of initial) names.add(name);
    if (action === "enroll") {
      validate(service);
      if (!names.has(service)) issue(dir, root, service, aliases);
      names.add(service);
    }
    if (service && !names.has(service)) throw Error("Unknown service");
    const rows = [];
    for (const name of service ? [service] : names) {
      validate(name);
      const base = join(services, name);
      let changed = false;
      if (action === "init" && !existsSync(base)) {
        issue(dir, root, name, name === "db" ? ["127.0.0.1", "localhost"] : []);
        changed = true;
      }
      const path = generation(dir, name);
      const configured = JSON.parse(read(join(path, "aliases.json")));
      if (action === "enroll" && san(name, aliases) !== san(name, configured))
        throw Error("Existing identity has different aliases");
      let x = inspect(join(path, "tls.crt"), join(path, "tls.key"));
      if (
        action === "renew" &&
        (force || x.validToDate.getTime() - Date.now() <= 30 * day)
      ) {
        if (
          !x.verify(root.x.publicKey) ||
          !x.checkHost(name, { subject: "never", wildcards: false })
        )
          throw Error("Existing identity mismatch");
        x = issue(dir, root, name, configured);
        changed = true;
      } else x = verify(root, name, path, configured);
      const days = Math.floor((x.validToDate.getTime() - Date.now()) / day);
      rows.push({
        service: name,
        issuer: x.issuer,
        expires: x.validToDate.toISOString(),
        days,
        renew: days <= 30,
        verified: true,
        changed,
      });
    }
    return rows;
  } finally {
    if (mutate) unlinkSync(lock);
  }
}
