import {
  cpSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { components, hasPrerelease, nextVersion, parseVersion, releaseTag } from "../scripts/lib/versions.mjs";
import { runningBuild, verifyRealmImage } from "../scripts/lib/realm.mjs";

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { passed, proseOnly } from "../scripts/lib/verification.mjs";
import { testEnvironment, validate } from "./support/isolation.mjs";

test("reject ambiguous selectors and strip inherited endpoints", () => {
  for (const key of [
    "DATABASE_URL",
    "COMPOSE_FILE",
    "DOCKER_CONTEXT",
    "DOCKER_HOST",
    "COMPOSE_PROJECT_NAME",
    "PGHOST",
  ])
    assert.throws(() => testEnvironment({ [key]: "live" }));
  assert.deepEqual(
    testEnvironment({
      PUBLIC_ORIGIN: "live",
      ACCOUNT_CA: "live",
      NORMAL_PUBLIC_URL: "live",
      PATH: "ok",
    }),
    { PATH: "ok" },
  );
});
test("cleanup eligibility requires private project, mounts, tags and volumes", () => {
  const name = "termyratest" + "a".repeat(24);
  const model = {
    name,
    networks: { default: { name: name + "_default" } },
    volumes: { data: { name: name + "_data" } },
    services: {},
  };
  validate(model, name, ".");
  assert.throws(() => validate(model, "another", "."));
  for (const service of [
    { container_name: "db" },
    { build: {}, image: "termyra-realm:local" },
    { volumes: [{ type: "bind", source: "." }] },
  ])
    assert.throws(() =>
      validate({ ...model, services: { normal: service } }, name, "."),
    );
  model.volumes.data.name = "termyra_data";
  assert.throws(() => validate(model, name, "."));
});

const source = (file) => readFileSync(file, "utf8");
test("public help and invalid arguments work before setup and cannot run external tools", () => {
  const dir = mkdtempSync(join(tmpdir(), "termyra-help-"));
  try {
    for (const file of ["scripts", "config", ".env.example", "tests/support"])
      cpSync(file, join(dir, file), { recursive: true });
    for (const tool of [
      "setup",
      "distribution",
      "release",
      "db-reset",
      "version",
      "dev",
      "stack",
      "web",
      "realm",
      "pki",
      "check",
      "lib/account-types",
      "lib/static",
    ]) {
      const file = "scripts/" + tool + ".mjs";
      const invoke = (...args) =>
        spawnSync(process.execPath, [file, ...args], {
          cwd: dir,
          env: { PATH: "" },
          encoding: "utf8",
        });
      const help = invoke("--help");
      assert.equal(help.status, 0, help.stderr);
      assert.match(help.stdout, /Usage:/);
      if (!tool.startsWith("lib/"))
        assert.ok(source("scripts/README.md").includes(file));
      const invalid = {
        setup: ["--base", "--database-only"],
        dev: ["normal", "migarte"],
        stack: ["down", "--volumes"],
        web: ["down", "--volumes"],
        realm: ["create", "../db", "normal_v1"],
        pki: ["renew", "../db"],
        check: ["--fast", "--deployment"],
      }[tool];
      assert.equal(invoke(...(invalid ?? ["--typo"])).status, 1);
      if (tool === "check")
        for (const args of [
          ["--deployment", "typo"],
          ["--integration", "server", "--typo"],
          ["--unit", "cli", "--help"],
        ])
          assert.equal(invoke(...args).status, 1);
    }
    assert.deepEqual(readdirSync(dir).sort(), [
      ".env.example",
      "config",
      "scripts",
      "tests",
    ]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("fast selection never invokes Docker, migrations, Python or deployment", () => {
  const stub = `
 import cp from "node:child_process";
 import {syncBuiltinESMExports} from "node:module";
 cp.spawnSync=(cmd,args)=>{console.log(JSON.stringify([cmd,...args]));return {status:0};};
 cp.execFileSync=cp.spawn=()=>{throw Error("Unexpected external command");};
 syncBuiltinESMExports();`;
  const result = spawnSync(
    process.execPath,
    [
      "--import",
      "data:text/javascript," + encodeURIComponent(stub),
      "scripts/check.mjs",
      "--fast",
    ],
    {
      encoding: "utf8",
      env: {
        PATH: "",
        DATABASE_URL: "forbidden",
        COMPOSE_PROJECT_NAME: "live",
      },
    },
  );
  assert.equal(result.status, 0, result.stderr);
  const calls = result.stdout
    .trim()
    .split("\n")
    .map((row) => JSON.parse(row));
  assert.ok(calls.some((call) => call.includes("--check")));
  for (const [cmd, ...args] of calls) {
    assert.ok(["node", "cargo"].includes(cmd));
    assert.doesNotMatch(
      args.join(" "),
      /deployment|docker|setup|migrate|python|pki|--release|web\.mjs/,
    );
  }
});

test("workspace checks preserve unexpected files, trust state and symlink targets", () => {
  const dir = mkdtempSync(join(tmpdir(), "termyra-clean-"));
  const invoke = (action) =>
    spawnSync(process.execPath, [resolve("scripts/stack.mjs"), action], {
      cwd: dir,
    });
  try {
    const { mkdirSync, writeFileSync, symlinkSync } =
      process.getBuiltinModule("node:fs");
    cpSync("config", join(dir, "config"), { recursive: true });
    for (const path of ["target/debug/build", ".runtime", "artifacts/review"])
      mkdirSync(join(dir, path), { recursive: true });
    writeFileSync(join(dir, ".runtime/ca"), "preserve");
    const playtest = join(dir, "artifacts/playtest");
    mkdirSync(playtest);
    for (const name of ["report.md", "altar.png", "brace.png", "wheel.png"])
      writeFileSync(join(playtest, name), "evidence");
    for (const name of ["native-01-Title.png", "ratzilla-03-Realms.png", "native-company-45.png"])
      writeFileSync(join(dir, "artifacts/review", name), "generated");
    assert.equal(invoke("hygiene").status, 0);
    const stories = join(dir, "artifacts/review/p7");
    mkdirSync(stories);
    writeFileSync(join(stories, "index.html"), "generated");
    assert.equal(invoke("hygiene").status, 0);
    symlinkSync(join(dir, ".runtime/ca"), join(stories, "pier.png"));
    assert.equal(invoke("clean-review").status, 1);
    rmSync(join(stories, "pier.png"));
    const run = join(dir, "target/diagnostics/adventures-abc123");
    mkdirSync(run, { recursive: true });
    writeFileSync(join(run, "records.jsonl"), "sample");
    writeFileSync(join(run, "aggregate.json"), "{}");
    assert.equal(invoke("hygiene").status, 0);
    symlinkSync(join(dir, ".runtime/ca"), join(run, "summary.md"));
    assert.equal(invoke("hygiene").status, 1);
    rmSync(join(run, "summary.md"));
    writeFileSync(join(run, "unexpected.json"), "keep");
    assert.equal(invoke("clean-build").status, 1);
    assert.equal(source(join(run, "unexpected.json")), "keep");
    rmSync(join(run, "unexpected.json"));
    const timings = join(dir, "target/cargo-timings");
    mkdirSync(timings);
    for (const name of ["cargo-timing.html", "cargo-timing-20261220T175101511Z-eeb3137acea54706.html"])
      writeFileSync(join(timings, name), "report");
    assert.equal(invoke("hygiene").status, 0);
    const timingLink = join(timings, "cargo-timing-20261220T175101Z.html");
    symlinkSync(join(dir, ".runtime/ca"), timingLink);
    assert.equal(invoke("clean-build").status, 1);
    rmSync(timingLink);
    for (const name of ["notes.html", "cargo-timing.sh"]) {
      writeFileSync(join(timings, name), "keep");
      assert.equal(invoke("clean-build").status, 1);
      assert.equal(source(join(timings, name)), "keep");
      rmSync(join(timings, name));
    }
    mkdirSync(join(dir, "target/dist/build"), { recursive: true });
    const dist = join(dir, "target/distrib");
    const client = "termyra-client-x86_64-unknown-linux-gnu";
    mkdirSync(join(dist, client), { recursive: true });
    for (const notice of ["LICENSE", "LICENSING.md", "LICENSE-CC-BY-SA-4.0.txt"])
      writeFileSync(join(dist, client, notice), "notice");
    for (const name of [client + ".tar.xz.sha256", "termyra-client-installer.sh", client + "/termyra"])
      writeFileSync(join(dist, name), "build");
    assert.equal(invoke("hygiene").status, 0);
    const bundles = join(dir, "target/server-package");
    mkdirSync(bundles);
    const archive = join(bundles, "termyra-server-123456789abc-123456789abc.tar.gz");
    writeFileSync(archive, "archive");
    assert.equal(invoke("hygiene").status, 0);
    symlinkSync(archive, archive + ".sha256");
    assert.equal(invoke("clean-build").status, 1);
    assert.equal(source(archive), "archive");
    rmSync(archive + ".sha256");
    const unexpected = join(dist, "notes.sh");
    writeFileSync(unexpected, "keep");
    assert.equal(invoke("clean-build").status, 1);
    assert.equal(source(unexpected), "keep");
    rmSync(unexpected);
    const readme = join(dist, client, "README.md");
    symlinkSync(join(dir, ".runtime/ca"), readme);
    assert.equal(invoke("hygiene").status, 1);
    rmSync(readme);
    writeFileSync(join(dir, "target/debug/test3.log"), "inspect");
    assert.equal(invoke("hygiene").status, 1);
    assert.equal(invoke("clean-build").status, 1);
    assert.equal(source(join(dir, "target/debug/test3.log")), "inspect");
    rmSync(join(dir, "target/debug/test3.log"));
    mkdirSync(join(dir, "target/debug/incremental"));
    assert.equal(invoke("clean").status, 0);
    const { existsSync } = process.getBuiltinModule("node:fs");
    assert.ok(!existsSync(join(dir, "target/debug/incremental")));
    assert.ok(existsSync(join(dir, "target/debug/build")));
    const scratch = join(playtest, "scratch.png");
    writeFileSync(scratch, "inspect");
    assert.equal(invoke("hygiene").status, 1);
    assert.equal(invoke("clean-build").status, 0);
    assert.equal(source(scratch), "inspect");
    rmSync(scratch);
    const link = join(playtest, "wheel.png");
    rmSync(link);
    symlinkSync(join(dir, ".runtime"), link, "junction");
    assert.equal(invoke("hygiene").status, 1);
    assert.ok(!existsSync(join(dir, "target")));
    const unknown = join(dir, "artifacts/review/notes");
    writeFileSync(unknown, "preserve");
    assert.equal(invoke("clean-review").status, 1);
    assert.equal(source(unknown), "preserve");
    rmSync(unknown);
    assert.equal(invoke("clean-review").status, 0);
    assert.equal(source(join(playtest, "report.md")), "evidence");
    assert.equal(source(join(playtest, "altar.png")), "evidence");
    symlinkSync(
      join(dir, ".runtime"),
      join(dir, "artifacts/review"),
      "junction",
    );
    assert.equal(invoke("clean-review").status, 1);
    assert.equal(source(join(dir, ".runtime/ca")), "preserve");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("status reads running container labels without resolving a rebuilt image", () => {
  const row = '["0.7.0-dev+gfee23e94a390","fee23e94a390"]';
  function report(output) {
    return runningBuild("custom", "web", (args) => {
      assert.equal(args[0], "ps");
      assert.ok(args.includes("label=com.docker.compose.project=custom"));
      assert.ok(args.includes("label=com.docker.compose.service=web"));
      assert.match(args.at(-1), /image\.version.*image\.revision/);
      return output;
    });
  }
  assert.deepEqual(report(row + "\n"), {
    version: "0.7.0-dev+gfee23e94a390",
    revision: "fee23e94a390",
  });
  for (const value of ["", row + "\n" + row, '["",""]', '["unsafe!","?"]'])
    assert.deepEqual(report(value), { version: "unknown", revision: "unknown" });
  assert.equal(report('["0.6.1",""]').version, "0.6.1");
});

test("realm verification checks the running platform when only the image index changes", () => {
  const id = "0".repeat(64);
  const digest = (char) => "sha256:" + char.repeat(64);
  const expected = digest("a");
  const running = digest("b");
  const manifest = digest("c");
  const descriptor = JSON.stringify({
    digest: manifest,
    platform: { os: "linux", architecture: "arm64", variant: "v8" },
  });
  function verify(...outputs) {
    const calls = [];
    verifyRealmImage("custom", "west", (args) => {
      calls.push(args);
      assert.ok(outputs.length, "unexpected Docker inspection");
      return outputs.shift();
    });
    assert.equal(outputs.length, 0);
    return calls;
  }
  const direct = verify(id, expected, expected).flat();
  assert.ok(direct.includes("label=com.docker.compose.project=custom-r-west"));
  assert.ok(direct.includes("label=com.docker.compose.service=realm-west"));
  assert.ok(direct.includes("custom-realm:infra"));
  const equivalent = verify(id, expected, running, descriptor, manifest);
  assert.ok(
    equivalent.some(
      (call) => call.includes("linux/arm64/v8") && call.includes(expected),
    ),
  );
  for (const ids of ["", id + "\n" + id])
    assert.throws(() => verify(ids), /exactly one/);
  assert.throws(() => verify(id, expected, running, "null"), /Image mismatch/);
  assert.throws(
    () => verify(id, expected, running, descriptor, digest("d")),
    /Image mismatch/,
  );
});

test("application SemVer, registry tags and mixed bundle channels", () => {
  for (const bad of [
    "", "v1.0.0", "1.0", "01.0.0", "1.01.0", "1.0.01", "1.0.0-",
    "1.0.0-RC", "1.0.0-preview", "1.0.0-alpha.", "1.0.0-rc..2",
    "1.0.0-beta.01", "1.0.0-rc.-1", "1.0.0-rc.1.2", "1.0.0+meta",
    "1.0.0-beta.1+meta", "18446744073709551616.0.0", "1.0.0-rc." + "1".repeat(120),
  ]) assert.throws(() => releaseTag("client", bad), bad);
  assert.throws(() => releaseTag("gateway", "1.0.0"));
  assert.throws(() => releaseTag("server", "1.0.0-rc." + "1".repeat(40)));
  const stable = { client: "1.0.0", server: "2.0.0", accounts: "0.4.1" };
  assert.equal(hasPrerelease(stable), false);
  for (const name of components) {
    for (const channel of ["alpha", "beta", "rc"]) {
      const v = "1.0.0-" + channel;
      assert.equal(parseVersion(v).channel, channel);
      assert.equal(releaseTag(name, v), "termyra-" + name + "-v" + v);
      assert.equal(hasPrerelease({ ...stable, [name]: v }), true);
      assert.equal(nextVersion(v, "prerelease"), v + ".1");
      assert.equal(nextVersion(v + ".9", "prerelease"), v + ".10");
      assert.equal(nextVersion(v + ".9", v + ".10"), v + ".10");
      assert.throws(() => nextVersion(v + ".10", v + ".9"), /downgrade/);
      assert.throws(() => nextVersion(v, channel), /prerelease/);
      assert.throws(() => nextVersion("1.0.0", channel), /exact/);
      for (const step of ["patch", "minor", "major"])
        assert.throws(() => nextVersion(v, step), /stable/);
    }
  }
  assert.equal(nextVersion("1.1.0-alpha.2", "rc"), "1.1.0-rc.1");
  assert.equal(nextVersion("1.0.0", "1.0.1-rc.1"), "1.0.1-rc.1");
  assert.equal(nextVersion("1.9.9", "1.10.0"), "1.10.0");
  assert.equal(nextVersion("1.1.0", "2.0.0-alpha.1"), "2.0.0-alpha.1");
  assert.throws(() => nextVersion("1.0.0-rc.1", "beta"), /downgrade/);
  assert.throws(() => nextVersion("1.0.0", "1.0.0-rc.1"), /downgrade/);
});

test("application tags select exactly one image and match its manifest", () => {
  const plan = tag => spawnSync(process.execPath,
    ["scripts/distribution.mjs", "image", tag], { encoding: "utf8" });
  for (const [app, target] of [["client","web"],["server","server"],["accounts","accounts"]]) {
    const version = source("apps/" + app + "/Cargo.toml").match(/^version\s*=\s*"([^"]+)"/m)[1];
    const tag = "termyra-" + app + "-v" + version;
    const result = plan(tag);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(result.stdout.includes("image=ghcr.io/sxmxc/termyra-" + target + ":" + version + "\n"));
    const { include } = JSON.parse(result.stdout.match(/^matrix=(.+)$/m)[1]);
    assert.deepEqual(include.flatMap((job) => job.platforms.split(",")), ["linux/amd64", "linux/arm64"]);
    assert.deepEqual(include.map((job) => job.runner), app === "client"
      ? ["ubuntu-24.04"] : ["ubuntu-24.04", "ubuntu-24.04-arm"]);
    assert.equal(plan(tag + "-wrong").status, 1);
  }
  assert.equal(plan("bundle-abcdef").status, 1);
});

test("only known prose changes are eligible for reduced verification", () => {
  assert.ok(proseOnly(["docs/testing/checks.md", "README.md"]));
  assert.ok(!proseOnly([]));
  for (const file of ["docs/api/openapi.json", "docs/src/lib/client-release.mjs",
    "content/play/release.json", "Cargo.lock", "apps/client/Cargo.toml",
    ".github/workflows/images.yml", "tests/e2e/system/characters.py"]) {
    assert.ok(!proseOnly(["README.md", file]));
  }
});

test("the prose shortcut requires a successful main push on the base revision", () => {
  const revision = "a".repeat(40);
  const run = { head_sha: revision, head_branch: "main", event: "push",
    path: ".github/workflows/check.yml", status: "completed", conclusion: "success" };
  assert.ok(passed(run, revision));
  assert.ok(!passed(undefined, revision));
  for (const change of [{ head_sha: "b".repeat(40) }, { head_branch: "other" },
    { event: "pull_request" }, { path: ".github/workflows/docs.yml" },
    { status: "in_progress" }, { conclusion: "failure" }, { conclusion: "cancelled" }]) {
    assert.ok(!passed({ ...run, ...change }, revision));
  }
});
