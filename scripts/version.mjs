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
import { dirname, isAbsolute, join, relative, sep } from "node:path";
import {
  components,
  manifest,
  nextVersion,
  releaseTag,
  read,
  report,
  version,
} from "./lib/versions.mjs";

const usage =
  "Usage: node scripts/version.mjs [COMPONENT[,COMPONENT...]|all patch|minor|major|prerelease|beta|rc|stable|VERSION [--dry-run]]\nComponents: client, server, accounts. No arguments reports source versions.";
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
    !step ||
    [...selected].some((name) => !components.includes(name))
  )
    throw Error(usage);
  try {
    bump(selected, step, Boolean(preview));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

function workspacePath(path) {
  const file = relative(process.cwd(), path).split(sep).join("/");
  if (isAbsolute(file) || file === ".." || file.startsWith("../"))
    throw Error("Cargo input outside the workspace");
  return file;
}

function bump(selected, step, preview) {
  const plan = [];
  const errors = [];
  for (const name of selected) {
    try {
      const before = version(name);
      const after = nextVersion(before, step);
      releaseTag(name, after);
      plan.push({ name, before, after });
    } catch (error) {
      errors.push(name + ": " + error.message);
    }
  }
  if (errors.length) throw Error(errors.join("\n"));
  const width = Math.max(12, ...plan.map((row) => row.before.length)) + 2;
  if (preview) console.log("Dry run");
  console.log("Application    " + "Current".padEnd(width) + "Proposed");
  for (const { name, before, after } of plan)
    console.log(
      name.padEnd(15) +
        before.padEnd(width) +
        after +
        (before === after ? " (unchanged)" : ""),
    );
  const updates = plan.filter((row) => row.before !== row.after);
  if (!updates.length) throw Error("No application versions would change");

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
      ...packages.map((p) => workspacePath(p.manifest_path)),
    ]) {
      if (!lstatSync(file).isFile())
        throw Error("Expected regular file " + file);
      original.set(file, read(file));
      stage(file, original.get(file));
    }
    for (const pkg of packages)
      for (const target of pkg.targets)
        stage(workspacePath(target.src_path), "");
    for (const [target, apps] of Map.groupBy(updates, (row) => row.after)) {
      const packages = apps.flatMap(({ name }) => ["-p", "termyra-" + name]);
      execFileSync(tool, ["set-version", "--offline", ...packages, target], {
        cwd,
        stdio: "pipe",
      });
    }
    execFileSync(
      "cargo",
      ["tree", "--offline", "--workspace", "--depth", "0"],
      { cwd },
    );
    const changes = new Map();
    let lock = original.get("Cargo.lock");
    for (const { name, before, after } of plan) {
      if (version(name) !== before || version(name, cwd) !== after)
        throw Error("Unexpected or concurrent version change for " + name);
      if (before === after) continue;
      const file = manifest(name);
      changes.set(
        file,
        original
          .get(file)
          .replace(/^(version\s*=\s*")[^"]+"/m, "$1" + after + '"'),
      );
      const entry = `name = "termyra-${name}"\nversion = "`;
      if (!lock.includes(entry + before + '"'))
        throw Error("Cargo.lock does not match " + name);
      lock = lock.replace(entry + before + '"', entry + after + '"');
    }
    changes.set("Cargo.lock", lock);
    for (const [file, old] of original) {
      if (
        read(join(cwd, file)) !== (changes.get(file) ?? old) ||
        !lstatSync(file).isFile() ||
        read(file) !== old
      )
        throw Error("Unexpected or concurrent change to " + file);
    }
    if (preview) return;
    const written = [];
    try {
      for (const [file, value] of changes) {
        if (!lstatSync(file).isFile() || read(file) !== original.get(file))
          throw Error("Concurrent change to " + file);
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
