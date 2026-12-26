"""Paired checks through real TLS clients, using disposable accounts only."""
import os
import re
import tempfile
import time

from .registration import identity, post, mail_code
from .secure import Terminal, ORIGIN, trust_local_ca, sync_playwright
from .browser import screen, press
from .private import sql


def register():
    name, email, password = identity()
    assert post("register", username=name, email=email, password=password) == 204
    assert post("verify-email", email=email, password=password, code=mail_code(email)) == 204
    return name, password


def exercise(stack, server):
    home = stack.enter_context(tempfile.TemporaryDirectory())
    trust_local_ca(home)
    pw = stack.enter_context(sync_playwright())
    env = {k:v for k,v in os.environ.items() if not k.endswith(("_TEST_URL","_SERVICE_KEY","_DB_PASSWORD"))}
    browser = pw.chromium.launch(env=dict(env,HOME=home,XDG_CONFIG_HOME=home))
    stack.callback(browser.close)
    page = browser.new_page(viewport={"width":1130,"height":589})
    page.on("pageerror",lambda e:print("browser error",e,flush=True))
    term = Terminal(stack,"127.0.0.1:8080",TERMYRA_THEME="termyra",TERMYRA_COLOR="truecolor",TERMYRA_ASCII="1",NO_COLOR="")
    term.resize(24,80)
    page.goto(ORIGIN)
    def native(data):
        os.write(term.master,data)
    def pair(n,label):
        print("Checking paired state",n,flush=True)
        term.expect(label)
        screen(page,label)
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
    wait("DUNGEON MASTER")
    both("x")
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
    screen(observer,"DUNGEON MASTER")
    press(observer,"x")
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
    # Arrange earned XP only. Another account must see the applied level
    # both at the moment of advancement and on a fresh presence announcement.
    assert sql("""UPDATE play_states s SET state=jsonb_set(state,'{xp}','60')
      FROM characters c WHERE c.id=s.character_id AND c.realm=s.realm AND c.owner=s.owner
      AND c.creation->'draft'->>'name'='Juniper' RETURNING 1""",normal=True) == "1"
    press(observer,"Enter")
    wait("3 online")
    both("Escape")
    both("Escape")
    page.set_viewport_size({"width":1600,"height":900})
    screen(page, re.compile(r"Juniper +1 "))
    press(observer,"l")
    screen(observer,"ADVANCEMENT")
    press(observer,"Enter")
    screen(observer,"TRAINING COMPLETE")
    screen(page, re.compile(r"Juniper +2 "))
    press(observer,"x")
    screen(observer,"Juniper Lv 2")
    press(observer,"Escape")
    screen(observer,"Safe location")
    press(observer,"Escape")
    screen(observer,"Game menu")
    press(observer,"l")
    screen(observer,"1/5 active")
    wait("2 online")
    press(observer,"Enter")
    wait("3 online")
    screen(page, re.compile(r"Juniper +2 "))
    page.set_viewport_size({"width":1130,"height":589})
    press(page,"p")
    press(page,"Enter")
    screen(page,"Block")
    press(page,"ArrowDown")
    press(page,"ArrowDown")
    press(page,"Enter")
    screen(page,"Blocked")
    # Leave the private channel and test a public broadcast.
    native(b"\t\x1b[C\x1b[C\rHidden from Rowan\r")
    # Match the realm echo, not the draft. This is Arlen's third send.
    term.expect("Arlen  Hidden from Rowan")
    # Keep Arlen blocked for one full chat window before sending again.
    time.sleep(1.05)
    assert "Hidden from Rowan" not in page.locator("pre").text_content()
    press(page,"Enter")
    screen(page,"Unblock")
    press(page,"ArrowDown")
    press(page,"ArrowDown")
    press(page,"Enter")
    press(page,"Escape")
    page.get_by_role("button",name="Tavern",exact=True).click()
    native(b"Visible after unblock\r")
    term.expect("Arlen  Visible after unblock")
    screen(page,"Visible after unblock")
    assert "Hidden from Rowan" not in page.locator("pre").text_content()
    press(page,"Escape")
    native(b"\x1b")
    term.expect("[Left/Right] Channel")
    native(b"\x1b")
    term.expect("Players")
    from .characters import mine_offer
    mine_offer("Arlen",1)
    mine_offer("Rowan",1)
    both("r")
    pair(9,"Restore full HP")
    both("Escape")
    both("b")
    both("q")
    both("ArrowDown")
    pair(8,"ADVENTURE BOARD")
    both("Enter")
    wait("Depart")
    both("d")
    pair(10,"DISCOVERED MAP")
    # Leave the trapped chest alone and meet the patrol beyond the altar.
    for direction in ("West", "North", "East"):
        native(direction.lower().encode()+b"\r")
        page.get_by_label("Command",exact=True).fill(direction)
        press(page,"Enter")
        if direction == "West":
            wait("alarm wire")
        elif direction == "North":
            wait("Salt altar")
    wait("YOUR TURN")
    pair(11,"COMBAT LOG")
    both("2")
    pair(12,"COST")
    both("Escape")
    both("/")
    native(b"BRCID123\r")
    screen(page,"BRCID123")
    pair(16,"BRCID123")
    observer.get_by_role("button",name="Realm",exact=True).click()
    screen(observer,"BRCID123")
    assert "Private note" not in observer.locator("pre").text_content()
    assert "ADVENTURERS  1" in observer.locator("pre").text_content()
    both("Escape")
    both("Escape")
    wait("ROUND 01")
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
    staff_controls(observer, server)


