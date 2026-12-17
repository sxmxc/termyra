import {
	ENTRY_VERSION,
	type Entry,
	LIMIT,
	type RealmInfo,
} from "./protocol.ts";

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

function valid(value: unknown): value is RealmInfo {
	if (
		typeof value !== "object" ||
		value === null ||
		Object.keys(value).length !== 5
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
		typeof value.available === "boolean"
	);
}

export function realms(
	panel: HTMLElement,
	status: HTMLElement,
	expired: () => void,
) {
	const box = document.createElement("div");
	panel.append(box);
	let request: AbortController | undefined;
	let socket: WebSocket | undefined;
	let timer: number | undefined;
	let entries: RealmInfo[] = [];
	function stop() {
		request?.abort();
		request = undefined;
		window.clearTimeout(timer);
		if (socket) {
			socket.onopen = socket.onclose = socket.onerror = socket.onmessage = null;
			socket.close();
			socket = undefined;
		}
	}
	function action(label: string, click: () => void) {
		const element = document.createElement("button");
		element.type = "button";
		element.textContent = label;
		element.onclick = click;
		return element;
	}
	function list(message = "", focus = 0) {
		stop();
		status.textContent = message;
		box.replaceChildren();
		entries.forEach((entry, index) => {
			const button = action(
				`${entry.name} · ${entry.available ? "Available" : "Offline"}`,
				() => void enter(entry, index),
			);
			button.disabled = !entry.available;
			const text = document.createElement("small");
			text.textContent =
				entry.ruleset === "hardcore_v1"
					? "Hardcore · Death is permanent."
					: "Normal · Recover after death.";
			button.append(text);
			box.append(button);
		});
		box.append(action("Refresh realms", () => void refresh()));
		const buttons = box.querySelectorAll("button");
		const selected = buttons[focus];
		if (selected && !selected.disabled) selected.focus();
		else box.querySelector<HTMLButtonElement>("button:enabled")?.focus();
	}
	async function refresh() {
		stop();
		const controller = new AbortController();
		request = controller;
		status.textContent = "Finding realms…";
		try {
			const response = await fetch("/api/v1/realms", {
				redirect: "error",
				signal: AbortSignal.any([controller.signal, AbortSignal.timeout(6000)]),
			});
			if (controller.signal.aborted) return;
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
				!data.length ||
				data.length > 9 ||
				!data.every(valid) ||
				new Set(data.map((r) => r.id)).size !== data.length
			)
				throw new Error();
			entries = data;
			list();
		} catch {
			if (!controller.signal.aborted) {
				entries = [];
				list("Directory unavailable. Retry with Refresh realms.");
			}
		}
	}
	async function enter(entry: RealmInfo, index: number) {
		stop();
		const controller = new AbortController();
		request = controller;
		box.replaceChildren(action("Cancel", () => list("", index)));
		box.querySelector("button")?.focus();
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
					window.clearTimeout(timer);
					const heading = document.createElement("h2");
					heading.textContent = `Connected to ${entry.name}`;
					box.replaceChildren(
						heading,
						action("Return to realms", () => void refresh()),
					);
					box.querySelector("button")?.focus();
					status.textContent = "";
				} catch {
					fail();
				}
			};
		} catch {
			if (!controller.signal.aborted) fail();
		}
	}
	function key(event: KeyboardEvent) {
		if (event.key === "Escape" && (socket || request)) list();
	}
	window.addEventListener("keydown", key);
	void refresh();
	return () => {
		window.removeEventListener("keydown", key);
		stop();
	};
}
