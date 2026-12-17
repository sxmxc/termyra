import { database, run } from "./run.mjs";

database();
run("python3", "scripts/lifecycle.py");
