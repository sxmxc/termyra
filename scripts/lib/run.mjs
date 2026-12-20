import { buildArgs, bundle, image } from "./versions.mjs";
import { spawnSync } from "node:child_process";

export function run(command, ...args) {
  const result = spawnSync(command, args, {
    stdio: "inherit",
  });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

// Image names are project-scoped. Setup and startup reuse installed images,
// while an explicit build or rebuild refreshes only the requested tags.
export function buildImages(core, targets, missingOnly = false) {
  if (bundle) {
    for (const target of targets) {
      const name = target === "realms" ? "realm" : target;
      const ref = image(core, name);
      const inspect = () =>
        spawnSync("docker", ["image", "inspect", "-f", "{{.Id}}", ref], {
          encoding: "utf8",
        });
      const local = bundle.images[name].localId;
      if (local) {
        if (inspect().stdout.trim() !== local)
          throw Error("Missing or changed rehearsal image " + name);
      } else if (!missingOnly || inspect().status !== 0) {
        run("docker", "pull", ref);
      }
    }
    return;
  }
  const selected = targets
    .map((t) => (t === "realms" ? "realm" : t))
    .filter(
      (name) =>
        !missingOnly ||
        spawnSync(
          "docker",
          ["image", "inspect", core + "-" + name + ":infra"],
          { stdio: "ignore" },
        ).status !== 0,
    );
  if (!selected.length) return;
  const metadata = buildArgs();
  for (const name of selected) {
    const dockerfile =
      name === "web"
        ? ["-f", "apps/web/Dockerfile"]
        : ["-f", "config/docker/Dockerfile", "--target", name];
    run(
      "docker",
      "build",
      ...dockerfile,
      ...metadata,
      "-t",
      core + "-" + name + ":infra",
      ".",
    );
  }
}
