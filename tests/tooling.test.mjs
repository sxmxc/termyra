import {
  cpSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { verifyRealmImage } from "../scripts/lib/realm.mjs";
import { plan } from "../scripts/lib/environment.mjs";

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { testEnvironment, validate } from "./support/isolation.mjs";

test("help and malformed invocations need no executables", () => {
  for (const args of [
    ["--help"],
    ["--fast", "--deployment"],
    ["--deployment", "typo"],
    ["--integration", "server", "--typo"],
  ]) {
    const child = spawnSync(process.execPath, ["scripts/check.mjs", ...args], {
      env: { PATH: "", DATABASE_URL: "forbidden" },
      encoding: "utf8",
    });
    assert.equal(child.status, args.length === 1 ? 0 : 1);
    assert.match(child.stdout + child.stderr, /Usage:/);
  }
});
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
  assert.throws(() => validate(model, "sud", "."));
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
      assert.equal(invoke("--typo").status, 1);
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
      if (invalid) assert.equal(invoke(...invalid).status, 1);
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

test("documentation paths, anchors, script references and operator template", () => {
  const files = spawnSync(
    "git",
    ["ls-files", "--cached", "--others", "--exclude-standard", "*.md"],
    { encoding: "utf8" },
  );
  assert.equal(files.status, 0);
  for (const file of files.stdout.trim().split("\n")) {
    if (!existsSync(file)) continue;
    const body = source(file);
    for (const [, link] of body.matchAll(/\]\(([^\s)]+)\)/g)) {
      if (link.includes("://")) continue;
      const [path, hash] = link.split("#");
      const target = path ? resolve(dirname(file), path) : file;
      assert.ok(existsSync(target), file + " -> " + link);
      if (hash && target.endsWith(".md")) {
        const headings = Array.from(
          source(target).matchAll(/^#+ (.+)$/gm),
          (m) =>
            m[1]
              .toLowerCase()
              .replace(/[^\w -]/g, "")
              .replaceAll(" ", "-"),
        );
        assert.ok(headings.includes(hash), file + " -> " + link);
      }
    }
    for (const [script] of body.matchAll(/\bscripts\/[\w/-]+\.mjs/g))
      assert.ok(existsSync(script), script);
  }
  const reference = source("scripts/README.md");
  for (const dir of ["scripts", "scripts/lib"]) {
    for (const script of readdirSync(dir).filter((file) =>
      file.endsWith(".mjs"),
    )) {
      assert.ok(
        reference.includes(dir + "/" + script),
        "Undocumented script " + script,
      );
    }
  }
  const template = plan(source(".env.example"));
  assert.deepEqual(template.updates, {});
  for (const key of template.missing)
    assert.ok(source(".env.example").includes("# " + key + "="));
});

test("documentation covers every public just recipe exactly once", () => {
  const list = spawnSync("just", ["--summary"], { encoding: "utf8" });
  if (list.error?.code !== "ENOENT") assert.equal(list.status, 0, list.stderr);
  // CI can run the Node checks without just. Public recipes are grouped.
  const recipes = list.error
    ? Array.from(
        source("justfile").matchAll(/^\[group\(.+\)\]\r?\n([\w-]+)/gm),
        (match) => match[1],
      )
    : list.stdout.trim().split(/\s+/);
  const documented = Array.from(
    source("scripts/README.md").matchAll(/^### just ([\w-]+)$/gm),
    (match) => match[1],
  );
  assert.deepEqual(documented.sort(), recipes.sort());
  for (const file of [
    "README.md",
    "docs/development.md",
    "scripts/README.md",
  ]) {
    for (const [, cmd] of source(file).matchAll(/`just ([a-z][a-z0-9-]*)\b/g)) {
      assert.ok(recipes.includes(cmd), file + " unknown recipe " + cmd);
    }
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
      /deployment|docker|setup|migrate|python/,
    );
  }
});

test("binding tool and browser ABI match the Cargo lock", () => {
  const version = source("Cargo.lock").match(
    /name = "wasm-bindgen"\nversion = "([^"]+)"/,
  )?.[1];
  assert.ok(version);
  assert.ok(
    source("apps/web/Dockerfile").includes("--version " + version + " "),
  );
  assert.ok(source("scripts/web.mjs").includes('version = "' + version + '"'));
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
    assert.equal(invoke("hygiene").status, 0);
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
    assert.equal(invoke("clean-build").status, 0);
    assert.ok(!existsSync(join(dir, "target")));
    const unknown = join(dir, "artifacts/review/notes");
    writeFileSync(unknown, "preserve");
    assert.equal(invoke("clean-review").status, 1);
    assert.equal(source(unknown), "preserve");
    rmSync(unknown);
    assert.equal(invoke("clean-review").status, 0);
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
  const direct = verify(id, expected, expected);
  assert.ok(
    direct[0].includes("label=com.docker.compose.project=custom-r-west"),
  );
  assert.ok(direct[0].includes("label=com.docker.compose.service=realm-west"));
  assert.equal(direct[1].at(-1), "custom-realm:infra");
  const equivalent = verify(id, expected, running, descriptor, manifest);
  assert.deepEqual(equivalent.at(-1), [
    "image",
    "inspect",
    "--platform",
    "linux/arm64/v8",
    "-f",
    "{{.Id}}",
    expected,
  ]);
  for (const ids of ["", id + "\n" + id])
    assert.throws(() => verify(ids), /exactly one/);
  assert.throws(() => verify(id, expected, running, "null"), /Image mismatch/);
  assert.throws(
    () => verify(id, expected, running, descriptor, digest("d")),
    /Image mismatch/,
  );
});
