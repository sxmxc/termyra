"""Linux integration check. Run via node scripts/lifecycle.mjs after the debug build."""
import json
import os
import pty
import queue
import select
import signal
import socket
import subprocess
import termios
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, ExitStack
from urllib.request import urlopen

import pyte
from playwright.sync_api import expect, sync_playwright
from websockets.exceptions import ConnectionClosed
from websockets.sync.client import connect
from websockets.sync.server import serve

HOST = "127.0.0.1"
HELLO = {"type": "hello", "version": 1}


def free_port():
    with socket.socket() as sock:
        sock.bind((HOST, 0))
        return sock.getsockname()[1]


@contextmanager
def process(args, *, database=False, terminal=None, **settings):
    env = dict(os.environ, **settings)
    if not database:
        env.pop("DATABASE_URL", None)
        env.pop("POSTGRES_PASSWORD", None)
    with subprocess.Popen(args, start_new_session=True, env=env, stdin=terminal, stdout=terminal, stderr=terminal) as child:
        try:
            yield child
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(3)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(3)


def wait_http(child, url):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline and child.poll() is None:
        try:
            with urlopen(url, timeout=1) as response:
                if response.status == 200:
                    return
        except OSError:
            time.sleep(.05)
    raise AssertionError(f"Startup failed at {url}")


class Terminal:
    def __init__(self, stack, address):
        self.master, self.slave = pty.openpty()
        for fd in (self.master, self.slave):
            stack.callback(os.close, fd)
        self.before = termios.tcgetattr(self.slave)
        self.screen = pyte.Screen(100, 24)
        self.stream = pyte.ByteStream(self.screen)
        self.output = bytearray()
        termios.tcsetwinsize(self.slave, (24, 100))
        self.child = stack.enter_context(process(
            ["target/debug/cli"], terminal=self.slave, TERM="xterm-256color", SERVER_ADDR=address))

    def resize(self, rows, cols):
        self.screen.resize(lines=rows, columns=cols)
        termios.tcsetwinsize(self.slave, (rows, cols))
        self.child.send_signal(signal.SIGWINCH)

    def read(self):
        data = os.read(self.master, 65536)
        self.output.extend(data)
        self.stream.feed(data)

    def expect(self, *labels):
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            view = "\n".join(line.rstrip() for line in self.screen.display)
            if all(label in view for label in labels):
                return view.strip()
            if select.select([self.master], [], [], .1)[0]:
                self.read()
        raise AssertionError((labels, view))

    def quit(self):
        os.write(self.master, b"q")
        assert self.child.wait(3) == 0
        while select.select([self.master], [], [], 0)[0]:
            self.read()
        assert termios.tcgetattr(self.slave) == self.before
        assert b"\x1b[?1049l" in self.output and b"\x1b[?25h" in self.output


def test_peer(port, check):
    # Observe actual close frames and hold a handshake open for cancellation.
    replies = queue.Queue()
    hellos = queue.Queue()
    closes = queue.Queue()

    def handle(ws):
        hello = json.loads(ws.recv(timeout=3))
        reply = replies.get(timeout=3)
        hellos.put(hello)
        if reply:
            ws.send(json.dumps(reply))
        try:
            ws.recv(timeout=5)
        except TimeoutError:
            ws.close(1008)
        except ConnectionClosed:
            pass
        closes.put(ws.close_code)

    with serve(handle, HOST, port, close_timeout=1) as peer:
        thread = threading.Thread(target=peer.serve_forever, daemon=True)
        thread.start()
        try:
            for reply, state in [
                ({"type": "incompatible", "version": 2}, "Incompatible protocol"),
                (None, "Connecting…"),
                ({"type": "welcome", "version": 1, "title": "Test", "realm": "fixture",
                  "ruleset": "normal_v1"}, "Connected"),
            ]:
                for _ in range(2):
                    replies.put(reply)
                check(state)
                assert [hellos.get(timeout=4) for _ in range(2)] == [HELLO, HELLO]
                if state != "Incompatible protocol":
                    check("Disconnected", key=b"\x1b")
                results = [closes.get(timeout=4) for _ in range(2)]
                if state == "Connected":
                    assert results.count(1005) + results.count(1000) == 2, results
        finally:
            peer.shutdown()
            thread.join(2)


