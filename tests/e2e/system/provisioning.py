"""Maintain an admitted battle across independent realm changes."""
from .browser import screen as visible, press

import os, tempfile, time, re
from pathlib import Path
from contextlib import ExitStack
from e2e.system.secure import trust_local_ca, Terminal, sync_playwright, CA, ORIGIN
from e2e.system.registration import identity, mail_code, post


def realm(page, name):
    page.get_by_role("button", name=name + " · Available").press("Enter")


def quick(page, hero, *, warlock=False):
    page.get_by_role("button", name="Quick create").click()
    for k in ("Race", "Class"):
        visible(page,"Choose " + k)
        if k == "Class" and warlock:
            for _ in range(7):
                press(page, "ArrowDown")
            visible(page, "> Warlock")
        page.keyboard.press("Enter")
    page.get_by_label("Name", exact=True).fill(hero)
    page.get_by_role("button", name="Review", exact=True).click()
    visible(page,"Create " + hero + "?")
    page.keyboard.press("y")
    page.get_by_role("button", name=hero, exact=True).wait_for()
    time.sleep(1.1)


def login(page, name, password):
    page.goto(ORIGIN)
    visible(page,"Signed out  ● Account online")
    page.keyboard.press("l")
    page.keyboard.type(name)
    page.keyboard.press("Tab")
    page.keyboard.type(password)
    page.keyboard.press("Enter")
    visible(page,"Choose a realm")


def launch(pw, home):
    trust_local_ca(home)
    return pw.chromium.launch_persistent_context(
        str(Path(home, "profile")),
        env=dict(os.environ, HOME=home, XDG_CONFIG_HOME=home),
        viewport={"width": 1200, "height": 760},
    )


def native(stack, home, name, password):
    term = Terminal(
        stack, None, args=("--server", ORIGIN, "--ca", CA), XDG_CONFIG_HOME=home
    )
    term.expect("Account online")
    time.sleep(0.35)
    os.write(term.master, b"l")
    term.expect("Username or email")
    os.write(term.master, f"{name}\r{password}\r".encode())
    term.expect("Choose a realm", "Ashenfall", "Available")
    return term


def wait_vacant(tool):
    deadline = time.monotonic() + 25
    while time.monotonic() < deadline:
        if re.search(r"^frosthold[|][^|]+[|]online[|]0/",tool("realm","list"),re.M):
            return
        time.sleep(0.4)
    raise AssertionError("Frosthold did not report zero players")


def seek_battle(page):
    # A real posting may be uninhabited. If we return to the entry without
    # meeting a group, take a fresh exploration trip from the same board.
    for attempt in range(8):
        press(page, "b")
        visible(page, "ADVENTURE BOARD")
        press(page, "q" if attempt == 0 else "e")
        press(page, "Enter")
        visible(page, "PREPARE EXPEDITION")
        press(page, "d")
        visible(page, "DISCOVERED MAP")
        visible(page, re.compile(r"Exits\s+.*?(North|South|East|West)\?"))
        if explore_until_battle(page):
            return
        page.get_by_label("Command", exact=True).fill("return")
        press(page, "Enter")
        visible(page, "Secure collected loot")
        press(page, "y")
        visible(page, "The Tin Bell")
    raise AssertionError("No battle after eight expeditions")


def explore_until_battle(page):
    back = {"North":"South","South":"North","East":"West","West":"East"}
    stack = []
    for _ in range(45):
        frame = page.locator("pre").text_content()
        if "ROUND 01" in frame:
            return True
        # A wary group can hold the route without initiating combat. Use
        # the ordinary confirmation if the company meets one on the way.
        if re.search(r"Here · .*?/\s+attack 1\b", frame):
            page.get_by_label("Command",exact=True).fill("attack 1")
            press(page,"Enter")
            if "Their group will fight you" in page.locator("pre").text_content():
                press(page,"y")
            continue
        exit = re.search(r"Exits\s+.*?(North|South|East|West)\?",frame)
        if exit:
            direction = exit[1]
            stack.append(back[direction])
        elif stack:
            direction = stack.pop()
        else:
            return False
        page.get_by_label("Command",exact=True).fill(direction)
        press(page,"Enter",delay_ms=100)
    raise AssertionError("No battle found")


def exercise(tool, snapshot, root):
    before = snapshot()
    trust = root / ".runtime/pki/trust/ca.crt"
    original = trust.read_bytes()
    name, email, password = identity()
    amber = "Ar" + "".join(chr(97 + int(c, 16)) for c in os.urandom(4).hex())
    snow = "Sn" + amber
    assert post("register", username=name, email=email, password=password) == 204
    assert (
        post("verify-email", code=mail_code(email), email=email, password=password)
        == 204
    )
    with ExitStack() as stack:
        home = stack.enter_context(tempfile.TemporaryDirectory())
        browser = launch(stack.enter_context(sync_playwright()), home)
        page = browser.pages[0]
        page.set_default_timeout(7000)
        try:
            login(page, name, password)
            disconnected = []
            page.on(
                "websocket",
                lambda ws: ws.on("close", lambda *_: disconnected.append(True)),
            )
            realm(page, "Ashenfall")
            quick(page, amber)
            term = native(stack, home, name, password)
            os.write(term.master, b"\r")
            term.expect(amber, "1/5 active")
            os.write(term.master, b"\r")
            term.expect("DUNGEON MASTER")
            os.write(term.master, b"x")
            term.expect("The Tin Bell", "Safe location")
            os.write(term.master, b"b")
            term.expect("ADVENTURE BOARD", "Prepare")
            print("Native tavern and board")
            os.write(term.master, b"\x1b")
            term.expect("The Tin Bell", "Safe location")
            os.write(term.master, b"\x1b")
            term.expect("Game menu")
            os.write(term.master, b"l")
            term.expect("1/5 active")
            os.write(term.master, b"\x1b")
            term.expect("Choose a realm")
            page.get_by_role("button", name=amber, exact=True).press("Enter")
            visible(page,"The Tin Bell")
            seek_battle(page)
            visible(page,"ROUND 01")
            print("Browser tavern, board and active battle")
            tool("realm", "create", "frosthold", "normal_v1")
            os.write(term.master, b"r")
            term.expect("Frosthold", "Available")
            page2 = browser.new_page()
            page2.goto(ORIGIN)
            realm(page2, "Frosthold")
            quick(page2, snow)
            page2.keyboard.press("Escape")
            visible(page2, "Choose a realm")
            press(page, "1")
            visible(page, "CHOOSE TARGET")
            press(page, "Enter")
            outcome = re.compile(r"ROUND 02|VICTORY|DOWNED")
            visible(page, outcome)
            print("Battle advanced after Frosthold joined")
            wait_vacant(tool)
            tool("realm", "stop", "frosthold")
            tool("realm", "start", "frosthold")
            realm(page2, "Frosthold")
            page2.get_by_role("button", name=snow, exact=True).wait_for()
            page2.keyboard.press("Escape")
            wait_vacant(tool)
            cert = root / ".runtime/services/realm-frosthold/tls.crt"
            old = cert.read_bytes()
            tool("pki", "renew", "realm-frosthold", "--force")
            assert cert.read_bytes() != old and trust.read_bytes() == original
            assert snapshot() == before
            visible(page, outcome)
            assert not disconnected
            print("Frosthold persisted and rotated")
        finally:
            browser.close()
