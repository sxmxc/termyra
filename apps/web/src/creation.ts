import { button, navigation } from "./controls.ts";
import type {
	Category,
	CharacterCommand,
	Choice,
	Preview,
} from "./protocol.ts";
import { hint, type shell } from "./shell.ts";

function safe(v: unknown): v is string {
	return (
		typeof v === "string" &&
		v.trim() === v &&
		v.length > 0 &&
		new TextEncoder().encode(v).length <= 200 &&
		!/\p{Cc}/u.test(v)
	);
}
function strings(v: unknown) {
	return Array.isArray(v) && v.every(safe);
}
function option(v: unknown, i: number): v is Choice {
	return (
		!!v &&
		typeof v === "object" &&
		Object.keys(v).length === 4 &&
		"index" in v &&
		v.index === i &&
		"name" in v &&
		safe(v.name) &&
		"description" in v &&
		safe(v.description) &&
		"effects" in v &&
		strings(v.effects)
	);
}
export function preview(v: unknown): v is Preview {
	const scores = (a: unknown, max: number, min = 8) =>
		Array.isArray(a) &&
		a.length === 6 &&
		a.every((n) => Number.isInteger(n) && n >= min && n <= max);
	return (
		!!v &&
		typeof v === "object" &&
		Object.keys(v).length === 16 &&
		"race" in v &&
		safe(v.race) &&
		"class" in v &&
		safe(v.class) &&
		"background" in v &&
		safe(v.background) &&
		"package" in v &&
		safe(v.package) &&
		"attributes" in v &&
		scores(v.attributes, 17) &&
		"purchased" in v &&
		scores(v.purchased, 15) &&
		"modifiers" in v &&
		scores(v.modifiers, 3, -1) &&
		"bonuses" in v &&
		scores(v.bonuses, 2, 0) &&
		"costs" in v &&
		scores(v.costs, 9, 0) &&
		"remaining" in v &&
		typeof v.remaining === "number" &&
		Number.isInteger(v.remaining) &&
		v.remaining >= 0 &&
		v.remaining <= 27 &&
		"skills" in v &&
		strings(v.skills) &&
		"choices" in v &&
		strings(v.choices) &&
		"traits" in v &&
		strings(v.traits) &&
		Array.isArray(v.traits) &&
		v.traits.length <= 2 &&
		"items" in v &&
		strings(v.items) &&
		"proficiencies" in v &&
		strings(v.proficiencies) &&
		"pending" in v &&
		strings(v.pending)
	);
}
const attributes = ["STR", "DEX", "CON", "INT", "WIS", "CHA"];
const labels: Record<Category, string> = {
	race: "Race",
	class: "Class",
	trait: "Traits",
	skill: "Training",
	package: "Equipment",
	background: "Background",
	purchase: "Attributes",
	plus_one: "+1 bonus",
	plus_two: "+2 bonus",
};
const hints: Record<Category, string> = {
	race: "Pending capabilities",
	class: "Specializations at level 5",
	trait: "Pending drawback",
	skill:
		"Choose an untrained skill. The first choice uses class options when available.",
	package: "Starting items",
	background:
		"Pending capability and starting knowledge. Incompatible training will reset.",
	purchase: "Point cost",
	plus_one: "Choosing the +2 attribute swaps the bonuses.",
	plus_two: "Choosing the +1 attribute swaps the bonuses.",
};
const errors: Record<string, string> = {
	invalid_name:
		"Use an available non-reserved name with 3–24 letters and internal separators.",
	invalid_pronouns: "Use 1–48 printable ASCII characters without outer spaces.",
	over_budget: "Over 27 points. Lower another purchase first.",
	conflict: "Select up to two compatible traits. Select again to remove.",
	invalid_skill:
		"Already trained or outside class options. Pick another skill.",
	name_taken: "Name taken. Choose another name.",
	no_slot: "No free slot. Return to the roster.",
	rate_limited: "Wait a moment and retry.",
};

