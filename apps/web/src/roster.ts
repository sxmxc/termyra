import { button, navigation } from "./controls.ts";
import {
	type CharacterRequest,
	type CharacterRow,
	ENTRY_VERSION,
	type RosterPage,
} from "./protocol.ts";
import { hint, type shell } from "./shell.ts";

function label(value: unknown) {
	return (
		value === null ||
		(typeof value === "string" &&
			value.trim() === value &&
			value.length > 0 &&
			new TextEncoder().encode(value).length <= 200 &&
			!/\p{Cc}/u.test(value))
	);
}
function row(r: unknown, archive: boolean): r is CharacterRow {
	return (
		!!r &&
		typeof r === "object" &&
		Object.keys(r).length === 6 &&
		"name" in r &&
		typeof r.name === "string" &&
		/^[ -~]{3,24}$/.test(r.name) &&
		r.name.trim() === r.name &&
		"race" in r &&
		label(r.race) &&
		"class" in r &&
		label(r.class) &&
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

export function roster(
	ui: ReturnType<typeof shell>,
	box: HTMLElement,
	send: (query: CharacterRequest) => void,
	back: () => void,
) {
	let serial = 0,
		archive = false,
		after = "",
		pending = false,
		selected = "";
	const keys = new Map<string, () => void>();
	function load(history: boolean, cursor = "") {
		if (pending) return;
		pending = true;
		archive = history;
		after = cursor;
		ui.status.textContent = "Loading characters…";
		keys.clear();
		send({
			version: ENTRY_VERSION,
			request: ++serial,
			command: { type: "list", archive, after },
		});
	}
	function render(page: RosterPage) {
		const heading = document.createElement("h2");
		heading.textContent = `${archive ? "Archives" : "Characters"}   ${page.used}/${page.slots} active`;
		const grid = document.createElement("div");
		grid.className = "directory";
		box.replaceChildren(heading, grid);
		const rows = document.createElement("div");
		rows.className = "rows";
		const details = document.createElement("section");
		details.setAttribute("aria-live", "polite");
		navigation(rows);
		if (!page.rows.length) {
			grid.textContent = after
				? "No further characters."
				: archive
					? "No archived characters."
					: "No active characters.";
		} else {
			grid.append(rows, details);
			const labels = document.createElement("div");
			labels.className = "columns";
			for (const text of ["Name", "Class", "Level"]) {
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
				const title = document.createElement("h3");
				title.textContent = item.name;
				const info = document.createElement("p");
				info.textContent = `${item.race ?? "Race unavailable"} · ${item.class ?? "Class unavailable"}`;
				const state = document.createElement("p");
				state.textContent = `Level ${item.level ?? "unavailable"} · ${item.state}`;
				details.replaceChildren(title, info, state);
			};
			const el = button(item.name, choose);
			el.onfocus = choose;
			el.replaceChildren();
			for (const text of [
				item.name,
				item.class ?? "Unknown",
				String(item.level ?? "--"),
			]) {
				const col = document.createElement("span");
				col.textContent = text;
				el.append(col);
			}

			if (!focus || item.id === selected) focus = el;
			rows.append(el);
		}
		ui.commands.replaceChildren();
		function command(key: string, name: string, action: () => void) {
			keys.set(key.toLowerCase(), action);
			const el = button(name, action);
			el.replaceChildren(hint(key, name));
			ui.commands.append(el);
			return el;
		}
		const toggle = command("A", archive ? "Active" : "Archives", () =>
			load(!archive),
		);
		const last = page.rows.at(-1);
		if (page.more && last) command("N", "Next", () => load(archive, last.id));
		if (after) command("F", "First", () => load(archive));
		command("R", "Refresh", () => load(archive, after));
		command("Esc", "Return to realms", back);
		(focus ?? toggle).focus();
	}
	load(false);
	return {
		key: (key: string) => keys.get(key.toLowerCase())?.(),
		receive: (value: unknown) => {
			const page = decodeRoster(value, serial, archive, after);
			if (!pending || !page) return false;
			pending = false;
			ui.status.textContent = "";
			render(page);
			return true;
		},
	};
}
