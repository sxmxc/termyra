import { breakdown, context, safe, scores, strings } from "./character-data.ts";
import { button, navigation } from "./controls.ts";
import type {
	Category,
	CharacterCommand,
	Choice,
	Preview,
} from "./protocol.ts";
import {
	allocation,
	attributes,
	describe,
	line,
	pair,
	spread,
	summary,
	training,
} from "./sheet.ts";
import { hint, type shell } from "./shell.ts";

function option(v: unknown, i: number): v is Choice {
	return (
		!!v &&
		typeof v === "object" &&
		("context" in v
			? Object.keys(v).length === 5 && context(v.context)
			: Object.keys(v).length === 4) &&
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
	return (
		!!v &&
		typeof v === "object" &&
		("details" in v
			? Object.keys(v).length === 17 && breakdown(v.details)
			: Object.keys(v).length === 16) &&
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
	hard: boolean,
) {
	let customized = custom;
	let race = 0,
		slot = 0,
		name = "",
		pronouns = "",
		build: Preview | undefined;
	const options = (category: Category, offset = 0) =>
		ask({ type: "explore", category, offset, slot });
	function start(title: string, stage = "Customize") {
		clear();
		ui.status.textContent = "";
		ui.status.className = "";
		const steps = ["Race", "Class"];
		if (customized) steps.push("Customize");
		steps.push("Identity", "Review");
		const i = steps.indexOf(stage);
		box.replaceChildren();
		const progress = line(box, "", "progress mode", "div");
		line(progress, custom ? "Custom creation" : "Quick creation", "", "span");
		line(progress, ` ${i + 1}/${steps.length}  `, "", "span");
		for (const [j, name] of steps.entries()) {
			line(
				progress,
				`${j < i ? "+" : j === i ? ">" : ""}${name}  `,
				j < i ? "online" : j === i ? "current" : "",
				"span",
			);
		}
		line(box, title, "", "h2");
	}
	function list(
		title: string,
		rows: string[],
		show: (i: number, pane: HTMLElement) => void,
		choose: (i: number) => void,
		back: () => void,
		stage = "Customize",
	) {
		start(title, stage);
		const grid = document.createElement("div");
		grid.className = "directory rpg";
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
				pane.scrollTop = 0;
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
	function edit(b: Preview) {
		customized = true;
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
			"Customize build",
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
			(_, pane) => {
				if (category === "purchase") {
					pair(pane, "Remaining", b.remaining);
					line(
						pane,
						"Choose a base score from 8 to 15. Lower a score to free points.",
						"mode",
					);
					allocation(pane, b);
				} else {
					line(pane, `${b.choices.length} editable · all filled`);
					training(pane, b);
				}
			},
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
				describe(pane, item, b, slot);
				if (b && ["class", "race", "background"].includes(category))
					line(
						pane,
						"Only compatible training and equipment carry over.",
						"warning",
					);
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
			() =>
				category === "class"
					? options("race")
					: b
						? category === "skill" || category === "purchase"
							? slots(b, category)
							: edit(b)
						: exit(),
			category === "race" || category === "class"
				? labels[category]
				: "Customize",
		);
		const buttons = box.querySelectorAll(".choices button");
		rows.forEach((item, i) => {
			const btn = buttons[i];
			if (!btn) return;
			const c = item.context;
			if (c?.kind === "purchase") {
				const note = `${item.description} pt${c.affordable ? "" : "  over budget"}`;
				btn.textContent = `${item.name.padStart(2)}    ${note}`;
				btn.setAttribute("aria-description", note);
			}
			if (c?.kind === "skill" && !c.eligible) {
				btn.textContent = `${item.name}  – unavailable`;
				btn.setAttribute("aria-description", "Unavailable for this slot");
			}
		});
		if (more)
			command("N", category === "class" ? "More classes" : "More choices", () =>
				options(category, offset + rows.length),
			);
		if (offset) command("F", "First page", () => options(category));
	}
	function identity(b: Preview) {
		start("Character identity", "Identity");
		const grid = document.createElement("div");
		grid.className = "directory rpg";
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
			"3–24 characters. Letters, internal hyphens or apostrophes and one optional surname space.",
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
		start(`Create ${name}?`, "Review");
		const [left, right] = spread(box);
		line(left, "One slot. Class and background are permanent.", "warning");
		line(
			left,
			hard
				? "Hardcore · death archives permanently."
				: "Normal · recovery after death",
			hard ? "offline" : "mode",
		);
		if (pronouns) pair(left, "Pronouns", pronouns);
		summary(b, left, right);
		command("Y", "Create", () => ask({ type: "confirm", token }));
		command("X", "Cancel", () => exit());
		command("Esc", "Edit", () => identity(b)).focus();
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
			ui.status.className = v.code === "rate_limited" ? "warning" : "offline";
			ui.status.textContent = Object.hasOwn(errors, v.code)
				? (errors[v.code] ?? "Invalid choice.")
				: "Request failed. Try again.";
			return true;
		}
		if (
			q.type === "explore" &&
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
			if (custom || old || q.type === "edit") edit(build);
			else identity(build);
			if (old && (q.type === "recommend" || q.category === "background")) {
				const changed = [];
				if (old.choices.join() !== build.choices.join())
					changed.push("Training");
				if (old.package !== build.package) changed.push("Equipment");
				if (changed.length) {
					ui.status.className = "warning";
					ui.status.textContent = `${changed.join(" and ")} adjusted to fit the new choices.`;
				}
			}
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
