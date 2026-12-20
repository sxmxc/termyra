if (process.argv[2] === "--help") {
  console.log(
    "Usage: node scripts/lib/static.mjs PORT\nLaunch local TLS static server through just dev-web after setup.",
  );
  process.exit(0);
}
if (
  process.argv.length !== 3 ||
  !/^[1-9]\d{0,4}$/.test(process.argv[2]) ||
  Number(process.argv[2]) > 65535
)
  throw Error("Expected a valid TCP port");
import { constants, lstatSync, readdirSync, readFileSync } from "node:fs";
import { createServer } from "node:https";
const file = (name) => readFileSync(".runtime/services/web/tls." + name);
const dist = "apps/web/dist";
const assetName = /^(?:platform-[a-f0-9]{16}\.js|screen-[a-f0-9]{16}\.css|termyra_web-[a-f0-9]{16}\.(?:js|wasm))$/;
const types = {
  js: "text/javascript",
  css: "text/css",
  wasm: "application/wasm",
  html: "text/html",
};

// just build-web replaces dist while this process stays up. Rebuild the small
// URL map from regular files in the current package, never from request text.
function artifacts() {
  const urls = new Map();
  for (const dir of ["apps", "apps/web", dist])
    if (!lstatSync(dir).isDirectory()) return urls;
  const index = dist + "/index.html";
  if (lstatSync(index).isFile()) {
    urls.set("/", index);
    urls.set("/index.html", index);
  }
  const assets = dist + "/assets";
  if (!lstatSync(assets).isDirectory()) return urls;
  for (const entry of readdirSync(assets, { withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const name = entry.name;
    if (assetName.test(name))
      urls.set("/assets/" + name, assets + "/" + name);
  }
  return urls;
}

createServer({ cert: file("crt"), key: file("key") }, (req, res) => {
  try {
    const path = artifacts().get(req.url);
    if (path) {
      const data = readFileSync(path, {
        flag: constants.O_RDONLY | constants.O_NOFOLLOW,
      });
      res.writeHead(200, {
        "Content-Type": types[path.split(".").at(-1)],
        "Cache-Control": "no-store",
      });
      res.end(data);
      return;
    }
  } catch (error) {
    // A concurrent rebuild can remove the directory before the read.
    if (!["ENOENT", "ENOTDIR", "ELOOP"].includes(error.code)) {
      res.writeHead(500);
      res.end();
      return;
    }
  }
  res.writeHead(404);
  res.end();
}).listen(Number(process.argv[2]), "127.0.0.1");
