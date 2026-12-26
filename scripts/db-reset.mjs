// Source maintenance only. Never called by setup, upgrades or the server archive.
import { execFileSync } from "node:child_process";
import { X509Certificate } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { createInterface } from "node:readline/promises";
import { composeFiles, reconcile } from "./lib/environment.mjs";
import { bindings, checkAuthority, runtimeEnv } from "./lib/runtime.mjs";
import {
  backup,
  container,
  passwordFor,
  project,
  provisionDatabase,
  requireVolume,
  sql,
  verifyRole,
} from "./lib/provision.mjs";
import { migrateDatabase, register } from "./lib/realm.mjs";
import { buildArgs, image, source } from "./lib/versions.mjs";

const docker = (...args) =>
  execFileSync("docker", args, { encoding: "utf8" }).trim();
const accounts = { slug: "accounts", db: "termyra_accounts" };
const usage = `Usage: just db-reset SLUG | realms | all
SLUG replaces one realm database. realms replaces every local realm database.
This deletes characters, history, social preferences, reports and staff records.
all also permanently deletes Accounts, credentials, sessions and invitations.
Use a clean source checkout and matching images from just build. Stop affected
writers first. A private backup and typed confirmation precede deletion.`;

function requireImages(core, full) {
  const revision = source();
  if (!/^[a-f0-9]{12}$/.test(revision))
    throw Error("Use a clean source revision and run just build first.");
  const args = buildArgs();
  for (const app of full ? ["server", "accounts"] : ["server"]) {
    try {
      const tag = image(core, app === "server" ? "realm" : app);
      const labels = JSON.parse(
        docker("image", "inspect", "-f", "{{json .Config.Labels}}", tag),
      );
      const field = (key) => labels["org.opencontainers.image." + key];
      if (
        field("title") === "termyra-" + app &&
        field("revision") === revision &&
        args.includes(
          "TERMYRA_" + app.toUpperCase() + "_BUILD=" + field("version"),
        )
      )
        continue;
    } catch {
      /* missing local image */
    }
    throw Error("Missing or stale " + app + " migrator. Run just build first.");
  }
}

function stopped(core, records) {
  for (const { slug } of records) {
    const account = slug === accounts.slug;
    const owner = account ? core : core + "-r-" + slug;
    const service = account ? "accounts" : "realm-" + slug;
    if (
      docker(
        "ps",
        "-q",
        "--filter",
        "label=com.docker.compose.project=" + owner,
        "--filter",
        "label=com.docker.compose.service=" + service,
      )
    )
      throw Error(
        "Check vacancy first, then run " +
          (account ? "just stop accounts" : "just realm stop " + slug),
      );
  }
}

function validate(records, group) {
  if (
    group &&
    Number(sql(accounts.db, "SELECT count(*) FROM realm_registry")) !==
      records.length
  )
    throw Error("Registry and local realm inventory differ");
  for (const { id, slug, ruleset, db } of records) {
    const certificate = new X509Certificate(
      readFileSync(".runtime/services/realm-" + slug + "/tls.crt"),
    );
    const fingerprint = certificate.fingerprint256
      .replaceAll(":", "")
      .toLowerCase();
    if (
      sql(
        accounts.db,
        `SELECT id FROM realm_directory WHERE slug='${slug}'
      AND fingerprint=decode('${fingerprint}','hex') AND ruleset='${ruleset}' AND (deadline IS NULL OR deadline <= now())`,
      ) !== id
    )
      throw Error(
        "Conflicting registry or live lease for " +
          slug +
          ". Check just realm list.",
      );
    const rows = sql(db, "SELECT id,ruleset FROM public.realms");
    // Migration-only setup leaves this table empty until the first realm start.
    if (rows && rows !== id + "|" + ruleset)
      throw Error("Conflicting binding in " + db);
  }
}

function idle({ db }) {
  if (
    sql(
      "game",
      `SELECT oid FROM pg_database WHERE datname='${db}' AND NOT datistemplate
    AND pg_get_userbyid(datdba)='${db}' AND NOT EXISTS
    (SELECT FROM pg_stat_activity WHERE datname='${db}')`,
    )
  )
    return;
  throw Error(
    "Missing, incorrectly owned or busy database " +
      db +
      ". Check just db-status.",
  );
}

