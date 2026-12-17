import assert from "node:assert/strict";
import { test } from "node:test";
import { decodeRoster } from "../src/roster.ts";

test("Roster reads validate scope, cursors, ordering, shape and safe labels", () => {
	const row = {
		id: "9007199254740993",
		name: "Aren",
		race: null,
		class: "Warrior",
		level: 1,
		state: "active",
	};
	const page = { slots: 5, used: 1, archive: false, more: false, rows: [row] };
	const reply = { type: "roster", request: 3, page };
	assert.deepEqual(decodeRoster(reply, 3, false, ""), page);
	assert.equal(decodeRoster(reply, 2, false, ""), undefined);
	assert.equal(decodeRoster(reply, 3, true, ""), undefined);
	assert.equal(decodeRoster(reply, 3, false, row.id), undefined);
	for (const changes of [
		{ rows: [row, row] },
		{ slots: 0 },
		{ rows: [], more: true },
		{ owner: 2 },
		...[
			{ id: "01" },
			{ id: "9223372036854775808" },
			{ state: "retired" },
			{ level: 0 },
			{ class: "bad\x1b" },
			{ race: "界".repeat(70) },
			{ extra: 1 },
		].map((delta) => ({ rows: [{ ...row, ...delta }] })),
	]) {
		assert.equal(
			decodeRoster({ ...reply, page: { ...page, ...changes } }, 3, false, ""),
			undefined,
		);
	}
});
