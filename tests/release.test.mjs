import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

test("publish only missing manifest tags to a disposable origin and retry safely", (t) => {
  const root = mkdtempSync(join(tmpdir(), "termyra-release-test-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const cwd = join(root, "source");
  const remote = join(root, "origin.git");
  mkdirSync(cwd);
  const env = {
    ...Object.fromEntries(
      Object.entries(process.env).filter(
        ([k]) => !k.startsWith("GIT_") && !k.startsWith("COMPOSE_"),
      ),
    ),
    COMPOSE_PROJECT_NAME: "release-test",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: join(root, "empty"),
    GIT_ALLOW_PROTOCOL: "file",
  };
  const run = (cmd, ...args) =>
    execFileSync(cmd, args, {
      cwd,
      env,
      stdio: "pipe",
      encoding: "utf8",
    }).trim();
  const git = (...args) => run("git", ...args);
  const release = (...args) =>
    run(process.execPath, "scripts/release.mjs", ...args, "--no-build");
  const tags = () => git("ls-remote", "--tags", "--refs", "origin");
  git("init", "-q", "-b", "main");
  git("init", "-q", "--bare", remote);
  git("remote", "add", "origin", remote);
  git("config", "user.name", "Rehearsal");
  git("config", "user.email", "test@example.invalid");
  for (const file of [
    "scripts/release.mjs",
    "scripts/lib",
    ".env.example",
    "config/directory.json",
    "config/realms",
    "compose.yaml",
  ]) {
    cpSync(file, join(cwd, file), { recursive: true });
  }
  let lock = "";
  for (const [app, v] of [
    ["client", "1.2.3-rc.1"],
    ["server", "0.4.0"],
    ["accounts", "0.1.0"],
  ]) {
    mkdirSync(join(cwd, "apps", app), { recursive: true });
    const pkg = 'name = "termyra-' + app + '"\nversion = "' + v + '"\n';
    writeFileSync(join(cwd, "apps", app, "Cargo.toml"), "[package]\n" + pkg);
    lock += "[[package]]\n" + pkg;
  }
  writeFileSync(join(cwd, "Cargo.lock"), lock);
  git("add", ".");
  git("commit", "-qm", "test: initial revision");
  assert.throws(() => release(), /synchronize/);
  git("push", "origin", "main");
  assert.match(
    run(process.execPath, "scripts/release.mjs", "--dry-run"),
    /Publish termyra-client-v1.2.3-rc.1/,
  );
  assert.match(
    run(
      process.execPath,
      "scripts/release.mjs",
      "server",
      "0.4.0",
      "--dry-run",
    ),
    /release-test-realm:infra/,
  );
  assert.equal(git("tag"), "");
  assert.equal(tags(), "");
  assert.throws(() => release("client", "1.2.3"), /must match/);
  assert.throws(() => release("client,server", "0.4.0"), /Usage/);
  assert.throws(() => release("bogus"), /Usage/);
  assert.throws(() => release("server,server"), /Usage/);
  git("switch", "-qc", "other");
  assert.throws(() => release(), /clean main/);
  git("switch", "-q", "main");
  writeFileSync(join(cwd, "untracked"), "dirty");
  assert.throws(() => release(), /clean main/);
  git("add", ".");
  assert.throws(() => release(), /clean main/);
  git("restore", "--staged", "untracked");
  rmSync(join(cwd, "untracked"));
  writeFileSync(join(cwd, "Cargo.lock"), lock.replace("0.4.0", "0.4.1"));
  git("commit", "-qam", "test: stale lock");
  git("push", "origin", "main");
  assert.throws(() => release(), /Cargo.lock/);
  assert.equal(git("tag"), "");
  assert.equal(tags(), "");
  writeFileSync(join(cwd, "Cargo.lock"), lock);
  git("commit", "-qam", "test: restore lock");
  git("push", "origin", "main");
  git("tag", "-a", "unrelated", "-m", "unrelated");
  git("config", "push.followTags", "true");
  release("accounts", "0.1.0");
  const original = tags();
  assert.match(original, /^[a-f0-9]+\s+refs\/tags\/termyra-accounts-v0\.1\.0$/);
  git("commit", "--allow-empty", "-qm", "test: coordinated release");
  git("push", "--no-follow-tags", "origin", "main");
  // A remote without atomic push support must receive no tags.
  git("-C", remote, "config", "receive.advertiseAtomic", "false");
  assert.throws(() => release(), /git push/);
  assert.equal(tags(), original);
  git("-C", remote, "config", "--unset", "receive.advertiseAtomic");
  // Git can filter hidden refs before the transaction. A retry must
  // preserve any accepted tag and finish the missing publication.
  const client = git("rev-parse", "refs/tags/termyra-client-v1.2.3-rc.1");
  git(
    "-C",
    remote,
    "config",
    "receive.hideRefs",
    "refs/tags/termyra-server-v0.4.0",
  );
  assert.throws(() => release(), /git push/);
  assert.ok(tags().includes(original));
  assert.doesNotMatch(tags(), /termyra-server/);
  const pending = git("rev-parse", "refs/tags/termyra-server-v0.4.0");
  git("-C", remote, "config", "--unset", "receive.hideRefs");
  assert.match(release(), /Reuse termyra-accounts/);
  const published = tags();
  assert.ok(published.includes(original));
  assert.ok(published.includes(client));
  assert.ok(published.includes(pending));
  assert.equal(published.split("\n").length, 3);
  for (const tag of ["termyra-client-v1.2.3-rc.1", "termyra-server-v0.4.0"]) {
    assert.equal(git("cat-file", "-t", tag), "tag");
    assert.equal(git("rev-parse", tag + "^{}"), git("rev-parse", "HEAD"));
  }
  assert.doesNotMatch(release("client,server"), /Publish/);
  assert.equal(tags(), published);
  git("tag", "-f", "-a", "termyra-accounts-v0.1.0", "-m", "conflict");
  assert.throws(() => release(), /Conflicting tag/);
  assert.equal(tags(), published);
});