def probes(address):
    def probe(index):
        start = time.monotonic()
        path = "health" if index % 2 else "ready"
        with urlopen(f"http://{address}/{path}", timeout=3) as response:
            assert response.status == 200
        return (time.monotonic() - start) * 1000

    with ThreadPoolExecutor(4) as workers:
        times = sorted(workers.map(probe, range(100)))
    print(f"100 mixed probes, concurrency 4, p50 {times[49]:.2f} ms, p95 {times[94]:.2f} ms")


def exercise(stack):
    ports = set()
    while len(ports) < 3:
        ports.add(free_port())
    port, other, web = ports
    address = f"{HOST}:{port}"
    origin = f"http://{HOST}:{web}"
    vite = stack.enter_context(process([
        "node", "apps/web/node_modules/vite/bin/vite.js", "apps/web",
        "--bypass-lock", "--host", HOST, "--port", str(web), "--strictPort"], VITE_SERVER_ADDR=address))
    wait_http(vite, origin)
    cli = Terminal(stack, address)
    pw = stack.enter_context(sync_playwright())
    browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"), timeout=15000)
    stack.callback(browser.close)
    page = browser.new_page()
    page.set_default_timeout(8000)
    page.goto(origin)
    page.keyboard.press("Tab")
    button = page.locator("#toggle")

    def check(state, *labels, key=b"\r"):
        if key:
            os.write(cli.master, key)
            page.keyboard.press("Enter")
        expect(page.locator("#status")).to_have_text(state)
        expect(button).to_be_focused()
        for label in labels:
            expect(page.locator("#details")).to_contain_text(label)
        return cli.expect(state, *labels)

    check("Disconnected", key=None)
    check("Server unavailable")
    test_peer(port, check)

    def start(addr, realm):
        server = stack.enter_context(process(["target/debug/server"], database=True,
            REALM_CONFIG=f"config/realms/{realm}.json", LISTEN_ADDR=addr, ALLOWED_ORIGINS=origin))
        wait_http(server, f"http://{addr}/ready")
        return server

    normal = start(address, "normal")
    second = f"{HOST}:{other}"
    start(second, "hardcore")
    with connect(f"ws://{second}/ws", open_timeout=3, close_timeout=2) as ws:
        ws.send(json.dumps(HELLO))
        reply = json.loads(ws.recv(timeout=3))
        assert (reply["realm"], reply["ruleset"]) == ("local-hardcore", "hardcore_v1")
        labels = ("local-normal", "normal_v1", "Protocol v1 compatible")
        check("Connected", *labels)
        cli.resize(12, 40)
        page.set_viewport_size({"width": 320, "height": 640})
        expect(button).to_be_in_viewport()
        expect(button).to_be_focused()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        print(cli.expect("Connected", "local-normal", "[Esc] Disconnect"))
        cli.resize(24, 100)
        cli.expect(*labels)
        check("Disconnected", key=b"\x1b")
        check("Connected", *labels)
        probes(address)
        normal.kill()
        normal.wait(3)
        check("Connection lost", key=None)
        normal = start(address, "normal")
        check("Connected", *labels)
        with connect(f"ws://{address}/ws", open_timeout=3, close_timeout=2) as pending:
            normal.send_signal(signal.SIGINT)
            assert normal.wait(6) == 0
            pending.close()
            assert pending.close_code == 1005, pending.close_code
        check("Connection lost", key=None)
        assert ws.ping().wait(2)
    cli.quit()
    print("Client lifecycles and realm isolation passed")


if __name__ == "__main__":
    with ExitStack() as stack:
        exercise(stack)
