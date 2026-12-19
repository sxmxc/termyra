import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import {
  mkdtempSync,
  cpSync,
  existsSync,
  renameSync,
  readFileSync,
  readdirSync,
  statSync,
  writeFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { credentials, parse } from "../scripts/lib/config.mjs";
import { composeFiles, plan, reconcile } from "../scripts/lib/environment.mjs";

test("preserve credentials and comments, migrate aliases once, validate without writes", (t) => {
  t.mock.method(console, "log", () => {});
  const cwd = process.cwd(),
    dir = mkdtempSync(join(tmpdir(), "termyra-env-"));
  try {
    process.chdir(dir);
    const secrets = credentials
      .map((k) => k + "=" + randomBytes(32).toString("hex"))
      .join("\n");
    const old =
      secrets +
      "\nEDGE_INGRESS_KEY=" +
      randomBytes(32).toString("hex") +
      "\n# Keep me\nPUBLIC_HOST=game.lan:9443\nPUBLIC_BIND=192.0.2.1\nCOMPOSE_PATH_SEPARATOR=:\nCOMPOSE_FILE=compose.yaml:compose.dev.yaml\n";
    writeFileSync(".env", old);
    assert.throws(() => reconcile({ check: true }), /Reconcile/);
    assert.deepEqual(readdirSync("."), [".env"]);
    reconcile({});
    const migrated = readFileSync(".env", "utf8"),
      values = parse(migrated);
    assert.ok(
      migrated.includes("# Keep me") && !migrated.includes("COMPOSE_FILE"),
    );
    assert.ok(!("EDGE_INGRESS_KEY" in values));
    assert.equal(values.PUBLIC_ORIGIN, "https://game.lan:9443");
    assert.equal(values.HTTPS_PORT, "9443");
    for (const k of credentials) assert.ok(values[k] === parse(old)[k]);
    const backup = readdirSync(".").find((f) => f.startsWith(".env.backup-"));
    assert.ok(readFileSync(backup, "utf8") === old);
    if (process.platform !== "win32")
      assert.equal(statSync(backup).mode & 0o077, 0);
    reconcile({ check: true });
    reconcile({});
    assert.equal(readdirSync(".").length, 2);
    assert.ok(migrated === readFileSync(".env", "utf8"));
    writeFileSync(
      ".env",
      migrated + "\nEDGE_HTTPS_PORT=8443\nEDGE_TRUSTED_PROXIES=192.0.2.10/32\n",
    );
    const original = readFileSync(".env", "utf8");
    reconcile({ check: true });
    assert.equal(readFileSync(".env", "utf8"), original);
    reconcile({});
    const secured = readFileSync(".env", "utf8");
    assert.equal(parse(secured).EDGE_HTTPS_PORT, "8443");
    assert.equal(secured, original);
    reconcile({ check: true });
    reconcile({});
    assert.equal(readFileSync(".env", "utf8"), secured);
    for (const invalid of [
      "PUBLIC_ORIGIN=https://other",
      "PUBLIC_HOST=wrong.test",
      "SOMETHING=1",
      "GAME_ABBR=SEVEN77",
      "GAME_ABBR=BAD!",
      "NORMAL_PUBLIC_URL=ws://normal/ws",
      "NORMAL_PUBLIC_URL=wss://web/ws",
      "HARDCORE_PUBLIC_URL=wss://caddy/ws",
      "SMTP_MODE=local",
    ]) {
      assert.throws(() => plan(migrated + invalid));
    }

    assert.throws(
      () => plan("PUBLIC_ORIGIN=https://game.example\nHTTPS_PORT=9443"),
      /HTTPS_PORT/,
    );
    assert.throws(() => plan("NORMAL_SERVICE_KEY="), /Invalid/);
  } finally {
    process.chdir(cwd);
    rmSync(dir, { recursive: true });
  }
});

test("explicit SMTP mode matches the selected delivery credentials", () => {
  assert.equal(plan("SMTP_MODE=mailpit").values.SMTP_MODE, "mailpit");
  assert.throws(() => plan("SMTP_MODE=starttls"), /SMTP_HOST/);
  const relay =
    "SMTP_MODE=starttls\nSMTP_HOST=smtp.example.org\nSMTP_FROM=user@example.org\nSMTP_USERNAME=test\nSMTP_PASSWORD=test";
  assert.equal(plan(relay).values.SMTP_MODE, "starttls");
  for (const smtp of ["", relay])
    for (const db of ["off", "55432"])
      for (const http of ["8088", "off"]) {
        const { values } = plan(
          [smtp, "DB_PORT=" + db, "HTTP_PORT=" + http].join("\n"),
        );
        const files = composeFiles(values);
        assert.equal(files.includes("compose.mailpit.yaml"), !smtp);
        assert.equal(files.includes("compose.db.yaml"), db !== "off");
        assert.equal(files.includes("compose.http.yaml"), http !== "off");
        assert.ok(files.includes("compose.yaml"));
      }
});

test("dynamic provisioning preserves the pin, original credentials and conflicting bindings", async (t) => {
  const { prepare, provisionFiles, checkSlug } =
    await import("../scripts/lib/runtime.mjs");
  const cwd = process.cwd();
  const dir = mkdtempSync(join(tmpdir(), "termyra-bindings-"));
  t.after(() => {
    process.chdir(cwd);
    rmSync(dir, { recursive: true, force: true });
  });
  cpSync("config", join(dir, "config"), { recursive: true });
  process.chdir(dir);
  writeFileSync(
    ".env",
    "PUBLIC_ORIGIN=https://game.example\nNORMAL_DB_PASSWORD=original\n",
  );
  prepare();
  assert.equal(
    readFileSync(".runtime/realms/normal/password", "utf8"),
    "original",
  );
  const original = readFileSync(".env", "utf8");
  const binding = provisionFiles("north-pass", "normal_v1");
  assert.equal(binding.db, "termyra_north_pass");
  const secret = readFileSync(".runtime/realms/north-pass/password", "utf8");
  assert.deepEqual(provisionFiles("north-pass", "normal_v1"), binding);
  assert.throws(
    () => provisionFiles("north-pass", "hardcore_v1"),
    /Conflicting/,
  );
  for (const name of ["accounts", "normal/../db", "north_pass", "a-", "A", "-"])
    assert.throws(() => checkSlug(name));
  assert.equal(
    readFileSync(".runtime/realms/north-pass/password", "utf8"),
    secret,
  );
  assert.equal(readFileSync(".env", "utf8"), original);
  renameSync(".runtime", "recovery");
  assert.throws(prepare, /Restore the pinned/);
  assert.equal(existsSync(".runtime"), false);
});

test("gateway publication and trust are independent of the advertised port", () => {
  const base =
    "PUBLIC_ORIGIN=https://termyra.voidmoose.net\nEDGE_BIND=192.0.2.50\nEDGE_HTTPS_PORT=8443\nHTTP_PORT=off\n";
  const { values, missing } = plan(
    base + "EDGE_TRUSTED_PROXIES='192.0.2.10/32 2001:db8::/64'",
  );
  assert.equal(values.HTTPS_PORT, "443");
  assert.equal(values.EDGE_HTTPS_PORT, "8443");
  assert.equal(values.HTTP_PORT, "off");
  assert.deepEqual(missing, ["POSTGRES_PASSWORD", "ACCOUNTS_DB_PASSWORD"]);
  for (const invalid of [
    "private_ranges",
    "0.0.0.0/0",
    "192.0.2.9/33",
    "::/129",
    "localhost",
    "192.0.2.1/1/2",
  ])
    assert.throws(
      () => plan(base + "EDGE_TRUSTED_PROXIES=" + invalid),
      /EDGE_TRUSTED_PROXIES/,
    );
  assert.throws(() => plan(base.replace("8443", "65536")), /ports/);
});
