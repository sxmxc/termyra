import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { bindings } from "./runtime.mjs";

export function listener(slug) {
  const names = bindings().map((r) => r.slug);
  const index = names.indexOf(slug);
  if (index < 0) throw Error("Unknown realm");
  const prefix = slug.toUpperCase().replaceAll("-", "_");
  const value =
    process.env[prefix + "_LISTEN"] ||
    "127.0.0.1:" +
      (slug === "normal" ? 8080 : slug === "hardcore" ? 8081 : 8100 + index);
  if (
    !/^127\.0\.0\.1:[1-9]\d{0,4}$/.test(value) ||
    Number(value.split(":")[1]) > 65535
  )
    throw Error("Expected loopback realm listener");
  return value;
}

// Native development lacks Compose DNS. Expand the same route policy against
// individual loopback listeners and retain the service's authenticated DNS name.
export function nativeGateway() {
  const template = readFileSync("Caddyfile", "utf8");
  const from = template.indexOf("\t@realm {");
  const to = template.indexOf("\thandle /realms/*");
  if (from < 0 || to <= from) throw Error("Missing realm matcher");
  const routes = bindings().map(({ slug }) =>
    template
      .slice(from, to)
      .replaceAll("@realm", "@realm-" + slug)
      .replace(/path_regexp route .+/, "path /realms/" + slug + "/ws")
      .replace("realm-{re.route.1}:8080", listener(slug))
      .replace("realm-{re.route.1}", "realm-" + slug),
  );
  mkdirSync(".runtime", { recursive: true });
  const file = resolve(".runtime/development.Caddyfile");
  writeFileSync(
    file,
    template.slice(0, from) + routes.join("") + template.slice(to),
  );
  return file;
}
