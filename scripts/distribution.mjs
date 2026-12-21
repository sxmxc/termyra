import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, normalize } from "node:path";
import {
  components,
  imageNames as names,
  imageRegistry,
  releaseTag,
  protocols,
  read,
  source,
  version,
} from "./lib/versions.mjs";

const usage = `Usage: node scripts/distribution.mjs image TAG | package [--local PREFIX]
image validates a manifest tag and prints GitHub job outputs.
package verifies public Linux images with skopeo and writes target/server-package.
--local checks Docker images PREFIX-{accounts,realm,web}:trial for isolated rehearsals only.`;
if (process.argv[2] === "--help") {
  console.log(usage);
  process.exit(0);
}
const repository = "https://github.com/sxmxc/termyra";
const sha = (data) => createHash("sha256").update(data).digest("hex");
const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: "utf8" });
const versions = Object.fromEntries(
  components.map((app) => [app, version(app)]),
);
function plan(app) {
  const v = versions[app];
  const target = names[app];
  const registry = imageRegistry(app);
  const builds = app === "client"
    ? [{ id: "web", runner: "ubuntu-24.04", platforms: "linux/amd64,linux/arm64" }]
    : [
        { id: "amd64", runner: "ubuntu-24.04", platforms: "linux/amd64" },
        { id: "arm64", runner: "ubuntu-24.04-arm", platforms: "linux/arm64" },
      ];
  return {
    registry,
    matrix: JSON.stringify({ include: builds }),
    image: registry + ":" + v,
    tag: releaseTag(app, v),
    version: v,
    file: app === "client" ? "apps/web/Dockerfile" : "config/docker/Dockerfile",
    target: app === "client" ? "" : target,
    key: "TERMYRA_" + app.toUpperCase() + "_BUILD",
  };
}

function verify(app, labels) {
  const field = (key) => labels?.["org.opencontainers.image." + key];
  if (
    field("version") !== versions[app] ||
    field("title") !== "termyra-" + app ||
    field("source") !== repository ||
    !/^[0-9a-f]{12,40}$/.test(field("revision"))
  )
    throw Error("Unexpected release identity for " + app);
  return field("revision");
}
function resolveImage(app, local) {
  if (local) {
    const ref = local + "-" + names[app] + ":trial";
    const [info] = JSON.parse(run("docker", "image", "inspect", ref));
    if (info.Os !== "linux") throw Error("Expected Linux image");
    return {
      ref,
      revision: verify(app, info.Config.Labels),
      localId: info.Id,
      platforms: [info.Architecture],
    };
  }
  const { image, tag, registry: repo } = plan(app);
  const raw = execFileSync("skopeo", ["inspect", "--raw", "docker://" + image]);
  const index = JSON.parse(raw);
  const ref = repo + "@sha256:" + sha(raw);
  const platforms = ["amd64", "arm64"];
  const revision = run(
    "git",
    "rev-parse",
    "--verify",
    "refs/tags/" + tag + "^{commit}",
  ).trim();
  for (const arch of platforms) {
    const matches = index.manifests.filter(
      ({ platform: p }) => p?.os === "linux" && p.architecture === arch,
    );
    if (
      matches.length !== 1 ||
      !/^sha256:[a-f0-9]{64}$/.test(matches[0].digest)
    )
      throw Error("Missing or ambiguous Linux " + arch + " for " + image);
    const config = JSON.parse(
      run(
        "skopeo",
        "inspect",
        "--config",
        "docker://" + repo + "@" + matches[0].digest,
      ),
    );
    if (
      config.os !== "linux" ||
      config.architecture !== arch ||
      verify(app, config.config.Labels) !== revision
    )
      throw Error("Platform or tag revision mismatch for " + image);
  }
  return { ref, revision, platforms };
}

const files = [
  "LICENSE",
  "LICENSING.md",
  "LICENSE-CC-BY-SA-4.0.txt",
  ".env.example",
  "Caddyfile",
  "compose.yaml",
  "compose.db.yaml",
  "compose.http.yaml",
  "compose.mailpit.yaml",
  "config/directory.json",
  "config/realms/normal.json",
  "config/realms/hardcore.json",
  "config/docker/edge.sh",
  "config/docker/postgres.sh",
  "config/docker/realm-hba.conf",
  "docs/deployment.md",
  "docs/configuration.md",
  "docs/pki.md",
  ...["setup", "stack", "realm", "pki"].map((f) => "scripts/" + f + ".mjs"),
  ...[
    "caddy",
    "config",
    "environment",
    "pki",
    "provision",
    "realm",
    "renew",
    "route",
    "run",
    "runtime",
    "versions",
    "workspace",
  ].map((f) => "scripts/lib/" + f + ".mjs"),
];
function recipes() {
  const keep = new Set(
    "setup doctor up down restart status logs ca account db-status db-backup pki start stop realm".split(
      " ",
    ),
  );
  const blocks = read("justfile")
    .split(/\r?\n\r?\n/)
    .filter((block) => {
      const name = block.match(/^([a-z-]+)(?: |:)/m)?.[1];
      return keep.delete(name);
    });
  if (keep.size) throw Error("Missing operational recipes " + [...keep]);
  return (
    "[private]\ndefault:\n    @just --list\n\n" + blocks.join("\n\n") + "\n"
  );
}

