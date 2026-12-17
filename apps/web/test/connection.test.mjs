import assert from "node:assert/strict";
import { test } from "node:test";
import { parse } from "../src/connection.ts";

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
