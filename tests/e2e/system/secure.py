"""Run against isolated services and Caddy, with a disposable NSS trust store."""
from .browser import screen as visible, ready, button, press
import hashlib
import json
import os
from support.gallery import screenshot
import ssl
import signal
import select
import subprocess
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path
from playwright.sync_api import Error, expect, sync_playwright
from websockets.sync.client import connect
from support.runtime import Terminal
from support.gallery import terminal_html
from .registration import identity, mail_code

ORIGIN = os.environ["ACCOUNT_ORIGIN"]
CA = os.environ["ACCOUNT_CA"]
os.environ["ACCOUNT_ORIGIN"] = ORIGIN

OUT=Path("artifacts/review/journey")
if os.environ["TERMYRA_CAPTURE"] == "1":
    OUT.mkdir(parents=True,exist_ok=True)

def capture(term,name,*labels):
    term.expect(*labels)
    while select.select([term.master],[],[],.08)[0]:
        term.read()
    term.expect(*labels)
    if os.environ["TERMYRA_CAPTURE"] == "1":
        (OUT/(name+".html")).write_text(terminal_html(term.screen, light=name in ("mono","light")))

def capabilities():
    for name, rows, cols, settings in (
        ("ansi",24,80,dict(TERMYRA_COLOR="ansi",TERMYRA_ASCII="1")),
        ("light",24,80,dict(TERMYRA_COLOR="truecolor",TERMYRA_BACKGROUND="light")),
        ("mono",30,100,dict(NO_COLOR="1",TERMYRA_ASCII="1")),
        ("wide",40,120,dict(TERMYRA_COLOR="256")),
        ("long",50,160,dict(TERMYRA_COLOR="truecolor",TERMYRA_BACKGROUND="dark",GAME_TITLE="A"*48)),
    ):
        with ExitStack() as stack:
            term=Terminal(stack,"127.0.0.1:8080",**settings)
            term.expect("Account online")
            term.resize(rows,cols)
            while select.select([term.master],[],[],.1)[0]:
                term.read()
            divider = min(rows-4,33)+max(0,rows-37)//2
            assert "[Enter] Select" in term.screen.display[divider+2]
            assert "[S] Change server" in term.screen.display[divider+1] and ORIGIN in term.screen.display[divider+1]
            os.write(term.master,b"\x1b[B")
            capture(term,name,"> [C] Create account")
            cell=next(c for row in term.screen.buffer.values() for c in row.values() if c.data==">")
            if name=="mono":
                assert cell.reverse and cell.fg==cell.bg=="default"
            elif not os.getenv("NO_COLOR"):
                assert not cell.reverse and cell.bg!="default" and cell.fg!="default"
            if "TERMYRA_ASCII" in settings:
                assert all(line.isascii() for line in term.screen.display)
            os.write(term.master,b"\x1b[A\r")
            term.expect("Username or email")
            os.write(term.master,b"Draft")
            term.expect("Draft")
            term.resize(10,28)
            term.expect("Resize")
            term.resize(18,38)
            term.expect("Draft","Remember")
            os.write(term.master,b"\x1b[D\x7f")
            term.expect("Drat")
            os.write(term.master,b"\x1b")
            term.expect("[L] Log in")
            term.quit()


