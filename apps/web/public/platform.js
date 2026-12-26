import init, { Client } from "./termyra_web.js";

const root = document.querySelector("main"),
  screen = document.querySelector("#screen"),
  form = document.querySelector("form"),
  status = document.querySelector("output"),
  transcript = document.querySelector("pre");
let alignCells = false;
let probe,
  client,
  busy = false,
  disposed = false,
  accountLimit, clientLimit, serverLimit,
  controller,
  ws,
  waiting,
  observer;
let width = 0,
  height = 0,
  scale = 1,
  density = 0,
  resizePending = false;
const encoder = new TextEncoder();
const events = new AbortController();
const listen = (target, name, fn) =>
  target.addEventListener(name, fn, { signal: events.signal });

async function http(path, method, body, remember, after) {
  const headers = { "X-Account-Request": "1" };
  if (body) headers["Content-Type"] = "application/json";
  if (remember) headers["X-Remember"] = "1";
  if (after || path === "/api/v1/realms") {
    headers["X-After-Realm"] = after;
    headers["X-Directory-Version"] = "2";
    headers["X-Termyra-Software"] = "1";
  }
  const signal = controller.signal;
  try {
    const response = await fetch(path, {
      method,
      headers,
      credentials: "same-origin",
      mode: "same-origin",
      redirect: "error",
      cache: "no-store",
      body: body || undefined,
      signal,
    });
    const get = (name) => response.headers.get(name);
    const data = new Uint8Array(accountLimit);
    let n = 0;
    if (response.status === 200 && response.body) {
      const reader = response.body.getReader();
      while (true) {
        const { value, done } = await reader.read();
        if (done) break;
        if (n + value.length > accountLimit) {
          await reader.cancel();
          throw Error("Oversize reply");
        }
        data.set(value, n);
        n += value.length;
      }
    } else await response.body?.cancel();
    return JSON.stringify({
      status: response.status,
      body: new TextDecoder("utf-8", { fatal: true }).decode(
        data.subarray(0, n),
      ),
      invalid: get("x-invalid-field"),
      username: get("x-account-username"),
      registration: get("x-registration-mode"),
      abbr: get("x-game-abbr"),
      more: get("x-more-realms") === "1",
    });
  } catch {
    throw signal.reason === "cancel" ? "cancel" : "offline";
  }
}
function disconnect() {
  socialQueue.length = 0;
  const old = ws;
  ws = null;
  if (old) {
    old.onclose = old.onopen = old.onerror = old.onmessage = null;
    old.close();
  }
  waiting?.reject(
    controller?.signal.reason === "cancel" ? "cancel" : "offline",
  );
  waiting = undefined;
}
function closed(text = "") {
  if (!ws) return;
  const pending = waiting;
  disconnect();
  if (!pending && !busy && !disposed) {
    client.lost(text);
    paint();
  }
}
function deliver(data) {
  const pending = waiting;
  waiting = undefined;
  if (pending) pending.resolve(data);
  else closed(data);
}
function connect(endpoint) {
  disconnect();
  if (!endpoint.startsWith("wss://") || controller.signal.aborted)
    throw Error("Invalid connection");
  return new Promise((resolve, reject) => {
    ws = new WebSocket(endpoint);
    waiting = { resolve, reject };
    ws.onopen = () => deliver("");
    ws.onmessage = (e) => {
      if (
        typeof e.data !== "string" ||
        tooLarge(e.data, serverLimit)
      )
        return closed();
      if (e.data.startsWith('{"social":')) {
        if (busy) {
          if (socialQueue.length >= 128) return closed();
          socialQueue.push(e.data);
        } else if (client.social(e.data)) paint();
        else closed();
        return;
      }
      deliver(e.data);
    };
    ws.onerror = ws.onclose = () => closed();
  });
}
const socialQueue = [];
function tooLarge(text, limit) {
  return text.length > limit || encoder.encode(text).length > limit;
}
function chat(text) {
  if (ws?.readyState !== WebSocket.OPEN || ws.bufferedAmount > 8192 || tooLarge(text, clientLimit)) return false;
  ws.send(text);
  return true;
}
function message(text) {
  return new Promise((resolve, reject) => {
    if (
      tooLarge(text, clientLimit) ||
      waiting ||
      ws?.readyState !== WebSocket.OPEN ||
      controller.signal.aborted
    )
      return reject("offline");
    waiting = { resolve, reject };
    ws.send(text);
  });
}
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
globalThis.platform = { chat, http, connect, message, disconnect, pause,
  loadSettings() { return localStorage.getItem("termyra.settings"); },
  saveSettings(value) {
    try { localStorage.setItem("termyra.settings", value); return true; }
    catch { return false; }
  }
};