export function creation(
	ui: ReturnType<typeof shell>,
	box: HTMLElement,
	ask: (query: CharacterCommand) => void,
	command: (key: string, name: string, action: () => void) => HTMLButtonElement,
	clear: () => void,
	exit: (id?: string) => void,
	custom: boolean,
) {
	let race = 0,
		slot = 0,
		name = "",
		pronouns = "",
		build: Preview | undefined;
	const options = (category: Category, offset = 0) =>
		ask({ type: "options", category, offset });
	function start(title: string) {
		clear();
		ui.status.textContent = "";
		const h = document.createElement("h2");
		h.textContent = title;
		box.replaceChildren(h);
	}
	function line(parent: HTMLElement, text: string, style = "") {
		const p = document.createElement("p");
		p.className = style;
		p.textContent = text;
		parent.append(p);
	}
	function list(
		title: string,
		rows: string[],
		show: (i: number, pane: HTMLElement) => void,
		choose: (i: number) => void,
		back: () => void,
	) {
		start(title);
		const grid = document.createElement("div");
		grid.className = "directory";
		const buttons = document.createElement("div");
		buttons.className = "rows choices";
		navigation(buttons);
		const pane = document.createElement("section");
		pane.setAttribute("aria-live", "polite");
		grid.append(buttons, pane);
		box.append(grid);
		rows.forEach((name, i) => {
			const el = button(name, () => choose(i));
			el.onfocus = () => {
				for (const child of buttons.children)
					child.setAttribute("aria-pressed", String(child === el));
				pane.replaceChildren();
				show(i, pane);
			};
			buttons.append(el);
		});
		if (rows.length)
			ui.commands.append(hint("Up/Down", "Move"), hint("Enter", "Select"));
		const cancel = command("Esc", "Back", back);
		if (!rows.length) line(pane, "No choices available.");
		(buttons.querySelector("button") ?? cancel).focus();
	}
	function summary(b: Preview, pane: HTMLElement) {
		line(pane, [b.race, b.class, b.background].join(" · "));
		line(pane, attributes.map((a, i) => `${a} ${b.attributes[i]}`).join("  "));
		line(pane, `Unspent points  ${b.remaining}`, "mode");
		for (const [label, values] of Object.entries({
			Training: b.skills,
			Traits: b.traits,
			Proficiencies: b.proficiencies,
			[b.package]: b.items,
			"Pending capabilities": b.pending,
		})) {
			line(pane, `${label} · ${values.join(", ") || "None"}`);
		}
	}
	function edit(b: Preview) {
		const categories: Category[] = [
			"background",
			"purchase",
			"plus_two",
			"plus_one",
			"skill",
			"trait",
			"package",
		];
		list(
			"Custom creation",
			[
				"Identity and review",
				...categories.map((c) => labels[c]),
				"Change race and class",
			],
			(_, pane) => summary(b, pane),
			(i) => {
				if (i === 0) return identity(b);
				const category = categories[i - 1];
				if (!category) return options("race");
				if (category === "purchase" || category === "skill")
					return slots(b, category);
				options(category);
			},
			() => exit(),
		);
	}
	function slots(b: Preview, category: "purchase" | "skill") {
		list(
			labels[category],
			category === "skill"
				? b.choices
				: attributes.map(
						(a, i) =>
							`${a}  ${b.purchased[i]} +${b.bonuses[i]} = ${b.attributes[i]}  mod ${b.modifiers[i]}  ${b.costs[i]}pt`,
					),
			(_, pane) => summary(b, pane),
			(i) => {
				slot = i;
				options(category);
			},
			() => edit(b),
		);
	}
	function choices(
		category: Category,
		rows: Choice[],
		more: boolean,
		offset: number,
	) {
		const b = build;
		list(
			`Choose ${labels[category]}`,
			rows.map((r) => r.name),
			(i, pane) => {
				const item = rows[i];
				if (!item) return;
				if (b && category === "purchase")
					line(pane, `${attributes[slot]} · ${b.remaining} points left`);
				if (b && category === "trait")
					line(pane, `Selected · ${b.traits.join(", ") || "None"}`);
				if (category === "purchase") line(pane, `Cost · ${item.description}`);
				else {
					line(pane, item.description);
					line(pane, hints[category], "mode");
					for (const text of item.effects)
						line(pane, text, category === "trait" ? "warning" : "");
				}
				if (b && (category === "class" || category === "race"))
					line(pane, "A new pair resets build choices.", "warning");
			},
			(i) => {
				const item = rows[i];
				if (!item) return;
				if (category === "race") {
					race = item.index;
					return options("class");
				}
				if (category === "class")
					return ask({ type: "recommend", race, class: item.index });
				ask({ type: "edit", category, index: item.index, slot });
			},
			() => (category === "class" ? options("race") : b ? edit(b) : exit()),
		);
		if (more)
			command("N", "Next", () => options(category, offset + rows.length));
		if (offset) command("F", "First", () => options(category));
	}
	function identity(b: Preview) {
		start("Character identity");
		const grid = document.createElement("div");
		grid.className = "directory";
		const form = document.createElement("form");
		const pane = document.createElement("section");
		grid.append(form, pane);
		box.append(grid);
		function field(
			text: string,
			value: string,
			max: number,
			update: (s: string) => void,
		) {
			const label = document.createElement("label");
			label.textContent = text;
			const input = document.createElement("input");
			input.value = value;
			input.maxLength = max;
			input.autocomplete = "off";
			input.oninput = () => update(input.value);
			label.append(input);
			form.append(label);
			return input;
		}
		const first = field("Name", name, 24, (v) => {
			name = v;
		});
		field("Pronouns (optional)", pronouns, 48, (v) => {
			pronouns = v;
		});
		line(
			form,
			"3–24 letters with internal hyphens, apostrophes or one surname space.",
			"mode",
		);
		const review = () =>
			ask({ type: "review", name, pronouns: pronouns || null });
		const submit = document.createElement("button");
		submit.type = "submit";
		submit.textContent = "Review";
		submit.className = "primary";
		form.onsubmit = (e) => {
			e.preventDefault();
			review();
		};
		form.append(
			submit,
			button("Suggest name", () => ask({ type: "suggest" })),
			button("Customize", () => edit(b)),
		);
		summary(b, pane);
		command("Esc", "Back", () => edit(b));

		first.focus();
	}
	function review(b: Preview, token: string) {
		start(`Create ${name}?`);
		line(box, [name, pronouns].filter(Boolean).join(" · "));
		summary(b, box);
		line(
			box,
			"Class and background are permanent. Creation uses one slot.",
			"warning",
		);
		command("Enter", "Confirm", () => ask({ type: "confirm", token })).focus();
		command("Esc", "Back", () => identity(b));
	}
	options("race");
	return (q: CharacterCommand, v: object): boolean => {
		if (!("type" in v)) return false;
		const n = Object.keys(v).length;
		if (
			v.type === "failed" &&
			n === 3 &&
			"code" in v &&
			typeof v.code === "string"
		) {
			if (build) {
				if (q.type === "edit") edit(build);
				else identity(build);
			} else exit();
			ui.status.textContent = Object.hasOwn(errors, v.code)
				? (errors[v.code] ?? "Invalid choice.")
				: "Request failed. Try again.";
			return true;
		}
		if (
			q.type === "options" &&
			v.type === "options" &&
			n === 4 &&
			"choices" in v &&
			Array.isArray(v.choices) &&
			v.choices.length <= 8 &&
			"more" in v &&
			typeof v.more === "boolean" &&
			(!v.more || v.choices.length)
		) {
			const rows: Choice[] = [];
			for (const item of v.choices) {
				if (!option(item, q.offset + rows.length)) return false;
				rows.push(item);
			}
			choices(q.category, rows, v.more, q.offset);
			return true;
		}
		if (
			(q.type === "recommend" || q.type === "edit") &&
			v.type === "preview" &&
			n === 3 &&
			"build" in v &&
			preview(v.build)
		) {
			const old = build;
			build = v.build;
			if (custom || q.type === "edit") edit(build);
			else identity(build);
			if (
				q.type === "edit" &&
				q.category === "background" &&
				old?.choices.join() !== build.choices.join()
			)
				ui.status.textContent = "Training reset to match the background.";
			return true;
		}
		if (
			build &&
			q.type === "suggest" &&
			v.type === "suggestion" &&
			n === 3 &&
			"name" in v &&
			(v.name === null ||
				(typeof v.name === "string" && /^[ -~]{3,24}$/.test(v.name)))
		) {
			name = v.name ?? name;
			identity(build);
			if (!v.name)
				ui.status.textContent = "No names available. Enter your own.";
			return true;
		}
		if (
			build &&
			q.type === "review" &&
			v.type === "prepared" &&
			n === 3 &&
			"token" in v &&
			typeof v.token === "string" &&
			/^[a-f0-9]{32}$/.test(v.token)
		) {
			review(build, v.token);
			return true;
		}
		if (
			q.type === "confirm" &&
			v.type === "saved" &&
			n === 3 &&
			"id" in v &&
			typeof v.id === "string" &&
			/^[1-9][0-9]{0,18}$/.test(v.id) &&
			BigInt(v.id) <= 9223372036854775807n
		) {
			exit(v.id);
			return true;
		}
		return false;
	};
}
