import { bindings, prepare } from "./lib/runtime.mjs";
import { composeFiles, externalMail, reconcile } from "./lib/environment.mjs";
import { checkRunningRealms, composeRealm, register } from "./lib/realm.mjs";
import { container, project, provision } from "./lib/provision.mjs";
import { buildImages, run } from "./lib/run.mjs";

const flags = process.argv.slice(2);
const usage = `Usage: node scripts/setup.mjs [--check]
Reconcile .env, preserve identities and provision PostgreSQL with Docker Compose.
--check validates without writes or Docker. Use just setup to apply changes.`;
if (flags.length === 1 && flags[0] === "--help") {
  console.log(usage);
  process.exit(0);
}
if (
  flags.length > 1 ||
  (flags.length && !["--check", "--database-only"].includes(flags[0]))
)
  throw Error(usage);
const check = flags.includes("--check");
const core = check ? undefined : project();
const { values, legacy } = reconcile({ check });
if (!check) {
  prepare();
  const records = bindings();
  checkRunningRealms(core, records);
  // Disposable database fixtures run the migrators under test themselves.
  const migrate = !flags.includes("--database-only");
  if (migrate) buildImages(core, ["accounts", "realms"], true);
  run(
    "docker",
    ...composeFiles(values),
    "up",
    "-d",
    "--wait",
    "db",
    ...(externalMail(values) ? [] : ["mailpit"]),
  );
  container({ refresh: true });
  function migrateDatabase(record) {
    const name = record.slug;
    const args = ["run", "--rm", "--no-deps", "-T"];
    if (name === "accounts")
      run("docker", ...composeFiles(values), ...args, name, "migrate");
    else composeRealm(record, ...args, "realm-" + name, "migrate");
  }
  provision(legacy, migrate ? migrateDatabase : undefined);
  if (migrate) for (const r of records) register(r);
}
