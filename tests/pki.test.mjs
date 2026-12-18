import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  copyFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { connect, createServer, checkServerIdentity } from "node:tls";
import { once } from "node:events";
import { pki, generation } from "../scripts/lib/pki.mjs";
function deployment(t) {
  const home = mkdtempSync(join(tmpdir(), "termyra-test-"));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  const initial = ["db", "web", "accounts", "realm-one", "realm-two"];
  const run = (action, service, force = false) =>
    pki(action, { home, service, initial, force });
  const file = (name, f) => join(generation(join(home, "pki"), name), f);
  assert.ok(run("init").every((row) => row.verified && row.changed));
  return { home, run, file };
}
test("no-op and targeted renewal preserve established trust and unrelated identities", (t) => {
  const { run, file, home } = deployment(t);
  const ca = run("export-ca");
  assert.match(ca, /^-----BEGIN CERTIFICATE-----/);
  assert.doesNotMatch(ca, /PRIVATE/);
  const db = file("db", "tls.crt"),
    before = file("realm-one", "tls.crt");
  for (const action of ["init", "renew", "verify"])
    assert.ok(run(action).every((r) => !r.changed));
  assert.equal(run("renew", "realm-one", true)[0].changed, true);
  assert.notEqual(before, file("realm-one", "tls.crt"));
  assert.equal(db, file("db", "tls.crt"));
  assert.equal(ca, run("export-ca"));
  assert.throws(() => run("renew", "../web"));
  assert.throws(() =>
    pki("enroll", {
      home,
      service: "realm-test",
      aliases: ["a, DNS:accounts"],
    }),
  );
  copyFileSync(file("realm-one", "tls.key"), file("realm-two", "tls.key"));
  assert.throws(() => run("verify", "realm-two"), /mismatch/);
  const key = join(home, "pki/issuer/tls.key");
  renameSync(key, key + ".saved");
  assert.throws(() => run("init"));
  assert.equal(readFileSync(join(home, "pki/trust/ca.crt"), "utf8"), ca);
});
test("TLS authenticates the server and binds a trusted peer to the expected realm", async (t) => {
  const { run, file } = deployment(t);
  const tls = (name) => ({
    ca: run("export-ca"),
    key: readFileSync(file(name, "tls.key")),
    cert: readFileSync(file(name, "tls.crt")),
  });
  const server = createServer(
    { ...tls("accounts"), requestCert: true, rejectUnauthorized: true },
    (socket) => {
      const wrong = checkServerIdentity(
        "realm-one",
        socket.getPeerCertificate(),
      );
      socket.end(wrong ? "denied" : "accepted");
    },
  );
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => server.close());
  async function probe(name, servername, overrides = {}) {
    const socket = connect({
      ...tls(name),
      host: "127.0.0.1",
      port: server.address().port,
      servername,
      ...overrides,
    });
    try {
      return String((await once(socket, "data"))[0]);
    } finally {
      socket.destroy();
    }
  }
  assert.equal(await probe("realm-one", "accounts"), "accepted");
  assert.equal(await probe("realm-two", "accounts"), "denied");
  await assert.rejects(probe("realm-one", "web"), {
    code: "ERR_TLS_CERT_ALTNAME_INVALID",
  });
  await assert.rejects(probe("realm-one", "accounts", { ca: [] }));
});

test("expired and foreign realm certificates cannot establish private trust", (t) => {
  const { home, file } = deployment(t);
  const other = deployment(t);
  const verify = (cert, ...args) =>
    spawnSync(
      "openssl",
      [
        "verify",
        "-trusted",
        join(home, "pki/trust/ca.crt"),
        "-purpose",
        "sslclient",
        "-verify_hostname",
        "realm-one",
        ...args,
        cert,
      ],
      { encoding: "utf8" },
    );
  const cert = file("realm-one", "tls.crt");
  assert.equal(verify(cert).status, 0);
  const expired = verify(
    cert,
    "-attime",
    String(Math.ceil(Date.now() / 1000) + 91 * 86400),
  );
  assert.notEqual(expired.status, 0);
  assert.match(expired.stderr, /expired/);
  assert.notEqual(verify(other.file("realm-one", "tls.crt")).status, 0);
});
