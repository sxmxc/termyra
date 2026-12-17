function record(v: unknown, n?: number): v is Record<string, unknown> {
	return (
		!!v &&
		typeof v === "object" &&
		!Array.isArray(v) &&
		(n === undefined || Object.keys(v).length === n)
	);
}
export function count(x: unknown, max = 4294967295, min = 0) {
	return typeof x === "number" && Number.isInteger(x) && x >= min && x <= max;
}
export function scores(a: unknown, max = 17, min = 8) {
	return (
		Array.isArray(a) && a.length === 6 && a.every((n) => count(n, max, min))
	);
}
export function safe(v: unknown): v is string {
	return (
		typeof v === "string" &&
		v.trim() === v &&
		v.length > 0 &&
		new TextEncoder().encode(v).length <= 200 &&
		!/\p{Cc}/u.test(v)
	);
}
export function strings(v: unknown) {
	return Array.isArray(v) && v.every(safe);
}
export function context(c: unknown) {
	if (!record(c)) return false;
	switch (c.kind) {
		case "race":
			return (
				record(c, 4) && safe(c.lore) && strings(c.training) && count(c.extra, 1)
			);
		case "class":
			return (
				record(c, 7) &&
				strings(c.training) &&
				strings(c.options) &&
				strings(c.proficiencies) &&
				strings(c.packages) &&
				scores(c.recommended) &&
				count(c.specialization_level, 30, 1)
			);
		case "background":
			return record(c, 3) && strings(c.training) && strings(c.possessions);
		case "trait":
			return record(c, 2) && strings(c.conflicts);
		case "skill":
			return record(c, 2) && typeof c.eligible === "boolean";
		case "purchase":
			return record(c, 2) && typeof c.affordable === "boolean";
		default:
			return false;
	}
}
export function breakdown(d: unknown) {
	return (
		record(d, 6) &&
		safe(d.knowledge) &&
		strings(d.equipment) &&
		strings(d.inventory) &&
		strings(d.possessions) &&
		Array.isArray(d.training) &&
		d.training.every(
			(t) =>
				record(t, 4) &&
				safe(t.skill) &&
				safe(t.attribute) &&
				typeof t.chosen === "boolean" &&
				(t.source === "class" ||
					t.source === "race" ||
					t.source === "background"),
		) &&
		Array.isArray(d.tradeoffs) &&
		d.tradeoffs.length <= 2 &&
		d.tradeoffs.every(
			(t) =>
				record(t, 3) && safe(t.name) && safe(t.benefit) && safe(t.drawback),
		)
	);
}
export function brief(s: unknown) {
	return (
		record(s, 6) &&
		(s.background === null || safe(s.background)) &&
		(s.package === null || safe(s.package)) &&
		(s.recover_until === null || safe(s.recover_until)) &&
		(s.attributes === null || scores(s.attributes)) &&
		(s.trained === null || count(s.trained)) &&
		count(s.items)
	);
}
