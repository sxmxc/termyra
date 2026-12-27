import { lstatSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";

const stat = (path) => lstatSync(path, { throwIfNoEntry: false });
const entries = (path) => (stat(path)?.isDirectory() ? readdirSync(path) : []);
const profiles =
  /^(debug|release|browser|tmp|doc|package|tests|criterion|nextest|flycheck\d+|rust-analyzer|\.rustc_info.json|CACHEDIR.TAG|[\w_]+-(unknown|pc|apple|linux)-[\w-]+)$/;
const scratch =
  /\.(py|sh|mjs|deb|log\d*|out|env)$|^termyratest|^(?:usr|etc|apps|crates|venv|Cargo.toml|sg\d+)$/;
// Evidence may be grouped by run, scenario or client. Never follow links.
const evidenceFile = /\.(?:md|txt|png|jpe?g|webp|html|jsonl?|csv|zip|tar\.gz|sha256|sha512)$/i;
const scratchName = /^scratch(?:[._-]|$)/i;
const scratchDirectory =
  /^(?:node_modules|__pycache__|venv|site-packages|target|usr|etc|temporary-server)$/i;

function evidenceIssues(category) {
  const parent = stat("artifacts");
  if (!parent) return [];
  if (!parent.isDirectory()) return ["artifacts"];

  const found = [];
  function visit(dir) {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      const entry = stat(path);
      if (!entry || entry.isSymbolicLink() || name.startsWith(".") || scratchName.test(name)) {
        found.push(path);
      } else if (entry.isDirectory()) {
        if (scratchDirectory.test(name)) found.push(path);
        else visit(path);
      } else if (!entry.isFile() || !evidenceFile.test(name)) {
        found.push(path);
      }
    }
  }

  const root = join("artifacts", category);
  const directory = stat(root);
  if (directory && !directory.isDirectory()) return [root];
  if (directory) visit(root);
  return found;
}
// cargo-dist stages the client alongside archives, installers and checksums.
// The shell installer is the only exception to the scratch script rule.
function distributionIssues(root, found) {
  const client = /^termyra-client-((aarch64|x86_64)-(apple-darwin|unknown-linux-gnu)|x86_64-pc-windows-msvc)$/;
  const files = new Set([
    "README.md", "LICENSE", "LICENSING.md", "LICENSE-CC-BY-SA-4.0.txt",
    "termyra", "termyra.exe",
  ]);
  if (!stat(root)?.isDirectory()) return found.push(root);
  for (const name of entries(root)) {
    const path = join(root, name);
    if (client.test(name) && stat(path)?.isDirectory()) {
      for (const child of entries(path)) {
        const file = join(path, child);
        if (!stat(file)?.isFile() || !files.has(child))
          found.push(file);
      }
    } else if (
      !stat(path)?.isFile() ||
      (!/^(sha256\.sum|source\.tar\.gz(\.sha256)?|termyra-client-installer\.(sh|ps1))$/.test(name) &&
        !client.test(name.match(/^(.+)(?:-update|\.(?:tar\.xz|zip)(?:\.sha256)?)$/)?.[1] ?? ""))
    )
      found.push(path);
  }
}
function buildIssues() {
  const found = [];
  function visit(path, depth) {
    const directory = stat(path);
    if (directory?.isSymbolicLink() || (!depth && directory && !directory.isDirectory()))
      return found.push(path);
    for (const name of entries(path)) {
      const file = join(path, name);
      if (!depth && name === "diagnostics" && stat(file)?.isDirectory()) {
        for (const run of entries(file)) {
          const root = join(file, run);
          if (!/^(adventures|combat)-[A-Za-z0-9]{6}$/.test(run) || !stat(root)?.isDirectory()) {
            found.push(root);
            continue;
          }
          for (const child of entries(root)) {
            const path = join(root, child);
            if (!/^(aggregate\.json|manifest\.json|records\.jsonl|failures\.jsonl|summary\.md)$/.test(child) ||
                !stat(path)?.isFile()) found.push(path);
          }
        }
        continue;
      }
      if (!depth && name === "cargo-timings" && stat(file)?.isDirectory()) {
        for (const report of entries(file)) {
          const path = join(file, report);
          if (!/^cargo-timing(?:-\d{8}T\d{6}(?:\d{3})?Z(?:-[0-9a-f]{16})?)?\.html$/.test(report) ||
              !stat(path)?.isFile()) found.push(path);
        }
        continue;
      }
      if (!depth && name === "server-package" && stat(file)?.isDirectory()) {
        for (const entry of entries(file)) {
          const asset = join(file, entry);
          if (!/^termyra-server-[0-9a-f]{12}-[0-9a-f]{12}\.tar\.gz(\.sha256)?$/.test(entry) ||
              !stat(asset)?.isFile()) found.push(asset);
        }
        continue;
      }
      if (!depth && name === "distrib") {
        distributionIssues(file, found);
        continue;
      }
      if (!depth && name === "dist" && stat(file)?.isDirectory()) {
        visit(file, depth + 1);
        continue;
      }
      if (
        (path === join("target", "dist") &&
          !/^(build|examples|incremental|deps|\.fingerprint|\.cargo(?:-artifact|-build)?-lock)$/.test(name)) ||
        (!depth && !profiles.test(name)) ||
        scratch.test(name) ||
        stat(file)?.isSymbolicLink()
      )
        found.push(file);
      else if (
        depth < 2 &&
        !["build", "deps", "incremental", ".fingerprint", "doc"].includes(name)
      )
        visit(file, depth + 1);
    }
  }
  visit("target", 0);
  return found;
}
function issues() {
  const found = buildIssues();
  // The documentation build is optional. Never follow redirected output roots.
  if (stat("docs")?.isSymbolicLink()) found.push("docs");
  else {
    for (const path of ["docs/node_modules", "docs/.astro", "docs/dist"]) {
      const entry = stat(path);
      if (entry && !entry.isDirectory()) found.push(path);
    }
  }
  for (const dir of [".runtime", ".venv"]) {
    if (stat(dir)?.isSymbolicLink()) found.push(dir);
    for (const name of entries(dir))
      if (scratch.test(name)) found.push(join(dir, name));
  }
  const artifacts = stat("artifacts");
  if (artifacts && !artifacts.isDirectory()) found.push("artifacts");
  else {
    for (const name of entries("artifacts")) {
      if (name === "review" || name === "playtest")
        found.push(...evidenceIssues(name));
      else found.push(join("artifacts", name));
    }
  }
  for (const name of entries("apps/web"))
    if (/^dist\.next(?:-|$)/.test(name)) found.push(join("apps/web", name));
  return found;
}
function size(path, seen) {
  const s = stat(path);
  if (!s || s.isSymbolicLink()) return 0;
  if (s.isDirectory())
    return entries(path).reduce((n, key) => n + size(join(path, key), seen), 0);
  const id = s.dev + ":" + s.ino;
  if (seen.has(id)) return 0;
  if (s.nlink > 1) seen.add(id);
  return s.size;
}
export function workspace(action) {
  if (action === "disk-usage") {
    const measure = (path) => size(path, new Set());
    const report = (path, bytes) =>
      console.log((bytes / 1048576).toFixed(1).padStart(9), "MiB", path);
    for (const path of [
      "target",
      ".runtime",
      ".venv",
      "artifacts",
      "backups",
      "apps/web/dist",
    ])
      report(path, measure(path));
    console.log("Largest build categories (included above)");
    for (const [path, n] of entries("target")
      .flatMap((name) => {
        const root = join("target", name);
        return entries(root).map((child) => join(root, child));
      })
      .map((path) => [path, measure(path)])
      .sort((a, b) => b[1] - a[1])
      .slice(0, 6))
      report(path, n);
    return;
  }
  if (action === "clean-review") {
    const unknown = evidenceIssues("review");
    if (unknown.length)
      throw Error(
        "Refusing unrecognized review files or symlinks: " + unknown.join(", "),
      );
    rmSync("artifacts/review", { recursive: true, force: true });
    return;
  }
  const unexpected = action === "clean-build" ? buildIssues() : issues();
  if (unexpected.length)
    throw Error(
      "Inspect unexpected files in artifacts before cleaning:\n" + unexpected.join("\n"),
    );
  // Delete only the inspected workspace path, regardless of Cargo environment overrides.
  if (action === "clean-build")
    rmSync("target", { recursive: true, force: true });
  else console.log("Workspace hygiene OK");
}
