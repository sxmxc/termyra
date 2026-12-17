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
import { button, navigation } from "./controls.ts";
import { realms } from "./realms.ts";
import { shell } from "./shell.ts";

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
	const ui = shell(main);
	const { panel, status } = ui;
	ui.title("Adventurer's Gate");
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
				ui.title(label, response.headers.get("x-game-abbr"));
			}
		})
		.catch(() => {
			/* Keep the default during account outages. */
		});
	let active: AbortController | undefined;
	let address = "";
	let signed = false;
	let dispose: (() => void) | undefined;
	let back = () => show("menu");
	function account() {
		dispose?.();
		dispose = undefined;
		status.textContent = "";
		const title = document.createElement("h2");
		title.textContent = "Account";
		panel.replaceChildren(
			title,
			button("Return to realms", () => show("signed")),
			button("Log out", () => void session("POST")),
			button("Log out everywhere", () => void session("DELETE")),
		);
		ui.screen("account");
		panel.querySelector("button")?.focus();
		back = () => show("signed");
	}
	navigation(panel);
	function show(screen: Screen, message = "") {
		dispose?.();
		dispose = undefined;
		active?.abort();
		active = undefined;
		panel.replaceChildren();
		status.textContent = message;
		status.className = message.startsWith("Session ended")
			? "offline"
			: message.startsWith("Check your inbox") ||
					message.startsWith("If eligible")
				? ""
				: "online";
		signed = screen === "signed";
		ui.screen(screen);
		const parent =
			screen === "verify" || screen === "forgot"
				? "login"
				: screen === "reset"
					? "forgot"
					: screen === "resend"
						? "verify"
						: "menu";
		back = () => show(parent);
		if (screen === "signed") {
			dispose = realms(
				ui,
				() => show("menu", "Session ended. Log in again."),
				account,
			);
			return;
		}
		if (screen === "menu") {
			address = "";
			const heading = document.createElement("h2");
			heading.textContent = "Main menu";
			panel.append(
				heading,
				button(labels.login, () => show("login"), "login"),
				button(labels.register, () => show("register"), "register"),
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
		email.addEventListener("input", () => {
			address = email.value;
		});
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
		submit.className = "primary";
		const actions = document.createElement("div");
		actions.className = "actions";
		actions.append(
			submit,
			button("Back", () => back()),
		);
		form.append(actions);
		if (["login", "forgot", "register", "verify"].includes(screen)) {
			const links = document.createElement("div");
			links.className = "actions links";
			if (screen === "login")
				links.append(
					button("Forgot password", () => show("forgot")),
					button("Verify email", () => show("verify")),
				);
			else if (screen === "forgot")
				links.append(button("Reset password", () => show("reset")));
			else links.append(button("Resend code", () => show("resend")));
			form.append(links);
		}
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
		body: Forgot | Reset | Login | Register | Verify | Resend,
		success: string,
		remember = false,
	) {
		if (active) return;
		const controller = new AbortController();
		active = controller;
		status.className = "";
		status.textContent = "Connecting…";
		const submit = panel.querySelector<HTMLButtonElement>(
			'button[type="submit"]',
		);
		if (submit) submit.disabled = true;
		try {
			const response = await fetch(path, {
				method: "POST",
				redirect: "error",
				signal: AbortSignal.any([
					controller.signal,
					AbortSignal.timeout(18000),
				]),
				headers: {
					"Content-Type": "application/json",
					...(remember ? { "X-Remember": "1" } : {}),
				},
				body: JSON.stringify(body),
			});
			if (controller.signal.aborted) return;
			status.className = "offline";
			ui.service(response.status < 500);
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
				show(path !== VerifyPath ? "verify" : "menu", success);
			else status.textContent = error(response);
		} catch {
			if (!controller.signal.aborted) {
				status.className = "offline";
				ui.service(false);
				status.textContent =
					path === LoginPath
						? "Connection interrupted. Retry login."
						: "Connection interrupted. Check your inbox before retrying.";
			}
		} finally {
			if (active === controller) active = undefined;
			if (submit) submit.disabled = false;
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
			if (
				!controller.signal.aborted &&
				method === "GET" &&
				response.status === 401
			) {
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
			status.className = "offline";
			ui.service(response.status < 500);
			if (response.status === 204) {
				if (method === "GET") show("signed");
				else show("menu", "Signed out.");
			} else if (response.status === 401) {
				show("menu", initial ? "" : "Session ended. Log in again.");
				ui.service(true);
			} else throw new Error();
		} catch {
			if (!controller.signal.aborted) {
				status.className = "offline";
				ui.service(false);
				status.textContent =
					"Service unavailable. Check your connection and retry.";
			}
		} finally {
			if (active === controller) active = undefined;
		}
	}
	show("menu");
	void session("GET", true);
	window.addEventListener("keydown", (event) => {
		if (
			event.ctrlKey ||
			event.metaKey ||
			event.altKey ||
			event.isComposing ||
			event.repeat
		)
			return;
		if (
			main.dataset.screen === "menu" &&
			event.target instanceof HTMLButtonElement
		) {
			const key = event.key.toLowerCase();
			if (key === "l" || key === "c") {
				event.preventDefault();
				show(key === "l" ? "login" : "register");
			}
		}
		if (
			(!signed || main.dataset.screen === "account") &&
			event.key === "Escape"
		)
			back();
	});
	window.addEventListener("pagehide", () => show("menu"));
	window.addEventListener("pageshow", (event) => {
		if (event.persisted) void session("GET", true);
	});
}
