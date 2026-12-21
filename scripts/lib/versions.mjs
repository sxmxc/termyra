import { execFileSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";

export const components = ["client", "server", "accounts"];
export const imageNames = {
  accounts: "accounts",
  server: "realm",
  client: "web",
};
export function imageRegistry(app) {
  if (!components.includes(app)) throw Error("Unknown application");
  return "ghcr.io/sxmxc/termyra-" + (app === "client" ? "web" : app);
}
export const read = (path) => readFileSync(path, "utf8");
export const bundle =
  !existsSync("Cargo.toml") && existsSync("release.json")
    ? JSON.parse(read("release.json"))
    : null;
export function image(core, name) {
  if (!bundle) return core + "-" + name + ":infra";
  const ref = bundle.images[name]?.ref;
  if (!ref) throw Error("Missing packaged image for " + name);
  return ref;
}
export const manifest = (name) => `apps/${name}/Cargo.toml`;
export function version(name, root = ".") {
  if (bundle && root === ".") return bundle.versions[name];
  const value = read(root + "/" + manifest(name)).match(
    /^version\s*=\s*"([^"]+)"/m,
  );
  if (!value) throw Error("Missing application version for " + name);
  return value[1];
}
export function releaseTag(app, v) {
  if (
    !components.includes(app) ||
    !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(v) ||
    v.length > 128
  )
    throw Error("Expected an OCI-compatible application version");
  return "termyra-" + app + "-v" + v;
}
export function source() {
  if (bundle) return bundle.revision;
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
export function protocols() {
  const result = {};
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
      result[
        key === "VERSION"
          ? file === "lib"
            ? "base"
            : file
          : key === "PLAY_VERSION"
            ? "gameplay"
            : key.split("_")[0].toLowerCase()
      ] = Number(n);
  }
  return result;
}
export function report() {
  console.log("TERMYRA   Source checkout   " + source());
  for (const name of components) console.log(name.padEnd(15), version(name));
  console.log("\nProtocols");
  for (const [key, value] of Object.entries(protocols()))
    console.log(key.padEnd(15), value);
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
    const release = tags.includes(tag) || tags.includes("termyra-" + tag);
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
