"""Run against isolated services and Caddy, with a disposable NSS trust store."""
import json
import os
import ssl
import subprocess
import tempfile
from contextlib import ExitStack
from pathlib import Path
from playwright.sync_api import Error, sync_playwright
from websockets.sync.client import connect
from support.runtime import Terminal
from .registration import identity, mail_code

ORIGIN = os.environ["ACCOUNT_ORIGIN"]
CA = os.environ["ACCOUNT_CA"]
os.environ["ACCOUNT_ORIGIN"] = ORIGIN

OUT=Path("target/review")
OUT.mkdir(parents=True,exist_ok=True)

def capture(term,name,*labels):
    (OUT/(name+".txt")).write_text(term.expect(*labels)+"\n")

def exercise():
    with tempfile.TemporaryDirectory() as profile, ExitStack() as stack:
        for args in [("--server",ORIGIN,"--ca",CA,"--save-server"),()]:
            term=Terminal(stack,None,args=args,XDG_CONFIG_HOME=profile)
            term.expect("Main menu")
            os.write(term.master,b"\r")
            term.expect("Service available")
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
            term = Terminal(stack, "127.0.0.1:8080")
            capture(term,"menu","Main menu")
            if trusted:
                for key,screen,label in [(b"2","verification","Verify email"),(b"4","recovery","Forgot password"),(b"5","reset","Reset password")]:
                    os.write(term.master,key)
                    capture(term,screen,label,"> Email")
                    os.write(term.master,b"\x1b")
                    term.expect("Main menu")
            os.write(term.master,b"\r")
            print(term.expect("Service available" if trusted else "Unavailable"))
            if not trusted: capture(term,"failure","Unavailable")
            if trusted:
                name, email, password = identity()
                term.resize(15, 46)
                os.write(term.master,b"1")
                capture(term,"registration","Create account","> Username")
                os.write(term.master,f"{name}\r{email}\r{password}\r".encode())
                term.expect("Check your inbox")
                code = mail_code(email)
                os.write(term.master,f"{password}\r{code}\r".encode())
                term.expect("Email verified.")
                os.write(term.master,b"l")
                view=term.expect("Username or email","Remember")
                capture(term,"login","Username or email","Remember")
                remember="Remember unavailable" not in view
                if os.getenv("TEST_KEYRING"): assert remember
                if remember:
                    os.write(term.master,b"\x12")
                    term.expect("Remember me [x]")
                os.write(term.master,f"{name.lower()}\r{password}\r".encode())
                capture(term,"realms","Signed in","Log out everywhere","Hardcore · Available")
                os.write(term.master,b"\r")
                capture(term,"account","Session active.")
                for digit, label in [(b"1","Normal"),(b"2","Hardcore")]:
                    term.expect("Hardcore · Available")
                    os.write(term.master,digit)
                    capture(term,label.lower(),"Connected to "+label)
                    os.write(term.master,b"\x1b")
                    term.expect("Normal · Available")
                if remember:
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
                    term=Terminal(stack,"127.0.0.1:8080")
                    term.expect("Signed in","Normal · Available")
                    print("Native restart restored from OS credentials")
                os.write(term.master,b"l")
                term.expect("Signed out.")
                os.write(term.master,f"4{email}\r".encode())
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
                store = Path(home, ".pki/nssdb")
                store.mkdir(parents=True)
                tool = ["certutil", "-d", "sql:" + str(store)]
                subprocess.run(tool + ["-N", "--empty-password"], check=True)
                subprocess.run(tool + ["-A", "-n","local","-t","C,,","-i",CA], check=True)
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
                page.get_by_role("button", name="Check connection").focus()
                page.keyboard.press("Enter")
                page.get_by_text("Service available").wait_for()
                page.screenshot(path=OUT/"menu.png",full_page=True)
                for action,screen in [("Verify email","verification"),("Forgot password","recovery"),("Reset password","reset"),("Log in","login")]:
                    page.get_by_role("button",name=action).press("Enter")
                    page.screenshot(path=OUT/(screen+".png"),full_page=True)
                    page.keyboard.press("Escape")
                name, email, password = identity()
                page.get_by_role("button", name="Create account").press("Enter")
                page.screenshot(path=OUT/"registration.png",full_page=True)
                for value in [name, email, password]:
                    page.keyboard.type(value,delay=12)
                    page.keyboard.press("Tab")
                page.keyboard.press("Enter")
                page.get_by_text("Check your inbox.",exact=False).wait_for()
                page.keyboard.type(password,delay=12)
                page.keyboard.press("Tab")
                page.keyboard.type(mail_code(email),delay=12)
                page.keyboard.press("Enter")
                page.get_by_text("Email verified.").wait_for()
                page.get_by_role("button", name="Log in").press("Enter")
                page.keyboard.type(name.lower())
                page.keyboard.press("Tab")
                page.keyboard.type(password,delay=12)
                assert not page.get_by_role("checkbox").is_checked()
                page.keyboard.press("Tab")
                page.keyboard.press("Space")
                page.keyboard.press("Tab")
                page.keyboard.press("Enter")
                page.get_by_text("Signed in",exact=True).wait_for()
                browser.close()
                browser,page=launch()
                page.goto(ORIGIN)
                page.get_by_text("Signed in",exact=True).wait_for()
                print("Browser restart restored from HttpOnly cookie")
                page.reload()
                page.get_by_text("Signed in",exact=True).wait_for()
                page.get_by_text("Hardcore · Available").wait_for()
                page.screenshot(path=OUT/"realms.png",full_page=True)
                page.get_by_role("button",name="Check session").press("Enter")
                page.get_by_text("Hardcore · Available").wait_for()
                page.screenshot(path=OUT/"account.png",full_page=True)
                for label in ["Normal","Hardcore"]:
                    page.get_by_role("button",name=label+" · Available").press("Enter")
                    page.get_by_text("Connected to "+label).wait_for()
                    page.screenshot(path=OUT/(label.lower()+".png"),full_page=True)
                    page.get_by_text("Return to realms").press("Enter")
                page.get_by_text("Hardcore · Available").wait_for()
                browser.set_offline(True)
                page.get_by_role("button",name="Refresh realms").press("Enter")
                page.get_by_text("Directory unavailable.",exact=False).wait_for()
                page.screenshot(path=OUT/"failure.png",full_page=True)
                browser.set_offline(False)
                page.get_by_role("button",name="Refresh realms").press("Enter")
                page.get_by_text("Hardcore · Available").wait_for()
                page.get_by_role("button", name="Log out",exact=True).press("Enter")
                page.get_by_text("Signed out.").wait_for()
                from .sessions import login, session
                active = login(email,password)
                with ExitStack() as native:
                    term=Terminal(native,"127.0.0.1:8080")
                    term.expect("Main menu")
                    os.write(term.master,f"l{email}\r{password}\r".encode())
                    for digit,label in [(b"1","Normal"),(b"2","Hardcore")]:
                        term.expect("Hardcore · Available")
                        os.write(term.master,digit)
                        term.expect("Connected to "+label)
                        os.write(term.master,b"\x1b")
                    term.expect("Normal · Available")
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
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
                assert session(second,"DELETE")==204 and session(first)==401
                print("Shared browser and terminal identity, reset and logout everywhere passed")
            browser.close()
    print("HTTPS, untrusted CA rejection and both WSS routes passed")
