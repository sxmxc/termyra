import { execFileSync } from "node:child_process";

export function selectChecks(paths, reason = "") {
  if (!paths.length && !reason) return { checks: [], reason };
  const prose = paths.every(path => path.endsWith(".md") || path.startsWith(".codex/agents/"));
  const checks = [reason || !prose ? "ci" : "fast"];
  if (reason || paths.some(path => path.startsWith(".codex/agents/") || /(^|\/)AGENTS\.md$/.test(path)))
    checks.push("agents");
  return { checks, reason };
}

function git(cwd, ...args) {
  return execFileSync("git", args, {
    cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
  });
}

function changes(cwd, base, local) {
  const diff = (...args) => git(cwd, "diff", "--no-renames", "--name-only", "-z", ...args, "--");
  const files = [diff(base, "HEAD")];
  if (local) files.push(diff("--cached"), diff(), git(cwd, "ls-files", "-z", "--others", "--exclude-standard"));
  return { base, paths: [...new Set(files.join("").split("\0").filter(Boolean))], reason: "" };
}

function fallback(reason) {
  return { base: "", paths: [], reason };
}

export function localChanges(base, cwd) {
  try {
    const ref = base || (git(cwd, "remote").split("\n").includes("origin") ? "origin/main" : "@{upstream}");
    const revision = git(cwd, "rev-parse", "--verify", "--end-of-options", ref + "^{commit}").trim();
    const ancestor = git(cwd, "merge-base", "HEAD", revision).trim();
    return { ...changes(cwd, ancestor, true), base: ref + " (" + ancestor + ")" };
  } catch {
    return fallback("Unavailable local comparison revision or history");
  }
}

export async function hostedChanges({ event, repository, token, branch, base, cwd }) {
  try {
    if (event === "workflow_dispatch") return fallback("Manual verification");
    if (event === "pull_request") {
      if (!/^[a-f0-9]{40}$/.test(base)) return fallback("Missing pull request base");
      git(cwd, "merge-base", "--is-ancestor", base, "HEAD");
      return changes(cwd, base, false);
    }
    if (event !== "push" || !branch || !/^[\w.-]+\/[\w.-]+$/.test(repository))
      return fallback("Invalid workflow context");
    const url = new URL(`https://api.github.com/repos/${repository}/actions/workflows/check.yml/runs`);
    url.search = new URLSearchParams({ event, branch, status: "success", per_page: "30" });
    const response = await fetch(url, {
      signal: AbortSignal.timeout(15000),
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) return fallback("Workflow history unavailable");
    const head = git(cwd, "rev-parse", "HEAD").trim();
    for (const run of (await response.json()).workflow_runs) {
      const sha = run.head_sha;
      if (run.repository?.full_name !== repository || run.head_branch !== branch ||
          run.event !== event || run.path !== ".github/workflows/check.yml" ||
          run.status !== "completed" || run.conclusion !== "success" ||
          !/^[a-f0-9]{40}$/.test(sha)) continue;
      if (sha === head) continue;
      git(cwd, "merge-base", "--is-ancestor", sha, head);
      return changes(cwd, sha, false);
    }
    return fallback("No successful verified ancestor");
  } catch {
    return fallback("Unavailable workflow history or divergent revision");
  }
}
