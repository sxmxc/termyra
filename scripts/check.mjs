import { database, run } from "./run.mjs";

database();
run("node", "scripts/account-types.mjs", "--check");
run("cargo", "fmt", "--all", "--check");
run("cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings");
run("cargo", "build", "--workspace", "--locked");
run("cargo", "test", "--workspace", "--locked");
run("cargo", "run", "--locked", "-p", "protocol", "--example", "types", "--", "--check");
for (const task of ["lint", "test", "build"]) {
  run("npm", "--prefix", "apps/web", "run", task);
}
