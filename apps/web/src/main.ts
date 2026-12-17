import { connect, endpoint as serverEndpoint } from "./connection.ts";

const toggle = document.querySelector<HTMLButtonElement>("#toggle");
const status = document.querySelector("#status");
const details = document.querySelector("#details");
const endpoint = document.querySelector("#address");
if (!toggle || !status || !details || !endpoint)
	throw new Error("Incomplete session view");
if (location.protocol === "https:") {
	document.title = "Accounts";
	const heading = document.querySelector("h1");
	if (heading) heading.textContent = "Accounts";
	status.textContent = "Check account service";
	toggle.textContent = "Check connection";
	toggle.onclick = async () => {
		toggle.disabled = true;
		status.textContent = "Connecting…";
		try {
			const response = await fetch("/api/v1/ready", {
				redirect: "error",
				signal: AbortSignal.timeout(6000),
			});
			if (response.status !== 204) throw new Error();
			status.textContent = "Service available";
		} catch {
			status.textContent = "Unavailable · check connection and retry";
		} finally {
			toggle.disabled = false;
			toggle.focus();
		}
	};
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
