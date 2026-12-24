"""Disposable Linux Compose project. Only the gateway joins the client network."""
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
    expected = {"gateway", "web", "accounts", "db"}
    assert set(services) == (expected | {"mailpit"} if dev else expected)
    for name, service in services.items():
        assert "network_mode" not in service and "default" in service["networks"]
        assert set(service.get("depends_on", {})) <= {"db"}
        for port in service.get("ports", []):
            if name != "gateway":
                assert dev and name in {"db", "mailpit"} and port["host_ip"] == "127.0.0.1"
        env = service.get("environment", {})
        if name != "db":
            assert "POSTGRES_PASSWORD" not in env
        assert not any(k.endswith("_SERVICE_KEY") for k in env)
        if name=="accounts":
            assert env["SERVICE_DNS"]=="accounts" and env["INTERNAL_CA"]=="/trust/ca.crt"
    assert "build" not in services["gateway"]
    assert not services["web"].get("environment")
    assert services["gateway"]["environment"]["WEB_UPSTREAM"] == "web:8080"
    assert services["accounts"]["environment"]["SMTP_MODE"] == ("mailpit" if dev else "starttls")


def exercise(tmp):
    project = "termyratest" + secrets.token_hex(12)
    env = {k:v for k,v in os.environ.items() if k.startswith(("DOCKER_", "XDG_")) or k in ("PATH","HOME","LD_LIBRARY_PATH")}
    env["COMPOSE_PROJECT_NAME"] = project
    ports = set()
    while len(ports)<5:
        ports.add(free_port())
    https, http, db, smtp, ui = ports
    origin = f"https://127.0.0.1:{https}"
    for name in ("compose.yaml","compose.mailpit.yaml","compose.db.yaml","compose.http.yaml",".env.example","Caddyfile","justfile"):
        shutil.copy(name,tmp)
    for name in ("scripts","config"):
        shutil.copytree(name,tmp/name)
    for app in ("accounts", "client", "server"):
        manifest = Path("apps", app, "Cargo.toml")
        (tmp/manifest.parent).mkdir(parents=True)
        shutil.copy(manifest, tmp/manifest)
    settings = tmp/".env"
    settings.write_text(f"""POSTGRES_PASSWORD={secrets.token_hex(32)}
ACCOUNTS_DB_PASSWORD='{secrets.token_hex(18)}:@/?#%+'
PUBLIC_ORIGIN={origin}
HTTPS_PORT={https}
HTTP_PORT={http}
DB_PORT={db}
MAIL_SMTP_PORT={smtp}
MAIL_UI_PORT={ui}
""")
    def run(*args, **kwargs):
        return subprocess.run(args,env=env,check=True,text=True,**kwargs).stdout

    realm_image = f"{project}-realm:infra"
    def tool(script,*args):
        return run("node","scripts/"+script+".mjs",*args,cwd=tmp,stdout=subprocess.PIPE if args in (("list",),("invite",)) else None)

    def compose(*args, base=False, **kwargs):
        files = [] if base else ["-f","compose.mailpit.yaml","-f","compose.db.yaml"]
        return run("docker","compose","--env-file",settings,"-f","compose.yaml",*files,"-f","compose.http.yaml",*args,cwd=tmp,**kwargs)

    ca = tmp/".runtime/gateway-root.crt"
    network = project+"-client"
    os.environ["XDG_CONFIG_HOME"]=str(tmp)
    os.environ["MAIL_UI_PORT"]=str(ui)
    for resource in ("volume","network","container","image"):
        flags = ["-a"] if resource in ("container","image") else []
        if project in run("docker",resource,"ls",*flags,stdout=subprocess.PIPE):
            raise RuntimeError("Test project already exists")
    def preflight():
        for base in (True,False):
            model=json.loads(compose("config","--format","json",base=base,stdout=subprocess.PIPE))
            validate(model["services"],not base)
            assert model["name"] == project
            for group in ("volumes","networks"):
                for key,item in model[group].items():
                    assert item["name"]==project+"_"+key and not item.get("external") and not item.get("driver_opts")
            for key,item in model["services"].items():
                assert not item.get("container_name") and not item.get("volumes_from")
                assert "build" not in item
                if key in ("accounts","web"):
                    assert item["image"]==f"{project}-{key}:infra"
                for mount in item.get("volumes",[]):
                    allowed = {"gateway":["Caddyfile","config/docker/gateway.sh",".runtime/pki/trust"],
                               "web":[".runtime/services/web",".runtime/pki/trust"],"db":[".runtime/services/db",".runtime/pki/trust",
                               "config/docker/postgres.sh","config/docker/realm-hba.conf"],
                               "accounts":[".runtime/services/accounts",".runtime/pki/trust"]}
                    assert (mount["type"]=="volume" and mount["source"] in model["volumes"]) or (
                        mount["type"]=="bind" and mount["read_only"] and
                        mount["source"] in [str(tmp/file) for file in allowed.get(key,[])])
    preflight()
    run("docker","network","create",network)
    try:
        run("node","scripts/setup.mjs","--database-only",cwd=tmp)
        # Recovery must work with a pending configuration and no app images.
        configured=settings.read_bytes()
        try:
            settings.write_bytes(configured+b"\nSMTP_MODE=starttls\nGATEWAY_BIND=invalid\n")
            tool("stack","db-status")
            tool("stack","db-backup")
            dump,=(tmp/"backups").iterdir()
            assert dump.suffix==".sql" and dump.stat().st_size>0 and not dump.stat().st_mode & 0o077
            assert b"PostgreSQL database cluster dump complete" in dump.read_bytes()
        finally:
            settings.write_bytes(configured)
        metadata, contracts = json.loads(run("node","--input-type=module","-e",
            'import {buildArgs,protocols} from "./scripts/lib/versions.mjs"; console.log(JSON.stringify([buildArgs(), protocols()]))',
            stdout=subprocess.PIPE))
        for name in ("accounts","realm","web"):
            build=["-f","apps/web/Dockerfile"] if name=="web" else ["-f","config/docker/Dockerfile","--target",name]
            image=f"{project}-{name}:infra"
            run("docker","build",*build,*metadata,"-t",image,".")
            labels=json.loads(run("docker","image","inspect","-f","{{json .Config.Labels}}",image,stdout=subprocess.PIPE))
            version=labels["org.opencontainers.image.version"]
            assert version and version!="unknown"
            if name!="web":
                info=run("docker","run","--rm","--network","none",image,"--version",stdout=subprocess.PIPE)
                assert info.splitlines()[0].endswith(" "+version)
                assert labels["org.opencontainers.image.revision"] in info
        tool("setup")
        configured=settings.read_bytes()
        tool("setup")
        assert settings.read_bytes()==configured
        # Rehearse the outgoing service on the same project, port and CA volume.
        outgoing = tmp/"outgoing.yaml"
        outgoing.write_text((tmp/"compose.yaml").read_text().replace("  gateway:", "  caddy:"))
        def old(*args, **kwargs):
            return run("docker","compose","-f",outgoing,*args,cwd=tmp,**kwargs)
        try:
            old("up","-d","--wait","--no-deps","caddy")
            original = old("exec","-T","caddy","cat","/data/caddy/pki/authorities/local/root.crt",
                           stdout=subprocess.PIPE).encode()
        finally:
            old("rm","--stop","--force","caddy")
        assert not old("ps","-aq","caddy",stdout=subprocess.PIPE).strip()
        tool("stack","up")
        run("just","restart","gateway",cwd=tmp)
        run("just","rebuild","gateway",cwd=tmp)
        status = run("just","status",cwd=tmp,stdout=subprocess.PIPE)
        assert project+"-gateway-1" in status and "publication pending" not in status
        tool("dev","ca")
        assert ca.read_bytes()==original
        previous=ca.with_name("development-root.crt")
        ca.rename(previous)
        tool("dev","ca")
        assert previous.read_bytes()==ca.read_bytes()==original
        os.environ.update(ACCOUNT_CA=str(ca),ACCOUNT_ORIGIN=origin)
        from . import registration
        name,email,password=registration.identity()
        assert registration.post("register",username=name,email=email,password=password)==204
        assert registration.post("verify-email",email=email,password=password,code=registration.mail_code(email))==204
        from .sessions import login

        def start_accounts():
            # The stack supplies the UID that can read the private TLS identity.
            # A bare Compose up would revert to the image's fallback user.
            tool("stack", "start", "accounts")

        def policy(mode):
            lines=[s for s in settings.read_text().splitlines() if not s.startswith("REGISTRATION_MODE=")]
            settings.write_text("\n".join([*lines, "REGISTRATION_MODE="+mode, ""]))
            start_accounts()

        def issue():
            result=tool("stack","invite")
            number,secret=result.split()[1],result.split()[-1]
            return int(number),secret

        def expire(number):
            compose("exec","-T","db","psql","-U","game","-d","termyra_accounts","-v","ON_ERROR_STOP=1",
                    input=f"UPDATE invitations SET expires_at=now() WHERE id={number};")

        baseline=settings.read_bytes()
        try:
            policy("invite")
            registration.private_registration(issue,lambda i:tool("stack","revoke",str(i)),expire,name)
            settings.write_bytes(baseline)
            policy("closed")
            assert registration.post("register",username=name,email=email,password=password)==403
            login(name,password)
        finally:
            settings.write_bytes(baseline)
        # On failure the outer cleanup tears down the disposable project.
        # Do not replace the failed container and mask the original error.
        start_accounts()

        from urllib.request import Request, urlopen
        from websockets.sync.client import connect
        from contextlib import ExitStack
        from support.runtime import Terminal

        def container(service):
            return compose("ps","-q",service,stdout=subprocess.PIPE).strip()

        def address():
            return run("docker","inspect","-f","{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}",
                       container("web"),stdout=subprocess.PIPE).strip()

        # A private backend that is not Gateway cannot manufacture a client IP.
        raw = ("POST /api/v1/auth/refresh HTTP/1.1\r\nHost: accounts\r\n"
               "Connection: close\r\nContent-Length: 0\r\nX-Account-Request: 1\r\n"
               "X-Forwarded-For: 192.0.2.1\r\n\r\n")
        reply=compose("exec","-T","db","openssl","s_client","-quiet","-connect","accounts:8090",
                      "-verify_return_error","-verify_hostname","accounts","-CAfile","/trust/ca.crt",
                      input=raw,stdout=subprocess.PIPE,timeout=10)
        assert reply.startswith("HTTP/1.1 403")
        proxy, previous = container("gateway"), address()
        request = Request(origin+"/api/v1/realms/local-normal/ticket",data=b"",
                          headers={"Cookie":login(name,password),"X-Account-Request":"1"})
        with urlopen(request, context=registration.TLS, timeout=10) as response:
            token = response.read().decode()
        with connect("wss://"+origin[8:]+"/realms/normal/ws",ssl=registration.TLS,origin=origin,
                     open_timeout=5) as ws, ExitStack() as stack:
            ws.send(json.dumps({"version":3,"ticket":token}))
            assert json.loads(ws.recv(timeout=5))["type"]=="entered"
            compose("rm","-s","-f","web")
            # Reserve the former address to force a fresh Docker DNS lookup.
            holder = run("docker","run","--rm","-d","--network",project+"_default",
                         "--ip",previous,NODE,"sleep","180",stdout=subprocess.PIPE).strip()
            stack.callback(run,"docker","stop",holder)
            from urllib.error import HTTPError
            try:
                urlopen(origin,context=registration.TLS,timeout=5)
                raise AssertionError("Web still reachable")
            except HTTPError as error:
                assert error.code == 502
            term = Terminal(stack,None,args=("--server",origin,"--ca",str(ca)),XDG_CONFIG_HOME=str(tmp))
            term.expect("[L] Log in")
            os.write(term.master,f"l{name}\r{password}\r".encode())
            term.expect("Blackmarsh","Hardcore","Available","@"+name)
            os.write(term.master,b"2")
            term.expect("Blackmarsh","Realm online","No active characters.")
            os.write(term.master,b"q")
            term.expect("Choose Race","[Enter] Select")
            os.write(term.master,b"\r")
            term.expect("Choose Class")
            os.write(term.master,b"\r")
            term.expect("Character identity")
            os.write(term.master,b"Morn Vale\r\r\r")
            term.expect("Create Morn Vale?","[Y] Create","Hardcore")
            os.write(term.master,b"y")
            term.expect("Morn Vale","1/5 active","Character saved.")
            ws.send(json.dumps(dict(version=contracts["roster"],request=1,command=dict(type="list",archive=False,after=""))))
            assert json.loads(ws.recv(timeout=5))["page"]["rows"]==[]
            tool("stack","start","web")
            assert container("gateway")==proxy and address()!=previous
            with urlopen(origin,context=registration.TLS,timeout=5) as page:
                assert page.status==200
            assert ws.ping().wait(5)
            # Inject an outage with a player connected. Ordinary operator
            # shutdown deliberately refuses to interrupt an occupied realm.
            run("docker","stop",project+"-r-hardcore-realm-hardcore-1")
            term.expect("Connection lost")
            tool("realm","start","hardcore")
            os.write(term.master,b"2")
            term.expect("Blackmarsh","Realm online","Morn Vale","1/5 active")
            os.write(term.master,b"\r")
            term.expect("DUNGEON MASTER", "Enter the Tin Bell")
            os.write(term.master,b"\r")
            term.expect("Morn Vale","Adventure board")
            os.write(term.master,b"c")
            term.expect("Character sheet","Morn Vale","Armor class")
            os.write(term.master,b"\x1b[C\x1b[C")
            term.expect("[Skills]", "trained", "SOURCE")
            assert ws.ping().wait(5)
            os.write(term.master,b"\x03")
            assert term.child.wait(5)==0
        print("Native admission and WSS continuity across web IP replacement passed",flush=True)
        os.environ["TERMYRA_CAPTURE"]="0"
        from . import provisioning
        def snapshot():
            names=[project+"-"+service+"-1" for service in ("accounts","db","web","gateway","mailpit")]
            names.extend(project+"-r-"+label+"-realm-"+label+"-1" for label in ("normal","hardcore"))
            return run("docker","inspect","-f","{{.Id}} {{.State.StartedAt}}",*names,stdout=subprocess.PIPE)
        provisioning.exercise(tool,snapshot,tmp)
        remote=f"https://game.test:{https}"
        settings.write_text(settings.read_text().replace(origin,remote))
        tool("stack","down")
        tool("stack","up")
        tool("dev","ca")
        assert ca.read_bytes()==original
        def attach():
            gateway=compose("ps","-q","gateway",stdout=subprocess.PIPE).strip()
            run("docker","network","connect","--alias","game.test",network,gateway)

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
            if service=="accounts":compose("stop",service)
            else:run("docker","stop",project+"-r-"+service+"-realm-"+service+"-1")
            if service=="normal":
                compose("rm", "-s", "-f", "gateway")
                tool("stack", "start", "gateway")
                attach()
            probe(service)
            if service=="accounts":tool("stack","start",service)
            else:tool("realm","start",service)
        probe()
    finally:
        # Remove only tags owned by this run, including after partial builds.
        try:
            if (tmp/".runtime/initialized").exists():tool("stack","down")
            compose("down")
            for volume in ("ca", "data"):
                name = project+"_"+volume
                if name in run("docker","volume","ls","-q","--filter",
                               "label=com.docker.compose.project="+project,stdout=subprocess.PIPE).splitlines():
                    run("docker","volume","rm",name)
            tags = {realm_image, f"{project}-accounts:infra", f"{project}-web:infra"}
            images = run("docker","image","ls","--format","{{.Repository}}:{{.Tag}}",
                         stdout=subprocess.PIPE)
            owned = tags.intersection(images.splitlines())
            if owned:
                run("docker","image","rm",*sorted(owned))
        finally:
            run("docker","network","rm",network)


if not __debug__:
    raise RuntimeError("Assertions required")
with tempfile.TemporaryDirectory() as directory:
    exercise(Path(directory))