function assemble(local) {
  const images = Object.fromEntries(
    components.map((app) => [names[app], resolveImage(app, local)]),
  );
  const revision = local
    ? images.accounts.revision
    : run("git", "rev-parse", "HEAD").trim();
  if (
    !/^[a-f0-9]{12,40}$/.test(revision) ||
    (!local && source() !== revision.slice(0, 12))
  )
    throw Error("Package from a clean Git revision");
  const manifest = {
    rehearsal: Boolean(local),
    revision,
    versions,
    images,
    protocols: protocols(),
    content: JSON.parse(read("content/play/release.json")).version,
  };
  const temp = mkdtempSync(join(tmpdir(), "termyra-bundle-"));
  try {
    const root = join(temp, "termyra-server");
    function put(file, bytes) {
      const path = join(root, file);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, bytes, { flag: "wx", mode: 0o644 });
    }
    for (const file of files) {
      for (let part = file; part !== "."; part = dirname(part))
        if (lstatSync(part).isSymbolicLink())
          throw Error("Unexpected symlink " + part);
      if (!lstatSync(file).isFile())
        throw Error("Expected regular file " + file);
      if (file === "compose.yaml") {
        let compose = read(file);
        for (const name of ["accounts", "web"]) {
          const old = "$" + "{COMPOSE_PROJECT_NAME}-" + name + ":infra";
          if (!compose.includes(old))
            throw Error("Missing Compose image " + name);
          compose = compose.replace(old, images[name].ref);
        }
        put(file, compose);
      } else if (file.startsWith("docs/")) {
        // Preserve offline links within the bundle and pin source-only references.
        put(file, read(file).replace(/\]\(([^)\s]+)\)/g, (link, url) => {
          if (/^(https?:|#)/.test(url)) return link;
          const path = normalize(join(dirname(file), url));
          if (files.includes(path.split("#")[0])) return link;
          return "](" + repository + "/blob/" + revision + "/" + path + ")";
        }));
      } else put(file, readFileSync(file));
    }
    const generated = {
      justfile: recipes(),
      "SOURCE.txt": [
        "Operator files " + repository + "/tree/" + revision,
        ...Object.entries(images).map(([name, info]) => name + " " + repository + "/tree/" + info.revision),
      ].join("\n") + "\n",
      "release.json": JSON.stringify(manifest, null, 2) + "\n",
    };
    for (const [file, data] of Object.entries(generated)) put(file, data);
    execFileSync("just", ["--summary"], { cwd: root });
    const archive = execFileSync("tar", [
      "--sort=name",
      "--mtime=@0",
      "--owner=0",
      "--group=0",
      "--numeric-owner",
      "-czf",
      "-",
      "-C",
      temp,
      "termyra-server",
    ]);
    const contents = execFileSync("tar", ["-tzf", "-"], {
      input: archive,
      encoding: "utf8",
    })
      .trim()
      .split("\n")
      .filter((file) => !file.endsWith("/"));
    const expected = new Set(
      [...files, ...Object.keys(generated)].map((file) => "termyra-server/" + file),
    );
    for (const file of contents)
      if (!expected.delete(file)) throw Error("Unexpected or duplicate archive file: " + file);
    if (expected.size) throw Error("Missing archive files: " + [...expected].join(", "));
    const hash = sha(archive);
    const name =
      "termyra-server-" +
      revision.slice(0, 12) +
      "-" +
      hash.slice(0, 12) +
      ".tar.gz";
    const out = "target/server-package";
    for (const dir of ["target", out]) {
      if (!lstatSync(dir, { throwIfNoEntry: false })) mkdirSync(dir);
      if (!lstatSync(dir).isDirectory())
        throw Error("Invalid output directory");
    }
    for (const [file, data] of [
      [name, archive],
      [name + ".sha256", hash + "  " + name + "\n"],
    ]) {
      const path = join(out, file);
      const prior = lstatSync(path, { throwIfNoEntry: false });
      if (!prior) writeFileSync(path, data, { flag: "wx" });
      else if (!prior.isFile() || !readFileSync(path).equals(Buffer.from(data)))
        throw Error("Refusing to replace " + path);
    }
    console.log(name);
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}
const [action, arg, prefix, ...extra] = process.argv.slice(2);
if (action === "image" && arg && !prefix) {
  const selected = components.map(plan).find((p) => p.tag === arg);
  if (!selected)
    throw Error("Release tag must match an application manifest exactly");
  for (const [key, value] of Object.entries(selected))
    console.log(key + "=" + value);
} else if (
  action === "package" &&
  !extra.length &&
  (!arg || (arg === "--local" && prefix && /^[a-z][a-z0-9-]+$/.test(prefix)))
)
  assemble(prefix);
else throw Error(usage);
