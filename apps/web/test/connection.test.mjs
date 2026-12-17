import assert from "node:assert/strict";
import { test } from "node:test";
import { endpoint, parse } from "../src/connection.ts";

const welcome = {
	type: "welcome",
	version: 1,
	title: "Dev",
	realm: "local",
	ruleset: "normal_v1",
};
test("decode both responses", () => {
	for (const message of [welcome, { type: "incompatible", version: 2 }])
		assert.deepEqual(parse(JSON.stringify(message)), message);
});
test("reject malformed, oversized and unsafe replies", () => {
	for (const raw of [
		null,
		"{",
		" ".repeat(4096) + JSON.stringify(welcome),
		...[
			{ ruleset: "constructor" },
			{ title: "\x1b[0m" },
			{ version: 1.1 },
			{ extra: 1 },
			{ type: "unknown" },
			{ realm: null },
		].map((changes) => JSON.stringify({ ...welcome, ...changes })),
	])
		assert.throws(() => parse(raw));
});

test("only canonical loopback endpoints", () => {
	for (const host of ["127.0.0.1:80", "127.0.0.2:8081"])
		assert.equal(endpoint(host), `ws://${host}/ws`);
	for (const host of [
		"127.0.0.1:0",
		"127.0.0.1:65536",
		"0.0.0.0:8080",
		"127.0.0.1:8080@remote",
		"127.0.0.01:80",
	])
		assert.equal(endpoint(host), undefined);
});
