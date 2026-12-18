"""Paired captures through real TLS clients, using disposable accounts only."""
from pathlib import Path
import os
import select
import tempfile
import time

from .registration import identity, post, mail_code
from .secure import Terminal, ORIGIN, trust_local_ca, sync_playwright, terminal_html
from .browser import screen, press

OUT = Path("target/termyra-review")


def register():
    name, email, password = identity()
    assert post("register", username=name, email=email, password=password) == 204
    assert post("verify-email", email=email, password=password, code=mail_code(email)) == 204
    return name, password


def exercise(stack):
    OUT.mkdir(parents=True, exist_ok=True)
    home = stack.enter_context(tempfile.TemporaryDirectory())
    trust_local_ca(home)
    pw = stack.enter_context(sync_playwright())
    env = {k:v for k,v in os.environ.items() if not k.endswith(("_TEST_URL","_SERVICE_KEY","_DB_PASSWORD"))}
    browser = pw.chromium.launch(env=dict(env,HOME=home,XDG_CONFIG_HOME=home))
    stack.callback(browser.close)
    page = browser.new_page(viewport={"width":1130,"height":589})
    page.on("pageerror",lambda e:print("browser error",e,flush=True))
    proof = browser.new_page(viewport={"width":800,"height":480})
    term = Terminal(stack,"127.0.0.1:8080",SUD_COLOR="truecolor",SUD_ASCII="1",NO_COLOR="")
    term.resize(24,80)
    page.goto(ORIGIN)
    def native(data):
        os.write(term.master,data)
    def pair(n,label):
        print("Checking paired state",n,flush=True)
        term.expect(label)
        screen(page,label)
        while select.select([term.master],[],[],.12)[0]:
            term.read()
        proof.set_content(terminal_html(term.screen))
        proof.add_style_tag(content="body,pre{margin:0} pre{font:16px/20px monospace!important;letter-spacing:.36px} span{display:inline-block;height:20px}")
        proof.screenshot(path=OUT/f"native-{n:02}.png")
        assert page.locator("canvas").evaluate("c => [Math.floor(c.clientWidth/10)-1,Math.floor(c.clientHeight/19)-1]")==[112,30]
        if n==7:
            for lines,col in [(term.screen.display,49),(page.locator("pre").text_content().splitlines(),72)]:
                assert lines[1][col] in "+┌"
                assert lines[11 if col==49 else 14][col] in "+┌"
        page.screenshot(path=OUT/f"ratzilla-{n:02}.png")
        (OUT/f"native-{n:02}.txt").write_text("\n".join(term.screen.display))
        (OUT/f"ratzilla-{n:02}.txt").write_text(page.locator("pre").text_content())
    def both(key):
        native({"ArrowDown":b"\x1b[B","Enter":b"\r","Escape":b"\x1b","Tab":b"\t"}.get(key,key.encode()))
        press(page,key)
    def wait(label):
        term.expect(label)
        screen(page,label)
    pair(1,"Account online")
    both("l")
    pair(2,"Username or email")
    name,password=register()
    native(f"{name}\r{password}\r".encode())
    name,password=register()
    page.get_by_label("Username or email").fill(name)
    page.get_by_label("Password",exact=True).fill(password)
    press(page,"Enter")
    pair(3,"Available")
    both("Enter")
    wait("No active characters")
    both("q")
    wait("Choose Race")
    both("Enter")
    wait("Choose Class")
    for _ in range(3):
        both("ArrowDown")
    pair(5,"Mage")
    both("Enter")
    wait("Character identity")
    native(b"Arlen\r\r\r")
    page.get_by_label("Name",exact=True).fill("Rowan")
    page.get_by_role("button",name="Review",exact=True).click()
    wait("[Y] Create")
    both("y")
    pair(4,"1/5 active")
    time.sleep(1.1)
    both("Enter")
    wait("2 online")
    observer=browser.new_page(viewport={"width":1130,"height":589})
    observer.goto(ORIGIN)
    screen(observer,"Account online")
    name,password=register()
    press(observer,"l")
    observer.get_by_label("Username or email").fill(name)
    observer.get_by_label("Password",exact=True).fill(password)
    press(observer,"Enter")
    screen(observer,"Available")
    press(observer,"Enter")
    screen(observer,"No active characters")
    press(observer,"q")
    for kind in ("Race","Class"):
        screen(observer,"Choose "+kind)
        press(observer,"Enter")
    observer.get_by_label("Name",exact=True).fill("Juniper")
    observer.get_by_role("button",name="Review",exact=True).click()
    screen(observer,"[Y] Create")
    press(observer,"y")
    screen(observer,"1/5 active")
    press(observer,"Enter")
    screen(observer,"3 online")
    wait("Juniper")
    native(b"/At the bell\r")
    screen(page,"At the bell")
    press(page,"/")
    page.get_by_label("Message",exact=True).fill("Ready for the board?")
    press(page,"Enter")
    term.expect("Ready for the board?")
    both("Escape")
    both("Escape")
    pair(7,"ADVENTURERS")
    both("p")
    pair(13,"Actions")
    both("Enter")
    pair(14,"Whisper")
    both("Enter")
    native(b"Private note\r")
    screen(page,"Private note")
    pair(15,"Private note")
    screen(observer,"At the bell")
    assert "Private note" not in observer.locator("pre").text_content()
    press(observer,"Escape")
    screen(observer,"Game menu")
    press(observer,"l")
    screen(observer,"1/5 active")
    wait("2 online")
    press(observer,"Enter")
    wait("3 online")
    both("Escape")
    both("Escape")
    press(page,"p")
    press(page,"Enter")
    screen(page,"Mute")
    press(page,"ArrowDown")
    press(page,"ArrowDown")
    press(page,"Enter")
    screen(page,"Muted")
    native(b"/Hidden from Rowan\r")
    term.expect("Hidden from Rowan")
    press(page,"Enter")
    screen(page,"Unmute")
    press(page,"ArrowDown")
    press(page,"ArrowDown")
    press(page,"Enter")
    press(page,"Escape")
    native(b"Visible after unmute\r")
    screen(page,"Visible after unmute")
    assert "Hidden from Rowan" not in page.locator("pre").text_content()
    native(b"\x1b")
    term.expect("[Left/Right] Channel")
    native(b"\x1b")
    term.expect("Players")
    both("r")
    pair(9,"Restore full HP")
    both("Escape")
    both("b")
    both("ArrowDown")
    pair(8,"DUNGEON BOARD")
    both("Enter")
    wait("Depart")
    both("d")
    pair(10,"DISCOVERED MAP")
    both("1")
    pair(11,"COMBAT LOG")
    both("a")
    pair(12,"CLASS ABILITY")
    both("Escape")
    both("/")
    both("Tab")
    both("Tab")
    native(b"BRCID123\r")
    screen(page,"BRCID123")
    pair(16,"BRCID123")
    observer.get_by_role("button",name="Realm",exact=True).click()
    screen(observer,"BRCID123")
    assert "Private note" not in observer.locator("pre").text_content()
    assert "ADVENTURERS  1" in observer.locator("pre").text_content()
    both("Escape")
    both("Escape")
    wait("Round 1")
    both("Escape")
    wait("Game menu")
    both("l")
    wait("1/5 active")
    both("c")
    for kind in ["Race","Class"]:
        wait("Choose "+kind)
        both("Enter")
    wait("Customize build")
    both("ArrowDown")
    both("ArrowDown")
    both("Enter")
    pair(6,"points remaining")
    gallery()


