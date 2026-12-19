import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
  lstatSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
  components,
  manifest,
  read,
  report,
  version,
} from "./lib/versions.mjs";

const usage =
  "Usage: node scripts/version.mjs [COMPONENT[,COMPONENT...]|all patch|minor|major [--dry-run]]\nComponents: client, server, accounts. No arguments reports source versions.";
const args = process.argv.slice(2);
if (!args.length) report();
else if (args.length === 1 && args[0] === "--help") console.log(usage);
else {
  const [selector, step, preview] = args;
  const selected = new Set(
    selector === "all" ? components : selector.split(","),
  );
  if (
    args.length > 3 ||
    (args.length === 3 && preview !== "--dry-run") ||
    !["patch", "minor", "major"].includes(step) ||
    [...selected].some((name) => !components.includes(name))
  )
    throw Error(usage);
  bump(selected, step, Boolean(preview));
}

function bump(selected, step, preview) {
  const rev = "0.13.7";
  const root = join(
    process.env.CARGO_HOME || join(homedir(), ".cargo"),
    "termyra",
    "cargo-edit-" + rev,
  );
  const tool = join(
    root,
    "bin",
    "cargo-set-version" + (process.platform === "win32" ? ".exe" : ""),
  );
  if (!existsSync(tool))
    execFileSync(
      "cargo",
      [
        "install",
        "cargo-edit",
        "--locked",
        "--version",
        rev,
        "--no-default-features",
        "--features",
        "set-version",
        "--root",
        root,
      ],
      { stdio: "inherit" },
    );
  if (
    execFileSync(tool, ["set-version", "--version"], {
      encoding: "utf8",
    }).trim() !==
    "cargo-edit-set-version " + rev
  )
    throw Error("Unexpected cargo-edit version");
  const cwd = mkdtempSync(join(tmpdir(), "termyra-version-"));
  const original = new Map();
  try {
    // Cargo needs manifests and target paths for discovery, never operator data.
    const packages = JSON.parse(
      execFileSync("cargo", [
        "metadata",
        "--locked",
        "--offline",
        "--no-deps",
        "--format-version=1",
      ]),
    ).packages;
    const stage = (file, value) => {
      const dest = join(cwd, file);
      mkdirSync(dirname(dest), { recursive: true });
      writeFileSync(dest, value);
    };
    for (const file of [
      "Cargo.lock",
      "Cargo.toml",
      ...packages
        .map((p) => p.manifest_path)
        .map((path) => path.slice(process.cwd().length + 1)),
    ]) {
      if (!lstatSync(file).isFile())
        throw Error("Expected regular file " + file);
      original.set(file, read(file));
      stage(file, original.get(file));
    }
    for (const pkg of packages)
      for (const target of pkg.targets)
        stage(target.src_path.slice(process.cwd().length + 1), "");
    execFileSync(
      tool,
      [
        "set-version",
        "--offline",
        "--bump",
        step,
        ...[...selected].flatMap((name) => ["-p", "termyra-" + name]),
      ],
      { cwd, stdio: "inherit" },
    );
    execFileSync(
      "cargo",
      ["tree", "--offline", "--workspace", "--depth", "0"],
      { cwd },
    );
    const changes = new Map();
    let lock = original.get("Cargo.lock");
    console.log("Application    Current       Proposed");
    for (const name of components) {
      const before = version(name),
        after = version(name, cwd);
      console.log(
        name.padEnd(14),
        before.padEnd(13),
        selected.has(name) ? after : "unchanged",
      );
      if (!selected.has(name)) continue;
      if (before === after) throw Error("No increment for " + name);
      const file = manifest(name);
      changes.set(
        file,
        original
          .get(file)
          .replace(/^(version\s*=\s*")[^"]+"/m, "$1" + after + '"'),
      );
      const entry = `name = "termyra-${name}"\nversion = "`;
      lock = lock.replace(entry + before + '"', entry + after + '"');
    }
    changes.set("Cargo.lock", lock);
    for (const [file, old] of original) {
      if (
        read(join(cwd, file)) !== (changes.get(file) ?? old) ||
        read(file) !== old
      )
        throw Error("Unexpected or concurrent change to " + file);
    }
    if (preview) return;
    const written = [];
    try {
      for (const [file, value] of changes) {
        written.push(file);
        writeFileSync(file, value);
      }
    } catch (error) {
      const failures = [error];
      for (const file of written.reverse()) {
        try {
          writeFileSync(file, original.get(file));
        } catch (failure) {
          failures.push(failure);
        }
      }
      if (failures.length > 1)
        throw new AggregateError(
          failures,
          "Check version files after rollback failure",
        );
      throw error;
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}
