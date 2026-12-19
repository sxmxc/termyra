import { execFileSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";

export const components = ["client", "server", "accounts"];
export const read = (path) => readFileSync(path, "utf8");
export const manifest = (name) => `apps/${name}/Cargo.toml`;
export function version(name, root = ".") {
  const value = read(root + "/" + manifest(name)).match(
    /^version\s*=\s*"([^"]+)"/m,
  );
  if (!value) throw Error("Missing application version for " + name);
  return value[1];
}
export function source() {
  const git = (...args) =>
    execFileSync("git", args, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  try {
    if (!existsSync(".git")) return "unknown";
    return (
      git("rev-parse", "--short=12", "HEAD") +
      (git("status", "--porcelain", "--untracked-files=normal") ? "-dirty" : "")
    );
  } catch {
    return "unknown";
  }
}
export function report() {
  console.log("TERMYRA   Source checkout   " + source());
  for (const name of components) console.log(name.padEnd(15), version(name));
  console.log("\nProtocols");
  for (const file of [
    "lib",
    "creation",
    "roster",
    "play",
    "inspection",
    "inventory",
  ]) {
    for (const [, key, n] of read(`crates/protocol/src/${file}.rs`).matchAll(
      /^pub const (\w*VERSION): u16 = (\d+);/gm,
    ))
      console.log(
        (key === "VERSION"
          ? file === "lib"
            ? "base"
            : file
          : key === "PLAY_VERSION"
            ? "gameplay"
            : key.split("_")[0].toLowerCase()
        ).padEnd(15),
        n,
      );
  }
  console.log(
    "Content release",
    JSON.parse(read("content/play/release.json")).version,
  );
}

// Pass only verified component tags. Never copy .git or a remote URL (which
// may carry credentials) into a build context.
export function buildArgs() {
  const revision = source();
  const tags = /^[0-9a-f]+$/.test(revision)
    ? execFileSync("git", ["tag", "--points-at", "HEAD"], {
        encoding: "utf8",
      }).split("\n")
    : [];
  const args = { TERMYRA_REVISION: revision, TERMYRA_TAGS: "" };
  for (const component of components) {
    const declared = version(component);
    const tag = component + "-v" + declared;
    const release = tags.includes(tag);
    if (release) args.TERMYRA_TAGS += tag + " ";
    const base = declared.split("+")[0];
    args["TERMYRA_" + component.toUpperCase() + "_BUILD"] = release
      ? declared
      : base +
        (base.includes("-") ? ".dev" : "-dev") +
        (revision === "unknown" ? "" : "+g" + revision);
  }
  return Object.entries(args).flatMap(([key, value]) => [
    "--build-arg",
    key + "=" + value.trim(),
  ]);
}
