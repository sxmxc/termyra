export function hint(key: string, label: string) {
	const item = document.createElement("span");
	const kbd = document.createElement("kbd");
	kbd.textContent = `[${key}]`;
	item.append(kbd, ` ${label}`);
	return item;
}

export function shell(main: HTMLElement) {
	const header = document.createElement("header");
	const brand = document.createElement("strong");
	const heading = document.createElement("h1");
	const context = document.createElement("span");
	const connection = document.createElement("span");
	const identity = document.createElement("span");
	identity.className = "identity";
	header.append(brand, heading, context, identity, connection);
	let available: boolean | undefined;
	function service(online: boolean) {
		available = online;
		connection.textContent = online ? "* Account online" : "Account offline";
		connection.className = online ? "online" : "offline";
	}
	function directory(username?: string | null) {
		if (username !== undefined)
			identity.textContent =
				username && /^[A-Za-z][A-Za-z0-9_]{2,23}$/.test(username)
					? `@${username}`
					: "";
		context.textContent = "/ Realms";
		if (available !== undefined) service(available);
	}
	function entered(name: string) {
		context.textContent = `/ ${name}`;
		connection.textContent = "* Realm online";
		connection.className = "online";
	}

	const panel = document.createElement("div");
	const status = document.createElement("p");
	status.role = "status";
	const commands = document.createElement("div");
	commands.className = "commands";
	const footer = document.createElement("footer");
	footer.append(status, commands);
	main.className = "gate";
	main.replaceChildren(header, panel, footer);
	function title(label: string, abbr?: string | null) {
		heading.textContent = label;
		document.title = label;
		if (abbr && /^[A-Z0-9]{1,6}$/.test(abbr)) {
			brand.textContent = `${abbr} /`;
			return;
		}
		brand.textContent = `${label
			.split(/ +/)
			.slice(0, 3)
			.map((word) => word[0])
			.join("")
			.toUpperCase()} /`;
	}
	function formCommands(target: EventTarget | null) {
		const checkbox =
			target instanceof HTMLInputElement && target.type === "checkbox";
		const secondary =
			target instanceof HTMLButtonElement && target.type !== "submit";
		commands.replaceChildren(
			hint("Tab", "Next"),
			hint("Shift+Tab", "Previous"),
			checkbox
				? hint("Space", "Toggle")
				: hint(
						"Enter",
						secondary
							? "Select"
							: target instanceof HTMLElement && target.closest(".rpg")
								? "Review"
								: "Submit",
					),
			hint("Esc", "Back"),
		);
	}
	panel.addEventListener("focusin", (event) => {
		if (event.target instanceof HTMLElement && event.target.closest("form"))
			formCommands(event.target);
	});
	function screen(name: string) {
		main.dataset.screen = name;
		if (name !== "account" && name !== "signed") identity.textContent = "";
		context.textContent =
			name === "menu"
				? ""
				: "/ " +
					(name === "signed"
						? "Realms"
						: name === "account"
							? "Account"
							: "Authentication");
		commands.replaceChildren();
		if (name === "signed") return;
		if (name === "menu" || name === "account")
			commands.append(hint("Up/Down", "Navigate"), hint("Enter", "Select"));
		else return formCommands(null);
		if (name !== "menu") commands.append(hint("Esc", "Back"));
	}
	return {
		title,
		panel,
		status,
		commands,
		screen,
		service,
		directory,
		entered,
	};
}
