import { accounts } from "./accounts.ts";
import { connect, endpoint as serverEndpoint } from "./connection.ts";

const toggle = document.querySelector<HTMLButtonElement>("#toggle");
const status = document.querySelector("#status");
const details = document.querySelector("#details");
const endpoint = document.querySelector("#address");
if (!toggle || !status || !details || !endpoint)
	throw new Error("Incomplete session view");
if (location.protocol === "https:") {
	const main = document.querySelector("main");
	if (main) accounts(main);
} else {
	const address = serverEndpoint(
		import.meta.env.VITE_SERVER_ADDR ?? "127.0.0.1:8080",
	);
	if (!address) {
		status.textContent = "Invalid server address";
		toggle.disabled = true;
	} else {
		endpoint.textContent = address;
		let disconnect: (() => void) | undefined;
		toggle.onclick = () => {
			if (disconnect) return disconnect();
			disconnect = connect(address, (state, info, active) => {
				status.textContent = state;
				details.textContent = info;
				toggle.textContent = active ? "Disconnect" : "Connect";
				if (!active) disconnect = undefined;
			});
		};
		window.addEventListener("pagehide", () => disconnect?.());
	}
}