def gallery():
    """Self-contained pairs. Preserve source pixels, including the Canvas inset."""
    from base64 import b64encode
    from html import escape
    import json

    root = Path("docs/design/gameplay/references/termyra")
    html = ["""<!doctype html><meta charset="utf-8"><title>Termyra visual review</title>
    <style>body{margin:3%;background:#0c1521;color:#e3edf7;font:16px/1.5 system-ui}
    h1,h2{color:#6be9e6}section{display:grid;grid-template-columns:1fr 1fr;gap:1em}
    img{width:100%;display:block}a{color:#94acbf}p{max-width:78ch}</style>
    <h1>Termyra visual review</h1><p>Approved reference on the left, live capture on the right.
    Open either image at full resolution. Native captures use 80 × 24 styled PTY cells.
    Browser captures use 112 × 30 Ratzilla cells with Canvas margins.
    Both clients used separate authenticated characters in a disposable realm.</p>
    <p>Server-generated layouts, names, resources, combat rolls and party-free
    encounters vary. The current release has one crypt theme. Creation retains
    its extra choices, costs and training details. Login fields are empty to keep
    credentials out of captures. The browser has no Quit action.</p>"""]
    for n in range(1,17):
        for platform in ("native","ratzilla"):
            name=f"{platform}-{n:02}"
            ref,=(root/"ref").glob(name+"-*.png")
            cells=json.loads((root/"cells"/(ref.stem+".json")).read_text())
            assert len(cells["text"]) == (24 if platform=="native" else 30)
            assert len(cells["text"][0]) == (80 if platform=="native" else 112)
            html.append(f"<h2>{escape(ref.stem)}</h2><section>")
            for label,path in (("Approved",ref),("Production",OUT/(name+".png"))):
                data=b64encode(path.read_bytes()).decode("ascii")
                html.append(f'<a href="data:image/png;base64,{data}" download="{label}-{ref.name}">{label}<img alt="{label} {ref.stem}" src="data:image/png;base64,{data}"></a>')
            html.append("</section>")
    (OUT/"index.html").write_text("\n".join(html))
