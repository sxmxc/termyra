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
// SemVer subset shared by Cargo manifests, release tags and OCI image tags.
// Cargo uses u64 core fields. Prerelease counters can exceed JS safe integers.
const channels = ["alpha", "beta", "rc", "stable"];
export function parseVersion(value) {
  const match =
    typeof value === "string" &&
    value.length <= 128 &&
    /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-(alpha|beta|rc)(?:\.(0|[1-9]\d*))?)?$/.exec(
      value,
    );
  if (!match)
    throw Error(
      "Expected X.Y.Z optionally followed by -alpha, -beta or -rc and an optional .N (128 characters maximum)",
    );
  const core = match.slice(1, 4).map(BigInt);
  if (core.some((n) => n >= 2n ** 64n))
    throw Error("Version exceeds Cargo's numeric range");
  const channel = match[4] ?? "stable";
  const counter = BigInt(match[5] ?? -1);
  return { core, channel, counter };
}

export function nextVersion(value, step) {
  const { core, channel, counter } = parseVersion(value);
  const index = ["major", "minor", "patch"].indexOf(step);
  let target = step;
  if (index >= 0) {
    if (channel !== "stable")
      throw Error("Use stable to promote or specify an exact version");
    target = core
      .map((n, i) => (i < index ? n : i === index ? n + 1n : 0n))
      .join(".");
  } else if (step === "prerelease" || channels.includes(step)) {
    if (channel === "stable")
      throw Error("Already stable. Specify an exact version");
    if (step === channel)
      throw Error("Use prerelease to increment the current channel");
    target = core.join(".");
    if (step === "prerelease")
      target += "-" + channel + "." + (counter < 0n ? 1n : counter + 1n);
    else if (step !== "stable") target += "-" + step + ".1";
  }
  const next = parseVersion(target);
  // An absent counter sorts before .0 and stable follows every prerelease.
  const before = [...core, channels.indexOf(channel), counter];
  const after = [...next.core, channels.indexOf(next.channel), next.counter];
  const first = before.findIndex((n, i) => n !== after[i]);
  if (first >= 0 && after[first] < before[first])
    throw Error("Cannot downgrade " + value + " to " + target);
  return target;
}

export function hasPrerelease(versions) {
  return components.some(
    (name) => parseVersion(versions[name]).channel !== "stable",
  );
}

export function version(name, root = ".") {
  const value =
    bundle && root === "."
      ? bundle.versions[name]
      : read(root + "/" + manifest(name)).match(
          /^version\s*=\s*"([^"]+)"/m,
        )?.[1];
  if (!value) throw Error("Missing application version for " + name);
  releaseTag(name, value);
  return value;
}
export function releaseTag(app, v) {
  if (!components.includes(app)) throw Error("Unknown application");
  parseVersion(v);
  if (app === "server" && v.length > 48)
    throw Error("Realm registry versions may contain at most 48 characters");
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
    const { channel } = parseVersion(declared);
    args["TERMYRA_" + component.toUpperCase() + "_BUILD"] = release
      ? declared
      : declared +
        (channel === "stable" ? "-dev" : ".dev") +
        (revision === "unknown" ? "" : "+g" + revision);
  }
  return Object.entries(args).flatMap(([key, value]) => [
    "--build-arg",
    key + "=" + value.trim(),
  ]);
}