def staff_controls(page, server):
    """Run the same private operator path used by a one-off realm container."""
    import json
    import secrets
    import subprocess
    from .private import identity, ROOT, sql

    owner, username = sql("""SELECT i.owner,i.username FROM realm_identities i
        JOIN characters c USING(realm,owner) WHERE c.name='Juniper'""", normal=True).split("|")
    env = {k: v for k, v in os.environ.items() if not k.endswith(("_TEST_URL", "_SERVICE_KEY", "_DB_PASSWORD"))}
    env.update(identity("realm-normal"), DATABASE_URL=os.environ["NORMAL_TEST_URL"],
               LISTEN_ADDR=os.environ["NORMAL_LISTEN"], ALLOWED_ORIGINS=ORIGIN,
               REALM_CONFIG=str(ROOT / "realms/normal/realm.json"))

    def operate(operation, **fields):
        request = dict(realm="local-normal", operation=operation, owner=owner, name=username, **fields)
        subprocess.run(["target/debug/termyra-server", "operator"], env=env,
                       input=json.dumps(request).encode(), check=True, timeout=15)

    prior = sql("SELECT state FROM play_states ORDER BY state::text", normal=True)
    operate("grant", rank="administrator")
    secret = secrets.token_hex(16)
    operate("admin-password", credential=secret)
    screen(page, "[ADMIN]")
    press(page, "Escape")
    press(page, "Escape")
    screen(page, "[A] Administration")
    press(page, "a")
    screen(page, "admin login")
    press(page, "Enter")
    field = page.get_by_label("Administrator credential", exact=True)
    assert field.get_attribute("type") == "password"
    field.fill(secret)
    if secret in page.locator("pre").text_content():
        raise AssertionError("Credential appeared in the frame")
    press(page, "Enter")
    screen(page, "Administrator access active")
    press(page, "Escape")
    press(page, "ArrowDown")
    press(page, "ArrowDown")
    press(page, "Enter")
    screen(page, "connected")
    operate("revoke", rank="administrator")
    screen(page, "Game menu")
    assert "Administration" not in page.locator("pre").text_content()
    press(page, "Escape")
    operate("announce Check the bell")
    screen(page, "[SERVER]")
    screen(page, "Check the bell")
    operate("shutdown 15m Test countdown")
    screen(page, "Test countdown")
    operate("shutdown-cancel")
    screen(page, "shutdown-cancel")
    assert sql("SELECT state FROM play_states ORDER BY state::text", normal=True) == prior
    operate("shutdown 3s Maintenance")
    assert server.wait(timeout=20) == 0
    assert sql("SELECT stopped FROM realm_maintenance", normal=True) == "t"
    assert sql("SELECT state FROM play_states ORDER BY state::text", normal=True) == prior
    print("Live administrator controls, revocation, cancellation and graceful stop preserved play", flush=True)
