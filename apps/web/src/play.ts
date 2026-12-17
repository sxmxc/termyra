import { count, safe, strings } from "./character-data.ts";
import type { Move, Scene, Service } from "./protocol.ts";

const moves: Record<Exclude<Move, object | "rest">, true> = {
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
	death_save: true,
};
const services: Record<Service, true> = {
	board: true,
	rest: true,
	sheet: true,
	inventory: true,
};
function record(v: unknown, n: number): v is Record<string, unknown> {
	return (
		!!v &&
		typeof v === "object" &&
		!Array.isArray(v) &&
		Object.keys(v).length === n
	);
}
function decimal(s: unknown) {
	return (
		typeof s === "string" &&
		/^(0|[1-9][0-9]{0,19})$/.test(s) &&
		BigInt(s) <= 18446744073709551615n
	);
}
function state(s: unknown, hp: unknown, capacity: number) {
	if (record(s, 1) && s.kind === "memorial") return hp === 0;
	const seen = new Set<unknown>();
	if (record(s, 3) && s.kind === "expedition") {
		return (
			strings(s.details) &&
			Array.isArray(s.choices) &&
			s.choices.every((c: unknown) => {
				if (
					!record(c, 2) ||
					!safe(c.label) ||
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
	if (
		!record(s, 8) ||
		s.kind !== "tavern" ||
		hp === 0 ||
		typeof s.hardcore !== "boolean" ||
		typeof s.rested !== "boolean" ||
		!count(s.rest_seconds) ||
		!count(s.rest_points, capacity) ||
		!count(s.rest_gold) ||
		!Array.isArray(s.services) ||
		!s.services.length ||
		new Set(s.services).size !== s.services.length ||
		!s.services.every(
			(v: unknown) => typeof v === "string" && Object.hasOwn(services, v),
		)
	)
		return false;
	const b = s.board;
	return (
		record(b, 4) &&
		strings(b.inhabitants) &&
		safe(b.theme) &&
		safe(b.boss) &&
		Array.isArray(b.contracts) &&
		b.contracts.every((c: unknown) => {
			if (
				!record(c, 4) ||
				!count(c.id) ||
				seen.has(c.id) ||
				!count(c.rooms, 255, 1) ||
				!count(c.threat, 3) ||
				!count(c.bounty, 65535)
			)
				return false;
			seen.add(c.id);
			return true;
		})
	);
}
export function validScene(v: unknown): v is Scene {
	return (
		record(v, 14) &&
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
		count(v.tonics, 255) &&
		strings(v.log) &&
		state(v.state, v.hp, v.capacity)
	);
}
