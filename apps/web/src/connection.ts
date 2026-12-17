import {
	type Client,
	LIMIT,
	type Ruleset,
	type Server,
	VERSION,
} from "./protocol.ts";
export function endpoint(host: string): string | undefined {
	if (!/^127(\.[0-9]{1,3}){3}:[1-9][0-9]{0,4}$/.test(host)) return;
	const raw = `ws://${host}/ws`;
	if (!URL.canParse(raw)) return;
	const url = new URL(raw);
	if (url.href === raw || host === `${url.hostname}:80`) return raw;
	return;
}
const rules: Record<Ruleset, true> = { normal_v1: true, hardcore_v1: true };
function label(value: unknown): value is string {
	return (
		typeof value === "string" &&
		/^[ -~]{1,48}$/.test(value) &&
		value.trim() === value
	);
}
export function parse(raw: unknown): Server {
	if (
		typeof raw === "string" &&
		raw.length <= LIMIT &&
		new TextEncoder().encode(raw).length <= LIMIT
	) {
		const data: unknown = JSON.parse(raw);
		if (
			data &&
			typeof data === "object" &&
			"type" in data &&
			"version" in data &&
			typeof data.version === "number" &&
			Number.isInteger(data.version) &&
			data.version >= 0 &&
			data.version <= 65535
		) {
			const version = data.version;
			if (data.type === "incompatible" && Object.keys(data).length === 2)
				return { type: data.type, version };
			if (
				data.type === "welcome" &&
				Object.keys(data).length === 5 &&
				"title" in data &&
				label(data.title) &&
				"realm" in data &&
				label(data.realm) &&
				"ruleset" in data &&
				typeof data.ruleset === "string" &&
				Object.hasOwn(rules, data.ruleset)
			) {
				return {
					type: data.type,
					version,
					title: data.title,
					realm: data.realm,
					ruleset: data.ruleset as Ruleset,
				};
			}
		}
	}
	throw new Error("Invalid server message");
}

export function connect(
	address: string,
	render: (state: string, details: string, active: boolean) => void,
) {
	const socket = new WebSocket(address);
	let ended = false;
	let connected = false;
	const timer = setTimeout(() => end("Connection timed out"), 6000);
	function end(status = "Disconnected", details = "") {
		if (ended) return;
		ended = true;
		clearTimeout(timer);
		socket.onopen = socket.onerror = socket.onclose = socket.onmessage = null;
		socket.close();
		render(status, details, false);
	}
	socket.onopen = () =>
		socket.send(
			JSON.stringify({ type: "hello", version: VERSION } satisfies Client),
		);
	socket.onerror = () =>
		end(connected ? "Connection lost" : "Server unavailable");
	socket.onclose = () =>
		end(connected ? "Connection lost" : "Server unavailable");
	socket.onmessage = (event) => {
		if (connected) return end("Unexpected message");
		let reply: Server;
		try {
			reply = parse(event.data);
		} catch {
			return end("Invalid server message");
		}
		if (reply.type === "incompatible" || reply.version !== VERSION)
			return end(
				"Incompatible protocol",
				`Server v${reply.version} / client v${VERSION}`,
			);
		connected = true;
		clearTimeout(timer);
		render(
			"Connected",
			`${reply.title}\n${reply.realm} / ${reply.ruleset}\nProtocol v${VERSION} compatible`,
			true,
		);
	};
	render("Connecting…", "", true);
	return () => end();
}
