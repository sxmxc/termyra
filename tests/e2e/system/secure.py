"""Run against isolated services and Caddy, with a disposable NSS trust store."""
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
from playwright.sync_api import Error, sync_playwright
from websockets.sync.client import connect
from support.runtime import Terminal
from support.gallery import terminal_html, review_gallery
from .registration import identity, mail_code

ORIGIN = os.environ["ACCOUNT_ORIGIN"]
CA = os.environ["ACCOUNT_CA"]
os.environ["ACCOUNT_ORIGIN"] = ORIGIN

OUT=Path("target/review")
if os.environ["SUD_CAPTURE"] == "1":
    OUT.mkdir(parents=True,exist_ok=True)

def capture(term,name,*labels):
    term.expect(*labels)
    while select.select([term.master],[],[],.08)[0]:
        term.read()
    view = term.expect(*labels)
    if os.environ["SUD_CAPTURE"] == "1":
        (OUT/(name+".txt")).write_text(view+"\n")
        (OUT/(name+".html")).write_text(terminal_html(term.screen, light=name in ("mono","light")))

def capabilities():
    for name, rows, cols, settings in (
        ("ansi",24,80,dict(SUD_COLOR="ansi",SUD_ASCII="1")),
        ("light",24,80,dict(SUD_COLOR="truecolor",SUD_BACKGROUND="light")),
        ("mono",30,100,dict(NO_COLOR="1",SUD_ASCII="1")),
        ("wide",40,120,dict(SUD_COLOR="256")),
        ("long",50,160,dict(SUD_COLOR="truecolor",SUD_BACKGROUND="dark",GAME_TITLE="A"*48)),
    ):
        with ExitStack() as stack:
            term=Terminal(stack,"127.0.0.1:8080",**settings)
            term.expect("Account online")
            term.resize(rows,cols)
            while select.select([term.master],[],[],.1)[0]:
                term.read()
            assert "[Enter] Select" in term.screen.display[-1]
            os.write(term.master,b"\x1b[B")
            capture(term,name,"> [C] Create account")
            cell=next(c for row in term.screen.buffer.values() for c in row.values() if c.data==">")
            if name=="mono":
                assert cell.reverse and cell.fg==cell.bg=="default"
            elif not os.getenv("NO_COLOR"):
                assert not cell.reverse and cell.bg!="default" and cell.fg!="default"
            if "SUD_ASCII" in settings:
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
            term.expect("Main menu")
            term.quit()


