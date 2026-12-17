import { brief, count, safe } from "./character-data.ts";
import { button, navigation } from "./controls.ts";
import { creation, preview } from "./creation.ts";
import { validScene } from "./play.ts";
import {
	CHARACTER_VERSION,
	type CharacterCommand,
	type CharacterRequest,
	type CharacterRow,
	type Lifecycle,
	PLAY_VERSION,
	type RosterPage,
	type Scene,
	type Sheet,
} from "./protocol.ts";
import { line, overview, pair, spread, summary, watchPanes } from "./sheet.ts";
import { hint, type shell } from "./shell.ts";

function row(r: unknown, archive: boolean): r is CharacterRow {
	return (
		!!r &&
		typeof r === "object" &&
		("summary" in r
			? Object.keys(r).length === 7 && brief(r.summary)
			: Object.keys(r).length === 6) &&
		"name" in r &&
		typeof r.name === "string" &&
		/^[ -~]{3,24}$/.test(r.name) &&
		r.name.trim() === r.name &&
		"race" in r &&
		(r.race === null || safe(r.race)) &&
		"class" in r &&
		(r.class === null || safe(r.class)) &&
		"id" in r &&
		typeof r.id === "string" &&
		/^[1-9][0-9]{0,18}$/.test(r.id) &&
		BigInt(r.id) <= 9223372036854775807n &&
		"level" in r &&
		(r.level === null ||
			(typeof r.level === "number" &&
				Number.isInteger(r.level) &&
				r.level >= 1 &&
				r.level <= 30)) &&
		"state" in r &&
		typeof r.state === "string" &&
		(archive
			? ["retired", "recoverable", "expired", "deceased"].includes(r.state)
			: r.state === "active")
	);
}

export function decodeRoster(
	value: unknown,
	request: number,
	archive: boolean,
	after: string,
): RosterPage | undefined {
	if (
		!value ||
		typeof value !== "object" ||
		Object.keys(value).length !== 3 ||
		!("type" in value) ||
		value.type !== "roster" ||
		!("request" in value) ||
		value.request !== request ||
		!("page" in value)
	)
		return;
	const p = value.page;
	if (
		!p ||
		typeof p !== "object" ||
		Object.keys(p).length !== 5 ||
		!("slots" in p) ||
		typeof p.slots !== "number" ||
		!Number.isInteger(p.slots) ||
		p.slots < 1 ||
		p.slots > 255 ||
		!("used" in p) ||
		typeof p.used !== "number" ||
		!Number.isInteger(p.used) ||
		p.used < 0 ||
		p.used > 4294967295 ||
		!("archive" in p) ||
		p.archive !== archive ||
		!("more" in p) ||
		typeof p.more !== "boolean" ||
		!("rows" in p) ||
		!Array.isArray(p.rows) ||
		p.rows.length > 8 ||
		(p.more && !p.rows.length)
	)
		return;
	let last = BigInt(after);
	const rows: CharacterRow[] = [];
	for (const item of p.rows) {
		if (!row(item, archive) || BigInt(item.id) <= last) return;
		rows.push(item);
		last = BigInt(item.id);
	}
	return { archive, slots: p.slots, used: p.used, more: p.more, rows };
}

