import {delimiter} from "node:path";
import { database,run } from "./lib/run.mjs";
import { cleanEnvironment, databaseUrl,services } from "./lib/config.mjs";

const mode = process.argv[2];
if(mode==="--deployment" && process.argv.length===3){
  run("cargo","build","--locked","-p","cli");
  process.env.PYTHONPATH=["tests",process.env.PYTHONPATH].filter(Boolean).join(delimiter);
  process.env.PYTHONDONTWRITEBYTECODE="1";
  run("python3","-m","e2e.system.deployment");
  process.exit(0);
}
if (process.argv.length>3 || ![undefined,"--unit","--integration","--e2e"].includes(mode))
  throw new Error("Choose --unit, --integration, --deployment, --e2e or no arguments");
if (!mode || mode==="--unit") {
  run("node","--test","tests/config.test.mjs");
  run("node","scripts/lib/account-types.mjs","--check");
  run("cargo","fmt","--all","--check");
  run("cargo","clippy","--workspace","--all-targets","--locked","--","-D","warnings");
  run("cargo","run","--locked","-p","protocol","--example","types","--","--check");
  for(const task of ["lint","test","build"])run("npm","--prefix","apps/web","run",task);
  if(mode)run("cargo","test","--locked","-p","engine","-p","game-content","-p","protocol","-p","cli","-p","account-service");
}
if(mode!=="--unit"){
  run("cargo","build","--workspace","--locked");
  database();
  if(mode!=="--e2e")run("cargo","test","--workspace","--locked");
}
if(mode==="--e2e"){
  for(const name of ["ACCOUNT_ORIGIN","ACCOUNT_CA","NORMAL_PUBLIC_URL","HARDCORE_PUBLIC_URL","PRIVATE_BRIDGE","TLS_ISSUER","BROWSER_ORIGIN","REALM_DIRECTORY"])delete process.env[name];
  run("npm","--prefix","apps/web","run","build");
  process.env.PYTHONPATH=["tests",process.env.PYTHONPATH].filter(Boolean).join(delimiter);
  process.env.PYTHONDONTWRITEBYTECODE="1";
  run("python3","tests/e2e/system/lifecycle.py");
  cleanEnvironment();
  for(const name of services)process.env[name.toUpperCase()+"_TEST_URL"]=databaseUrl(name);
  run("python3","-m","e2e.system");
}
