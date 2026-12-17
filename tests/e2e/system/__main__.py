"""Run the HTTPS suite without interrupting a developer's servers."""
import os
import secrets
import tempfile
import time
from pathlib import Path
from contextlib import ExitStack
from support.runtime import process, free_port, wait_http

with ExitStack() as stack:
    ports = set()
    while len(ports)<6:
        ports.add(free_port())
    os.environ["EDGE_HTTP_PORT"]=str(ports.pop())
    os.environ["EDGE_HEALTH_PORT"]=str(ports.pop())
    os.environ["ACCOUNT_ORIGIN"] = "https://localhost:"+str(ports.pop())
    for service in ("NORMAL","HARDCORE","ACCOUNT"):
        os.environ[service+"_LISTEN"] = "127.0.0.1:"+str(ports.pop())
        os.environ[service+"_UPSTREAM"]=os.environ[service+"_LISTEN"]
        os.environ[service+"_INTERNAL_URL"]="http://"+os.environ[service+"_LISTEN"]
    os.environ["PUBLIC_ORIGIN"]=os.environ["ACCOUNT_ORIGIN"]
    directory = stack.enter_context(tempfile.TemporaryDirectory())
    caddy = stack.enter_context(process(["caddy","run","--config","Caddyfile"], XDG_DATA_HOME=directory))
    ca = Path(directory,"caddy/pki/authorities/local/root.crt")
    for _ in range(150):
        if ca.exists():
            break
        assert caddy.poll() is None
        time.sleep(.1)
    os.environ["ACCOUNT_CA"]=str(ca)
    for name in ("NORMAL","HARDCORE"):
        os.environ[name+"_SERVICE_KEY"]=secrets.token_hex(32)
    from . import registration, sessions, secure
    for realm in ("normal","hardcore"):
        addr=os.environ[realm.upper()+"_LISTEN"]
        child=stack.enter_context(process(["target/debug/server"],database=True,
            REALM_SERVICE_KEY=os.environ[realm.upper()+"_SERVICE_KEY"],
            DATABASE_URL=os.environ[realm.upper()+"_TEST_URL"], LISTEN_ADDR=addr,
            ALLOWED_ORIGINS=os.environ["ACCOUNT_ORIGIN"],REALM_CONFIG=f"config/realms/{realm}.json"))
        wait_http(child,"http://"+addr+"/ready")
    sessions.exercise()
    with ExitStack() as service:
        sessions.start(service)
        registration.exercise()
    sessions.start(stack)
    secure.exercise()
