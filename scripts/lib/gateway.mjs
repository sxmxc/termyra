import { execFileSync } from "node:child_process";
import { X509Certificate } from "node:crypto";
import { mkdirSync, lstatSync, readFileSync, writeFileSync } from "node:fs";

export function exportRoot(file = ".runtime/gateway-root.crt") {
  mkdirSync(".runtime", { recursive: true, mode: 0o700 });
  if (!lstatSync(".runtime").isDirectory())
    throw Error("Expected a private .runtime directory");
  const pem = execFileSync("docker", [
    "compose",
    "-f",
    "compose.yaml",
    "exec",
    "-T",
    "gateway",
    "cat",
    "/data/caddy/pki/authorities/local/root.crt",
  ]);
  const root = new X509Certificate(pem);
  if (!root.ca || !root.verify(root.publicKey))
    throw Error("Invalid Caddy root");
  // Leave older exports intact for explicit overrides and saved connections.
  const current = lstatSync(file, { throwIfNoEntry: false });
  if (!current)
    writeFileSync(file, root.toString(), { flag: "wx", mode: 0o600 });
  else if (
    !current.isFile() ||
    new X509Certificate(readFileSync(file)).fingerprint256 !==
      root.fingerprint256
  )
    throw Error(
      "Existing Caddy export differs. Check the project and verify the CA before replacing it.",
    );
  console.log("Caddy public root verified at " + file);
}
