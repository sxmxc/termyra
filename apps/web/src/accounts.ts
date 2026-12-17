import {
	type Forgot,
	ForgotPath,
	type Login,
	LoginPath,
	type Register,
	RegisterPath,
	type Resend,
	ResendPath,
	type Reset,
	ResetPath,
	type Verify,
	VerifyPath,
} from "./account-api.ts";
import { realms } from "./realms.ts";

type Screen =
	| "forgot"
	| "reset"
	| "login"
	| "signed"
	| "menu"
	| "register"
	| "verify"
	| "resend";
const labels = {
	forgot: "Forgot password",
	reset: "Reset password",
	login: "Log in",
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
		case 202:
			return "Delivery uncertain. Try Resend code.";
		default:
			return "Service unavailable. Check your connection and retry.";
	}
}

export function accounts(main: HTMLElement) {
	const title = "Adventurer's Gate";
	document.title = title;
	const heading = document.createElement("h1");
	heading.textContent = title;
	void fetch("/api/v1/title", {
		redirect: "error",
		signal: AbortSignal.timeout(5000),
	})
		.then(async (response) => {
			if (
				!response.ok ||
				Number(response.headers.get("content-length") ?? Infinity) > 48
			)
				return;
			const label = await response.text();
			if (/^[ -~]{1,48}$/.test(label) && label.trim() === label) {
				heading.textContent = label;
				document.title = label;
			}
		})
		.catch(() => {
			/* Keep the default during account outages. */
		});
	const panel = document.createElement("div");
	const status = document.createElement("p");
	status.role = "status";
	main.className = "gate";
	main.replaceChildren(heading, panel, status);
	let active: AbortController | undefined;
	let address = "";
	let signed = false;
	let dispose: (() => void) | undefined;
	function button(text: string, click: () => void) {
		const el = document.createElement("button");
		el.type = "button";
		el.textContent = text;
		el.onclick = click;
		return el;
	}
	function show(screen: Screen, message = "") {
		dispose?.();
		dispose = undefined;
		active?.abort();
		active = undefined;
		panel.replaceChildren();
		status.textContent = message;
		signed = screen === "signed";
		if (screen === "signed") {
			const heading = document.createElement("h2");
			heading.textContent = "Signed in";
			panel.append(heading);
			dispose = realms(panel, status, () =>
				show("menu", "Session ended. Log in again."),
			);
			panel.append(
				button("Check session", () => void session("GET")),
				button("Log out", () => void session("POST")),
				button("Log out everywhere", () => void session("DELETE")),
			);
			panel.querySelector("button")?.focus();
			return;
		}
		if (screen === "menu") {
			address = "";
			for (const key of [
				"login",
				"register",
				"verify",
				"resend",
				"forgot",
				"reset",
			] as const)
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
		const email = field(
			screen === "login" ? "Username or email" : "Email",
			"text",
			screen === "login" ? "username" : "email",
		);
		email.value = address;
		const password =
			screen === "forgot"
				? undefined
				: field(
						screen === "reset"
							? "New password · 15–128 characters"
							: screen === "register"
								? "Password · 15–128 characters"
								: "Password",
						"password",
						screen === "reset" || screen === "register"
							? "new-password"
							: "current-password",
					);
		const code =
			screen === "verify" || screen === "reset"
				? field("Email code", "password", "one-time-code")
				: undefined;
		const remember = document.createElement("input");
		remember.type = "checkbox";
		if (screen === "login") {
			const wrap = document.createElement("label");
			wrap.append(remember, " Remember me for up to 30 days");
			form.append(wrap);
		}
		const submit = document.createElement("button");
		submit.textContent = labels[screen];
		submit.type = "submit";
		form.append(
			submit,
			button("Back", () => show("menu")),
		);
		panel.append(form);
		(username ?? (address && password ? password : email)).focus();
		form.onsubmit = (event) => {
			event.preventDefault();
			address = email.value;
			if (!password) {
				void send(
					ForgotPath,
					{ email: address } satisfies Forgot,
					"If eligible, check your inbox. Code valid for 15 minutes.",
				);
				return;
			}
			const base = {
				email: address,
				password: password.value,
			} satisfies Resend;
			if (screen === "login")
				void send(
					LoginPath,
					{ identifier: address, password: password.value },
					"",
					remember.checked,
				);
			else if (username)
				void send(
					RegisterPath,
					{ ...base, username: username.value } satisfies Register,
					"Check your inbox. Codes expire after 30 minutes.",
				);
			else if (code && screen === "reset")
				void send(
					ResetPath,
					{ ...base, code: code.value } satisfies Reset,
					"Password changed. Log in again.",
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
		body: Forgot | Reset | Login | Register | Verify | Resend | undefined,
		success: string,
		remember = false,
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
							headers: {
								"Content-Type": "application/json",
								...(remember ? { "X-Remember": "1" } : {}),
							},
							body: JSON.stringify(body),
						}
					: {}),
			});
			if (controller.signal.aborted) return;
			if (path === ForgotPath && response.status === 204) {
				show("reset", success);
				return;
			}
			if (path === ResetPath) {
				if (response.status === 204) {
					show("menu", success);
					return;
				}
				if (response.status === 401) {
					status.textContent = "Check your email and latest reset code.";
					return;
				}
			}
			if (path === LoginPath && response.status === 204) show("signed");
			else if (path === LoginPath && response.status === 401)
				status.textContent = "Check your username or email and password.";
			else if (path === LoginPath && response.status === 403)
				status.textContent = "Verify your email before logging in.";
			else if (response.status === 204)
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
	async function session(method: "GET" | "POST" | "DELETE", initial = false) {
		if (active) return;
		const controller = new AbortController();
		active = controller;
		status.textContent = "Checking session…";
		try {
			const path =
				method === "GET"
					? "/api/v1/account"
					: method === "POST"
						? "/api/v1/auth/logout"
						: "/api/v1/account/sessions";
			let response = await fetch(path, {
				method,
				redirect: "error",
				headers: { "X-Account-Request": "1" },
				signal: AbortSignal.any([controller.signal, AbortSignal.timeout(6000)]),
			});
			if (method === "GET" && response.status === 401) {
				response = await fetch("/api/v1/auth/refresh", {
					method: "POST",
					redirect: "error",
					headers: { "X-Account-Request": "1" },
					signal: AbortSignal.any([
						controller.signal,
						AbortSignal.timeout(6000),
					]),
				});
			}
			if (controller.signal.aborted) return;
			if (response.status === 204) {
				if (method === "GET") show("signed", initial ? "" : "Session active.");
				else show("menu", "Signed out.");
			} else if (response.status === 401)
				show("menu", initial ? "" : "Session ended. Log in again.");
			else throw new Error();
		} catch {
			if (!controller.signal.aborted)
				status.textContent = "Could not confirm session. Retry.";
		} finally {
			if (active === controller) active = undefined;
		}
	}
	show("menu");
	void session("GET", true);
	window.addEventListener("keydown", (event) => {
		if (!signed && event.key === "Escape") show("menu");
	});
	window.addEventListener("pagehide", () => show("menu"));
	window.addEventListener("pageshow", (event) => {
		if (event.persisted) void session("GET", true);
	});
}
