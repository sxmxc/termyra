export function button(text: string, click: () => void, kind = "") {
	const el = document.createElement("button");
	el.type = "button";
	el.className = kind;
	el.textContent = text;
	el.setAttribute("aria-label", text);
	el.onclick = click;
	return el;
}

export function navigation(group: HTMLElement) {
	group.addEventListener("keydown", (event) => {
		if (
			event.altKey ||
			event.ctrlKey ||
			event.metaKey ||
			event.shiftKey ||
			!(event.target instanceof HTMLButtonElement)
		)
			return;
		const buttons = Array.from(
			group.querySelectorAll<HTMLButtonElement>("button:enabled"),
		);
		const index = buttons.indexOf(event.target);
		const last = buttons.length - 1;
		const destinations: Record<string, number> = {
			ArrowUp: index - 1,
			ArrowLeft: index - 1,
			ArrowDown: index + 1,
			ArrowRight: index + 1,
			Home: 0,
			End: last,
			PageUp: 0,
			PageDown: last,
		};
		const next = destinations[event.key];
		if (next === undefined) return;
		event.preventDefault();
		event.stopPropagation();
		buttons[(next + buttons.length) % buttons.length]?.focus();
	});
}
