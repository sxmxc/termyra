import { renew, verifyListener } from "./lib/renew.mjs";
import { pki } from "./lib/pki.mjs";
import { checkAuthority, initializeAuthority } from "./lib/runtime.mjs";
const args = process.argv.slice(2);
const live = args[0] === "verify" && args.at(-1) === "--live";
if (live) args.pop();
const [action, service, flag, ...rest] = args;
const usage =
  "Usage: node scripts/pki.mjs init | export-ca | status [service] | verify [service] [--live] | renew [service [--force]]";
if (action === "--help" && !service) console.log(usage);
else if (
  !["init", "export-ca", "status", "verify", "renew"].includes(action) ||
  (["init", "export-ca"].includes(action) && service) ||
  rest.length ||
  (flag && (flag !== "--force" || action !== "renew"))
)
  throw Error(usage);
else {
  if (action !== "init") checkAuthority();
  const result =
    action === "init"
      ? initializeAuthority()
      : action === "renew"
        ? await renew(service, flag === "--force")
        : pki(action, { service });
  if (live) for (const row of result) row.live = verifyListener(row.service);
  if (typeof result === "string") process.stdout.write(result);
  else console.table(result);
}
