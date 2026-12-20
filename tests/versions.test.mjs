import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  copyFileSync,
  rmSync,
  readFileSync,
  appendFileSync,
} from "node:fs";
import { join, dirname } from "node:path";
import { tmpdir } from "node:os";
import test from "node:test";

test("release preparation preserves unrelated resolutions and refuses partial changes", () => {
  const cwd = mkdtempSync(join(tmpdir(), "termyra-bumps-"));
  try {
    const run = (...args) =>
      execFileSync(process.execPath, ["scripts/version.mjs", ...args], {
        cwd,
        stdio: "pipe",
      });
    const read = (f) => readFileSync(join(cwd, f), "utf8");
    for (const f of execFileSync(
      "git",
      [
        "ls-files",
        "apps",
        "crates",
        "Cargo.toml",
        "Cargo.lock",
        "scripts/version.mjs",
        "scripts/lib/versions.mjs",
      ],
      { encoding: "utf8" },
    )
      .trim()
      .split("\n")) {
      if (!/\.(toml|lock|rs|mjs)$/.test(f)) continue;
      mkdirSync(dirname(join(cwd, f)), { recursive: true });
      copyFileSync(f, join(cwd, f));
    }
    const lock = read("Cargo.lock");
    run("client,server", "minor", "--dry-run");
    for (const args of [
      ["all,client", "patch"],
      ["client,bad", "minor"],
      ["client", "feature"],
      ["accounts", "major", "extra"],
    ])
      assert.throws(() => run(...args));
    assert.equal(read("Cargo.lock"), lock);
    for (const [names, step] of [
      ["client,client", "patch"],
      ["server,accounts", "minor"],
      ["all", "major"],
    ]) {
      const old = read("Cargo.lock");
      run(names, step);
      const expected = old.replace(
        /(name = "termyra-(client|accounts|server)"\nversion = ")(\d+)\.(\d+)\.(\d+)/g,
        (line, label, name, a, b, c) =>
          names === "all" || names.split(",").includes(name)
            ? label +
              (step === "major"
                ? +a + 1 + ".0.0"
                : step === "minor"
                  ? a + "." + (+b + 1) + ".0"
                  : a + "." + b + "." + (+c + 1))
            : line,
      );
      assert.equal(read("Cargo.lock"), expected);
    }
    const before = read("apps/client/Cargo.toml");
    appendFileSync(join(cwd, "apps/server/Cargo.toml"), "\n[broken");
    assert.throws(() => run("client,server", "minor"));
    assert.equal(read("apps/client/Cargo.toml"), before);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("archive builds and clean component tags identify only the selected application", () => {
  const cwd = mkdtempSync(join(tmpdir(), "termyra-identify-"));
  try {
    const build = join(
      cwd,
      process.platform === "win32" ? "build.exe" : "build",
    );
    execFileSync("rustc", [
      "--edition=2024",
      "apps/client/build.rs",
      "-o",
      build,
    ]);
    const env = {
      ...process.env,
      CARGO_PKG_NAME: "termyra-client",
      CARGO_PKG_VERSION: "0.2.0",
      TARGET: "wasm32-unknown-unknown",
    };
    for (const key of [
      "TERMYRA_REVISION",
      "TERMYRA_TAGS",
      "TERMYRA_CLIENT_BUILD",
    ])
      delete env[key];
    const identify = () =>
      execFileSync(build, [], { cwd, env, encoding: "utf8" }).match(
        /APP_BUILD=(.*)/,
      )[1];
    assert.equal(identify(), "0.2.0-dev");
    env.TERMYRA_REVISION = "123456789abc";
    env.TERMYRA_TAGS = "server-v0.2.0 client-v0.2.1";
    assert.equal(identify(), "0.2.0-dev+g123456789abc");
    env.TERMYRA_TAGS = "client-v0.2.0";
    assert.equal(identify(), "0.2.0");
    env.TERMYRA_TAGS = "termyra-client-v0.2.0";
    assert.equal(identify(), "0.2.0");
    env.TERMYRA_REVISION += "-dirty";
    assert.equal(identify(), "0.2.0-dev+g123456789abc-dirty");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});
