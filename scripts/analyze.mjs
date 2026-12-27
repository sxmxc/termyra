import { summarize } from "./lib/analysis.mjs";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const usage = "Usage: just analyze adventures [COUNT | SEED OFFER] or just analyze combat";
const args = process.argv.slice(2);
while (args.at(-1) === "") args.pop();
const [mode, input, offer] = args;
if (mode === "--help") {
  console.log(usage);
  process.exit(0);
}
const integer = (s) => /^(0|[1-9]\d*)$/.test(s);
const count = args.length === 2 && integer(input) && +input >= 1 && +input <= 10000;
const replay = args.length === 3 && integer(input) && +input < 10000 &&
  integer(offer) && +offer <= 4294967295;
const valid = mode === "combat"
  ? args.length === 1
  : mode === "adventures" && (args.length === 1 || count || replay);
if (!valid) throw Error(usage);

function digest(paths) {
  const hash = createHash("sha256");
  function add(path) {
    const stat = lstatSync(path);
    if (stat.isDirectory()) {
      for (const name of readdirSync(path).sort()) add(path + "/" + name);
    } else if (stat.isFile()) {
      hash.update(path + "\0" + stat.size + "\0").update(readFileSync(path));
    } else throw Error(path);
  }
  paths.forEach(add);
  return hash.digest("hex");
}
for (const path of ["target", "target/diagnostics"]) {
  if (!existsSync(path)) mkdirSync(path);
  if (!lstatSync(path).isDirectory()) throw Error(path);
}
const dir = mkdtempSync(resolve("target/diagnostics", mode + "-"));
const ranks = [];
Array.from({ length: 10000 }, (_, seed) => [
  createHash("sha256").update("v19/" + seed).digest("hex"), seed,
]).sort().forEach(([, seed], i) => { ranks[seed] = i; });
const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();
const manifest = {
  client: readFileSync("apps/client/Cargo.toml", "utf8").match(/^version = "([^"]+)"/m)[1],
  realm: readFileSync("apps/server/Cargo.toml", "utf8").match(/^version = "([^"]+)"/m)[1],
  revision: git("rev-parse", "HEAD"),
  baseline: "dd0a05c",
  play: JSON.parse(readFileSync("content/play/release.json")).version,
  save: Number(readFileSync("crates/game/src/adventure/mod.rs", "utf8").match(/SAVE_VERSION: u32 = (\d+)/)[1]),
  content: digest(["content"]),
  diagnostic: digest(["scripts/analyze.mjs", "scripts/lib/analysis.mjs", "crates/content/tests/analyze.rs", "crates/content/tests/analysis", "justfile"]),
  engine: digest(["crates/game/src", "crates/rpg/src", "crates/dungeon-master/src", "crates/content/src", "crates/game-types/src", "Cargo.lock"]),
  rust: execFileSync("rustc", ["-V"], { encoding: "utf8" }).trim(),
  command: "just analyze " + args.join(" "), mode,
  start: offer === undefined ? 0 : +input,
  count: mode === "combat" ? 32 : offer === undefined ? +(input ?? 10000) : 1,
  offer: offer === undefined ? null : +offer,
  plan: mode === "combat" ? "Mage seeds 0..31, other classes 0..3. Last offer, population, elite and surviving population to elite. Levels 1/10/20, sizes 1/2/4 plus 3/5/7/11/14/15/17. Path by seed modulo three, path mastery by party size and second direction on odd seeds and paired opposite builds at 20. Focused/area/tactical with starting or arranged triggers, 200 decisions" :
    "SHA256(v19/SEED) rank r, level 1+r%20, size 1+floor(r/20)%4. Trace ranks <1000 or explicit replay, 200 commands each. Compare posted work, force and continued exploration. Independently sample every destination with short, interactive and scavenging visits. Full boards also check five ward profiles and the Warlock substitute, tracing ranks below 100.",
  ranks: mode === "combat" ? [] : ranks,
};
writeFileSync(dir + "/manifest.json", JSON.stringify(manifest));
console.log(dir);
execFileSync("cargo", ["test", "--release", "--locked", "-p", "termyra-content", "--test", "analyze", "--", "--ignored"], {
  env: { ...process.env, TERMYRA_ANALYSIS: dir },
  stdio: "inherit",
});
await summarize(dir);
console.log(readFileSync(dir + "/summary.md", "utf8"));
