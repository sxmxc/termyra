import { verifyRoute } from "./lib/route.mjs";
import { realms } from "./lib/config.mjs";
import {
  checkAuthority,
  checkSlug,
  readRealm,
  provisionFiles,
  runtimeEnv,
} from "./lib/runtime.mjs";
import {
  checkRunningRealms,
  project,
  register,
  requireVacant,
  backup,
  composeRealm,
  inventory,
  provisionRealm,
  start,
  staff,
  prepareStart,
  state,
} from "./lib/realm.mjs";
const [action, slug, ...args] = process.argv.slice(2);
const options = args.join(" ").trim();
const [ruleset, ...extra] = options ? options.split(/\s+/) : [];
const staffActions = new Set([
  "roles", "grant", "revoke", "admin-password",
  "reports", "report", "restrictions", "history", "resolve", "dismiss",
  "silence", "unsilence", "ban", "unban", "warn", "kick",
  "announce", "shutdown", "shutdown-cancel", "cleanup",
]);
const usage =
  "Usage: node scripts/realm.mjs list | create SLUG normal_v1|hardcore_v1 | start|stop|restart|status|logs|drain|enable|disable|backup|upgrade SLUG\nStaff: roles|reports|restrictions|history|cleanup SLUG · grant|revoke SLUG USER moderator|administrator · admin-password SLUG USER · report SLUG NUMBER · resolve|dismiss SLUG NUMBER REASON · ban|silence SLUG USER DURATION REASON · warn|unban|unsilence|kick SLUG USER [REASON] · announce SLUG MESSAGE · shutdown SLUG DURATION REASON · shutdown-cancel SLUG";
if ((action === "--help" && !slug) || (slug === "--help" && !ruleset)) {
  console.log(usage);
  process.exit(0);
}
if (staffActions.has(action)) {
  runtimeEnv();
  checkAuthority();
  await staff(readRealm(checkSlug(slug)), action, options);
  process.exit(0);
}
if (
  extra.length ||
  ![
    "list",
    "create",
    "start",
    "stop",
    "restart",
    "status",
    "logs",
    "drain",
    "enable",
    "disable",
    "backup",
    "upgrade",
  ].includes(action) ||
  (action === "list") !== !slug ||
  (action === "create") !== Boolean(ruleset)
)
  throw Error(usage);
runtimeEnv();
if (action === "status") {
  console.log(inventory(checkSlug(slug)));
  process.exit(0);
}
if (action === "list") {
  console.log("REALM|RULESET|STATE|PLAYERS|VERSION\n" + inventory());
  process.exit(0);
}
checkSlug(slug);
if (action === "logs") {
  composeRealm({ slug }, "logs", "--tail", "100", "--follow");
  process.exit(0);
}
checkAuthority();
if (action === "create") {
  if (["all", "realms"].includes(slug)) throw Error("Reserved reset target");
  if (realms.some((r) => r.service === slug || r.realm === slug))
    throw Error("Reserved migration identity");
  const r = provisionFiles(slug, ruleset);
  checkRunningRealms(project(), [r]);
  register(r);
  provisionRealm(r);
  await start(r);
  await verifyRoute(r);
} else {
  const r = readRealm(slug);
  switch (action) {
    case "drain":
    case "enable":
    case "disable":
      if (action === "enable") prepareStart(r, true);
      state(
        slug,
        { drain: "draining", enable: "enabled", disable: "disabled" }[action],
      );
      break;
    case "backup":
      backup(r);
      break;
    case "start":
      checkRunningRealms(project(), [r]);
      prepareStart(r);
      await start(r);
      break;
    case "restart":
    case "stop":
    case "upgrade": {
      requireVacant(r);
      composeRealm(r, "stop", "-t", "15");
      if (action !== "stop") await start(r, { recreate: action === "upgrade" });
      break;
    }
  }
}
