"""Run the HTTPS suite without interrupting a developer's servers."""

import os
import ssl
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import subprocess
import tempfile
import time
from pathlib import Path
from contextlib import ExitStack
from support.runtime import process, free_port
from .private import ROOT, fingerprint, identity, sql, wait_ready

with ExitStack() as stack:
    ports = set()
    while len(ports) < 8:
        ports.add(free_port())
    os.environ["GATEWAY_HTTP_PORT"] = str(ports.pop())
    os.environ["GATEWAY_HEALTH_PORT"] = str(ports.pop())
    os.environ["ACCOUNT_ORIGIN"] = "https://localhost:" + str(ports.pop())
    for service in ("NORMAL", "HARDCORE", "ACCOUNT"):
        os.environ[service + "_LISTEN"] = "127.0.0.1:" + str(ports.pop())
        os.environ[service + "_UPSTREAM"] = os.environ[service + "_LISTEN"]
    os.environ["PUBLIC_ORIGIN"] = os.environ["ACCOUNT_ORIGIN"]
    directory = stack.enter_context(tempfile.TemporaryDirectory())
    alternate = "127.0.0.1:" + str(ports.pop())
    os.environ["NORMAL_PUBLIC_URL"] = f"wss://{alternate}/entry"
    os.environ["REALM_CONNECT_SOURCES"] = f"wss://{alternate}"
    web = os.environ["WEB_UPSTREAM"] = "127.0.0.1:" + str(ports.pop())
    static = stack.enter_context(
        ThreadingHTTPServer(
            ("127.0.0.1", int(web.split(":")[1])),
            partial(SimpleHTTPRequestHandler, directory="apps/web/dist"),
        )
    )
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.minimum_version = ssl.TLSVersion.TLSv1_2
    tls.load_cert_chain(ROOT / "services/web/tls.crt", ROOT / "services/web/tls.key")
    static.socket = tls.wrap_socket(static.socket, server_side=True)
    threading.Thread(target=static.serve_forever, daemon=True).start()
    stack.callback(static.shutdown)
    # Use the production Caddy route policy, expanded for native DNS.
    subprocess.run(
        [
            "node",
            "--input-type=module",
            "-e",
            'import {nativeGateway} from "./scripts/lib/native.mjs";nativeGateway()',
        ],
        cwd=ROOT.parent,
        check=True,
    )
    route_file = Path(directory, "Caddyfile")
    route_file.write_text(
        (ROOT.parent / ".runtime/development.Caddyfile").read_text()
        + """
https://{$ALTERNATE_HOST} {
    bind 127.0.0.1
    tls internal
    handle /entry {
        rewrite * /ws
        reverse_proxy {$NORMAL_UPSTREAM} {
            import private realm-normal
            header_up -Cookie
            header_up -Authorization
        }
    }
}
"""
    )
    caddy = stack.enter_context(
        process(
            ["caddy", "run", "--config", str(route_file)],
            XDG_DATA_HOME=directory,
            GATEWAY_SNI="127.0.0.1",
            ALTERNATE_HOST=alternate,
        )
    )
    ca = Path(directory, "caddy/pki/authorities/local/root.crt")
    for _ in range(150):
        if ca.exists():
            break
        assert caddy.poll() is None
        time.sleep(0.1)
    os.environ["ACCOUNT_CA"] = str(ca)
    from . import registration, sessions, secure

    subprocess.run(
        ["target/debug/termyra-accounts", "migrate"],
        check=True,
        env=dict(os.environ, ACCOUNT_DATABASE_URL=os.environ["ACCOUNTS_TEST_URL"]),
    )
    servers = {}

    story = os.getenv("TERMYRA_JOURNEY") == "story"
    if story:
        import json
        import shutil
        categories = ["npcs", "dialogue", "quests", "campaigns", "adventures"]
        catalogue = shutil.copytree("content", Path(directory, "content"), symlinks=True,
                                    ignore=lambda path, _: categories if Path(path) == Path("content/play") else [])
        # The workshop replaces the production cast and their postings.
        tavern = catalogue / "play/tavern.json"
        if tavern.is_symlink() or not tavern.resolve().is_relative_to(catalogue.resolve()):
            raise RuntimeError("Unexpected fixture tavern path")
        home = json.loads(tavern.read_text())
        home.pop("descriptions", None)
        tavern.write_text(json.dumps(home))
        sites = catalogue / "play/sites/locations.json"
        if sites.is_symlink() or not sites.resolve().is_relative_to(catalogue.resolve()):
            raise RuntimeError("Unexpected fixture site path")
        rows = json.loads(sites.read_text())
        for row in rows:
            if "employers" in row:
                row["employers"] = [e for e in row["employers"] if "source" not in e]
        sites.write_text(json.dumps(rows))
        for fixture in ("conversation", "crossing"):
            shutil.copytree(Path("crates/content/tests/fixtures", fixture), catalogue / "play", dirs_exist_ok=True)

        # Exercise editorial capacity in the workshop without modifying any source file.
        def expand(resource, select, extra):
            path = catalogue / "play" / (resource + ".json")
            if path.is_symlink() or not path.resolve().is_relative_to(catalogue.resolve()):
                raise RuntimeError("Unexpected workshop path")
            data = json.loads(path.read_text())
            row, key = select(data)
            row[key] += "\n\n" + extra
            path.write_text(json.dumps(data))

        expand("npcs/printer", lambda v: (v[0], "description"),
               "A silver thimble hangs by a thread from the printer’s apron. " * 8 + "The rim is split.")
        script = catalogue / "play/dialogue/printer.yaml"
        if script.is_symlink() or not script.resolve().is_relative_to(catalogue.resolve()):
            raise RuntimeError("Unexpected workshop path")
        opening = "The press is broken."
        extra = "I’ve checked each letter. The little copper sorts keep sliding left. " * 10
        text = script.read_text(encoding="utf-8")
        assert text.count(opening) == 1
        script.write_text(text.replace(opening, json.dumps(opening + "\n\n" + extra + "\n\nI need a hand.")), encoding="utf-8")
        expand("quests/conversation", lambda v: (v[0]["discoveries"][0], "text"),
               "The thread catches where the weight rests on the press. " * 6 + "A small burr marks the spot.")
        expand("quests/conversation", lambda v: (v[0]["outcomes"][0], "text"),
               "We took the screw out and set the type again. " * 7 + "The next sheet came out clean.")
        expand("adventures/crossing", lambda v: (v[0]["rooms"][0], "description"),
               "The reeds lean towards the current. A high line of leaves marks the last flood. " * 12 +
               "\n\nThe far bank is quiet.")

    def start_realm(realm):
        addr = os.environ[realm.upper() + "_LISTEN"]
        dns = "realm-" + realm
        child = stack.enter_context(
            process(
                [str(Path("target/debug/termyra-server").resolve())],
                cwd=directory if story else None,
                database=True,
                **identity(dns),
                ACCOUNT_INTERNAL_URL="https://accounts:"
                + os.environ["ACCOUNT_LISTEN"].split(":")[1],
                ACCOUNT_CONNECT=os.environ["ACCOUNT_LISTEN"],
                PLAYER_CAPACITY="64",
                DATABASE_URL=os.environ[realm.upper() + "_TEST_URL"],
                LISTEN_ADDR=addr,
                ALLOWED_ORIGINS=os.environ["ACCOUNT_ORIGIN"],
                REALM_CONFIG=str(ROOT / "realms" / realm / "realm.json"),
            )
        )
        child.service = dns
        servers[realm] = child
        wait_ready(child, addr)

    for realm in ("normal", "hardcore"):
        dns = "realm-" + realm
        url = "NULL" if realm == "hardcore" else f"'wss://{alternate}/entry'"
        label = "Ashenfall" if realm == "normal" else "Blackmarsh"
        sql(f"""INSERT INTO realm_registry(id,slug,display_name,ruleset,slots,capacity,status,service_dns,fingerprint,public_url)
         VALUES('local-{realm}','{realm}','{label}','{realm}_v1',5,64,'enabled','{dns}',decode('{fingerprint(dns)}','hex'),{url});""")
        start_realm(realm)

    def restart_normal():
        import signal
        prior = servers["normal"]
        prior.send_signal(signal.SIGINT)
        assert prior.wait(timeout=15) == 0
        start_realm("normal")
        wait_normal()

    def wait_normal():
        for _ in range(150):
            if sql("SELECT availability FROM realm_directory WHERE slug='normal'") == "online":
                return
            time.sleep(0.1)
        raise AssertionError("Normal realm did not register")

    journey = os.getenv("TERMYRA_JOURNEY")
    if journey in ("story", "people", "gameplay", "characters", "social"):
        sessions.start(stack)
        # Accounts readiness precedes realm registration. Both clients
        # need Ashenfall available on their first directory read.
        wait_normal()
        if journey == "social":
            from . import social
            social.exercise(stack, servers["normal"])
        else:
            from . import characters
            characters.focused(stack, journey, restart_normal)
        raise SystemExit(0)
    sessions.exercise()
    with ExitStack() as service:
        sessions.start(service)
        registration.exercise()
    if journey == "auth":
        raise SystemExit(0)
    sessions.start(stack)
    secure.exercise(servers["hardcore"])
