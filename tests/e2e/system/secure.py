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

def exercise():
    for realm in ["normal", "hardcore"]:
        with connect(f"wss://{ORIGIN[8:]}/{realm}/ws", origin=ORIGIN,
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
            term.expect("Main menu")
            os.write(term.master,b"\r")
            print(term.expect("Service available" if trusted else "Unavailable"))
            if trusted:
                name, email, password = identity()
                term.resize(15, 46)
                os.write(term.master,b"1")
                capture = term.expect("Create account","> Username")
                Path("target/terminal.txt").write_text(capture+"\n")
                os.write(term.master,f"{name}\r{email}\r{password}\r".encode())
                term.expect("Check your inbox")
                code = mail_code(email)
                os.write(term.master,f"{password}\r{code}\r".encode())
                term.expect("Email verified.")
                os.write(term.master,b"l")
                view=term.expect("Username or email","Remember")
                remember="Remember unavailable" not in view
                if os.getenv("TEST_KEYRING"): assert remember
                if remember:
                    os.write(term.master,b"\x12")
                    term.expect("Remember me [x]")
                os.write(term.master,f"{name.lower()}\r{password}\r".encode())
                Path("target/signed.txt").write_text(term.expect("Signed in","Log out everywhere")+"\n")
                os.write(term.master,b"\r")
                term.expect("Session active.")
                if remember:
                    os.write(term.master,b"\x03")
                    assert term.child.wait(5)==0
                    term=Terminal(stack,"127.0.0.1:8080")
                    term.expect("Signed in")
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
                page.screenshot(path="target/secure.png")
                name, email, password = identity()
                page.get_by_role("button", name="Create account").press("Enter")
                page.screenshot(path="target/register.png")
                for value in [name, email, password]:
                    page.keyboard.type(value)
                    page.keyboard.press("Tab")
                page.keyboard.press("Enter")
                page.get_by_text("Check your inbox.",exact=False).wait_for()
                page.keyboard.type(password)
                page.keyboard.press("Tab")
                page.keyboard.type(mail_code(email))
                page.keyboard.press("Enter")
                page.get_by_text("Email verified.").wait_for()
                page.get_by_role("button", name="Log in").press("Enter")
                page.keyboard.type(name.lower())
                page.keyboard.press("Tab")
                page.keyboard.type(password)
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
                page.screenshot(path="target/signed.png")
                page.get_by_role("button", name="Log out everywhere").press("Enter")
                page.get_by_text("Signed out.").wait_for()
                page.get_by_role("button", name="Forgot password").press("Enter")
                page.keyboard.type(email)
                page.keyboard.press("Enter")
                page.get_by_text("If eligible",exact=False).wait_for()
                page.keyboard.type(identity()[2])
                page.keyboard.press("Tab")
                page.keyboard.type(mail_code(email,subject="Reset your password"))
                page.keyboard.press("Enter")
                page.get_by_text("Password changed.",exact=False).wait_for()
            browser.close()
    print("HTTPS, untrusted CA rejection and both WSS routes passed")