def exercise(hardcore):
    # All clients share one source address. This journey now has more than
    # 30 POSTs. Cross the real source window before the final recovery burst.
    recovery_window=time.monotonic()+61
    with tempfile.TemporaryDirectory() as profile, ExitStack() as stack:
        for args in [("--server",ORIGIN,"--ca",CA,"--save-server"),()]:
            term=Terminal(stack,None,args=args,XDG_CONFIG_HOME=profile)
            term.expect("[L] Log in")
            term.expect("Account online")
            term.quit()
        directory=json.loads(Path(profile,"termyra/connection.json").read_text())
        assert set(directory)=={"entries","selected"}
        assert directory["entries"][directory["selected"]]=={"server":ORIGIN,"name":"","ca":str(Path(CA).resolve())}
    for realm in ["normal", "hardcore"]:
        from websockets.exceptions import InvalidStatus
        try:
            with connect(f"wss://{ORIGIN[8:]}/realms/{realm}/ws", origin="https://invalid.test", ssl=ssl.create_default_context(cafile=CA), open_timeout=5):
                raise AssertionError("Unexpected WebSocket origin accepted")
        except InvalidStatus as error:
            assert error.response.status_code==403
        with connect(f"wss://{ORIGIN[8:]}/realms/{realm}/ws", origin=ORIGIN,
                     ssl=ssl.create_default_context(cafile=CA), open_timeout=5) as ws:
            ws.send(json.dumps({"type":"hello","version":1}))
            assert json.loads(ws.recv(timeout=5))["realm"] == "local-" + realm

    for trusted in [False, True]:
        with ExitStack() as stack:
            if trusted:
                os.environ["ACCOUNT_CA"] = CA
            else:
                os.environ.pop("ACCOUNT_CA", None)
            storage = dict(TERMYRA_CREDENTIAL_STORE="auto", DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent",
                           XDG_STATE_HOME=stack.enter_context(tempfile.TemporaryDirectory()))
            if os.getenv("TEST_KEYRING"):
                storage = dict(TERMYRA_CREDENTIAL_STORE="system")
            term = Terminal(stack, "127.0.0.1:8080", **storage, TERMYRA_COLOR="truecolor", TERMYRA_BACKGROUND="dark")
            if not trusted:
                capture(term,"failure","Unavailable")
            if trusted:
                capabilities()
                with ExitStack() as isolated:
                    ordinary=Terminal(isolated,None,args=("--server",ORIGIN,"--ca",CA),TERMYRA_CREDENTIAL_STORE="system",DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent")
                    ordinary.expect("Account online")
                    os.write(ordinary.master,b"C")
                    ordinary.expect("> Username","Account online")
                    os.write(ordinary.master,b"\x1b")
                    ordinary.expect("[L] Log in")
                    os.write(ordinary.master,b"L")
                    capture(ordinary,"keyring","[ ] Remember me","unavailable","Account online")
                    os.write(ordinary.master,b"\t\t")
                    ordinary.expect("> [ Log in ]")
                    os.write(ordinary.master,b"\x1b")
                    ordinary.expect("[L] Log in")
                    ordinary.quit()
                capture(term,"menu","[L] Log in","Account online")
                os.write(term.master,b"\x1b[B\x1b[B\r")
                term.expect("SETTINGS","Reduced motion")
                os.write(term.master,b"\x1b")
                term.expect("> [P] Settings")
                os.write(term.master,b"\x1b[A\x1b[A")
                term.expect("> [L] Log in")
                os.write(term.master,b"\r")
                capture(term,"login","Username or email","Forgot password")
                os.write(term.master,b"MissingUser\rincorrect-password\r")
                capture(term,"invalid","Check your username","****")
                assert b"incorrect-password" not in term.output
                os.write(term.master,b"\x1b")
                term.expect("[L] Log in")
                os.write(term.master,b"l\x1b[Z\r")
                capture(term,"verification","> Email","Resend code")
                os.write(term.master,b"\x1b[Z\r")
                capture(term,"resend","Resend code","> Email","Password")
                os.write(term.master,b"\x1b")
                term.expect("Verify email","> Email","Email code")
                os.write(term.master,b"\x1b")
                term.expect("Username or email")
                os.write(term.master,b"\x1b[Z\x1b[Z\r")
                capture(term,"recovery","Forgot password","Reset password")
                os.write(term.master,b"\x1b[Z\r")
                capture(term,"reset","Reset password","New password")
                for label in ("Forgot password","Username or email","[L] Log in"):
                    os.write(term.master,b"\x1b")
                    term.expect(label)
                os.write(term.master,b"\x1b[B")
                term.expect("> [C] Create account")
                name, email, password = identity()
                term.resize(15, 46)
                term.expect("─"*46,"> [C] Create account","[Enter] Select")
                os.write(term.master,b"\r")
                capture(term,"registration","Create account","> Username")
                os.write(term.master,f"{name}\r{email}\r{password}\r".encode())
                term.expect("Check your inbox")
                code = mail_code(email)
                os.write(term.master,f"{password}\r{code}\r".encode())
                term.expect("Email verified.")
                os.write(term.master,b"l")
                view=term.expect("Username or email","Remember")
                term.resize(30,100)
                term.expect("Username or email","Remember")
                remember="unavailable" not in view and "storage unavailable" not in view
                assert remember
                assert ("local file" in view) == (not os.getenv("TEST_KEYRING"))
                if remember:
                    os.write(term.master,b"\t\t ")
                    if "local file" in view:
                        term.expect("not encrypted","> Cancel")
                        os.write(term.master,b"\t\r")
                    term.expect("[x] Remember me")
                    os.write(term.master,b"\x1b[Z\x1b[Z")
                os.write(term.master,f"{name.lower()}\r{password}\r".encode())
                capture(term,"ashenfall","Choose a realm","Available","Ashenfall","Normal rules","@"+name,"Account online")
                os.write(term.master,b"\x1b[B")
                capture(term,"realms","> Blackmarsh","Death is permanent")
                term.resize(24,80)
                capture(term,"compact","> Blackmarsh","Death is permanent","REALM","RULESET","STATE")
                y=next(i for i,line in enumerate(term.screen.display) if "> Blackmarsh" in line)
                line=term.screen.display[y]
                if not os.getenv("NO_COLOR"):
                    assert term.screen.buffer[y][line.index(">")].bg != term.screen.buffer[y][line.index("│")].bg
                term.resize(40,120)
                capture(term,"large","> Blackmarsh","Death is permanent")
                term.resize(18,38)
                capture(term,"stacked","> Blackmarsh","Death is permanent")
                term.resize(24,80)
                term.expect("> Blackmarsh","Death is permanent")
                os.write(term.master,b"\x1b")
                capture(term,"account","Log out everywhere","@"+name)
                os.write(term.master,b"\x1b")
                term.expect("> Blackmarsh")
                for digit, label in [(b"\x1b[A\r","Ashenfall"),(b"2","Blackmarsh")]:
                    term.expect("Blackmarsh","Available")
                    os.write(term.master,digit)
                    capture(term,("normal" if label=="Ashenfall" else "hardcore"),label,"Realm online","@"+name,"Characters   0/5 active","No active characters.")
                    os.write(term.master,b"a")
                    term.expect("No archived characters.")
                    os.write(term.master,b"a")
                    term.expect("No active characters.")
                    os.write(term.master,b"\x1b")
                    term.expect("Ashenfall","Available")
                if remember:
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
                    saved = None
                    if "XDG_STATE_HOME" in storage:
                        saved = Path(storage["XDG_STATE_HOME"],"termyra/credentials",hashlib.sha256((ORIGIN+"#ca="+hashlib.sha256(Path(CA).read_bytes()).hexdigest()).encode()).hexdigest())
                        assert saved.stat().st_mode & 0o777 == 0o600
                        before = saved.read_bytes()
                        untrusted = Terminal(stack,None,args=("--server",ORIGIN),**storage)
                        untrusted.expect("Account offline", absent=("Cannot restore session","Choose a realm"))
                        untrusted.quit()
                        assert saved.read_bytes() == before
                    term=Terminal(stack,"127.0.0.1:8080",**storage)
                    term.expect("Choose a realm","Ashenfall","Available","@"+name)
                    if saved:
                        rotated = saved.read_bytes()
                        assert len(rotated)==32 and rotated!=before
                    os.write(term.master,b"\x1b")
                    term.expect("Quit game","Log out everywhere")
                    term.quit()
                    term=Terminal(stack,"127.0.0.1:8080",**storage)
                    term.expect("Choose a realm","Ashenfall","Available","@"+name)
                    if saved:
                        previous, rotated = rotated, saved.read_bytes()
                        assert len(rotated)==32 and rotated!=previous
                    print("Native restart restored after Ctrl+C and Quit game")
                os.write(term.master,b"l")
                term.expect("Signed out.")
                if saved:
                    assert not saved.exists()
                    with open(saved,"xb",opener=lambda path,flags:os.open(path,flags,0o600)) as token:
                        token.write(rotated)
                    revoked=Terminal(stack,"127.0.0.1:8080",**storage)
                    revoked.expect("Session ended")
                    revoked.quit()
                    assert not saved.exists()
                os.write(term.master,f"l\x1b[Z\x1b[Z\r{email}\r".encode())
                term.expect("If eligible")
                new_password = identity()[2]
                recovery = mail_code(email,subject="Reset your password")
                os.write(term.master,f"{new_password}\r{recovery}\r".encode())
                term.expect("Password changed.")
                assert new_password.encode() not in term.output and recovery.encode() not in term.output
                assert password.encode() not in term.output and code.encode() not in term.output
            term.quit()

        with tempfile.TemporaryDirectory() as home, sync_playwright() as pw:
            if trusted:
                trust_local_ca(home)
            def launch():
                env={k:v for k,v in os.environ.items() if not k.endswith(("_TEST_URL","_SERVICE_KEY"))}
                browser = pw.chromium.launch_persistent_context(
                    str(Path(home,"profile")),executable_path=os.getenv("CHROMIUM_PATH"),
                    env=dict(env,HOME=home,XDG_CONFIG_HOME=home),viewport={"width":360,"height":640})
                page=browser.pages[0]
                page.set_default_timeout(20000)
                return browser,page
            browser,page=launch()
            try:
                page.goto(ORIGIN)
            except Error as error:
                assert not trusted and "ERR_CERT_AUTHORITY_INVALID" in str(error), error
            else:
                assert trusted
                visible(page,"Account online")
                screenshot(page, path=OUT/"menu.png",full_page=True)
                page.set_viewport_size({"width":1200,"height":760})
                screenshot(page, path=OUT/"desktop.png")
                assert page.locator("button").all_text_contents()==["Log in","Create account","Settings","Version"]
                before=page.locator("pre").text_content()
                assert all(s not in before for s in ("▀","▒","▥","╱"))
                page.wait_for_timeout(300)
                assert page.locator("pre").text_content()==before
                button(page,"Settings").click()
                visible(page,"Reduced motion")
                press(page,"Escape")
                assert page.evaluate("document.activeElement.textContent")=="Settings"
                button(page,"Version").click()
                visible(page,"TERMYRA / VERSION")
                press(page,"Escape")
                page.keyboard.press("Shift+C")
                page.get_by_label("Username",exact=True).wait_for()
                page.keyboard.press("Escape")
                page.keyboard.press("l")
                page.get_by_label("Username or email").wait_for()
                visible(page,"* Account online")
                page.keyboard.press("Escape")
                page.keyboard.press("ArrowDown")
                assert page.evaluate("document.activeElement.textContent")=="Create account"
                page.keyboard.press("ArrowUp")
                page.keyboard.press("Enter")
                assert page.evaluate("document.activeElement.autocomplete")=="username"
                screenshot(page, path=OUT/"login.png")
                page.keyboard.type("DraX")
                page.keyboard.press("Backspace")
                page.keyboard.type("ft")
                page.keyboard.press("Control+a")
                page.keyboard.press("Control+c")
                page.keyboard.press("Backspace")
                page.keyboard.press("Control+v")
                assert page.evaluate("document.activeElement.value")=="Draft"
                page.set_viewport_size({"width":360,"height":640})
                assert page.evaluate("document.activeElement.value")=="Draft"
                page.keyboard.press("Tab")
                page.keyboard.type("incorrect-password")
                assert page.evaluate("document.activeElement.type")=="password"
                page.keyboard.press("Enter")
                page.locator("output").filter(has_text="Connecting").wait_for()
                screenshot(page, path=OUT/"pending.png",full_page=True)
                visible(page,"Check your username")
                screenshot(page, path=OUT/"invalid.png",full_page=True)
                page.keyboard.press("Escape")
                page.keyboard.press("Enter")
                for action,screen in [("Verify email","verification"),("Resend code","resend"),("Forgot password","recovery"),("Reset password","reset")]:
                    page.get_by_role("button",name=action).press("Enter")
                    screenshot(page, path=OUT/(screen+".png"),full_page=True)
                    if screen in ("resend","reset"):
                        page.keyboard.press("Escape")
                        page.keyboard.press("Escape")
                page.keyboard.press("Escape")
                name, email, password = identity()
                page.get_by_role("button", name="Create account").press("Enter")
                screenshot(page, path=OUT/"registration.png",full_page=True)
                for value in [name, email, password]:
                    page.keyboard.type(value,delay=12)
                    page.keyboard.press("Tab")
                with page.expect_response("**/api/v1/auth/register") as registration:
                    page.keyboard.press("Enter")
                assert registration.value.status == 204, registration.value.status
                visible(page,"Check your inbox.")
                assert page.evaluate("document.activeElement.autocomplete")=="current-password"
                page.keyboard.type(password,delay=12)
                page.keyboard.press("Tab")
                assert page.evaluate("document.activeElement.autocomplete")=="one-time-code"
                page.keyboard.type(mail_code(email),delay=12)
                assert page.evaluate("document.activeElement.value.length")==32
                with page.expect_response("**/api/v1/auth/verify-email") as verification:
                    page.keyboard.press("Enter")
                assert verification.value.status==204,verification.value.status
                visible(page,"Email verified.")
                page.get_by_role("button", name="Log in").press("Enter")
                page.get_by_label("Username or email").fill(name.lower())
                page.keyboard.press("Tab")
                page.keyboard.type(password,delay=12)
                assert not page.get_by_role("checkbox").is_checked()
                page.keyboard.press("Tab")
                page.keyboard.press("Space")
                assert page.get_by_role("checkbox").is_checked()
                page.keyboard.press("Tab")
                with page.expect_response(ORIGIN+"/api/v1/auth/login") as login_response:
                    page.keyboard.press("Enter")
                assert login_response.value.status==204,login_response.value.status
                visible(page,"Choose a realm")
                browser.close()
                browser,page=launch()
                page.goto(ORIGIN)
                visible(page,"Choose a realm")
                print("Browser restart restored from HttpOnly cookie")
                page.reload()
                visible(page,"Choose a realm")
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                screenshot(page, path=OUT/"ashenfall.png",full_page=True)
                page.keyboard.press("ArrowDown")
                visible(page,"Death is permanent.")
                assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
                screenshot(page, path=OUT/"compact.png",full_page=True)
                page.set_viewport_size({"width":1200,"height":760})
                assert page.evaluate("document.activeElement.getAttribute('aria-pressed')")=="true"
                visible(page,"@"+name)
                screenshot(page, path=OUT/"realms.png")
                row=page.locator('button[aria-pressed=true]')
                assert row.bounding_box()["width"] < 600
                press(page,"r")
                page.locator("button[aria-pressed=true]").filter(has_text="Blackmarsh").wait_for()
                page.keyboard.press("a")
                page.get_by_role("button", name="Return to realms").wait_for()
                page.keyboard.press("Escape")
                visible(page,"Choose a realm")
                page.keyboard.press("Escape")
                screenshot(page, path=OUT/"account.png",full_page=True)
                page.get_by_role("button",name="Return to realms").press("Enter")
                for label in ["Ashenfall","Blackmarsh"]:
                    page.get_by_role("button",name=label+" · Available").press("Enter")
                    visible(page,"/ "+label)
                    visible(page,"No active characters.")
                    visible(page,"* Realm online")
                    visible(page,"@"+name)
                    screenshot(page, path=OUT/(("normal" if label=="Ashenfall" else "hardcore")+".png"),full_page=True)
                    page.keyboard.press("a")
                    visible(page,"No archived characters.")
                    page.keyboard.press("a")
                    visible(page,"No active characters.")
                    if label=="Blackmarsh":
                        page.keyboard.press("q")
                        for step in ("Choose Race","Choose Class"):
                            visible(page,step)
                            page.keyboard.press("Enter")
                        page.get_by_label("Name",exact=True).fill("Storm Haven")
                        button(page,"Review").click()
                        visible(page,"Hardcore")
                        screenshot(page, path=OUT/"permanence.png")
                        press(page,"Escape")
                        assert page.get_by_label("Name",exact=True).input_value()=="Storm Haven"
                        button(page,"Review").click()
                        visible(page,"Create Storm Haven?")
                        page.keyboard.press("x")
                        visible(page,"No active characters.")
                    press(page,"Escape")
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                browser.set_offline(True)
                press(page,"r")
                visible(page,"Unavailable. Press R")
                screenshot(page, path=OUT/"failure.png",full_page=True)
                browser.set_offline(False)
                press(page,"r")
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                from .sessions import login, session
                active = login(email,password)
                with ExitStack() as native:
                    term=Terminal(native,"127.0.0.1:8080")
                    term.expect("[L] Log in")
                    os.write(term.master,f"l{email}\r{password}\r".encode())
                    for digit,label in [(b"1","Ashenfall"),(b"2","Blackmarsh")]:
                        term.expect("Blackmarsh","Available")
                        os.write(term.master,digit)
                        term.expect(label,"Realm online","No active characters.")
                        os.write(term.master,b"a")
                        term.expect("No archived characters.")
                        os.write(term.master,b"a")
                        term.expect("No active characters.")
                        if digit==b"1":
                            os.write(term.master,b"\x1b")
                    os.write(term.master,b"q")
                    for step in ("Choose Race","Choose Class"):
                        term.expect(step)
                        os.write(term.master,b"\r")
                    term.expect("Character identity")
                    os.write(term.master,b"Storm Haven\r\r\r")
                    capture(term,"permanence","Create Storm Haven?","Hardcore","[Y] Create")
                    hardcore.send_signal(signal.SIGINT)
                    hardcore.wait(5)
                    term.expect("Connection lost","Ashenfall","LAST SEEN","Available")
                    os.write(term.master,b"r")
                    term.expect("Offline")
                    os.write(term.master,b"2")
                    capture(term,"offline","Realm offline","Available","Death is permanent")
                    os.write(term.master,b"1")
                    term.expect("Ashenfall","Realm online","No active characters.")
                    button(page,"Refresh").click()
                    ready(page)
                    page.get_by_role("button",name="Blackmarsh · Offline").click()
                    assert not button(page,"Join").count()
                    screenshot(page, path=OUT/"offline.png")
                    from . import characters
                    characters.exercise(page,term,capture,OUT)
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
                time.sleep(max(0,recovery_window-time.monotonic()))
                page.get_by_role("button",name="Account").click()
                page.get_by_role("button", name="Log out",exact=True).press("Enter")
                visible(page,"Signed out.")
                page.get_by_role("button",name="Log in").press("Enter")
                page.get_by_role("button", name="Forgot password").press("Enter")
                page.keyboard.type(email)
                page.keyboard.press("Enter")
                visible(page,"If eligible")
                new_password=identity()[2]
                page.keyboard.type(new_password)
                page.keyboard.press("Tab")
                page.keyboard.type(mail_code(email,subject="Reset your password"))
                page.keyboard.press("Enter")
                visible(page,"Password changed.")
                assert session(active)==401
                first,second=login(name,new_password),login(email,new_password)
                page.get_by_role("button",name="Log in").click()
                page.keyboard.type(email)
                page.keyboard.press("Tab")
                page.keyboard.type(new_password)
                page.keyboard.press("Enter")
                visible(page,"@"+name)
                assert session(second,"DELETE")==204 and session(first)==401
                button(page,"Refresh").click()
                ready(page)
                visible(page,"Session ended. Log in again.")
                assert "@"+name not in page.locator("pre").text_content()
                screenshot(page, path=OUT/"expired.png")
                print("Shared browser and terminal identity, reset and logout everywhere passed")
            browser.close()
    if os.environ["TERMYRA_CAPTURE"] == "1":
        from preview import review_index
        review_index()
    print("HTTPS, untrusted CA rejection and both WSS routes passed")

def trust_local_ca(home):
    store = Path(home, ".pki/nssdb")
    store.mkdir(parents=True)
    tool = ["certutil", "-d", "sql:" + str(store)]
    subprocess.run(tool + ["-N", "--empty-password"], check=True)
    subprocess.run(tool + ["-A", "-n","local","-t","C,,","-i",CA], check=True)


def inspect_directory(name,password,last):
    """Navigate a real nine-entry directory, including the longest legal label."""
    with ExitStack() as stack:
        term=Terminal(stack,None,args=("--server",ORIGIN,"--ca",CA),TERMYRA_BACKGROUND="dark")
        term.expect("[L] Log in")
        os.write(term.master,f"l{name}\r{password}\r".encode())
        term.expect("Ashenfall","East")
        term.resize(18,38)
        capture(term,"dense","Ashenfall","East")
        os.write(term.master,b"9")
        capture(term,"scroll","> The western","Realm offline","Normal rules")
        os.write(term.master,b"\x03")
        assert term.child.wait(5)==0
    with tempfile.TemporaryDirectory() as home,sync_playwright() as pw:
        trust_local_ca(home)
        browser=pw.chromium.launch_persistent_context(
            str(Path(home,"profile")),executable_path=os.getenv("CHROMIUM_PATH"),
            env={k:v for k,v in dict(os.environ,HOME=home,XDG_CONFIG_HOME=home).items() if not k.endswith(("_TEST_URL","_SERVICE_KEY"))},
            viewport={"width":1024,"height":640})
        page=browser.pages[0]
        page.goto(ORIGIN)
        visible(page,"Signed out  ● Account online")
        page.keyboard.press("l")
        assert page.evaluate("document.activeElement.autocomplete==='username' && !document.activeElement.value")
        page.get_by_label("Username or email").fill(name)
        press(page, "Tab")
        field=page.locator('input[type="password"]')
        field.fill(password)
        with page.expect_response(ORIGIN+"/api/v1/auth/login") as login:
            field.press("Enter")
        assert login.value.status==204,login.value.status
        visible(page,"Choose a realm")
        screenshot(page, path=OUT/"dense.png")
        page.set_viewport_size({"width":320,"height":640})
        # The same realm buttons exist before the asynchronous resize repaint.
        expect(page.locator("canvas")).to_have_js_property("clientWidth", 320)
        press(page,"9")
        selected = button(page,last+" · Offline")
        expect(selected).to_be_focused()
        expect(selected).to_have_attribute("aria-pressed", "true")
        width, viewport = page.evaluate("[document.documentElement.scrollWidth, innerWidth]")
        assert width <= viewport, f"Directory width {width}px exceeds {viewport}px viewport"
        screenshot(page, path=OUT/"scroll.png",full_page=True)
        press(page,"r")
        button(page,last+" · Offline").wait_for()
        assert not button(page,"Join").count()
        browser.close()
