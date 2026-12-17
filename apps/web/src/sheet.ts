import type { CharacterRow, Choice, Preview } from "./protocol.ts";
export const attributes = ["STR", "DEX", "CON", "INT", "WIS", "CHA"];
export function line(parent: HTMLElement, text: string, style = "", tag = "p") {
	const el = document.createElement(tag);
	el.className = style;
	el.textContent = text;
	parent.append(el);
	return el;
}
function heading(p: HTMLElement, text: string) {
	line(p, text, "", "h3");
}
export function pair(
	p: HTMLElement,
	label: string,
	value: string | number | null | undefined,
) {
	if (value == null) return;
	const dl = document.createElement("dl");
	line(dl, label, "mode", "dt");
	line(dl, String(value), "", "dd");
	p.append(dl);
}
function group(p: HTMLElement, label: string, items: string[]) {
	if (items.length) {
		heading(p, label);
		line(p, items.join(", "));
	}
}
function items(p: HTMLElement, label: string, values: string[]) {
	if (!values.length) return;
	heading(p, label);
	const counts = new Map<string, number>();
	for (const name of values) counts.set(name, (counts.get(name) ?? 0) + 1);
	for (const [name, count] of counts) line(p, `${count} × ${name}`);
}
function table(p: HTMLElement, labels: string[], values: string[][]) {
	const el = document.createElement("table");
	const head = el.createTHead().insertRow();
	for (const name of labels) line(head, name, "mode", "th");
	const body = el.createTBody();
	for (const row of values) {
		const tr = body.insertRow();
		for (const value of row) tr.insertCell().textContent = value;
	}
	p.append(el);
}
function stats(p: HTMLElement, a: number[]) {
	table(p, attributes, [a.map(String)]);
}
export function allocation(p: HTMLElement, b: Preview) {
	heading(p, "Attributes");
	table(
		p,
		["", "Base", "Add", "Total", "Mod", "Cost"],
		attributes.map((a, i) => [
			a,
			String(b.purchased[i]),
			`+${b.bonuses[i]}`,
			String(b.attributes[i]),
			`${(b.modifiers[i] ?? 0) >= 0 ? "+" : ""}${b.modifiers[i]}`,
			String(b.costs[i]),
		]),
	);
	if (b.remaining) line(p, `${b.remaining} points unspent`, "warning");
}
export function training(p: HTMLElement, b: Preview) {
	if (b.details) {
		heading(p, `${b.skills.length} trained skills`);
		table(
			p,
			["Skill", "Attribute", "Source"],
			b.details.training.map((t) => [
				t.skill,
				t.attribute,
				`${t.source} ${t.chosen ? "choice" : "grant"}`,
			]),
		);
	} else group(p, "Training", b.skills);
	group(p, "Proficiencies", b.proficiencies);
}
export function summary(b: Preview, p: HTMLElement, other = p, saved = false) {
	pair(p, "Race", b.race);
	pair(p, "Class", b.class);
	pair(p, "Background", b.background);
	allocation(p, b);
	training(other, b);
	heading(other, "Starting package");
	line(other, b.package);
	const d = b.details;
	if (d) {
		items(other, "Equipment", d.equipment);
		items(other, "Background possessions", d.possessions);
		if (saved) items(other, "Current inventory", d.inventory);
		heading(other, "Starting knowledge");
		line(other, d.knowledge);
		heading(other, "Traits");
		if (!d.tradeoffs.length) line(other, "None", "mode");
		for (const t of d.tradeoffs) {
			line(other, t.name);
			line(other, "Not active yet", "mode");
			pair(other, "Benefit", t.benefit);
			pair(other, "Drawback", t.drawback);
		}
	} else {
		items(other, "Items", b.items);
		group(other, "Traits", b.traits);
	}
	if (b.pending.length) {
		heading(other, "Features · not active yet");
		for (const value of b.pending) line(other, value, "mode");
	}
}
export function overview(p: HTMLElement, r: CharacterRow) {
	heading(p, r.name);
	pair(p, "Level", r.level);
	pair(p, "Race", r.race);
	pair(p, "Class", r.class);
	pair(p, "Status", r.state);
	const s = r.summary;
	if (!s) return;
	pair(p, "Background", s.background);
	if (s.attributes) {
		heading(p, "Attributes");
		stats(p, s.attributes);
	}
	if (s.trained != null) pair(p, "Training", `${s.trained} skills`);
	pair(p, "Package", s.package);
	pair(p, "Inventory", `${s.items} items`);
	pair(p, "Until", s.recover_until);
}
export function describe(
	p: HTMLElement,
	item: Choice,
	b: Preview | undefined,
	slot: number,
) {
	const c = item.context;
	heading(p, item.name);
	switch (c?.kind) {
		case "race":
			line(p, item.description);
			line(p, c.lore, "mode");
			group(p, "Trained skills", c.training);
			if (c.extra) pair(p, "Extra skill", c.extra);
			if (item.effects.length) {
				heading(p, "Not active yet");
				for (const v of item.effects) line(p, v, "mode");
			}
			break;
		case "class":
			line(p, item.description);
			heading(p, "Recommended scores");
			stats(p, c.recommended);
			group(p, "Trained skills", c.training);
			group(p, "Training options", c.options);
			group(p, "Proficiencies", c.proficiencies);
			group(p, "Starting packages", c.packages);
			group(
				p,
				`Specializations · level ${c.specialization_level}`,
				item.effects,
			);
			break;
		case "background":
			line(p, item.description);
			group(p, "Trained skills", c.training);
			items(p, "Possessions", c.possessions);
			pair(p, "Knowledge", item.effects[1]);
			heading(p, "Not active yet");
			line(p, item.effects[0] ?? "", "mode");
			break;
		case "trait":
			line(p, "Effects not active yet", "mode");
			pair(p, "Benefit", item.description);
			pair(p, "Drawback", item.effects.join(", "));
			group(p, "Incompatible with", c.conflicts);
			heading(p, "Choose up to two · repeat to remove");
			line(p, b?.traits.join(", ") || "None");
			break;
		case "skill":
			pair(p, "Attribute", item.description);
			if (c.eligible) line(p, "Available for this slot", "online");
			else
				line(
					p,
					"Already granted or outside this slot’s training options.",
					"warning",
				);
			if (b) {
				pair(p, "Replacing", b.choices[slot]);
				training(p, b);
			}
			break;
		case "purchase":
			pair(p, "Point cost", item.description);
			pair(p, "Editing", attributes[slot]);
			pair(p, "Remaining", b?.remaining);
			if (!c.affordable)
				line(p, "Over budget. Lower another score first.", "warning");
			if (b) allocation(p, b);
			break;
		default:
			if (item.effects.length) {
				pair(p, "Class", item.description);
				items(p, "Package contents", item.effects);
			} else {
				line(p, "Choosing the other bonus swaps them.", "mode");
				if (b) allocation(p, b);
			}
	}
}
export function spread(box: HTMLElement) {
	const grid = line(box, "", "directory rpg", "div");
	const left = line(grid, "", "record", "div");
	const right = line(grid, "", "", "section");
	return [left, right] as const;
}

