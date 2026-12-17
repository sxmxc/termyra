import { database, run } from "./run.mjs";

database();
run("cargo", "run", "--locked", "-p", "server", "--", ...process.argv.slice(2));
