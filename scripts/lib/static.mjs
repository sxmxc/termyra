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
import { readFileSync } from "node:fs";
import { createServer } from "node:https";
const file = (name) => readFileSync(".runtime/services/web/tls." + name);
const types = {
  js: "text/javascript",
  css: "text/css",
  wasm: "application/wasm",
  html: "text/html",
};
createServer({ cert: file("crt"), key: file("key") }, (req, res) => {
  const path = req.url === "/" ? "/index.html" : req.url;
  if (
    path === "/index.html" ||
    /^\/assets\/[a-z]+-[a-f0-9]{16}\.(js|wasm|css)$/.test(path)
  ) {
    try {
      const data = readFileSync("apps/web/dist" + path);
      res.writeHead(200, {
        "Content-Type": types[path.split(".").at(-1)],
        "Cache-Control": "no-store",
      });
      res.end(data);
      return;
    } catch {}
  }
  res.writeHead(404);
  res.end();
}).listen(Number(process.argv[2]), "127.0.0.1");
