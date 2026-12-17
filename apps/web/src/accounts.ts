import {
	type Register,
	RegisterPath,
	type Resend,
	ResendPath,
	type Verify,
	VerifyPath,
} from "./account-api.ts";

type Screen = "menu" | "register" | "verify" | "resend";
const labels = {
	register: "Create account",
	verify: "Verify email",
	resend: "Resend code",
};
const fieldErrors: Record<string, string> = {
	username:
		"Use 3–24 letters, digits or underscores. Start with a letter. Avoid reserved names, double or final underscores.",
	email: "Enter a valid email address.",
	password: "Use 15–128 characters without control characters.",
};
function error(response: Response): string {
	switch (response.status) {
		case 422:
			return (
				fieldErrors[response.headers.get("x-invalid-field") ?? ""] ??
				"Check your details."
			);
		case 409:
			return "Username or email unavailable. If registered, try Resend code.";
		case 401:
			return "Check your email, password and latest code. Codes expire after 30 minutes.";
		case 429:
			return "Too many attempts. Wait one minute and retry.";
		case 502:
			return "Delivery uncertain. Try Resend code.";
		default:
			return "Service unavailable. Check your connection and retry.";
	}
}

export function accounts(main: HTMLElement) {
	const title = import.meta.env.VITE_GAME_TITLE || "Adventurer’s Gate";
	document.title = title;
	const heading = document.createElement("h1");
	heading.textContent = title;
	const panel = document.createElement("div");
	const status = document.createElement("p");
	status.role = "status";
	main.className = "gate";
	main.replaceChildren(heading, panel, status);
	let active: AbortController | undefined;
	let address = "";
	function button(text: string, click: () => void) {
		const el = document.createElement("button");
		el.type = "button";
		el.textContent = text;
		el.onclick = click;
		return el;
	}
	function show(screen: Screen, message = "") {
		active?.abort();
		active = undefined;
		panel.replaceChildren();
		status.textContent = message;
		if (screen === "menu") {
			address = "";
			for (const key of ["register", "verify", "resend"] as const)
				panel.append(button(labels[key], () => show(key)));
			panel.append(
				button(
					"Check connection",
					() => void send("/api/v1/ready", undefined, "Service available"),
				),
			);
			panel.querySelector("button")?.focus();
			return;
		}
		const form = document.createElement("form");
		const sub = document.createElement("h2");
		sub.textContent = labels[screen];
		form.append(sub);
		function field(label: string, type: string, autocomplete: AutoFill) {
			const el = document.createElement("input");
			el.type = type;
			el.autocomplete = autocomplete;
			el.required = true;
			el.spellcheck = false;
			el.autocapitalize = "none";
			const wrap = document.createElement("label");
			wrap.append(label, el);
			form.append(wrap);
			return el;
		}
		const username =
			screen === "register" ? field("Username", "text", "username") : undefined;
		const email = field("Email", "text", "email");
		email.value = address;
		const password = field(
			screen === "register" ? "Password · 15–128 characters" : "Password",
			"password",
			screen === "register" ? "new-password" : "current-password",
		);
		const code =
			screen === "verify"
				? field("Email code", "password", "one-time-code")
				: undefined;
		const submit = document.createElement("button");
		submit.textContent = labels[screen];
		submit.type = "submit";
		form.append(
			submit,
			button("Back", () => show("menu")),
		);
		panel.append(form);
		(username ?? (address ? password : email)).focus();
		form.onsubmit = (event) => {
			event.preventDefault();
			address = email.value;
			const base = {
				email: address,
				password: password.value,
			} satisfies Resend;
			if (username)
				void send(
					RegisterPath,
					{ ...base, username: username.value } satisfies Register,
					"Check your inbox. Codes expire after 30 minutes.",
				);
			else if (code)
				void send(
					VerifyPath,
					{ ...base, code: code.value } satisfies Verify,
					"Email verified.",
				);
			else void send(ResendPath, base, "Use the newest code from your inbox.");
		};
	}
	async function send(
		path: string,
		body: Register | Verify | Resend | undefined,
		success: string,
	) {
		if (active) return;
		const controller = new AbortController();
		active = controller;
		status.textContent = "Connecting…";
		try {
			const response = await fetch(path, {
				method: body ? "POST" : "GET",
				redirect: "error",
				signal: AbortSignal.any([
					controller.signal,
					AbortSignal.timeout(18000),
				]),
				...(body
					? {
							headers: { "Content-Type": "application/json" },
							body: JSON.stringify(body),
						}
					: {}),
			});
			if (controller.signal.aborted) return;
			if (response.status === 204)
				show(body && path !== VerifyPath ? "verify" : "menu", success);
			else status.textContent = error(response);
		} catch {
			if (!controller.signal.aborted)
				status.textContent =
					"Connection interrupted. Check your inbox before retrying.";
		} finally {
			if (active === controller) active = undefined;
		}
	}
	show("menu");
	window.addEventListener("keydown", (event) => {
		if (event.key === "Escape") show("menu");
	});
	window.addEventListener("pagehide", () => show("menu"));
}
