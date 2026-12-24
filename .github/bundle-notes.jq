def commit($sha):
  "[`\($sha[:12])`](\($repo)/commit/\($sha))";

def component($label; $app; $image):
  .images[$image] as $i |
  "| \($label) | `\(.versions[$app])` | \($i.platforms | join(", ")) | \(commit($i.revision)) |";

"## Self-hosting bundle",
"",
"[Download archive](\($download)/\($archive)) · [SHA-256 checksum](\($download)/\($archive).sha256) · [Installation guide](\($repo)/blob/\(.revision)/docs/src/content/docs/hosting/self-hosting.md#self-hosting-archive)",
"",
"## Packaged versions",
"",
"| Component | Version | Linux architectures | Source |",
"| --- | --- | --- | --- |",
component("Web client"; "client"; "web"),
component("Realm server"; "server"; "realm"),
component("Accounts"; "accounts"; "accounts"),
"",
"**Content release** \(.content) · **Operator files** \(commit(.revision))",
"",
"<details>",
"<summary>Protocol versions and pinned images</summary>",
"",
"| Protocol | Version |",
"| --- | --- |",
(.protocols | to_entries[] | "| \(.key) | \(.value) |"),
"",
"### Image references",
"",
(.images[] | "- `\(.ref)`"),
"",
"</details>"
