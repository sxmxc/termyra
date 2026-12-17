import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { testEnvironment, validate } from "./support/isolation.mjs";

test("help and malformed invocations need no executables", () => {
  for (const args of [
    ["--help"],
    ["--fast", "--deployment"],
    ["--deployment", "typo"],
    ["--integration", "server", "--help"],
  ]) {
    const child = spawnSync(process.execPath, ["scripts/check.mjs", ...args], {
      env: { PATH: "", DATABASE_URL: "forbidden" },
      encoding: "utf8",
    });
    assert.equal(child.status, args.length === 1 ? 0 : 1);
    assert.match(child.stdout + child.stderr, /Usage:/);
  }
});
test("reject ambiguous selectors and strip inherited endpoints", () => {
  for (const key of [
    "DATABASE_URL",
    "COMPOSE_FILE",
    "DOCKER_CONTEXT",
    "DOCKER_HOST",
    "COMPOSE_PROJECT_NAME",
    "PGHOST",
  ])
    assert.throws(() => testEnvironment({ [key]: "live" }));
  assert.deepEqual(
    testEnvironment({
      PUBLIC_ORIGIN: "live",
      ACCOUNT_CA: "live",
      NORMAL_PUBLIC_URL: "live",
      PATH: "ok",
    }),
    { PATH: "ok" },
  );
});
test("cleanup eligibility requires private project, mounts, tags and volumes", () => {
  const name = "sudtest" + "a".repeat(24);
  const model = {
    name,
    networks: { default: { name: name + "_default" } },
    volumes: { data: { name: name + "_data" } },
    services: {},
  };
  validate(model, name, ".");
  assert.throws(() => validate(model, "sud", "."));
  for (const service of [
    { container_name: "db" },
    { build: {}, image: "sud-realm:local" },
    { volumes: [{ type: "bind", source: "." }] },
  ])
    assert.throws(() =>
      validate({ ...model, services: { normal: service } }, name, "."),
    );
  model.volumes.data.name = "sud_data";
  assert.throws(() => validate(model, name, "."));
});
