import { count, safe, strings } from "./character-data.ts";
import type { Move, Scene } from "./protocol.ts";

const moves: Record<Move, true> = {
	depart0: true,
	depart1: true,
	depart2: true,
	depart3: true,
	north: true,
	south: true,
	east: true,
	west: true,
	attack: true,
	ability: true,
	defend: true,
	take: true,
	drink: true,
	extract: true,
	rest: true,
	death_save: true,
};
function decimal(s: unknown) {
	return (
		typeof s === "string" &&
		/^(0|[1-9][0-9]{0,19})$/.test(s) &&
		BigInt(s) <= 18446744073709551615n
	);
}
export function validScene(value: unknown): value is Scene {
	if (
		!value ||
		typeof value !== "object" ||
		Array.isArray(value) ||
		Object.keys(value).length !== 14
	)
		return false;
	const v: Record<string, unknown> = { ...value };
	const seen = new Set<string>();
	return (
		decimal(v.revision) &&
		decimal(v.gold) &&
		decimal(v.xp) &&
		safe(v.location) &&
		safe(v.description) &&
		safe(v.resource) &&
		typeof v.max_hp === "number" &&
		count(v.max_hp, 65535, 1) &&
		count(v.hp, v.max_hp) &&
		count(v.armor, 65535) &&
		typeof v.capacity === "number" &&
		count(v.capacity, 255, 1) &&
		count(v.points, v.capacity) &&
		Array.isArray(v.details) &&
		v.details.length <= 8 &&
		strings(v.details) &&
		Array.isArray(v.log) &&
		v.log.length <= 6 &&
		strings(v.log) &&
		Array.isArray(v.choices) &&
		v.choices.length <= 9 &&
		v.choices.every((c: unknown) => {
			if (
				!c ||
				typeof c !== "object" ||
				Object.keys(c).length !== 2 ||
				!("label" in c) ||
				!safe(c.label) ||
				!("action" in c) ||
				typeof c.action !== "string" ||
				!Object.hasOwn(moves, c.action) ||
				seen.has(c.action)
			)
				return false;
			seen.add(c.action);
			return true;
		})
	);
}
