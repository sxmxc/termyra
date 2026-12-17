import assert from "node:assert/strict";
import test from "node:test";
import { validScene } from "../src/play.ts";

test("Gameplay accepts bounded visible state only", () => {
	const view = {
		revision: "0",
		location: "Tavern",
		description: "Warm fire.",
		hp: 5,
		max_hp: 8,
		armor: 12,
		resource: "Mana",
		points: 2,
		capacity: 6,
		gold: "0",
		xp: "100",
		details: [],
		log: [],
		choices: [{ action: "rest", label: "Rest" }],
	};
	assert.ok(validScene(view));
	for (const bad of [
		{ hp: 9 },
		{ points: -1 },
		{ log: ["\x1b[2J"] },
		{ choices: [...view.choices, ...view.choices] },
		{ choices: [{ action: "reroll", label: "Roll" }] },
		{ revision: "01" },
		{ xp: "18446744073709551616" },
		{ seed: 0 },
	]) {
		assert.equal(validScene({ ...view, ...bad }), false);
	}
});
