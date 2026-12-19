import { execFileSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";

export const components = ["client", "server", "accounts"];
export const read = path => readFileSync(path, "utf8");
export const manifest = name => `apps/${name}/Cargo.toml`;
export function version(name, root = ".") {
  const value = read(root + "/" + manifest(name)).match(/^version\s*=\s*"([^"]+)"/m);
  if (!value) throw Error("Missing application version for " + name);
  return value[1];
}
export function source() {
  const git = (...args) => execFileSync("git", args, {
    encoding: "utf8", stdio: ["ignore", "pipe", "ignore"],
  }).trim();
  try {
    if (!existsSync(".git")) return "unknown";
    return git("rev-parse", "--short=12", "HEAD") +
      (git("status", "--porcelain", "--untracked-files=normal") ? "-dirty" : "");
  } catch { return "unknown"; }
}
export function report() {
  console.log("TERMYRA   Source checkout   " + source());
  for (const name of components) console.log(name.padEnd(15), version(name));
  console.log("\nProtocols");
  for (const file of ["lib","creation","roster","play","inspection","inventory"]) {
    for (const [,key,n] of read(`crates/protocol/src/${file}.rs`).matchAll(/^pub const (\w*VERSION): u16 = (\d+);/gm))
      console.log((key==="VERSION" ? (file==="lib" ? "base":file) : key.split("_")[0].toLowerCase()).padEnd(15), n);
  }
  console.log("Content release", JSON.parse(read("content/play/release.json")).version);
}
