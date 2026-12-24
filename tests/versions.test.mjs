import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  copyFileSync,
  rmSync,
  readFileSync,
  appendFileSync,
  writeFileSync,
} from "node:fs";
import { join, dirname } from "node:path";
import { tmpdir } from "node:os";
import test from "node:test";
import { components, manifest, version } from "../scripts/lib/versions.mjs";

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
    // Make the starting point independent of the current release channel.
    for (const [i, name] of components.entries()) {
      const initial = "0." + (i + 1) + ".0";
      const current = version(name, cwd);
      const entry = 'name = "termyra-' + name + '"\nversion = "';
      writeFileSync(
        join(cwd, "Cargo.lock"),
        read("Cargo.lock").replace(entry + current, entry + initial),
      );
      writeFileSync(
        join(cwd, manifest(name)),
        read(manifest(name)).replace(
          'version = "' + current + '"',
          'version = "' + initial + '"',
        ),
      );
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
    const snapshot = () =>
      ["Cargo.lock", ...components.map(manifest)].map(read);
    const start = snapshot();
    // Interrupt the final write after manifests have actually changed.
    writeFileSync(
      join(cwd, "interrupt.mjs"),
      `
      import fs from "node:fs";
      import { syncBuiltinESMExports } from "node:module";
      const write = fs.writeFileSync;
      let failed = false;
      fs.writeFileSync = (path, ...args) => {
        if (!failed && path === "Cargo.lock") {
          failed = true;
          throw Error("Interrupted lockfile write");
        }
        return write(path, ...args);
      };
      syncBuiltinESMExports();
    `,
    );
    assert.throws(
      () =>
        execFileSync(
          process.execPath,
          [
            "--import",
            "./interrupt.mjs",
            "scripts/version.mjs",
            "all",
            "2.0.0-alpha.1",
          ],
          { cwd, stdio: "pipe" },
        ),
      /Interrupted lockfile write/,
    );
    assert.deepEqual(snapshot(), start);

    run("client", "2.0.0-alpha.1");
    assert.deepEqual(snapshot().slice(2), start.slice(2));
    const mixed = snapshot();
    assert.throws(
      () => run("all", "prerelease"),
      /server:.*exact[\s\S]*accounts:.*exact/,
    );
    assert.throws(() => run("all", "1.9.0"), /client:.*downgrade/);
    assert.deepEqual(snapshot(), mixed);
    for (const [step, expected] of [
      ["2.0.0-alpha.1", "2.0.0-alpha.1"],
      ["prerelease", "2.0.0-alpha.2"],
      ["beta", "2.0.0-beta.1"],
      ["rc", "2.0.0-rc.1"],
      ["stable", "2.0.0"],
    ]) {
      const old = snapshot();
      const preview = run("all", step, "--dry-run").toString();
      assert.match(preview, /Dry run/);
      if (step === expected) assert.match(preview, /client.*unchanged/);
      assert.deepEqual(snapshot(), old);
      run("all", step);
      for (const app of components) {
        assert.equal(version(app, cwd), expected);
        assert.ok(
          read("Cargo.lock").includes(
            'name = "termyra-' + app + '"\nversion = "' + expected + '"',
          ),
        );
      }
      assert.throws(() => run("all", expected), /No application/);
    }
    run("server", "2.1.0-alpha");
    run("client", "2.0.1-rc.9");
    run("client,server", "prerelease");
    assert.deepEqual(
      components.map((name) => version(name, cwd)),
      ["2.0.1-rc.10", "2.1.0-alpha.1", "2.0.0"],
    );
    run("all", "2.1.0");
    execFileSync(
      "cargo",
      ["tree", "--locked", "--offline", "--workspace", "--depth", "0"],
      { cwd },
    );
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
    env.CARGO_PKG_VERSION = "1.0.0-beta.2";
    assert.equal(identify(), "1.0.0-beta.2.dev+g123456789abc");
    env.TERMYRA_TAGS = "termyra-client-v1.0.0-beta.2";
    assert.equal(identify(), "1.0.0-beta.2");
    env.CARGO_PKG_VERSION = "0.2.0";
    env.TERMYRA_TAGS = "termyra-client-v0.2.0";
    env.TERMYRA_REVISION += "-dirty";
    assert.equal(identify(), "0.2.0-dev+g123456789abc-dirty");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});
