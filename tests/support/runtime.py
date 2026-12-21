"""Shared Linux PTY and supervised child process fixtures."""

import os
import pty
import select
import signal
import socket
import subprocess
import termios
import time
from contextlib import contextmanager
from urllib.request import urlopen

import pyte

def interrupt(*_):
    raise KeyboardInterrupt

signal.signal(signal.SIGTERM, interrupt)
HOST = "127.0.0.1"
HELLO = {"type": "hello", "version": 1}


def free_port():
    with socket.socket() as sock:
        sock.bind((HOST, 0))
        return sock.getsockname()[1]


@contextmanager
def process(args, *, database=False, terminal=None, cwd=None, **settings):
    env = {k:v for k,v in os.environ.items() if not k.endswith(("_TEST_URL","_SERVICE_KEY","_DB_PASSWORD"))}
    env.update(settings)
    if args[0]=="target/debug/termyra" and "SERVER_ADDR" not in settings:
        for key in ("ACCOUNT_ORIGIN","ACCOUNT_CA","SERVER_ADDR"):
            env.pop(key,None)
    if not database:
        env.pop("DATABASE_URL", None)
        env.pop("POSTGRES_PASSWORD", None)
    with subprocess.Popen(args, cwd=cwd, start_new_session=True, env=env, stdin=terminal, stdout=terminal, stderr=terminal) as child:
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
    def __init__(self, stack, address, *, args=(), **settings):
        settings.setdefault("TERMYRA_CREDENTIAL_STORE","disabled")
        self.master, self.slave = pty.openpty()
        for fd in (self.master, self.slave):
            stack.callback(os.close, fd)
        self.before = termios.tcgetattr(self.slave)
        self.screen = pyte.Screen(100, 24)
        self.stream = pyte.ByteStream(self.screen)
        self.output = bytearray()
        termios.tcsetwinsize(self.slave, (24, 100))
        self.child = stack.enter_context(process(
            ["target/debug/termyra", *args], terminal=self.slave, TERM="xterm-256color",
            **({"SERVER_ADDR":address} if address else {}), **settings))

    def resize(self, rows, cols):
        self.screen.resize(lines=rows, columns=cols)
        termios.tcsetwinsize(self.slave, (rows, cols))
        self.child.send_signal(signal.SIGWINCH)

    def resize_and_wait(self, rows, cols):
        """Send the next key after the resize redraw, including split PTY writes."""
        self.resize(rows, cols)
        deadline = time.monotonic() + 5
        assert select.select([self.master], [], [], 5)[0], "No resize redraw"
        self.read()
        while select.select([self.master], [], [], 0.1)[0]:
            self.read()
            assert time.monotonic() < deadline, "Resize redraw did not settle"

    def read(self):
        data = os.read(self.master, 65536)
        self.output.extend(data)
        self.stream.feed(data)

    def expect(self, *labels, absent=()):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            view = "\n".join(line.rstrip() for line in self.screen.display)
            if all(label in view for label in labels) and not any(label in view for label in absent):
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
