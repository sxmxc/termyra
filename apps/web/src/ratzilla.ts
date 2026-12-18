import type { CharacterRow, Move, Scene, Sheet } from "./protocol.ts";
import { hint, type shell } from "./shell.ts";

interface View {
	draw(): void;
	resize(width: number, height: number): void;
	key(key: string): string;
	point(x: number, y: number): string;
	transcript(): string;
	hints(): string;
	free(): void;
}
interface Bindings {
	default(): Promise<unknown>;
	TavernView: new (scene: string, row: string, sheet: string) => View;
}
let loading: Promise<Bindings> | undefined;
async function bindings() {
	const path = "/ratzilla/tavern.js";
	const module: Bindings = await import(/* @vite-ignore */ path);
	await module.default();
	return module;
}

// The session and request envelope stay in the existing roster controller.
export function mount(
	ui: ReturnType<typeof shell>,
	box: HTMLElement,
	scene: Scene,
	row: CharacterRow,
	sheet: Sheet,
	send: (move: Move) => void,
	leave: () => void,
) {
	const host = document.createElement("div");
	host.id = "tavern-canvas";
	host.tabIndex = 0;
	host.setAttribute("aria-label", "Tavern and dungeon board");
	const transcript = document.createElement("pre");
	transcript.setAttribute("aria-live", "polite");
	host.append(transcript);
	box.replaceChildren(host);
	ui.commands.replaceChildren();
	const feedback = ui.status.textContent;
	if (!feedback) ui.status.textContent = "Opening tavern…";
	let stopped = false,
		view: View | undefined,
		width = 0,
		height = 0,
		previous = "";
	const observer = new ResizeObserver(resize);
	function stop() {
		stopped = true;
		observer.disconnect();
		window.removeEventListener("keydown", onKey, true);
		host.removeEventListener("click", click);
		view?.free();
		view = undefined;
	}
	function fail() {
		if (stopped) return;
		stop();
		loading = undefined;
		ui.status.textContent =
			"Tavern could not open. Return to the roster or open the regular client.";
		const back = document.createElement("button");
		back.textContent = "Roster";
		back.onclick = leave;
		ui.commands.replaceChildren(back);
	}
	function refresh() {
		if (!view) return;
		const text = view.transcript();
		if (transcript.textContent !== text) transcript.textContent = text;
		const hints = view.hints();
		if (hints === previous) return;
		previous = hints;
		ui.commands.replaceChildren();
		function command(label: string, key: string) {
			const button = document.createElement("button");
			button.append(hint(key.replace("Arrow", ""), label));
			button.onclick = () => input((v) => v.key(key));
			ui.commands.append(button);
		}
		for (const [key, label] of JSON.parse(hints) as [
			string,
			string,
			boolean,
		][]) {
			if (key === "Up/Down") {
				command(label, "ArrowUp");
				command(label, "ArrowDown");
			} else command(label, key);
		}
		command("Scroll", "PageUp");
		command("Scroll", "PageDown");
		host.focus({ preventScroll: true });
	}
	function resize() {
		if (!view || !host.clientWidth || !host.clientHeight) return;
		const w = Math.min(4096, Math.max(280, host.clientWidth));
		const h = Math.min(2500, Math.max(266, host.clientHeight));
		if (w === width && h === height) return;
		width = w;
		height = h;
		host.querySelector("canvas")?.remove();
		try {
			view.resize(w, h);
			const ctx = host.querySelector("canvas")?.getContext("2d");
			if (!ctx) return fail();
			ctx.font = '16px "DejaVu Sans Mono", Menlo, Consolas, monospace';
			ctx.fillStyle = getComputedStyle(host).backgroundColor;
			ctx.fillRect(0, 0, w, h);
			view.draw();
			refresh();
		} catch {
			fail();
		}
	}
	function input(run: (v: View) => string) {
		if (!view || !width || box.inert) return;
		try {
			const result = run(view);
			if (!result) return refresh();
			if (result === "leave") return leave();
			const { type, action } = JSON.parse(result);
			if (
				type === "play" &&
				(action === "rest" || Number.isSafeInteger(action?.depart))
			) {
				send(action === "rest" ? "rest" : { depart: action.depart });
			} else fail();
		} catch {
			fail();
		}
	}
	function onKey(e: KeyboardEvent) {
		if (e.altKey || e.metaKey || e.ctrlKey || e.isComposing || !width) return;
		if (e.key === "Enter" && e.target instanceof HTMLButtonElement) return;
		if (
			!/^(Arrow(Up|Down|Left|Right)|Enter|Escape|Home|End|PageUp|PageDown|[a-zA-Z])$/.test(
				e.key,
			)
		)
			return;
		e.preventDefault();
		e.stopPropagation();
		if (!e.repeat || e.key.startsWith("Arrow") || e.key.startsWith("Page"))
			input((v) => v.key(e.key));
	}
	function click(e: MouseEvent) {
		if (!(e.target instanceof HTMLCanvasElement)) return;
		const r = e.target.getBoundingClientRect();
		// Ratzilla 0.3.1 CanvasBackend uses a 5px inset and 10 × 19px cells.
		const x = Math.floor((((e.clientX - r.left) * width) / r.width - 5) / 10);
		const y = Math.floor((((e.clientY - r.top) * height) / r.height - 5) / 19);
		if (x >= 0 && y >= 0) input((v) => v.point(x, y));
	}
	loading ??= bindings();
	loading
		.then(({ TavernView }) => {
			if (stopped) return;
			view = new TavernView(
				JSON.stringify(scene),
				JSON.stringify(row),
				JSON.stringify(sheet),
			);
			ui.status.textContent = feedback;
			window.addEventListener("keydown", onKey, true);
			host.addEventListener("click", click);
			observer.observe(host);
			resize();
		})
		.catch(fail);
	return stop;
}
