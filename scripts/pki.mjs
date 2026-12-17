import { pki } from "./lib/pki.mjs";
import { realms } from "./lib/config.mjs";
const [action, service, flag, ...rest] = process.argv.slice(2);
const usage =
  "Usage: node scripts/pki.mjs init | export-ca | status [service] | verify [service] | renew [service [--force]]";
if (action === "--help" && !service) console.log(usage);
else if (
  !["init", "export-ca", "status", "verify", "renew"].includes(action) ||
  (["init", "export-ca"].includes(action) && service) ||
  rest.length ||
  (flag && (flag !== "--force" || action !== "renew"))
)
  throw Error(usage);
else {
  const result = pki(action, {
    service,
    force: flag === "--force",
    initial: [
      "accounts",
      "web",
      "db",
      ...realms.map((r) => "realm-" + r.service),
    ],
  });
  if (typeof result === "string") process.stdout.write(result);
  else console.table(result);
}
