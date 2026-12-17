"""Run against local.mjs services and Caddy, with a disposable NSS trust store."""
import json
import os
import ssl
import subprocess
import tempfile
from contextlib import ExitStack
from pathlib import Path
from playwright.sync_api import Error, sync_playwright
from websockets.sync.client import connect
from lifecycle import Terminal

ORIGIN = "https://localhost:8443"
CA = os.environ["ACCOUNT_CA"]
os.environ["ACCOUNT_ORIGIN"] = ORIGIN

for realm in ["normal", "hardcore"]:
    with connect(f"wss://localhost:8443/{realm}/ws", origin=ORIGIN,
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
        term.expect("Check account service")
        os.write(term.master,b"\r")
        print(term.expect("Service available" if trusted else "Unavailable"))
        term.quit()

    with tempfile.TemporaryDirectory() as home, sync_playwright() as pw:
        if trusted:
            store = Path(home, ".pki/nssdb")
            store.mkdir(parents=True)
            tool = ["certutil", "-d", "sql:" + str(store)]
            subprocess.run(tool + ["-N", "--empty-password"], check=True)
            subprocess.run(tool + ["-A", "-n","local","-t","C,,","-i",CA], check=True)
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"),
                                     env=dict(os.environ, HOME=home))
        page = browser.new_page(viewport={"width":360,"height":640})
        page.set_default_timeout(6000)
        try:
            page.goto(ORIGIN)
        except Error as error:
            assert not trusted and "ERR_CERT_AUTHORITY_INVALID" in str(error), error
        else:
            assert trusted
            page.keyboard.press("Tab")
            page.keyboard.press("Enter")
            page.get_by_text("Service available").wait_for()
            page.screenshot(path="target/secure.png")
        browser.close()
print("HTTPS, untrusted CA rejection and both WSS routes passed")
