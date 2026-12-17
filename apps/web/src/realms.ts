import { button as action, navigation } from "./controls.ts";
import {
	ENTRY_VERSION,
	type Entry,
	LIMIT,
	type RealmInfo,
} from "./protocol.ts";
import { roster } from "./roster.ts";
import { hint, type shell } from "./shell.ts";

function secureEndpoint(value: unknown) {
	if (typeof value !== "string" || value.length > 240 || !URL.canParse(value))
		return false;
	const url = new URL(value);
	return (
		url.protocol === "wss:" &&
		!url.username &&
		!url.password &&
		!url.search &&
		!url.hash
	);
}

function validStatus(d: unknown, available: boolean) {
	return (
		!!d &&
		typeof d === "object" &&
		Object.keys(d).length === 3 &&
		"status" in d &&
		typeof d.status === "string" &&
		[
			"online",
			"offline",
			"full",
			"starting",
			"provisioning",
			"disabled",
			"draining",
			"maintenance",
			"stale",
		].includes(d.status) &&
		(d.status === "online") === available &&
		"capacity" in d &&
		typeof d.capacity === "number" &&
		Number.isInteger(d.capacity) &&
		d.capacity >= 1 &&
		d.capacity <= 65535 &&
		"players" in d &&
		(d.players === null ||
			(typeof d.players === "number" &&
				Number.isInteger(d.players) &&
				d.players >= 0 &&
				d.players <= d.capacity))
	);
}
function valid(value: unknown): value is RealmInfo {
	if (
		typeof value !== "object" ||
		value === null ||
		Object.keys(value).length !== ("details" in value ? 6 : 5)
	)
		return false;
	return (
		"id" in value &&
		typeof value.id === "string" &&
		/^[a-z0-9-]{1,48}$/.test(value.id) &&
		"endpoint" in value &&
		secureEndpoint(value.endpoint) &&
		"ruleset" in value &&
		(value.ruleset === "normal_v1" || value.ruleset === "hardcore_v1") &&
		"name" in value &&
		typeof value.name === "string" &&
		/^[ -~]{1,48}$/.test(value.name) &&
		"available" in value &&
		typeof value.available === "boolean" &&
		(!("details" in value) || validStatus(value.details, value.available))
	);
}

