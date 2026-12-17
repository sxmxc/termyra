import { button, navigation } from "./controls.ts";
import { creation } from "./creation.ts";
import {
	type CharacterCommand,
	type CharacterRequest,
	type CharacterRow,
	ENTRY_VERSION,
	type Lifecycle,
	type RosterPage,
	type Sheet,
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

export function validSheet(v: unknown, id: string): v is Sheet {
	const count = (x: unknown) =>
		typeof x === "number" && Number.isInteger(x) && x >= 0 && x <= 4294967295;
	return (
		!!v &&
		typeof v === "object" &&
		Object.keys(v).length === 5 &&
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
) {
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
		ui.status.textContent = query.type === "confirm" ? "Saving…" : "Loading…";
		box.inert = true;
		ui.commands.replaceChildren();
		keys.clear();
		send({ version: ENTRY_VERSION, request: ++serial, command: query });
	}
	function load(history: boolean, cursor = "") {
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
		const confirm = token
			? command("Enter", "Confirm", () => ask({ type: "confirm", token }))
			: undefined;
		const cancel = command("Esc", "Back", () => load(archive, after));
		(confirm ?? cancel).focus();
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
		function actions(item?: CharacterRow) {
			keys.clear();
			ui.commands.replaceChildren();
			if (item) {
				const id = item.id;
				const prepare = (change: Lifecycle) =>
					ask({ type: "prepare", change, id });
				command("Enter", archive ? "Inspect" : "Select", () =>
					ask({ type: "inspect", id, select: !archive }),
				);
				if (!archive) {
					command("I", "Inspect", () =>
						ask({ type: "inspect", id, select: false }),
					);
					command("D", "Delete", () => prepare("delete"));
					command("T", "Retire", () => prepare("retire"));
				} else if (item.state === "recoverable")
					command("U", "Restore", () => prepare("restore"));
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
							if (id) selected = id;
							load(false);
						},
						custom,
					);
				};
				command("Q", "Quick create", () => begin(false));
				command("C", "Custom create", () => begin(true));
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
		else actions().focus();
	}
	load(false);
	return {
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
				ui.status.textContent =
					value.code === "no_slot"
						? "No free slot."
						: value.code === "rate_limited"
							? "Wait a moment and retry."
							: "Request failed. Refresh the roster.";
				render(current);
				return true;
			}
			if (query.type === "list") {
				const page = decodeRoster(value, serial, archive, after);
				if (!page) return false;
				current = page;
				render(page);
				return true;
			}
			const item = current?.rows.find((row) => row.id === selected);
			if (!item) return false;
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
				const sheet = value.sheet;
				detail((query.select ? "Selected · " : "Inspection · ") + item.name, [
					[
						sheet.pronouns,
						item.race,
						item.class,
						`Level ${item.level ?? "unknown"}`,
					]
						.filter(Boolean)
						.join(" · "),
					sheet.attributes
						.map(
							(n, i) => `${["STR", "DEX", "CON", "INT", "WIS", "CHA"][i]} ${n}`,
						)
						.join(" · "),
					`${sheet.trained} trained skills · ${sheet.items} items`,
				]);
				return true;
			}
			return false;
		},
	};
}
