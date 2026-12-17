import { button, navigation } from "./controls.ts";
import type {
	CharacterRow,
	Move,
	Scene,
	Service,
	Sheet,
	Tavern,
} from "./protocol.ts";
import { line, summary } from "./sheet.ts";
import { hint, type shell } from "./shell.ts";

const services: Record<Service, [string, string, string]> = {
	board: ["B", "Dungeon board", "Private contracts"],
	rest: ["R", "Rest upstairs", "Review recovery"],
	sheet: ["C", "Character sheet", "Attributes and training"],
	inventory: ["I", "Inventory", "Items and supplies"],
};
const tiers = ["Low", "Standard", "Hard", "Deadly"];
type Panel = "home" | "menu" | "prepare" | Service;
type Command = (
	key: string,
	label: string,
	action: () => void,
) => HTMLButtonElement;
export function gameplay(
	ui: ReturnType<typeof shell>,
	box: HTMLElement,
	scene: Scene,
	row: CharacterRow,
	sheet: Sheet,
	keys: Map<string, () => void>,
	command: Command,
	send: (action: Move) => void,
	leave: () => void,
) {
	const s = scene;
	let service = 0,
		contract = 0;
	function resources(parent: HTMLElement) {
		for (const [name, value, max, style] of [
			["HP", s.hp, s.max_hp, "health"],
			[s.resource, s.points, s.capacity, "magic"],
		] as const) {
			const meter = line(parent, "", `gauge ${style}`, "div");
			line(meter, name, "", "span");
			const bar = document.createElement("meter");
			bar.max = max;
			bar.value = value;
			bar.setAttribute("aria-label", name);
			meter.append(bar);
			line(meter, `${value}/${max}`, "", "span");
		}
	}
	function hero(p: HTMLElement) {
		line(p, "Character", "", "h3");
		line(p, row.name, "hero-name");
		line(
			p,
			[row.race, row.class, row.level ? `Lv ${row.level}` : ""]
				.filter(Boolean)
				.join(" · "),
			"mode",
		);
		resources(p);
		line(p, `AC ${s.armor}    ·    ${s.gold} gold`, "warning");
		line(p, "Party", "", "h3");
		line(p, `Solo   ·   ${s.tonics} tonics`);
		line(p, "Recovery", "", "h3");
		line(
			p,
			s.hp === s.max_hp &&
				s.state.kind === "tavern" &&
				s.points === s.state.rest_points
				? "Fully rested"
				: "Review recovery upstairs",
			"mode",
		);
	}
	function board(
		t: Tavern,
		left: HTMLElement,
		right: HTMLElement,
		review: boolean,
	) {
		const b = t.board;
		if (!review) line(left, "Available expeditions", "scene-title");
		const list = line(left, "", "contracts", "div");
		const buttons: HTMLButtonElement[] = [];
		function columns(el: HTMLElement, values: string[]) {
			for (const value of values) line(el, value, "", "span");
		}
		function select(i: number) {
			contract = i;
			for (const [index, el] of buttons.entries())
				el.setAttribute("aria-pressed", String(index === i));
			right.replaceChildren();
			const c = b.contracts[i];
			if (!c) {
				line(right, "No contracts available.");
				return;
			}
			line(right, "Selected contract", "", "h3");
			line(right, b.theme, "scene-title");
			line(right, "Primary objective", "mode");
			line(right, `Defeat ${b.boss}`, "warning");
			line(right, `Possible foes · ${b.inhabitants.join(", ")}`, "mode");
			line(
				right,
				`${tiers[c.threat]} · ${c.rooms} rooms   ·   ${c.bounty} gold bounty`,
			);
			line(right, "Readiness", "", "h3");
			resources(right);
			line(right, `${s.tonics} tonics`);
			if (s.hp < s.max_hp || s.points < t.rest_points)
				line(right, "Rest available upstairs", "warning");
			if (t.hardcore)
				line(
					right,
					"Hardcore · Death permanently archives this character.",
					"offline",
				);
			const primary = button(
				review ? "[D] Depart" : "Prepare expedition",
				review ? () => send({ depart: c.id }) : () => render("prepare"),
				"primary",
			);
			right.append(primary);
		}
		if (!review) {
			columns(line(list, "", "legend", "div"), [
				"Dungeon",
				"Rooms",
				"Threat",
				"Bounty",
			]);
			navigation(list);
			for (const [i, c] of b.contracts.entries()) {
				const values = [
					b.theme,
					String(c.rooms),
					tiers[c.threat] ?? "",
					`${c.bounty} g`,
				];
				const el = button(values.join(" "), () => {
					select(i);
					el.focus();
				});
				el.replaceChildren();
				columns(el, values);
				el.onfocus = () => select(i);
				el.onkeydown = (e) => {
					if (e.key === "Enter") {
						e.preventDefault();
						render("prepare");
					}
				};
				buttons.push(el);
				list.append(el);
			}
		} else {
			line(left, "Review your contract before departure.", "mode");
		}
		line(left, "Expedition party", "", "h3");
		line(left, `${row.name}   ·   ${row.class ?? ""}   ·   Solo`);
		select(contract);
		if (review) {
			const c = b.contracts[contract];
			if (c) command("D", "Depart", () => send({ depart: c.id }));
			command("Esc", "Board", () => render("board")).focus();
		} else {
			if (buttons.length) {
				ui.commands.append(hint("↑↓", "Browse"));
				command("Enter", "Prepare", () => render("prepare"));
			}
			const back = command("Esc", "Tavern", () => render("home"));
			(buttons[contract] ?? back).focus();
		}
	}
	function render(panel: Panel) {
		keys.clear();
		ui.commands.replaceChildren();
		box.replaceChildren();
		const t = s.state;
		const heading =
			panel === "home"
				? t.kind === "tavern"
					? "Tavern"
					: row.name
				: panel === "board"
					? "Dungeon board"
					: panel === "prepare"
						? "Prepare expedition"
						: panel === "menu"
							? "Game menu"
							: services[panel][1];
		line(
			box,
			`${s.location}   /   ${heading}`,
			panel === "home" && t.kind === "tavern" ? "game-heading" : "",
			"h2",
		);
		const grid = line(box, "", "directory rpg gameplay", "div");
		const left = line(grid, "", "record", "div");
		const right = line(grid, "", "", "section");
		right.setAttribute("aria-live", "polite");
		const back = () => render("home");
		if (panel === "menu") {
			line(left, "Release control and keep the saved adventure.");
			left.append(button("[L] Return to character roster", leave));
			keys.set("l", leave);
			hero(right);
			command("Esc", "Resume", back).focus();
		} else if (panel === "sheet") {
			hero(left);
			line(left, `${s.xp} XP`);
			if (sheet.profile) summary(sheet.profile, left, right, true);
			else
				line(right, `${sheet.trained} trained skills · ${sheet.items} items`);
			command("Esc", "Back", back).focus();
		} else if (panel === "inventory") {
			line(left, `${s.tonics} tonics · ${s.gold} gold`);
			const items = sheet.profile?.details?.inventory;
			if (items?.length) for (const item of items) line(left, item);
			else line(left, `${sheet.items} items`);
			hero(right);
			command("Esc", "Back", back).focus();
		} else if (t.kind === "tavern") {
			if (panel === "board" || panel === "prepare") {
				board(t, left, right, panel === "prepare");
				return;
			}
			hero(right);
			if (panel === "rest") {
				line(
					left,
					`${t.rest_seconds / 3600} hours · ${t.rest_gold} gold`,
					"warning",
				);
				line(
					left,
					`Restore full HP. ${s.resource} becomes ${t.rest_points}/${s.capacity}. Your contracts stay on the board.`,
				);
				left.append(button("[R] Confirm rest", () => send("rest"), "primary"));
				keys.set("r", () => send("rest"));
				command("Esc", "Cancel", back).focus();
				return;
			}
			line(left, "Tavern   /   Safe location", "online");
			line(left, s.location, "scene-title");
			line(left, s.description);
			line(left, "Services", "", "h3");
			const list = line(left, "", "services", "div");
			navigation(list);
			const buttons = t.services.map((id, i) => {
				const [key, name, desc] = services[id];
				const open = () => {
					service = i;
					render(id);
				};
				const el = button(name, open);
				el.replaceChildren(hint(key, name));
				line(
					el,
					id === "board"
						? `Browse ${t.board.contracts.length} expeditions`
						: id === "rest"
							? `${t.rest_gold} gold / ${t.rest_seconds / 3600} hours`
							: desc,
					"mode",
					"span",
				);
				el.onfocus = () => {
					service = i;
					for (const child of list.children)
						child.classList.toggle("current", child === el);
				};
				list.append(el);
				keys.set(key.toLowerCase(), open);
				return el;
			});
			if (t.rested) line(left, "Rest complete. HP restored.", "online");
			for (const event of s.log) line(left, event);
			ui.commands.append(hint("↑↓", "Services"));
			command("Enter", "Open", () => buttons[service]?.click());
			for (const id of t.services) {
				if (id === "sheet" || id === "inventory") {
					const [key, label] = services[id];
					const open = keys.get(key.toLowerCase());
					if (open) command(key, label, open);
				}
			}
			command("Esc", "Menu", () => render("menu"));
			buttons[service]?.focus();
		} else {
			line(
				left,
				"HP " +
					s.hp +
					"/" +
					s.max_hp +
					"   AC " +
					s.armor +
					"   " +
					s.resource +
					" " +
					s.points +
					"/" +
					s.capacity,
			);
			line(left, `${s.gold} gold · ${s.xp} XP`);
			line(left, s.description);
			if (t.kind === "expedition") {
				for (const d of t.details) line(left, d);
				navigation(right);
				for (const [i, c] of t.choices.entries()) {
					const key = String(i + 1);
					const act = () => send(c.action);
					keys.set(key, act);
					right.append(button(`[${key}] ${c.label}`, act));
				}
			}
			for (const event of s.log) line(left, event);
			command("C", "Sheet", () => render("sheet"));
			keys.set("i", () => render("sheet"));
			const menu = command("Esc", "Menu", () => render("menu"));
			(right.querySelector("button") ?? menu).focus();
		}
	}
	render("home");
}
