import { execFileSync } from "node:child_process";

export function proseOnly(paths) {
  return paths.length > 0 && paths.every((path) =>
    /^(?:README|TODO|AGENTS|docs\/(?!api\/)[^\n]+)\.md$/.test(path)
  );
}

// A merge ref already includes the base branch. Compare the complete trees,
// including deletions and both sides of renames. Unknown bases get full CI.
export function changedPaths(base) {
  if (!/^[a-f0-9]{40}$/.test(base) || /^0+$/.test(base)) return [];
  try {
    return execFileSync("git", [
      "diff", "--no-renames", "--name-only", "-z", base, "HEAD", "--",
    ], { encoding: "utf8" }).split("\0").filter(Boolean);
  } catch {
    return [];
  }
}

// Support Git's scp-style syntax and standard SSH and HTTPS URLs.
// Never forward remote credentials or send an API token to the Git remote.
export function githubRepository(origin) {
  const remote = origin.replace(/^(?:[^@/]+@)?github\.com:/i, "ssh://github.com/");
  if (!/^(?:https?|ssh|git):\/\//i.test(remote)) return null;
  const url = new URL(remote);
  if (url.hostname.toLowerCase() !== "github.com") return null;
  const name = url.pathname.match(/^\/([\w.-]+\/[\w.-]+?)(?:\.git)?\/?$/i);
  if (!name) throw Error("Invalid GitHub origin");
  return name[1];
}

export function passed(run, revision) {
  return run?.head_sha === revision && run.head_branch === "main" &&
    run.event === "push" && run.path === ".github/workflows/check.yml" &&
    run.status === "completed" && run.conclusion === "success";
}

export async function verified(revision, repository, token) {
  if (!/^[a-f0-9]{40}$/.test(revision) || !/^[\w.-]+\/[\w.-]+$/.test(repository))
    throw Error("Invalid GitHub revision or repository");
  const url = new URL(`https://api.github.com/repos/${repository}/actions/workflows/check.yml/runs`);
  url.search = new URLSearchParams({
    event: "push", branch: "main", head_sha: revision, per_page: "1",
  });
  const response = await fetch(url, {
    signal: AbortSignal.timeout(15000),
    headers: token ? { Authorization: "Bearer " + token } : {},
  });
  if (!response.ok) throw Error("Cannot verify GitHub Actions result (HTTP " + response.status + ")");
  const { workflow_runs } = await response.json();
  return passed(workflow_runs[0], revision);
}
