// Rehearse the save 14 transition with the prior binary's real catalogue,
// command processing and serializer. The current game never reads these files.
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isolated, testEnvironment } from "./isolation.mjs";

const previous = "9ca3920726f6a838b9db824c479d4e84232894bd";
const env = testEnvironment(process.env);
const dir = mkdtempSync(join(tmpdir(), "termyra-upgrade-"));
try {
  const archive = join(dir, "previous.tar");
  execFileSync("git", ["archive", previous, "-o", archive], { env });
  execFileSync("tar", ["-xf", archive, "-C", dir], { env });
  appendFileSync(
    join(dir, "crates/content/tests/expedition.rs"),
    readFileSync("tests/support/save14.rs"),
  );
  execFileSync(
    "cargo",
    ["test", "--locked", "-p", "termyra-content", "--test", "expedition", "write_v14_upgrade_case"],
    { cwd: dir, env, stdio: "inherit" },
  );
  env.TERMYRA_PREVIOUS_FIXTURE = join(dir, "crates/content/v14.json");
  await isolated(env, (run) =>
    run("cargo", "test", "--locked", "-p", "termyra-server", "--bin", "termyra-server",
        "upgrade::tests", "--", "--include-ignored"),
  );
} finally {
  rmSync(dir, { recursive: true, force: true });
}