// Observe only the current workspace. The footer stays independent of scrolling.
export function watchPanes(box: HTMLElement) {
	const update = () => {
		const h = box.querySelector("h2");
		if (!h) return;
		const hints: string[] = [];
		for (const pane of box.querySelectorAll<HTMLElement>(
			".rpg > :is(section,.record,.rows)",
		)) {
			const list = pane.classList.contains("rows");
			const bottom = pane.scrollHeight - pane.clientHeight;
			if (!list) pane.tabIndex = bottom > 1 ? 0 : -1;
			if (bottom <= 1) continue;
			const directions = [
				pane.scrollTop > 1 ? "up" : "",
				pane.scrollTop < bottom - 1 ? "down" : "",
			].filter(Boolean);
			hints.push(
				`${list ? "List" : pane.classList.contains("record") ? "Identity" : "Details"} ${directions.join("/")}`,
			);
		}
		h.dataset.overflow = hints.join(" · ");
	};
	const sizes = new ResizeObserver(update);
	const changes = new MutationObserver(() => {
		sizes.disconnect();
		for (const pane of box.querySelectorAll(".rpg > *")) sizes.observe(pane);
		update();
	});
	changes.observe(box, { childList: true, subtree: true });
	box.addEventListener("scroll", update, true);
	function scroll(e: KeyboardEvent) {
		if (
			e.ctrlKey ||
			e.altKey ||
			e.metaKey ||
			e.shiftKey ||
			e.isComposing ||
			!["PageDown", "PageUp"].includes(e.key)
		)
			return;
		const target =
			e.target instanceof HTMLElement
				? e.target.closest<HTMLElement>(".record")
				: null;
		const pane = target ?? box.querySelector<HTMLElement>(".rpg section");
		if (!pane || pane.scrollHeight <= pane.clientHeight) return;
		e.preventDefault();
		e.stopPropagation();
		pane.scrollBy(0, (e.key === "PageDown" ? 1 : -1) * pane.clientHeight * 0.8);
	}
	window.addEventListener("keydown", scroll, true);
	return () => {
		sizes.disconnect();
		changes.disconnect();
		box.removeEventListener("scroll", update, true);
		window.removeEventListener("keydown", scroll, true);
	};
}