export function realms(
	ui: ReturnType<typeof shell>,
	expired: () => void,
	account: () => void,
) {
	const { commands, panel, status } = ui;
	const box = document.createElement("div");
	panel.append(box);
	let request: AbortController | undefined;
	let socket: WebSocket | undefined;
	let timer: number | undefined;
	let characters: ReturnType<typeof roster> | undefined;
	let entries: RealmInfo[] = [];
	function stop() {
		characters?.stop();
		box.inert = false;
		characters = undefined;
		request?.abort();
		request = undefined;
		window.clearTimeout(timer);
		if (socket) {
			socket.onopen = socket.onclose = socket.onerror = socket.onmessage = null;
			socket.close();
			socket = undefined;
		}
	}
	let selected = "";
	function list(
		message = "",
		focus = entries.findIndex((e) => e.id === selected),
	) {
		stop();
		ui.directory();
		status.className = "offline";
		status.textContent = message;
		const title = document.createElement("h2");
		title.textContent = "Choose a realm";
		const grid = document.createElement("div");
		grid.className = "directory";
		const rows = document.createElement("div");
		rows.className = "rows";
		navigation(rows);
		const detail = document.createElement("section");
		detail.setAttribute("aria-live", "polite");
		const join = action(
			"Join realm",
			() => {
				const i = entries.findIndex((e) => e.id === selected);
				const entry = entries[i];
				if (entry?.available) void enter(entry, i);
			},
			"join",
		);
		const columns = document.createElement("div");
		columns.className = "columns";
		for (const text of ["Realm", "Ruleset", "State"]) {
			const label = document.createElement("span");
			label.textContent = text;
			columns.append(label);
		}
		if (entries.length) rows.append(columns);
		const buttons = entries.map((entry) => {
			const row = action(entry.name, () => select());
			const availability = document.createElement("span");
			const state = entry.details?.status ?? "offline";
			availability.textContent = entry.available
				? "Available"
				: state[0]?.toUpperCase() + state.slice(1);
			availability.className = entry.available ? "online" : "offline";
			const name = document.createElement("span");
			name.textContent = entry.name;
			const mode = document.createElement("span");
			mode.textContent =
				entry.ruleset === "hardcore_v1" ? "Hardcore" : "Normal";
			row.replaceChildren(name, mode, availability);
			function select() {
				selected = entry.id;
				for (const child of rows.querySelectorAll("button"))
					child.setAttribute("aria-pressed", String(child === row));
				const hard = entry.ruleset === "hardcore_v1";
				const rule = document.createElement("h3");
				rule.textContent = hard ? "Hardcore rules" : "Normal rules";
				const description = document.createElement("p");
				description.textContent = hard
					? "Death is permanent. Fallen characters are archived in the memorial."
					: "Characters can recover after death.";
				description.className = hard ? "warning" : "";
				const label = document.createElement("h3");
				label.textContent = entry.name;
				rule.className = "mode";
				detail.replaceChildren(label, rule, description);
				if (
					entry.details &&
					entry.details.players !== null &&
					["online", "draining", "full"].includes(state)
				) {
					const population = document.createElement("p");
					population.textContent = `${entry.details.players}/${entry.details.capacity} players`;
					detail.append(population);
				}
				if (!entry.available) {
					const offline = document.createElement("p");
					offline.textContent = `${availability.textContent}. Refresh to check again.`;
					offline.className = "offline";
					detail.append(offline);
				}
				join.disabled = !entry.available;
			}
			row.onfocus = select;
			row.setAttribute("aria-description", mode.textContent);
			row.setAttribute(
				"aria-label",
				`${entry.name} · ${availability.textContent}`,
			);
			row.onkeydown = (e) => {
				if (e.key === "Enter" && !e.altKey && !e.metaKey && !e.ctrlKey) {
					e.preventDefault();
					join.click();
				}
			};
			rows.append(row);
			return row;
		});
		commands.replaceChildren();
		if (entries.length) {
			join.replaceChildren(hint("Enter", "Join"));
			commands.append(hint("↑/↓", "Select"), join);
		}
		const refreshButton = action("Refresh realms", () => void refresh());
		refreshButton.replaceChildren(hint("R", "Refresh"));
		const manage = action("Account", account);
		manage.replaceChildren(hint("A/Esc", "Account"));
		commands.append(refreshButton, manage);
		grid.append(rows, detail);
		box.replaceChildren(title, grid);
		(buttons[focus] ?? buttons[0] ?? refreshButton).focus();
	}
	async function refresh() {
		stop();
		const controller = new AbortController();
		request = controller;
		box.replaceChildren();
		commands.replaceChildren(action("Cancel", () => list()));
		ui.directory();
		status.className = "";
		status.textContent = "Finding realms…";
		try {
			const found: RealmInfo[] = [];
			const seen = new Set<string>();
			const signal = AbortSignal.any([
				controller.signal,
				AbortSignal.timeout(10000),
			]);
			for (;;) {
				const response = await fetch("/api/v1/realms", {
					headers: {
						"X-Directory-Version": "2",
						"X-After-Realm": found.at(-1)?.id ?? "",
					},
					redirect: "error",
					signal,
				});
				if (controller.signal.aborted) return;
				ui.service(response.status < 500);
				if (response.status === 401) return expired();
				if (
					response.status !== 200 ||
					Number(response.headers.get("content-length") ?? Infinity) > LIMIT
				)
					throw new Error();
				const data: unknown = await response.json();
				if (controller.signal.aborted) return;
				if (
					!Array.isArray(data) ||
					found.length + data.length > 4096 ||
					data.length > 9 ||
					!data.every(valid) ||
					data.some((r) => seen.has(r.id) || !seen.add(r.id))
				)
					throw new Error();
				ui.service(true);
				ui.directory(response.headers.get("x-account-username"));
				found.push(...data);
				if (response.headers.get("x-more-realms") !== "1") break;
				if (!data.length) throw new Error();
			}
			entries = found.sort((a, b) =>
				a.name < b.name ? -1 : a.name > b.name ? 1 : 0,
			);
			list(
				entries.length ? "" : "No realms registered. Refresh to check again.",
			);
		} catch {
			if (!controller.signal.aborted) {
				ui.service(false);
				entries = [];
				list("Directory unavailable. Retry with Refresh realms.");
			}
		}
	}
	async function enter(entry: RealmInfo, index: number) {
		stop();
		const controller = new AbortController();
		request = controller;
		commands.replaceChildren(hint("Esc", "Cancel"));
		box.replaceChildren(action("Cancel", () => list("", index)));
		box.querySelector("button")?.focus();
		status.className = "";
		status.textContent = `Connecting to ${entry.name}…`;
		const fail = () => list("Connection lost. Select a realm to retry.", index);
		timer = window.setTimeout(fail, 10000);
		try {
			const response = await fetch(`/api/v1/realms/${entry.id}/ticket`, {
				method: "POST",
				headers: { "X-Account-Request": "1" },
				redirect: "error",
				signal: controller.signal,
			});
			if (controller.signal.aborted) return;
			ui.service(response.status < 500);
			if (response.status === 401) return expired();
			if (
				response.status !== 200 ||
				response.headers.get("content-length") !== "32"
			)
				return list(
					response.status === 429
						? "Too many attempts. Wait one minute."
						: "Realm unavailable. Refresh and retry.",
					index,
				);
			const ticket = await response.text();
			if (controller.signal.aborted) return;
			if (!/^[a-f0-9]{32}$/.test(ticket)) throw new Error();
			const ws = new WebSocket(entry.endpoint);
			socket = ws;
			let connected = false;
			ws.onopen = () => {
				ws.send(
					JSON.stringify({ version: ENTRY_VERSION, ticket } satisfies Entry),
				);
				ws.onopen = null;
			};
			ws.onerror = fail;
			ws.onclose = fail;
			ws.onmessage = (event) => {
				if (
					typeof event.data !== "string" ||
					new TextEncoder().encode(event.data).length > LIMIT
				)
					return fail();
				try {
					const reply: unknown = JSON.parse(event.data);
					if (!reply || typeof reply !== "object" || !("type" in reply))
						return fail();
					if (reply.type === "rejected")
						return connected
							? expired()
							: list("Entry rejected or expired. Select again.", index);
					if (characters) {
						window.clearTimeout(timer);
						if (!characters.receive(reply)) fail();
						return;
					}
					if (
						connected ||
						reply.type !== "entered" ||
						Object.keys(reply).length !== 3 ||
						!("realm" in reply) ||
						reply.realm !== entry.id ||
						!("ruleset" in reply) ||
						reply.ruleset !== entry.ruleset
					)
						return fail();
					connected = true;
					ui.entered(entry.name);
					window.clearTimeout(timer);
					characters = roster(
						ui,
						box,
						(query) => {
							timer = window.setTimeout(fail, 10000);
							ws.send(JSON.stringify(query));
						},
						() => void refresh(),
						entry.ruleset === "hardcore_v1",
					);
				} catch {
					fail();
				}
			};
		} catch {
			if (!controller.signal.aborted) fail();
		}
	}
	function key(event: KeyboardEvent) {
		if (
			event.altKey ||
			event.ctrlKey ||
			event.metaKey ||
			event.isComposing ||
			event.repeat
		)
			return;
		if (event.key === "Escape") {
			if (characters) characters.key(event.key);
			else if (socket || request) list();
			else account();
		} else if (characters) {
			characters.key(event.key);
		} else if (
			!socket &&
			!request &&
			event.target instanceof Node &&
			panel.parentElement?.contains(event.target)
		) {
			if (event.key.toLowerCase() === "r") void refresh();
			if (event.key.toLowerCase() === "a") account();
		}
	}
	window.addEventListener("keydown", key);
	void refresh();
	return () => {
		window.removeEventListener("keydown", key);
		stop();
	};
}
