import { execFileSync } from "node:child_process";

const comprehensive = ["ci", "agents", "docs", "e2e", "deployment", "hygiene"];

export function selectChecks(paths, reason = "") {
  const checks = new Set();
  for (const path of paths) {
    checks.add("fast");
    if (/^(?:\.codex\/agents\/[^/]+\.toml|(?:.*\/)?AGENTS\.md)$/.test(path))
      checks.add("agents");
    else if (/^(?:docs\/api\/|.*\/Cargo\.toml$|Cargo\.|rust-toolchain|\.github\/workflows\/check\.yml)/.test(path))
      reason ||= "Shared build or verification input";
    else if (/^docs\/(?!src\/).*\.md$/.test(path)) continue;
    else if (/^(docs\/|\.github\/workflows\/docs\.yml$)/.test(path))
      checks.add("docs");
    else if (/^(?:[^/]+|.*\/README)\.md$/.test(path)) continue;
    else if (/^(content|crates\/content)\//.test(path)) {
      checks.add("content").add("docs");
      // Native preview fixtures and rendering tests consume catalogue JSON.
      if (path.startsWith("content/") && path.endsWith(".json")) checks.add("preview");
      // characters.rs embeds these resources for persisted dialogue upgrades.
      if (/^(crates\/content\/|content\/play\/dialogue\/(edric|tern)\.yaml$)/.test(path))
        checks.add("server");
    } else if (/^crates\/engine\//.test(path))
      checks.add("ci").add("docs");
    else if (/^apps\/web\/(Dockerfile|nginx\.conf)$/.test(path))
      checks.add("client").add("tools").add("deployment");
    else if (/^(apps\/(client|web)\/|scripts\/web\.mjs$)/.test(path))
      checks.add("client");
    else if (/^apps\/accounts\//.test(path)) checks.add("accounts");
    else if (/^(apps\/server|migrations)\//.test(path)) checks.add("server");
    else if (/^(?:Caddyfile$|compose(?:\.\w+)?\.yaml$|config\/|\.env\.example$|scripts\/(?:setup|stack|realm|pki|lib\/(?:gateway|config|environment|provision|realm|renew|route|runtime|pki))\.mjs$)/.test(path))
      checks.add("tools").add("deployment");
    else if (path === "tests/agents.py") checks.add("agents");
    else if (/^tests\/(config|tooling|pki|static|verification)\.test\.mjs$/.test(path))
      checks.add("tools");
    else if (/^(?:scripts\/(?:distribution|release|version|lib\/versions)\.mjs|dist-workspace\.toml|\.github\/workflows\/(?:images|server-package|termyra-client-release)\.yml|tests\/(release|versions)\.test\.mjs)$/.test(path)) {
      checks.add("tools").add("versions");
      if (path === "scripts/lib/versions.mjs") checks.add("docs");
    } else reason ||= "Unknown or shared path";
  }
  if (reason) return { checks: [...comprehensive], reason };
  if (checks.has("client")) checks.delete("preview");
  if (checks.has("ci"))
    for (const name of ["fast", "tools", "versions", "preview", "client", "content", "accounts", "server"])
      checks.delete(name);
  return { checks: [...checks], reason };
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
    if (event === "workflow_dispatch") return fallback("Manual comprehensive verification");
    if (event === "pull_request") {
      if (!/^[a-f0-9]{40}$/.test(base)) return fallback("Missing pull request base");
      git(cwd, "merge-base", "--is-ancestor", base, "HEAD");
      return changes(cwd, base, false);
    }
    if (!["schedule", "push"].includes(event) || !branch || !/^[\w.-]+\/[\w.-]+$/.test(repository))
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
      if (event === "schedule" && sha !== head) continue;
      if (event === "push" && sha === head) continue;
      git(cwd, "merge-base", "--is-ancestor", sha, head);
      return changes(cwd, sha, false);
    }
    return fallback("No successful verified ancestor");
  } catch {
    return fallback("Unavailable workflow history or divergent revision");
  }
}
