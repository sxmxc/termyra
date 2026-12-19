import { homedir } from "node:os";
import { execFileSync } from "node:child_process";
import {
  mkdtempSync,
  existsSync,
  readFileSync,
  writeFileSync,
  mkdirSync,
  renameSync,
  rmSync,
} from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
const usage = `Usage: node scripts/web.mjs setup|check|build|preview
setup installs the wasm32-unknown-unknown target and pinned wasm-bindgen CLI under Cargo home/termyra/VERSION.
check reports missing prerequisites without installing. build compiles and packages apps/web/dist.
preview builds debug fixtures in a private site for tests/preview.py only.
Set WASM_BINDGEN to an existing matching executable to skip local installation.
Example: node scripts/web.mjs build`;
const [cmd, ...extra] = process.argv.slice(2);
if (cmd === "--help" && !extra.length) {
  console.log(usage);
  process.exit(0);
}
if (!["setup", "check", "build", "preview"].includes(cmd) || extra.length)
  throw Error(usage);
const target = "wasm32-unknown-unknown",
  version = "0.2.130";
const root = resolve(
  process.env.CARGO_HOME || resolve(homedir(), ".cargo"),
  "termyra",
  version,
);
const tool =
  process.env.WASM_BINDGEN ||
  resolve(
    root,
    "bin/wasm-bindgen" + (process.platform === "win32" ? ".exe" : ""),
  );
const run = (file, ...args) => execFileSync(file, args, { stdio: "inherit" });
const output = (file, ...args) =>
  execFileSync(file, args, { encoding: "utf8" }).trim();
if (
  !output("rustup", "target", "list", "--installed")
    .split(/\s+/)
    .includes(target)
) {
  if (cmd !== "setup")
    throw Error("Missing Rust WASM target. Run node scripts/web.mjs setup");
  run("rustup", "target", "add", target);
}
if (
  !existsSync(tool) ||
  output(tool, "--version") !== "wasm-bindgen " + version
) {
  if (cmd !== "setup" || process.env.WASM_BINDGEN)
    throw Error(
      "Expected wasm-bindgen " +
        version +
        ". Run node scripts/web.mjs setup or correct WASM_BINDGEN",
    );
  run(
    "cargo",
    "install",
    "wasm-bindgen-cli",
    "--version",
    version,
    "--locked",
    "--root",
    root,
    "--bin",
    "wasm-bindgen",
  );
}
if (cmd === "preview") {
  const dest = process.env.TERMYRA_PREVIEW_DIR;
  if (!dest || existsSync(dest)) throw Error("Use just preview SCENE browser");
  run(
    "cargo",
    "build",
    "--locked",
    "-p",
    "termyra-client",
    "--lib",
    "--features",
    "preview",
    "--target",
    target,
    "--target-dir",
    "target",
  );
  run(
    tool,
    "--target",
    "web",
    "--no-typescript",
    "--out-dir",
    dest + "/assets",
    "target/" + target + "/debug/termyra_web.wasm",
  );
  process.exit(0);
}
if (cmd !== "build") process.exit(0);
run(
  "cargo",
  "build",
  "--locked",
  "--profile",
  "browser",
  "-p",
  "termyra-client",
  "--lib",
  "--target",
  target,
  "--target-dir",
  "target",
);
// Stage beside the destination so publishing works across filesystem boundaries.
const dir = "apps/web/dist";
const stage = mkdtempSync(dir + ".next-");
try {
  const tmp = stage + "/site";
  const bindings = stage + "/bindings";
  mkdirSync(tmp + "/assets", { recursive: true });
  run(
    tool,
    "--target",
    "web",
    "--no-typescript",
    "--remove-name-section",
    "--remove-producers-section",
    "--out-dir",
    bindings,
    "target/" + target + "/browser/termyra_web.wasm",
  );
  function asset(name, ext, data) {
    const hash = createHash("sha256").update(data).digest("hex").slice(0, 16);
    const file = name + "-" + hash + "." + ext;
    writeFileSync(tmp + "/assets/" + file, data);
    return file;
  }
  const read = (s) => readFileSync(s, "utf8");
  const wasm = asset(
    "termyra_web",
    "wasm",
    readFileSync(bindings + "/termyra_web_bg.wasm"),
  );
  const js = asset(
    "termyra_web",
    "js",
    read(bindings + "/termyra_web.js").replaceAll("termyra_web_bg.wasm", wasm),
  );
  const app = asset(
    "platform",
    "js",
    read("apps/web/public/platform.js").replace("./termyra_web.js", "./" + js),
  );
  const css = asset("screen", "css", read("apps/web/public/screen.css"));
  writeFileSync(
    tmp + "/index.html",
    read("apps/web/public/index.html")
      .replace("platform.js", app)
      .replace("screen.css", css),
  );
  rmSync(dir, { recursive: true, force: true });
  renameSync(tmp, dir);
} finally {
  rmSync(stage, { recursive: true, force: true });
}
