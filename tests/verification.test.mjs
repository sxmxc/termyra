import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import { hostedChanges, localChanges, selectChecks } from "../scripts/lib/verification.mjs";

test("select the union of affected consumers without repeating checks", () => {
  const checks = (...paths) => selectChecks(paths).checks;
  assert.deepEqual(checks(), []);
  assert.deepEqual(checks("README.md"), ["fast"]);
  for (const path of ["apps/client/AGENTS.md", ".codex/agents/engine-developer.toml"])
    assert.deepEqual(checks(path), ["fast", "agents"]);
  for (const path of ["content/play/dialogue/brin.yaml", "content/backgrounds/artisan.json",
    "content/items/weapons.json", "content/play/enemies/rat.json"]) {
    const plan = checks(path);
    assert.ok(plan.includes("content"), path);
    assert.ok(!plan.some(x => ["ci", "tools", "deployment", "accounts", "server"].includes(x)));
  }
  assert.ok(checks("content/classes/mage/class.json").includes("preview"));
  assert.ok(checks("content/play/dialogue/edric.yaml").includes("server"));
  assert.ok(checks("scripts/version.mjs").includes("versions"));
  assert.deepEqual(checks("docs/development.md"), ["fast"]);
  for (const [group, paths] of Object.entries({
    docs: ["docs/src/content/docs/index.md", "crates/content/examples/reference.rs"],
    client: ["apps/web/public/platform.js", "apps/client/src/main.rs"],
    accounts: ["apps/accounts/src/main.rs"],
    server: ["apps/server/src/lib.rs", "migrations/001.sql"],
    deployment: ["Caddyfile", "compose.yaml", "scripts/setup.mjs", "apps/web/Dockerfile", "apps/web/nginx.conf"],
    tools: ["scripts/release.mjs", ".github/workflows/images.yml"],
    ci: ["crates/engine/src/lib.rs"],
  })) for (const path of paths) assert.ok(checks(path).includes(group), path);
  assert.deepEqual(checks("apps/web/public/index.html", "apps/client/src/main.rs",
    "apps/server/src/main.rs"), ["fast", "client", "server"]);
  for (const path of ["Cargo.lock", "apps/server/Cargo.toml", "crates/protocol/src/lib.rs",
    "crates/game-types/src/lib.rs", ".github/workflows/check.yml", "unknown/input"]) {
    const plan = selectChecks(["README.md", path]);
    assert.ok(plan.reason && plan.checks.includes("ci") && plan.checks.includes("deployment"), path);
  }
});

function repository(t) {
  const cwd = mkdtempSync(join(tmpdir(), "termyra-verify-"));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const git = (...args) => execFileSync("git", args, { cwd, encoding: "utf8" }).trim();
  const write = (path, data = "initial") => {
    mkdirSync(join(cwd, dirname(path)), { recursive: true });
    writeFileSync(join(cwd, path), data);
  };
  function commit() {
    git("add", ".");
    git("-c", "user.name=Test", "-c", "user.email=test@example.org",
      "-c", "commit.gpgsign=false", "commit", "-qm", "fixture");
    return git("rev-parse", "HEAD");
  }
  git("init", "-qb", "main");
  write("README.md");
  write("apps/client/source");
  return { cwd, git, write, commit, base: commit() };
}

test("local comparison includes each Git layer and both sides of moves", t => {
  const { cwd, git, write, commit, base } = repository(t);
  git("remote", "add", "origin", ".");
  git("update-ref", "refs/remotes/origin/main", base);
  assert.deepEqual(localChanges(undefined, cwd).paths, []);
  write("committed");
  commit();
  write("staged");
  git("add", "staged");
  write("README.md", "unstaged");
  write("new\nfile");
  mkdirSync(join(cwd, "apps/server"));
  renameSync(join(cwd, "apps/client/source"), join(cwd, "apps/server/source"));
  git("add", "apps");
  rmSync(join(cwd, "committed"));
  assert.deepEqual(localChanges(undefined, cwd).paths.sort(),
    ["README.md", "apps/client/source", "apps/server/source", "committed", "new\nfile", "staged"]);
  assert.ok(localChanges("bad-base", cwd).reason);
});

test("verified ancestors cover cancelled and failed commits, PR merges and API failures", async t => {
  const { cwd, git, write, commit, base } = repository(t);
  const context = { cwd, repository: "owner/project", branch: "main", event: "push" };
  const run = { head_sha: base, event: "push", head_branch: "main", status: "completed",
    conclusion: "success", repository: { full_name: context.repository }, path: ".github/workflows/check.yml" };
  let runs = [];
  const api = t.mock.method(globalThis, "fetch", async () => Response.json({ workflow_runs: runs }));
  const hosted = (args = {}) => hostedChanges({ ...context, ...args });
  assert.ok((await hosted()).reason);
  git("checkout", "-qb", "other");
  write("diverged");
  const diverged = commit();
  git("checkout", "-q", "main");
  write("apps/server/src/store.rs");
  const first = commit();
  write("README.md", "docs");
  const head = commit();
  runs = [{ ...run, head_sha: first, conclusion: "cancelled" },
    { ...run, head_sha: first, conclusion: "failure" }, run];
  const push = await hosted();
  assert.equal(push.base, base);
  assert.deepEqual(push.paths, ["README.md", "apps/server/src/store.rs"]);
  assert.deepEqual(selectChecks(push.paths), selectChecks(localChanges(base, cwd).paths));
  assert.deepEqual((await hosted({ event: "pull_request", base })).paths, push.paths);
  assert.ok((await hosted({ event: "pull_request", base: diverged })).reason);
  for (const override of [{ head_sha: diverged }, { head_sha: "0".repeat(40) },
    { path: "other" }, { head_branch: "other" }, { repository: { full_name: "other/project" } },
    { event: "pull_request" }, { status: "in_progress" }]) {
    runs = [{ ...run, ...override }];
    assert.ok((await hosted()).reason);
  }
  runs = [{ ...run, event: "schedule", head_sha: head }];
  assert.deepEqual((await hosted({ event: "schedule" })).paths, []);
  assert.ok((await hosted({ event: "workflow_dispatch" })).reason);
  runs[0].conclusion = "failure";
  assert.ok((await hosted({ event: "schedule" })).reason);
  api.mock.mockImplementation(async () => new Response("", { status: 503 }));
  assert.ok((await hosted()).reason);
  api.mock.mockImplementation(async () => { throw Error("offline"); });
  assert.ok((await hosted()).reason);
});

test("empty plans skip execution and a failing selected check fails the command", t => {
  const { cwd, write, commit } = repository(t);
  for (const dir of ["scripts", "config", "tests/support"])
    cpSync(dir, join(cwd, dir), { recursive: true });
  write("tests/static.test.mjs", 'throw Error("selected check failed");');
  commit();
  const env = { ...process.env };
  delete env.NODE_TEST_CONTEXT; // Run the child CLI as an independent test runner.
  const verify = (...args) => spawnSync(process.execPath,
    ["scripts/check.mjs", "--changed", "HEAD", ...args], { cwd, env, encoding: "utf8" });
  const empty = verify();
  assert.equal(empty.status, 0, empty.stderr);
  assert.match(empty.stdout, /No changes/);
  write("README.md", "new text");
  const dry = verify("--dry-run");
  assert.equal(dry.status, 0, dry.stderr);
  assert.match(dry.stdout, /fast/);
  const failed = verify();
  assert.equal(failed.status, 1);
  assert.match(failed.stdout + failed.stderr, /static.test.mjs/);
  assert.doesNotMatch(failed.stdout, /Verification passed/);
});
