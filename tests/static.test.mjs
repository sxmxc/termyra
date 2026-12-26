import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import test from "node:test";
import { plan } from "../scripts/lib/environment.mjs";
const source = (file) => readFileSync(file, "utf8");

function markdown() {
  const files = spawnSync(
    "git",
    ["ls-files", "--cached", "--others", "--exclude-standard", "*.md"],
    { encoding: "utf8" },
  );
  assert.equal(files.status, 0);
  return files.stdout
    .trim()
    .split("\n")
    .filter((file) => existsSync(file));
}

test("documentation paths, anchors, script references and operator template", () => {
  for (const file of markdown()) {
    const body = source(file);
    for (const [, link] of body.matchAll(/\]\(([^\s)]+)\)/g)) {
      if (link.includes("://")) continue;
      const [path, hash] = link.split("#");
      let target = path ? resolve(dirname(file), path) : file;
      if (path.startsWith("/termyra/")) {
        const route = path.slice("/termyra/".length).replace(/\/$/, "");
        const wiki = "docs/src/content/docs/";
        target = [wiki + route + ".md", wiki + route + "/index.md",
          wiki + "hosting/" + route + ".md", "docs/public/" + route,
          "docs/src/pages/" + (route || "index") + ".astro"].find(existsSync);
        // Generated entries only exist in a full wiki build.
        if (!target && route.startsWith("reference/")) continue;
        assert.ok(target, file + " -> " + link);
      }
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
  const template = plan(source(".env.example"));
  assert.deepEqual(template.updates, {});
  for (const key of template.missing)
    assert.match(
      source(".env.example"),
      new RegExp("^\\s*#\\s*" + key + "\\s*=", "m"),
    );
});

test("documentation covers every public just recipe and names valid commands", () => {
  const list = spawnSync("just", ["--summary"], { encoding: "utf8" });
  if (list.error?.code !== "ENOENT") assert.equal(list.status, 0, list.stderr);
  // CI can run the Node checks without just. Public recipes are grouped.
  const recipes = list.error
    ? Array.from(
        source("justfile").matchAll(/^\[group\(.+\)\]\r?\n([\w-]+)/gm),
        (match) => match[1],
      )
    : list.stdout.trim().split(/\s+/);
  const manual = source("docs/src/content/docs/development/commands.md");
  for (const name of recipes)
    assert.ok(new RegExp("just " + name + "(?![a-z0-9-])").test(manual), name);
  for (const file of markdown()) {
    for (const [, cmd] of source(file).matchAll(/`just ([a-z][a-z0-9-]*)\b/g)) {
      assert.ok(recipes.includes(cmd), file + " unknown recipe " + cmd);
    }
  }
});

test("binding tool and browser ABI match the Cargo lock", () => {
  const version = source("Cargo.lock").match(
    /name = "wasm-bindgen"\nversion = "([^"]+)"/,
  )?.[1];
  assert.ok(version);
  const docker = source("apps/web/Dockerfile").match(
    /wasm-bindgen-cli[^\n]*--version\s+(\S+)/,
  );
  const packager = source("scripts/web.mjs").match(
    /\bversion\s*=\s*["']([\d.]+)["']/,
  );
  assert.equal(docker?.[1], version);
  assert.equal(packager?.[1], version);
});

test("Pages prefers matching installers and falls back only to stable native pairs", async () => {
  const { availableClient, sourceClient } = await import("../docs/src/lib/client-release.mjs");
  const pair = {
    tag_name: "termyra-client-v0.0.1",
    published_at: "2025-01-01",
    assets: ["sh", "ps1"].map(ext => ({
      name: "termyra-client-installer." + ext,
      state: "uploaded",
      size: 100,
    })),
  };
  const current = { ...pair, tag_name: "termyra-client-v" + sourceClient };
  const unavailable = [
    { ...current, assets: pair.assets.slice(1) },
    { ...current, prerelease: true },
    { ...current, draft: true },
    { ...current, tag_name: "termyra-client-v1.2.3-rc.1", prerelease: false },
    { ...current, tag_name: "termyra-client-v01.2.3" },
    { ...current, tag_name: "termyra-server-v1.0.0" },
  ];
  assert.equal(availableClient(unavailable), undefined);
  assert.equal(availableClient([...unavailable, pair]), "0.0.1");
  assert.equal(availableClient([pair, current]), sourceClient.includes("-") ? "0.0.1" : sourceClient);
});

test("server bundles have readable, self-contained operator guides", async () => {
  const { operatorDocs } = await import("../scripts/lib/operator-docs.mjs");
  const docs = operatorDocs();
  for (const name of ["deployment", "configuration", "networking", "moderation", "pki", "updates", "backups", "commands"])
    assert.match(docs.get(name + ".md"), /^# /);
  for (const [name, body] of docs) {
    for (const [, url] of body.matchAll(/\]\(([^)]+)\)/g)) {
      if (url.startsWith("https://") || url.startsWith("http://")) continue;
      const [file, hash] = url.split("#");
      const target = docs.get(file || name);
      assert.ok(target, name + " -> " + url);
      if (hash) assert.ok(target.toLowerCase().includes("## " + hash.replaceAll("-", " ")), url);
    }
  }
});
