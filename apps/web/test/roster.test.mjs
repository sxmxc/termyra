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

import { preview } from "../src/creation.ts";
import { validSheet } from "../src/roster.ts";

test("Character data must be safe, bounded and tied to the selected row", () => {
	const attributes = [10, 12, 11, 15, 17, 9];
	const sheet = { id: "47", attributes, pronouns: null, items: 4, trained: 5 };
	assert.ok(validSheet(sheet, "47"));
	assert.ok(!validSheet(sheet, "46"));
	assert.ok(!validSheet({ ...sheet, pronouns: "a\n" }, "47"));
	const build = {
		race: "Human",
		class: "Rogue",
		background: "Sailor",
		package: "Tools",
		attributes,
		purchased: [10, 12, 11, 14, 15, 9],
		remaining: 0,
		modifiers: [0, 1, 0, 2, 3, -1],
		bonuses: [0, 0, 0, 1, 2, 0],
		costs: [2, 4, 3, 7, 9, 1],
		skills: ["Insight"],
		choices: ["Insight"],
		traits: [],
		items: ["Lantern"],
		proficiencies: [],
		pending: [],
	};
	assert.ok(preview(build));
	for (const invalid of [
		{ traits: ["a", "b", "c"] },
		{ remaining: -1 },
		{ attributes: [22] },
		{ items: ["\x1b"] },
		{ other: 4 },
	]) {
		assert.ok(!preview({ ...build, ...invalid }));
	}
});

import { breakdown, brief, context } from "../src/character-data.ts";

test("Character details reject unsafe or mixed grant and choice data", () => {
	const race = { kind: "race", lore: "Oaths", training: [], extra: 1 };
	assert.ok(context(race));
	assert.ok(!context({ ...race, extra: 2 }));
	assert.ok(!context({ ...race, lore: "\x1b" }));
	assert.ok(!context({ ...race, eligible: false }));
	const data = {
		training: [
			{
				skill: "Lore",
				attribute: "Intelligence",
				source: "race",
				chosen: false,
			},
		],
		equipment: ["Staff"],
		inventory: [],
		possessions: [],
		knowledge: "Routes",
		tradeoffs: [],
	};
	assert.ok(breakdown(data));
	assert.ok(
		!breakdown({
			...data,
			training: [{ ...data.training[0], source: "actor" }],
		}),
	);
	assert.ok(!breakdown({ ...data, inventory: ["\n"] }));
	const row = {
		background: null,
		package: null,
		attributes: null,
		trained: null,
		items: 1,
		recover_until: null,
	};
	assert.ok(brief(row));
	assert.ok(!brief({ ...row, items: -1 }));
	assert.ok(!brief({ ...row, package: "\x1b" }));
});
