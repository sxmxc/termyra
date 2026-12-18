import { lstatSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { execFileSync } from "node:child_process";

const stat = path => lstatSync(path, {throwIfNoEntry:false});
const entries = path => stat(path)?.isDirectory() ? readdirSync(path) : [];
const profiles = /^(debug|release|browser|tmp|doc|package|tests|criterion|nextest|flycheck\d+|rust-analyzer|\.rustc_info.json|CACHEDIR.TAG|[\w_]+-(unknown|pc|apple|linux)-[\w-]+)$/;
const scratch = /\.(py|sh|mjs|deb|log\d*|out|env)$|^(?:sud|termyra)test|^(?:usr|etc|apps|crates|venv|Cargo.toml|sg\d+)$/;
function issues() {
  const found = [];
  function visit(path, depth) {
    if (stat(path)?.isSymbolicLink()) return found.push(path);
    for (const name of entries(path)) {
      const file = join(path,name);
      if ((!depth && !profiles.test(name)) || scratch.test(name) || stat(file)?.isSymbolicLink()) found.push(file);
      else if (depth < 2 && !["build","deps","incremental",".fingerprint","doc"].includes(name)) visit(file,depth+1);
    }
  }
  visit("target",0);
  return found;
}
function size(path, seen) {
  const s = stat(path);
  if (!s || s.isSymbolicLink()) return 0;
  if (s.isDirectory()) return entries(path).reduce((n,key)=>n+size(join(path,key),seen),0);
  const id = s.dev+":"+s.ino;
  if (seen.has(id)) return 0;
  if(s.nlink>1) seen.add(id);
  return s.size;
}
export function workspace(action) {
  if (action === "disk-usage") {
    const measure = path => size(path,new Set());
    const report = (path,bytes) => console.log((bytes/1048576).toFixed(1).padStart(9),"MiB",path);
    for (const path of ["target",".runtime",".venv","artifacts","backups","apps/web/dist"]) report(path,measure(path));
    console.log("Largest build categories (included above)");
    for (const [path,n] of entries("target").flatMap(name=>{
      const root=join("target",name);
      return entries(root).map(child=>join(root,child));
    }).map(path=>[path,measure(path)]).sort((a,b)=>b[1]-a[1]).slice(0,6)) report(path,n);
    return;
  }
  if (action === "clean-review") {
    for (const dir of ["artifacts","artifacts/review"])
      if (stat(dir)?.isSymbolicLink()) throw Error("Refusing symlink "+dir);
    rmSync("artifacts/review",{recursive:true,force:true});
    return;
  }
  const unexpected = issues();
  if (unexpected.length) throw Error("Inspect unexpected output before cleaning:\n"+unexpected.join("\n"));
  if (action === "clean-build") execFileSync("cargo",["clean","--target-dir","target"],{stdio:"inherit"});
  else console.log("Workspace hygiene OK");
}