export function validSheet(v: unknown, id: string): v is Sheet {
	return (
		!!v &&
		typeof v === "object" &&
		("profile" in v
			? Object.keys(v).length === 6 && preview(v.profile)
			: Object.keys(v).length === 5) &&
		"id" in v &&
		v.id === id &&
		"attributes" in v &&
		Array.isArray(v.attributes) &&
		v.attributes.length === 6 &&
		v.attributes.every((n) => Number.isInteger(n) && n >= 8 && n <= 17) &&
		"pronouns" in v &&
		(v.pronouns === null ||
			(typeof v.pronouns === "string" &&
				/^[ -~]{1,48}$/.test(v.pronouns) &&
				v.pronouns.trim() === v.pronouns)) &&
		"items" in v &&
		count(v.items) &&
		"trained" in v &&
		count(v.trained)
	);
}
const consequences: Record<Lifecycle, string> = {
	delete: "Free this slot. Recover within 7 days while the name is reserved.",
	retire: "Permanent. Free this slot and reserve the name for 30 days.",
	restore: "Use one free slot to return to the active roster.",
};
export function roster(
	ui: ReturnType<typeof shell>,
	box: HTMLElement,
	send: (query: CharacterRequest) => void,
	back: () => void,
	hard: boolean,
) {
	let saved = false;
	let controlled: Sheet | undefined;
	let lastScene: Scene | undefined;
	let serial = 0,
		archive = false,
		after = "",
		selected = "";
	let pending: CharacterCommand | undefined, current: RosterPage | undefined;
	let editor: ReturnType<typeof creation> | undefined;
	const keys = new Map<string, () => void>();
	function command(key: string, name: string, action: () => void) {
		keys.set(key.toLowerCase(), action);
		const el = button(name, action);
		if (key) el.replaceChildren(hint(key, name));
		ui.commands.append(el);
		return el;
	}
	function ask(query: CharacterCommand) {
		if (pending) return;
		pending = query;
		ui.status.className = "";
		ui.status.textContent = query.type === "confirm" ? "Saving…" : "Loading…";
		box.inert = true;
		ui.commands.replaceChildren();
		keys.clear();
		send({
			version: query.type === "play" ? PLAY_VERSION : CHARACTER_VERSION,
			request: ++serial,
			command: query,
		});
	}
	function load(history: boolean, cursor = "") {
		controlled = undefined;
		lastScene = undefined;
		archive = history;
		after = cursor;
		ask({ type: "list", archive, after });
	}
	function detail(title: string, lines: string[], token?: string) {
		const h = document.createElement("h2");
		h.textContent = title;
		if (token) h.className = "warning";
		box.replaceChildren(h);
		for (const line of lines) {
			const el = document.createElement("p");
			el.textContent = line;
			box.append(el);
		}
		if (token) command("Y", "Confirm", () => ask({ type: "confirm", token }));
		command("Esc", "Back", () => load(archive, after)).focus();
	}
	function showSheet(sheet: Sheet, item: CharacterRow, active: boolean) {
		keys.clear();
		ui.commands.replaceChildren();
		detail((active ? "Selected · " : "Inspection · ") + item.name, []);
		const [left, right] = spread(box);
		pair(left, "Pronouns", sheet.pronouns);
		if (sheet.profile) {
			pair(left, "Status", item.state);
			pair(left, "Level", item.level);
			summary(sheet.profile, left, right, true);
		} else {
			overview(left, item);
			line(right, `${sheet.trained} trained skills · ${sheet.items} items`);
			line(right, "Detailed grants unavailable.", "mode");
		}

		if (active && lastScene) {
			const scene = lastScene;
			keys.clear();
			ui.commands.replaceChildren();
			command("Esc", "Return", () => play(scene, item)).focus();
		}
	}
	function play(scene: Scene, item: CharacterRow) {
		lastScene = scene;
		keys.clear();
		ui.commands.replaceChildren();
		detail(`${item.name} · ${scene.location}`, []);
		const [left, right] = spread(box);
		line(
			left,
			`HP ${scene.hp}/${scene.max_hp}   AC ${scene.armor}   ${scene.resource} ${scene.points}/${scene.capacity}`,
			"",
			"h3",
		);
		line(left, `${scene.gold} gold · ${scene.xp} XP`, "mode");
		line(left, scene.description);
		for (const entry of scene.details) line(left, entry);
		for (const entry of scene.log) line(left, entry, "mode");
		right.classList.add("rows", "choices");
		navigation(right);
		for (const [i, c] of scene.choices.entries()) {
			const key = String(i + 1);
			const move = () =>
				ask({
					type: "play",
					id: item.id,
					revision: scene.revision,
					action: c.action,
				});
			keys.set(key, move);
			right.append(button(`[${key}] ${c.label}`, move));
		}
		command("I", "Sheet", () => {
			if (controlled) showSheet(controlled, item, true);
		});
		right.querySelector("button")?.focus();
	}
	function manage(item: CharacterRow) {
		keys.clear();
		ui.commands.replaceChildren();
		detail(`Manage ${item.name}`, []);
		const action = (key: string, name: string, change: Lifecycle) => {
			const el = command(key, name, () =>
				ask({ type: "prepare", change, id: item.id }),
			);
			el.className =
				change === "restore" ? "" : change === "delete" ? "warning" : "offline";
			box.append(el);
			line(box, consequences[change], "mode");
		};
		if (item.state === "active") {
			action("D", "Delete", "delete");
			action("T", "Retire", "retire");
		} else {
			action("U", "Restore", "restore");
			pair(box, "Until", item.summary?.recover_until);
		}
	}
	function render(page: RosterPage) {
		const heading = document.createElement("h2");
		heading.textContent = `${archive ? "Archives" : "Characters"}   ${page.used}/${page.slots} active`;
		const grid = document.createElement("div");
		grid.className = "directory rpg roster";
		box.replaceChildren(heading, grid);
		const rows = document.createElement("div");
		rows.className = "rows";
		const details = document.createElement("section");
		details.setAttribute("aria-live", "polite");
		navigation(rows);
		if (!page.rows.length) {
			line(
				box,
				after
					? "No further characters."
					: archive
						? "No archived characters."
						: "No active characters.",
				"mode",
			);
			grid.remove();
		} else {
			grid.append(rows, details);
			const labels = document.createElement("div");
			labels.className = "columns";
			for (const text of ["Name", "Lv", "Class", "Status"]) {
				const col = document.createElement("span");
				col.textContent = text;
				labels.append(col);
			}
			rows.append(labels);
		}
		let focus: HTMLButtonElement | undefined;
		for (const item of page.rows) {
			const choose = () => {
				selected = item.id;
				for (const child of rows.querySelectorAll("button"))
					child.setAttribute("aria-pressed", String(child === el));
				details.replaceChildren();
				details.scrollTop = 0;
				overview(details, item);
				actions(item);
			};
			const el = button(item.name, () => {
				choose();
				ask({ type: "inspect", id: selected, select: !archive });
			});
			el.onfocus = choose;
			el.replaceChildren();
			for (const text of [
				item.name,
				String(item.level ?? "--"),
				item.class ?? "Unknown",
				item.state,
			]) {
				const col = document.createElement("span");
				col.textContent = text;
				el.append(col);
			}

			if (!focus || item.id === selected) focus = el;
			rows.append(el);
		}
		function actions(item?: CharacterRow) {
			keys.clear();
			ui.commands.replaceChildren();
			if (item) {
				const id = item.id;
				command("Enter", archive ? "Inspect" : "Select", () =>
					ask({ type: "inspect", id, select: !archive }),
				);
				if (!archive) {
					command("I", "Inspect", () =>
						ask({ type: "inspect", id, select: false }),
					);
				}
				if (!archive || item.state === "recoverable")
					command("M", "Manage", () => manage(item));
			}
			if (!archive && page.used < page.slots) {
				const begin = (custom: boolean) => {
					editor = creation(
						ui,
						box,
						ask,
						command,
						() => {
							keys.clear();
							ui.commands.replaceChildren();
						},
						(id) => {
							editor = undefined;
							if (id) {
								selected = id;
								saved = true;
							}
							load(false);
						},
						custom,
						hard,
					);
				};
				const q = command("Q", "Quick create", () => begin(false));
				const c = command("C", "Custom create", () => begin(true));
				if (!item) {
					const menu = line(box, "", "new-character", "div");
					navigation(menu);
					menu.append(q);
					line(
						menu,
						"Choose race and class, then edit a recommended build.",
						"mode",
					);
					menu.append(c);
					line(
						menu,
						"Choose your background, scores, training, traits and equipment.",
						"mode",
					);
				}
			}
			const toggle = command("A", archive ? "Active" : "Archives", () =>
				load(!archive),
			);
			const last = page.rows.at(-1);
			if (page.more && last) command("N", "Next", () => load(archive, last.id));
			if (after) command("F", "First", () => load(archive));
			command("R", "Refresh", () => load(archive, after));
			command("Esc", "Return to realms", back);
			return toggle;
		}
		if (focus) focus.focus();
		else {
			const toggle = actions();
			(box.querySelector("button") ?? toggle).focus();
		}
	}
	load(false);
	return {
		stop: watchPanes(box),
		key: (key: string) => {
			if (key === "Escape") {
				if (pending) back();
				else keys.get("esc")?.();
			} else if (
				key !== "Enter" &&
				!(document.activeElement instanceof HTMLInputElement)
			)
				keys.get(key.toLowerCase())?.();
		},
		receive: (value: unknown) => {
			const query = pending;
			if (
				!query ||
				!value ||
				typeof value !== "object" ||
				!("request" in value) ||
				value.request !== serial ||
				!("type" in value)
			)
				return false;
			pending = undefined;
			box.inert = false;
			ui.status.textContent = "";
			if (editor) return editor(query, value);
			if (
				value.type === "failed" &&
				current &&
				Object.keys(value).length === 3 &&
				"code" in value &&
				typeof value.code === "string" &&
				[
					"invalid",
					"unavailable",
					"incompatible",
					"rate_limited",
					"no_slot",
					"name_taken",
					"stale",
				].includes(value.code)
			) {
				ui.status.className =
					value.code === "rate_limited" ? "warning" : "offline";
				ui.status.textContent =
					value.code === "no_slot"
						? "No free slot."
						: value.code === "rate_limited"
							? "Wait a moment and retry."
							: "Request failed. Refresh the roster.";
				if (query.type === "play") {
					const item = current.rows.find((row) => row.id === selected);
					if (!item) return false;
					if (lastScene) play(lastScene, item);
					else
						detail("Gameplay unavailable", [
							"Return to the roster and reselect.",
						]);
				} else render(current);
				return true;
			}
			if (query.type === "list") {
				const page = decodeRoster(value, serial, archive, after);
				if (!page) return false;
				current = page;
				if (saved) {
					saved = false;
					ui.status.className = "online";
					ui.status.textContent = "Character saved.";
				}
				render(page);
				return true;
			}
			const item = current?.rows.find((row) => row.id === selected);
			if (!item) return false;
			if (
				query.type === "play" &&
				value.type === "playing" &&
				Object.keys(value).length === 3 &&
				"scene" in value &&
				validScene(value.scene)
			) {
				play(value.scene, item);
				return true;
			}
			if (
				query.type === "prepare" &&
				value.type === "prepared" &&
				Object.keys(value).length === 3 &&
				"token" in value &&
				typeof value.token === "string" &&
				/^[a-f0-9]{32}$/.test(value.token)
			) {
				const action = query.change;
				detail(
					action.charAt(0).toUpperCase() +
						action.slice(1) +
						" " +
						item.name +
						"?",
					[consequences[action]],
					value.token,
				);
				return true;
			}
			if (
				query.type === "confirm" &&
				value.type === "saved" &&
				Object.keys(value).length === 3 &&
				"id" in value &&
				value.id === selected
			) {
				saved = true;
				load(false);
				return true;
			}
			if (
				query.type === "inspect" &&
				value.type === "inspected" &&
				Object.keys(value).length === 4 &&
				"selected" in value &&
				value.selected === query.select &&
				"sheet" in value &&
				validSheet(value.sheet, item.id)
			) {
				if (query.select) {
					controlled = value.sheet;
					ask({ type: "play", id: item.id, revision: null, action: null });
				} else showSheet(value.sheet, item, false);
				return true;
			}
			return false;
		},
	};
}
