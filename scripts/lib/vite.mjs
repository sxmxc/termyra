if (process.argv[2] === "--help") {
  console.log(
    "Usage: node scripts/lib/vite.mjs PORT\nLaunch local TLS Vite through just dev-web after setup.",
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
const { createServer } =
  await import("../../apps/web/node_modules/vite/dist/node/index.js");
const file = (name) => readFileSync(".runtime/services/web/tls." + name);
const server = await createServer({
  root: "apps/web",
  server: {
    host: "127.0.0.1",
    port: Number(process.argv[2]),
    strictPort: true,
    https: { cert: file("crt"), key: file("key") },
  },
});
await server.listen();
server.printUrls();