async function confirm(target) {
  if (!process.stdin.isTTY) return false;
  const prompt = createInterface({
    input: process.stdin,
    output: process.stdout,
  });
  const expected = "RESET " + target;
  try {
    return await Promise.race([
      prompt
        .question("Type " + expected + " to continue: ")
        .then((line) => line === expected),
      new Promise((resolve) => prompt.once("close", () => resolve(false))),
    ]);
  } finally {
    prompt.close();
  }
}

async function reset(target) {
  const realms = existsSync(".runtime/realms") ? bindings() : [];
  if (!target || target === "--help") {
    console.log(
      usage,
      "\nConfigured realms:",
      realms.map((r) => r.slug).join(", ") || "none",
    );
    return;
  }
  const full = target === "all";
  const group = full || target === "realms";
  const selected = group ? realms : realms.filter((r) => r.slug === target);
  if (!selected.length || (group && realms.some((r) => r.slug === target)))
    throw Error("Unknown or ambiguous reset target. Run just db-reset.");
  if (new Set(selected.map((r) => r.id)).size !== selected.length)
    throw Error("Duplicate permanent realm identity");
  // Drop Accounts last so a partial reset cannot orphan existing characters.
  const records = full ? [...selected, accounts] : selected;
  const core = project();
  const { values } = reconcile({ check: true });
  runtimeEnv();
  if (!checkAuthority()) throw Error("Missing installation CA pin");
  requireImages(core, full);
  stopped(core, records);
  requireVolume(core);
  if (
    !docker(
      "ps",
      "-q",
      "--filter",
      "label=com.docker.compose.project=" + core,
      "--filter",
      "label=com.docker.compose.service=db",
    )
  )
    execFileSync(
      "docker",
      [
        ...composeFiles(values),
        "up",
        "-d",
        "--wait",
        "--no-deps",
        "--no-recreate",
        "--pull",
        "never",
        "db",
      ],
      { stdio: "inherit" },
    );
  const id = container();
  const preflight = () => {
    if (container({ refresh: true }) !== id)
      throw Error("Database container changed");
    stopped(core, records);
    for (const record of records) {
      idle(record);
      verifyRole(record.db, passwordFor(record));
    }
    validate(selected, group);
  };
  preflight();
  console.log("Project", core, "in", process.cwd());
  for (const r of selected) console.log(r.name, "(" + r.slug + ")", r.db);
  console.log(
    "Permanently delete every record in the selected realm databases, including characters, companions, inventories, progression, expeditions, history, social preferences, blocks, reports, staff roles and moderation actions.",
  );
  console.log(
    full
      ? "WARNING: ALL ACCOUNT IDENTITIES, passwords, invitations and ALL GAMEPLAY will be permanently deleted (termyra_accounts included)."
      : "Accounts (termyra_accounts) and any unselected realms remain intact.",
  );
  console.log(
    "Keep configuration, roles, certificates and realm definitions. Private",
    group ? "cluster" : "realm",
    "backup first.",
  );
  if (!(await confirm(target)))
    throw Error("Cancelled before backup or deletion.");
  preflight();
  const path = backup(group ? undefined : selected[0]);
  requireImages(core, full);
  preflight();
  const changed = [];
  try {
    for (const record of records) {
      stopped(core, [record]);
      idle(record);
      sql("game", "DROP DATABASE " + record.db);
      changed.push(record.db);
      console.log("Dropped", record.db);
      provisionDatabase(record.db, passwordFor(record));
      migrateDatabase(record);
      console.log("Migrated", record.db);
    }
    if (full) for (const r of selected) register(r);
  } catch (error) {
    console.error(
      "Dropped:",
      changed.join(", ") || "none",
      "Untouched:",
      records
        .slice(changed.length)
        .map((r) => r.db)
        .join(", ") || "none",
    );
    console.error(
      "Keep services stopped. Restore",
      path,
      "with matching software and configuration. See docs/src/content/docs/hosting/backups.md.",
    );
    throw error;
  }
  console.log(
    group
      ? "Reset complete. Run just setup then just up when ready."
      : `Reset complete. Run just realm upgrade ${target} then just realm status ${target}.`,
  );
  if (!full)
    console.log("Re-enable previously enabled realms after checking health.");
}

try {
  if (process.argv.length > 3) throw Error(usage);
  await reset(process.argv[2]);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