function layout() {
  if (busy) {
    resizePending = true;
    return;
  }
  const w = root.clientWidth,
    h = root.clientHeight;
  if (!w || !h) return;
  const ratio = Math.min(
    (devicePixelRatio * root.getBoundingClientRect().width) / w,
    3,
  );
  const s = Math.min(1, w / 390);
  const nextW = Math.floor(w / s),
    nextH = Math.floor(h / s);
  if (width === nextW && height === nextH && ratio === density && scale === s)
    return;
  width = nextW;
  height = nextH;
  scale = s;
  density = ratio;
  screen.replaceChildren();
  client.resize(width, height);
  const canvas = screen.querySelector("canvas");
  const ctx = canvas.getContext("2d");
  const px = density * scale;
  canvas.style.width = width * scale + "px";
  canvas.style.height = height * scale + "px";
  canvas.width = Math.round(width * px);
  canvas.height = Math.round(height * px);
  ctx.scale(px, px);
  ctx.textBaseline = "top";
  ctx.font =
    getComputedStyle(root).fontSize + " " + getComputedStyle(root).fontFamily;
  // Canvas top aligns the em square. Center terminal line and block glyphs
  // by their actual ink bounds inside Ratzilla's 19px clipping rectangle.
  const block = ctx.measureText("█");
  const offset = (19 + block.actualBoundingBoxAscent - block.actualBoundingBoxDescent) / 2;
  if (Number.isFinite(offset) && Math.abs(offset) <= 5) {
    const draw = ctx.fillText.bind(ctx);
    ctx.fillText = (s, x, y) =>
      draw(s, x, y + (alignCells && /^[\u2500-\u259f]$/u.test(s) ? offset : 0));
  }
  paint();
}
const previous = new WeakMap();
function sync(input, focus) {
  const ok = client.edit(+input.dataset.id, input.value, focus);
  if (ok) previous.set(input, input.value);
  else input.value = previous.get(input) || "";
}
function flush() {
  for (const el of form.querySelectorAll("input:not([type=checkbox])"))
    sync(el, el === document.activeElement);
}
const motion = matchMedia("(prefers-reduced-motion: reduce)");
let ambientTimer;
function scheduleAmbient() {
  const period = !busy && !client.preview && !probe &&
    client.ambient_delay(motion.matches);
  if (!period || document.hidden || !document.hasFocus()) {
    clearTimeout(ambientTimer);
    ambientTimer = undefined;
    return;
  }
  if (ambientTimer !== undefined) return;
  const ambientStart = performance.now();
  function tick() {
    const elapsed = performance.now() - ambientStart;
    const frame = Math.floor(elapsed / period);
    ambientTimer = setTimeout(tick, Math.ceil((frame + 1) * period - elapsed));
    client.ambient_frame(frame);
  }
  ambientTimer = setTimeout(tick, period);
}
let feedbackTimer, feedbackDelay;
function paint() {
  if (disposed) return;
  alignCells = client.title_visible();
  scheduleAmbient();
  const delay = !busy && !client.preview && client.feedback(motion.matches);
  if (delay) {
    if (delay !== feedbackDelay) {
      clearTimeout(feedbackTimer);
      feedbackTimer = undefined;
      feedbackDelay = delay;
    }
    feedbackTimer ??= setTimeout(() => {
      feedbackTimer = undefined;
      if (!disposed && !busy) {
        client.advance_frame();
        paint();
      }
    }, delay);
  } else {
    clearTimeout(feedbackTimer);
    feedbackTimer = undefined;
  }
  const frame = JSON.parse(client.draw(busy));
  if (frame.grid) window.grid = frame.grid;
  if (document.title !== frame.title) document.title = frame.title;
  document.querySelector("h1").textContent = frame.title;
  if (transcript.textContent !== frame.text)
    transcript.textContent = frame.text;
  const notice = busy
    ? "Connecting…"
    : frame.status ||
      frame.controls.find((c) => c.selected)?.label ||
      frame.text.split("\n")[2] ||
      "";
  if (status.textContent !== notice) status.textContent = notice;
  form.setAttribute("aria-busy", String(busy));
  if (busy) {
    form.inert = true;
    return;
  }
  form.inert = false;
  const old = new Map([...form.children].map((el) => [el.dataset.key, el]));
  let active;
  frame.controls.forEach((control, id) => {
    const { kind, label, x, y, width, selected, value, autocomplete } = control;
    const key = kind + "-" + id + "-" + label;
    let el = old.get(key);
    if (!el) {
      el = document.createElement(kind === "button" ? "button" : "input");
      el.type = kind;
      el.dataset.key = key;
      el.setAttribute("aria-label", label);
      if (kind === "button") el.textContent = label;
      else if (kind !== "checkbox") {
        el.name = label.toLowerCase().replaceAll(" ", "-");
        el.autocomplete = autocomplete;
        el.spellcheck = false;
        el.addEventListener("focus", () => {
          if (!busy) sync(el, true);
        });
        el.addEventListener("input", (e) => {
          if (!e.isComposing && !busy) {
            sync(el, true);
            if (label === "Command") paint();
          }
        });
        el.addEventListener("compositionend", () => {
          if (!busy) sync(el, true);
        });
      }
      if (kind === "button" || kind === "checkbox") {
        el.addEventListener("focus", () => {
          if (
            !busy &&
            el.matches(":focus-visible") &&
            el.ariaPressed !== "true" &&
            client.focus(+el.dataset.id)
          )
            paint();
        });
        el.onclick = () => {
          if (probe) return toggleProbe();
          if (!busy) {
            flush();
            dispatch(() => client.activate(+el.dataset.id));
          }
        };
      }
    }
    if (form.children[id] !== el)
      form.insertBefore(el, form.children[id] ?? null);
    old.delete(key);
    el.dataset.id = id;
    if (kind === "checkbox") el.checked = value === "true";
    else if (kind !== "button") {
      el.dataset.shortcuts = control.shortcuts ?? "";
      if (el.value !== value) el.value = value;
      previous.set(el, value);
    }
    if (kind === "button" && control.selectable)
      el.setAttribute("aria-pressed", String(selected));
    if (selected) active = el;
    Object.assign(el.style, {
      left: (5 + x * 10) * scale + "px",
      top: (5 + y * 19) * scale + "px",
      width:
        Math.min(width * 10 * scale, root.clientWidth - (5 + x * 10) * scale) +
        "px",
      height: control.height * 19 * scale + "px",
      fontSize: 16 * scale + "px",
    });
  });
  for (const el of old.values()) el.remove();
  if (active && active !== document.activeElement)
    active.focus({ preventScroll: true });
}
async function run(start = false) {
  busy = true;
  controller = new AbortController();
  const cancel = () => disconnect();
  controller.signal.addEventListener("abort", cancel, { once: true });
  const timer = setTimeout(() => controller.abort("timeout"), 18000);
  try {
    paint();
    if (start) await client.start(location.origin);
    else await client.advance();
  } catch {
    problem();
  } finally {
    clearTimeout(timer);
    controller.signal.removeEventListener("abort", cancel);
    busy = false;
    if (!disposed) for (const event of socialQueue.splice(0)) client.social(event);
    if (disposed) client.free();
    else if (resizePending) {
      resizePending = false;
      density = 0;
      layout();
    } else paint();
  }
}
function dispatch(fn) {
  if (fn() && !client.preview) void run();
  else paint();
}
function keydown(e) {
  if (probe) {
    if (e.key === "Escape" && ws) toggleProbe();
    return;
  }
  if (e.repeat && ["Enter", " "].includes(e.key)) {
    e.preventDefault();
    return;
  }
  if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
  if (busy) {
    if (e.key === "Escape") controller.abort("cancel");
    return;
  }
  const editable =
    e.target instanceof HTMLInputElement && e.target.type !== "checkbox";
  if (editable && !["Tab", "Enter", "Escape"].includes(e.key) &&
      !(e.target.value === "" && e.target.dataset.shortcuts?.includes(e.key)) &&
      !(client.playing() && ["ArrowUp","ArrowDown","PageUp","PageDown"].includes(e.key))) return;
  if (
    !editable &&
    ["Enter", " "].includes(e.key) &&
    e.target.matches("button,input") &&
    !(client.intercept_activation() && (e.target.ariaPressed === "true" || feedbackTimer))
  )
    return;
  if (e.key === "Tab" && !editable && (!client.playing() || client.battle_navigation())) return;
  if (
    e.key.length > 1 &&
    !/^(Arrow(Up|Down|Left|Right)|Backspace|Delete|Enter|Escape|Page(Up|Down)|Home|End|Tab)$/.test(
      e.key,
    )
  )
    return;
  e.preventDefault();
  if (e.repeat && !e.key.startsWith("Arrow")) return;
  flush();
  dispatch(() =>
    client.key(e.shiftKey && e.key === "Tab" ? "Shift+Tab" : e.key),
  );
}
function teardown() {
  if (disposed) return;
  disposed = true;
  clearTimeout(feedbackTimer);
  clearTimeout(ambientTimer);
  observer?.disconnect();
  events.abort();
  controller?.abort("cancel");
  disconnect();
  if (!busy) client?.free();
  form.replaceChildren();
}
function problem() {
  teardown();
  status.className = "problem";
  status.textContent =
    "Unable to open the game. Check the connection and reload.";
}
// Only the explicit, uncredentialed loopback diagnostic uses plain WS.
function toggleProbe() {
  if (ws) {
    controller.abort();
    disconnect();
    client.report("Disconnected");
    paint();
    return;
  }
  client.report("Connecting…");
  paint();
  ws = new WebSocket(probe);
  const timer = setTimeout(() => finish("Server unavailable"), 6000);
  function finish(status) {
    clearTimeout(timer);
    disconnect();
    client.report(status);
    paint();
  }
  ws.onopen = () => {
    const hello = client.hello();
    if (tooLarge(hello, clientLimit)) return finish("Invalid handshake");
    ws.send(hello);
  };
  ws.onclose = ws.onerror = () => finish("Server unavailable");
  ws.onmessage = ({ data }) => {
    clearTimeout(timer);
    if (typeof data !== "string" || tooLarge(data, serverLimit))
      return finish("Server unavailable");
    if (!client.report("", data)) disconnect();
    else
      ws.onmessage = ws.onerror = ws.onclose = () => finish("Connection lost");
    paint();
  };
  controller = new AbortController();
  controller.signal.addEventListener("abort", () => clearTimeout(timer));
}
async function boot() {
  await init();
  client = new Client();
  // Only the development WASM build exports this method or returns a cell grid.
  if (client.preview) client.preview(location.search.slice(1));
  accountLimit = client.account_limit();
  clientLimit = client.client_limit();
  serverLimit = client.server_limit();
  if (
    location.protocol === "http:" &&
    location.hostname === "127.0.0.1" &&
    location.hash.startsWith("#probe=")
  ) {
    probe = client.diagnostic(location.hash.slice(7));
  }
  layout();
  observer = new ResizeObserver(layout);
  observer.observe(root);
  listen(window, "resize", layout);
  listen(motion, "change", () => { if (!busy) paint(); });
  listen(document, "visibilitychange", scheduleAmbient);
  listen(window, "blur", scheduleAmbient);
  listen(window, "focus", scheduleAmbient);
  listen(window, "keydown", keydown);
  listen(form, "submit", (e) => {
    e.preventDefault();
    if (!busy) {
      flush();
      dispatch(() => client.key("Enter"));
    }
  });
  listen(root, "wheel", (e) => {
    if (
      !busy &&
      !e.ctrlKey &&
      e.deltaY &&
      (transcript.textContent.includes("PgUp/Dn") ||
        transcript.textContent.includes("[PgUp]") || client.inventory_open())
    ) {
      e.preventDefault();
      dispatch(() => client.key(e.deltaY > 0 ? "PageDown" : "PageUp"));
    }
  });
  listen(window, "pagehide", teardown);
  window.addEventListener("pageshow", (e) => {
    if (e.persisted) location.reload();
  });
  if (!probe && !client.preview) await run(true);
}
boot().catch(problem);
