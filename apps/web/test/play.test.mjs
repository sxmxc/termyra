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
		tonics: 0,
		log: [],
		state: {
			kind: "expedition",
			details: [],
			choices: [{ action: "attack", label: "Attack" }],
		},
	};
	assert.ok(validScene(view));
	const offer = { id: 100, threat: 2, rooms: 7, bounty: 26 };
	const board = {
		theme: "Crypt",
		boss: "Keeper",
		inhabitants: ["Moth"],
		contracts: [offer],
	};
	const state = {
		kind: "tavern",
		services: ["board", "rest"],
		rest_seconds: 28800,
		rest_points: 6,
		rest_gold: 0,
		rested: false,
		hardcore: true,
		board,
	};
	assert.ok(validScene({ ...view, state }));
	for (const bad of [
		{ services: ["board", "board"] },
		{ services: ["reroll"] },
		{ board: { ...board, contracts: [offer, offer] } },
		{ board: { ...board, contracts: [{ ...offer, seed: 123 }] } },
		{ board: { ...board, boss: "\x1b" } },
	])
		assert.equal(validScene({ ...view, state: { ...state, ...bad } }), false);
	for (const bad of [
		{ hp: 9 },
		{ points: -1 },
		{ log: ["\x1b[2J"] },
		{
			state: {
				...view.state,
				choices: [...view.state.choices, ...view.state.choices],
			},
		},
		{
			state: { ...view.state, choices: [{ action: "reroll", label: "Roll" }] },
		},
		{ revision: "01" },
		{ xp: "18446744073709551616" },
		{ seed: 0 },
	]) {
		assert.equal(validScene({ ...view, ...bad }), false);
	}
});
