import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  components,
  image,
  imageNames,
  read,
  releaseTag,
  source,
  version,
} from "./lib/versions.mjs";
import { githubRepository, verified } from "./lib/verification.mjs";
import { buildImages } from "./lib/run.mjs";

const usage = `Usage: just release [SERVICE[,SERVICE...] [VERSION]] [--dry-run|--no-build]
  node scripts/release.mjs accepts the same arguments.
  SERVICE: client, server, accounts or all (default). VERSION must match one manifest.
  --dry-run   Check main and tags against origin without writing or building.
  New GitHub tags require successful Verify on the same main revision.
  By default, push missing annotated tags, then build local images at their exact tags.
  --no-build  Publish tags only. Existing remote tags never trigger a second push.`;

function options() {
  const args = process.argv.slice(2);
  if (args.length === 1 && args[0] === "--help") {
    console.log(usage);
    process.exit(0);
  }
  const option = args.at(-1)?.startsWith("--") ? args.pop() : undefined;
  const [selector = "all", expected, ...extra] = args;
  const apps = selector === "all" ? components : selector.split(",");
  if (
    ![undefined, "--dry-run", "--no-build"].includes(option) ||
    extra.length ||
    apps.some((a) => !components.includes(a)) ||
    apps.length !== new Set(apps).size ||
    (expected !== undefined && apps.length !== 1)
  )
    throw Error(usage);
  if (expected !== undefined && version(apps[0]) !== expected)
    throw Error(
      "Version must match Cargo.toml. Prepare and commit version changes first.",
    );
  return {
    apps,
    preview: option === "--dry-run",
    build: option !== "--no-build",
  };
}

const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();

function plan(apps) {
  const head = git("rev-parse", "HEAD");
  if (
    git("branch", "--show-current") !== "main" ||
    source() !== head.slice(0, 12)
  )
    throw Error("Release from a clean main checkout.");
  const url = git("remote", "get-url", "origin");
  if (git("remote", "get-url", "--push", "--all", "origin") !== url)
    throw Error(
      "Expected a single matching fetch and push destination for origin.",
    );
  const lock = read("Cargo.lock").replaceAll("\r\n", "\n");
  const remote = new Map(
    git(
      "ls-remote",
      "--refs",
      "origin",
      "refs/heads/main",
      "refs/tags/termyra-*-v*",
    )
      .split("\n")
      .map((line) => line.split("\t").reverse()),
  );
  if (remote.get("refs/heads/main") !== head)
    throw Error(
      "Release requires HEAD to match origin/main. Push or synchronize reviewed changes first.",
    );
  console.log("Release from origin/main " + head);
  return apps.map((app) => {
    const v = version(app);
    const tag = releaseTag(app, v);
    if (
      !lock.includes(
        '[[package]]\nname = "termyra-' + app + '"\nversion = "' + v + '"\n',
      )
    )
      throw Error("Cargo.lock does not match " + app);
    const ref = "refs/tags/" + tag;
    const published = remote.get(ref);
    const local = git("tag", "--list", tag) === tag;
    if (published && !local)
      throw Error("Missing local " + tag + ". Fetch origin tags and retry.");
    const commit = local ? git("rev-parse", ref + "^{commit}") : head;
    if (published ? git("rev-parse", ref) !== published : commit !== head)
      throw Error("Conflicting tag " + tag + ". Never move a release tag.");
    if (local && !published && git("cat-file", "-t", ref) !== "tag")
      throw Error("Expected an annotated tag for " + tag);
    if (commit !== head) git("merge-base", "--is-ancestor", commit, head);
    console.log(published ? "Reuse" : "Publish", tag, commit.slice(0, 12));
    return { app, v, tag, ref, published, local, commit };
  });
}

// A clean clone excludes ignored development files and lets independently
// released applications retain their own revision, Dockerfile and version.
function buildLocal(core, entries) {
  const root = process.cwd();
  const dir = mkdtempSync(join(tmpdir(), "termyra-release-"));
  try {
    git("clone", "--quiet", "--shared", "--no-checkout", ".", dir);
    process.chdir(dir);
    for (const { app, v, tag, commit } of entries) {
      git("checkout", "--quiet", "--detach", "refs/tags/" + tag);
      const revision = source();
      if (revision !== commit.slice(0, 12) || version(app) !== v)
        throw Error("Unexpected source for " + tag);
      const name = imageNames[app];
      buildImages(core, [name], false, commit);
      const ref = image(core, name);
      const labels = JSON.parse(
        execFileSync(
          "docker",
          ["image", "inspect", "--format", "{{json .Config.Labels}}", ref],
          { encoding: "utf8" },
        ),
      );
      if (
        labels["org.opencontainers.image.version"] !== v ||
        labels["org.opencontainers.image.revision"] !== revision ||
        labels["org.opencontainers.image.title"] !== "termyra-" + app
      )
        throw Error("Unexpected image identity for " + ref);
      console.log("Verified", ref, v, revision);
    }
  } finally {
    process.chdir(root);
    rmSync(dir, { recursive: true, force: true });
  }
}

async function release() {
  const { apps, preview, build } = options();
  const entries = plan(apps);
  const core = build ? (await import("./lib/provision.mjs")).project() : null;
  if (build)
    console.log(
      "Local builds:",
      entries.map((e) => image(core, imageNames[e.app])).join(", "),
    );
  const pending = entries.filter((e) => !e.published);
  if (pending.length) {
    const origin = git("remote", "get-url", "origin");
    const repository = githubRepository(origin);
    if (repository && !(await verified(pending[0].commit, repository, process.env.GH_TOKEN)))
      throw Error("Verify must pass on this origin/main revision before publishing tags.");
  }
  if (preview) return;
  if (build) execFileSync("docker", ["version"], { stdio: "ignore" });
  for (const { app, v, tag, local, commit } of pending) {
    if (!local) git("tag", "-a", tag, "-m", "Termyra " + app + " " + v, commit);
  }
  if (pending.length) {
    const specs = pending.map(({ ref, commit }) => {
      const object = git("rev-parse", ref);
      if (git("rev-parse", object + "^{commit}") !== commit)
        throw Error("Tag changed during release: " + ref);
      return object + ":" + ref;
    });
    try {
      git("push", "--atomic", "--no-follow-tags", "origin", ...specs);
    } catch (error) {
      console.error(
        "Push failed. Check origin with just release --dry-run before retrying. Matching tags will be reused.",
      );
      throw error;
    }
    console.log("Tags pushed. Check GitHub Actions for publication results.");
  }
  if (build) {
    try {
      buildLocal(core, entries);
    } catch (error) {
      console.error(
        "Local build failed. Release tags remain on origin. Resolve the build issue and retry the same selection.",
      );
      throw error;
    }
  }
}

release().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
