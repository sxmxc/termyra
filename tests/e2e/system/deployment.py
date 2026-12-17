"""Disposable Linux Compose project. Only the edge joins the client network."""
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import tempfile
from support.runtime import free_port

ROOT = Path.cwd()
NODE = "node:24-bookworm-slim@sha256:115c0283a4266dd3efe6c0cd3841738842d8fd66fb8b4fd2eebbaee2ff7d27b8"


def validate(services, dev):
    expected = {"edge", "accounts", "normal", "hardcore", "db"}
    assert set(services) == (expected | {"mailpit"} if dev else expected)
    for name, service in services.items():
        assert "network_mode" not in service and "default" in service["networks"]
        assert set(service.get("depends_on", {})) <= {"db"}
        for port in service.get("ports", []):
            if name != "edge":
                assert dev and name in {"db", "mailpit"} and port["host_ip"] == "127.0.0.1"
        env = service.get("environment", {})
        if name != "db":
            assert "POSTGRES_PASSWORD" not in env
        if name in {"normal","hardcore"}:
            assert env["ACCOUNT_INTERNAL_URL"] == "http://accounts:8090"
            assert "ACCOUNT_DATABASE_URL" not in env and "SMTP_PASSWORD" not in env
    assert services["normal"]["image"] == services["hardcore"]["image"]
    assert services["normal"]["build"] == services["hardcore"]["build"]
    assert services["accounts"]["environment"]["SMTP_MODE"] == ("mailpit" if dev else "starttls")


def exercise(tmp):
    project = "sudtest" + secrets.token_hex(6)
    env = {k:v for k,v in os.environ.items() if k.startswith(("DOCKER_", "XDG_")) or k in ("PATH","HOME","LD_LIBRARY_PATH")}
    env["COMPOSE_PROJECT_NAME"] = project
    ports = set()
    while len(ports)<5:
        ports.add(free_port())
    https, http, db, smtp, ui = ports
    origin = f"https://127.0.0.1:{https}"
    for name in ("compose.yaml","compose.dev.yaml",".env.example"):
        shutil.copy(name,tmp)
    for name in ("scripts","config"):
        shutil.copytree(name,tmp/name)
    settings = tmp/".env"
    settings.write_text(f"""POSTGRES_PASSWORD={secrets.token_hex(32)}
ACCOUNTS_DB_PASSWORD='{secrets.token_hex(18)}:@/?#%+'
NORMAL_DB_PASSWORD={secrets.token_hex(32)}
HARDCORE_DB_PASSWORD={secrets.token_hex(32)}
NORMAL_SERVICE_KEY={secrets.token_hex(32)}
HARDCORE_SERVICE_KEY={secrets.token_hex(32)}
PUBLIC_ORIGIN={origin}
HTTPS_PORT={https}
HTTP_PORT={http}
DB_PORT={db}
MAIL_SMTP_PORT={smtp}
MAIL_UI_PORT={ui}
""")
    def run(*args, **kwargs):
        return subprocess.run(args,env=env,check=True,text=True,**kwargs).stdout

    # Give both test realms one private tag so builds cannot replace the
    # development image or interfere with another deployment check.
    override = tmp / "test-images.json"
    realm_image = f"{project}-realm:local"
    override.write_text(json.dumps({"services": {
        name: {"image": realm_image} for name in ("normal", "hardcore")
    }}))

    def compose(*args, base=False, **kwargs):
        files = [] if base else ["-f","compose.dev.yaml"]
        return run("docker","compose","--env-file",settings,"-f","compose.yaml",*files,"-f",override,*args,**kwargs)

    def up(*names):
        compose("up","-d","--wait","--wait-timeout","90","--no-build",*names)

    ca = tmp/"ca.crt"
    network = project+"-client"
    run("docker","network","create",network)
    try:
        run("node","scripts/setup.mjs","--database-only",cwd=tmp)
        for base in (True,False):
            model=json.loads(compose("config","--format","json",base=base,stdout=subprocess.PIPE))
            validate(model["services"],not base)
        compose("build")
        up()
        compose("cp","edge:/data/caddy/pki/authorities/local/root.crt",ca)
        original=ca.read_bytes()
        os.environ.update(ACCOUNT_CA=str(ca),ACCOUNT_ORIGIN=origin)
        from . import registration
        registration.MAIL=f"http://127.0.0.1:{ui}/api/v1/"
        name,email,password=registration.identity()
        assert registration.post("register",username=name,email=email,password=password)==204
        assert registration.post("verify-email",email=email,password=password,code=registration.mail_code(email))==204
        remote=f"https://game.test:{https}"
        settings.write_text(settings.read_text().replace(origin,remote))
        compose("down")
        up()
        compose("cp","edge:/data/caddy/pki/authorities/local/root.crt",ca)
        assert ca.read_bytes()==original
        def attach():
            edge=compose("ps","-q","edge",stdout=subprocess.PIPE).strip()
            run("docker","network","connect","--alias","game.test",network,edge)

        def probe(down=None):
            run("docker","run","--rm","-i","--network",network,
                "-v",f"{ca}:/ca.crt:ro","-e","NODE_EXTRA_CA_CERTS=/ca.crt",
                "-v",f"{ROOT}/tests/e2e/system/remote.mjs:/remote.mjs:ro",
                NODE,"node","/remote.mjs",timeout=50,
                input=json.dumps(dict(origin=remote,identifier=email,password=password,down=down)))
            print("Remote admission passed with unavailable service",down,flush=True)

        attach()
        probe()
        compose("stop","mailpit")
        probe("mailpit")
        for service in ("normal","hardcore","accounts"):
            compose("stop",service)
            if service=="normal":
                up("--force-recreate","edge")
                attach()
            probe(service)
            up(service)
        probe()
    finally:
        # Remove only tags owned by this run, including after partial builds.
        try:
            compose("down","--volumes")
            tags = {realm_image, f"{project}-accounts:latest", f"{project}-edge:latest"}
            images = run("docker","image","ls","--format","{{.Repository}}:{{.Tag}}",
                         stdout=subprocess.PIPE)
            owned = tags.intersection(images.splitlines())
            if owned:
                run("docker","image","rm",*sorted(owned))
        finally:
            run("docker","network","rm",network)


with tempfile.TemporaryDirectory() as directory:
    exercise(Path(directory))