def exercise(hardcore):
    # All clients share one source address. This journey now has more than
    # 30 POSTs. Cross the real source window before the final recovery burst.
    recovery_window=time.monotonic()+61
    with tempfile.TemporaryDirectory() as profile, ExitStack() as stack:
        for args in [("--server",ORIGIN,"--ca",CA,"--save-server"),()]:
            term=Terminal(stack,None,args=args,XDG_CONFIG_HOME=profile)
            term.expect("Main menu")
            term.expect("Account online")
            term.quit()
        assert set(json.loads(Path(profile,"sud/connection.json").read_text()))=={"server","ca"}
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
            term = Terminal(stack, "127.0.0.1:8080", SUD_COLOR="truecolor", SUD_BACKGROUND="dark")
            if not trusted:
                capture(term,"failure","Unavailable")
            if trusted:
                capabilities()
                with ExitStack() as isolated:
                    ordinary=Terminal(isolated,None,args=("--server",ORIGIN,"--ca",CA),DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent")
                    ordinary.expect("Account online")
                    os.write(ordinary.master,b"C")
                    ordinary.expect("> Username","Account online")
                    os.write(ordinary.master,b"\x1b")
                    ordinary.expect("Main menu")
                    os.write(ordinary.master,b"L")
                    capture(ordinary,"keyring","[ ] Remember me","secure storage unavailable","Account online")
                    os.write(ordinary.master,b"\t\t")
                    ordinary.expect("> [ Log in ]")
                    os.write(ordinary.master,b"\x1b")
                    ordinary.expect("Main menu")
                    ordinary.quit()
                capture(term,"menu","Main menu","Account online")
                os.write(term.master,b"\r")
                capture(term,"login","Username or email","Forgot password")
                os.write(term.master,b"MissingUser\rincorrect-password\r")
                capture(term,"invalid","Check your username","****")
                assert b"incorrect-password" not in term.output
                os.write(term.master,b"\x1b")
                term.expect("Main menu")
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
                for label in ("Forgot password","Username or email","Main menu"):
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
                remember="no keyring" not in view and "storage unavailable" not in view
                if os.getenv("TEST_KEYRING"): assert remember
                if remember:
                    os.write(term.master,b"\t\t ")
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
                    term=Terminal(stack,"127.0.0.1:8080")
                    term.expect("Choose a realm","Ashenfall","Available","@"+name)
                    print("Native restart restored from OS credentials")
                os.write(term.master,b"l")
                term.expect("Signed out.")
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
                page.wait_for_function("document.querySelector('[role=status]')?.textContent === ''")
                screenshot(page, path=OUT/"menu.png",full_page=True)
                page.set_viewport_size({"width":1200,"height":760})
                screenshot(page, path=OUT/"desktop.png")
                page.keyboard.press("Shift+C")
                page.get_by_label("Username",exact=True).wait_for()
                page.keyboard.press("Escape")
                page.keyboard.press("l")
                page.get_by_label("Username or email").wait_for()
                page.get_by_text("* Account online").wait_for()
                page.keyboard.press("Escape")
                page.keyboard.press("ArrowDown")
                assert page.evaluate("document.activeElement.textContent")=="Create account"
                page.keyboard.press("ArrowUp")
                page.keyboard.press("Enter")
                assert page.evaluate("document.activeElement.autocomplete")=="username"
                screenshot(page, path=OUT/"login.png")
                page.keyboard.type("Draft")
                page.set_viewport_size({"width":360,"height":640})
                assert page.evaluate("document.activeElement.value")=="Draft"
                page.keyboard.press("Tab")
                page.keyboard.type("incorrect-password")
                assert page.evaluate("document.activeElement.type")=="password"
                page.keyboard.press("Enter")
                page.get_by_text("Connecting…",exact=True).wait_for()
                screenshot(page, path=OUT/"pending.png",full_page=True)
                page.get_by_text("Check your username",exact=False).wait_for()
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
                page.get_by_text("Check your inbox.",exact=False).wait_for()
                assert page.evaluate("document.activeElement.autocomplete")=="current-password"
                page.keyboard.type(password,delay=12)
                page.keyboard.press("Tab")
                assert page.evaluate("document.activeElement.autocomplete")=="one-time-code"
                page.keyboard.type(mail_code(email),delay=12)
                assert page.evaluate("document.activeElement.value.length")==32
                with page.expect_response("**/api/v1/auth/verify-email") as verification:
                    page.keyboard.press("Enter")
                assert verification.value.status==204,verification.value.status
                page.get_by_text("Email verified.").wait_for()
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
                page.get_by_text("Choose a realm",exact=True).wait_for()
                browser.close()
                browser,page=launch()
                page.goto(ORIGIN)
                page.get_by_text("Choose a realm",exact=True).wait_for()
                print("Browser restart restored from HttpOnly cookie")
                page.reload()
                page.get_by_text("Choose a realm",exact=True).wait_for()
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                page.get_by_text("@"+name,exact=True).wait_for()
                screenshot(page, path=OUT/"ashenfall.png",full_page=True)
                page.keyboard.press("ArrowDown")
                page.get_by_text("Death is permanent.",exact=False).wait_for()
                assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
                screenshot(page, path=OUT/"compact.png",full_page=True)
                page.set_viewport_size({"width":1200,"height":760})
                assert page.evaluate("document.activeElement.getAttribute('aria-pressed')")=="true"
                screenshot(page, path=OUT/"realms.png")
                assert page.evaluate("""() => {
                    const row=document.querySelector('[aria-pressed=true]');
                    return row.getBoundingClientRect().right < document.querySelector('.directory section').getBoundingClientRect().left
                        && [...row.children].every((c,i)=>c.getBoundingClientRect().left===document.querySelector('.columns').children[i].getBoundingClientRect().left);
                }""")
                page.keyboard.press("r")
                page.locator(".rows button[aria-pressed=true]").filter(has_text="Blackmarsh").wait_for()
                page.keyboard.press("a")
                page.get_by_role("button", name="Return to realms").wait_for()
                page.keyboard.press("Escape")
                page.get_by_text("Choose a realm",exact=True).wait_for()
                page.keyboard.press("Escape")
                screenshot(page, path=OUT/"account.png",full_page=True)
                page.get_by_role("button",name="Return to realms").press("Enter")
                for label in ["Ashenfall","Blackmarsh"]:
                    page.get_by_role("button",name=label+" · Available").press("Enter")
                    page.get_by_text("/ "+label,exact=True).wait_for()
                    page.get_by_text("No active characters.").wait_for()
                    page.get_by_text("* Realm online").wait_for()
                    page.get_by_text("@"+name).wait_for()
                    screenshot(page, path=OUT/(("normal" if label=="Ashenfall" else "hardcore")+".png"),full_page=True)
                    page.keyboard.press("a")
                    page.get_by_text("No archived characters.").wait_for()
                    page.keyboard.press("a")
                    page.get_by_text("No active characters.").wait_for()
                    if label=="Blackmarsh":
                        page.keyboard.press("q")
                        for step in ("Choose Race","Choose Class"):
                            page.get_by_text(step,exact=True).wait_for()
                            page.keyboard.press("Enter")
                        page.get_by_label("Name",exact=True).fill("Storm Haven")
                        page.keyboard.press("Enter")
                        page.get_by_text("Hardcore · death archives permanently.").wait_for()
                        screenshot(page, path=OUT/"permanence.png")
                        page.keyboard.press("Enter")
                        assert page.get_by_label("Name",exact=True).input_value()=="Storm Haven"
                        page.keyboard.press("Enter")
                        page.get_by_text("Create Storm Haven?").wait_for()
                        page.keyboard.press("x")
                        page.get_by_text("No active characters.").wait_for()
                    page.get_by_role("button",name="Return to realms").press("Enter")
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                browser.set_offline(True)
                page.get_by_role("button",name="Refresh realms").press("Enter")
                page.get_by_text("Directory unavailable.",exact=False).wait_for()
                screenshot(page, path=OUT/"failure.png",full_page=True)
                browser.set_offline(False)
                page.get_by_role("button",name="Refresh realms").press("Enter")
                page.get_by_role("button",name="Blackmarsh · Available").wait_for()
                from .sessions import login, session
                active = login(email,password)
                with ExitStack() as native:
                    term=Terminal(native,"127.0.0.1:8080")
                    term.expect("Main menu")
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
                    term.expect("Connection lost","Ashenfall","Available")
                    os.write(term.master,b"r")
                    term.expect("Offline")
                    os.write(term.master,b"2")
                    capture(term,"offline","Realm offline","Available","Death is permanent")
                    os.write(term.master,b"1")
                    term.expect("Ashenfall","Realm online","No active characters.")
                    page.get_by_role("button",name="Refresh realms").click()
                    page.get_by_role("button",name="Blackmarsh · Offline").click()
                    assert page.get_by_role("button",name="Join realm").is_disabled()
                    screenshot(page, path=OUT/"offline.png")
                    from . import characters
                    characters.exercise(page,term,capture,OUT)
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
                time.sleep(max(0,recovery_window-time.monotonic()))
                page.get_by_role("button",name="Account").click()
                page.get_by_role("button", name="Log out",exact=True).press("Enter")
                page.get_by_text("Signed out.").wait_for()
                page.get_by_role("button",name="Log in").press("Enter")
                page.get_by_role("button", name="Forgot password").press("Enter")
                page.keyboard.type(email)
                page.keyboard.press("Enter")
                page.get_by_text("If eligible",exact=False).wait_for()
                new_password=identity()[2]
                page.keyboard.type(new_password)
                page.keyboard.press("Tab")
                page.keyboard.type(mail_code(email,subject="Reset your password"))
                page.keyboard.press("Enter")
                page.get_by_text("Password changed.",exact=False).wait_for()
                assert session(active)==401
                first,second=login(name,new_password),login(email,new_password)
                page.get_by_role("button",name="Log in").click()
                page.keyboard.type(email)
                page.keyboard.press("Tab")
                page.keyboard.type(new_password)
                page.keyboard.press("Enter")
                page.get_by_text("@"+name).wait_for()
                assert session(second,"DELETE")==204 and session(first)==401
                page.get_by_role("button",name="Refresh realms").click()
                page.get_by_text("Session ended. Log in again.").wait_for()
                assert not page.get_by_text("@"+name).count()
                screenshot(page, path=OUT/"expired.png")
                print("Shared browser and terminal identity, reset and logout everywhere passed")
            browser.close()
    if os.environ["SUD_CAPTURE"] == "1":
        review_gallery(Path(os.getenv("REVIEW_BASELINE","target/before")), OUT)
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
        term=Terminal(stack,None,args=("--server",ORIGIN,"--ca",CA),SUD_BACKGROUND="dark")
        term.expect("Main menu")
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
        page.get_by_text("* Account online").wait_for()
        page.keyboard.press("l")
        assert page.evaluate("document.activeElement.autocomplete==='username' && !document.activeElement.value")
        page.get_by_label("Username or email").fill(name)
        field=page.locator('input[type="password"]')
        field.fill(password)
        with page.expect_response(ORIGIN+"/api/v1/auth/login") as login:
            field.press("Enter")
        assert login.value.status==204,login.value.status
        page.get_by_text("Choose a realm",exact=True).wait_for()
        screenshot(page, path=OUT/"dense.png")
        page.set_viewport_size({"width":320,"height":640})
        page.keyboard.press("End")
        page.get_by_role("heading",name=last,exact=True).wait_for()
        assert page.evaluate("document.querySelector('.rows').scrollTop > 0 && document.documentElement.scrollWidth <= innerWidth")
        screenshot(page, path=OUT/"scroll.png",full_page=True)
        page.keyboard.press("r")
        page.get_by_role("heading",name=last,exact=True).wait_for()
        assert page.get_by_role("button",name="Join realm").is_disabled()
        browser.close()
