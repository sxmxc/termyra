import { lstatSync, readdirSync, readFileSync } from "node:fs";

// Preserve the filenames used by the installer and earlier server archives.
function filename(slug) {
  if (slug === "self-hosting") return "deployment.md";
  if (slug === "certificates") return "pki.md";
  return slug + ".md";
}

export function operatorDocs() {
  const dir = "docs/src/content/docs/hosting";
  for (const path of ["docs", "docs/src", "docs/src/content", "docs/src/content/docs", dir])
    if (!lstatSync(path).isDirectory()) throw Error("Unsafe directory " + path);
  const guides = new Map();
  for (const file of readdirSync(dir, { withFileTypes: true })) {
    if (!file.isFile() || !/^[a-z-]+\.md$/.test(file.name))
      throw Error("Unexpected operator guide " + file.name);
    const source = readFileSync(dir + "/" + file.name, "utf8");
    const slug = file.name.slice(0, -3);
    const name = filename(slug);
    const body = source
      .replace(/^---\r?\ntitle: (.+)\r?\nslug: ([a-z-]+)\r?\n---/, (_, title, route) => {
        if (route !== slug) throw Error("Unexpected route " + route);
        return "# " + title;
      })
      .replace(/<span id="[a-z-]+"><\/span>/g, "")
      .replace(/\]\(\/termyra\/([a-z-]+)\//g, (_, slug) => "](" + filename(slug));
    if (!body.startsWith("# ") || guides.has(name)) throw Error("Invalid operator guide " + name);
    guides.set(name, body);
  }
  return guides;
}
