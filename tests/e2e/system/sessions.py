"""Exercise account restarts with private test listeners."""
import os
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import re
import secrets
import socket
import subprocess
import time
from contextlib import ExitStack

from urllib.request import Request, urlopen
from urllib.error import HTTPError

from support.runtime import process
from .registration import ORIGIN, TLS, identity, mail_code, post


def start(stack, port=None, **settings):
    from . import private
    db = os.environ["ACCOUNTS_TEST_URL"]
    assert db.split("?")[0].endswith("@127.0.0.1:"+os.environ["DB_PORT"]+"/termyra_accounts")
    child = stack.enter_context(process(
        ["target/debug/termyra-accounts"], ACCOUNT_DATABASE_URL=db,
        **private.identity("accounts"),
        ACCOUNT_ORIGIN=ORIGIN, SMTP_MODE="local", SMTP_HOST="127.0.0.1",
        SMTP_FROM="game@example.test", SMTP_PORT=port or os.environ["MAIL_SMTP_PORT"], **settings))
    for _ in range(100):
        assert child.poll() is None
        try:
            with urlopen(ORIGIN+"/api/v1/ready",context=TLS,timeout=1) as response:
                assert response.status == 204
                return
        except OSError:
            time.sleep(.1)
    raise AssertionError("Account service unavailable")


def login(identifier, password):
    request = Request(ORIGIN+"/api/v1/auth/login",
                      json.dumps(dict(identifier=identifier,password=password)).encode(),
                      {"Content-Type":"application/json"})
    with urlopen(request,context=TLS,timeout=15) as response:
        assert response.status == 204
        cookie = response.headers["Set-Cookie"]
        assert "Secure; HttpOnly; SameSite=Strict" in cookie
        return cookie.split(";")[0]


def session(cookie, method="GET", csrf=True):
    path = {"GET":"account","POST":"auth/logout","DELETE":"account/sessions"}[method]
    headers = {"Cookie":cookie}
    if csrf:
        headers["X-Account-Request"] = "1"
    request = Request(ORIGIN+"/api/v1/"+path,headers=headers,method=method)
    try:
        with urlopen(request,context=TLS,timeout=5) as response:
            return response.status
    except HTTPError as error:
        return error.code


def expire(name, assignment):
    assert re.fullmatch("Test[0-9a-f]{12}", name)
    subprocess.run(["docker","exec","-i",os.environ["TERMYRA_TEST_DB"],"psql","-U","game","-d",
                    "termyra_accounts","-v","ON_ERROR_STOP=1"],check=True,text=True,
                   input=f"""UPDATE sessions SET {assignment}
                   WHERE account_id=(SELECT id FROM accounts WHERE username='{name}');""")


def exercise():
    with socket.socket() as probe:
        assert probe.connect_ex(("127.0.0.1",int(os.environ["ACCOUNT_LISTEN"].split(":")[1]))) != 0, "Stop local account service first"
    name,email,password=identity()
    with ExitStack() as stack:
        start(stack,"1")
        assert post("register",username=name,email=email,password=password)==202
    with ExitStack() as stack:
        start(stack)
        assert post("login",identifier=name,password=password)==403
        assert post("resend-verification",email=email,password=password)==204
        assert post("verify-email",code=mail_code(email),email=email,password=password)==204
        assert post("login",identifier=name,password=secrets.token_hex(16))==401
        first,second=login(name.lower(),password),login(email.lower(),password)
        assert first!=second and session(first)==session(second)==204
    additional_realms(first,name,password)
    with ExitStack() as stack:
        start(stack)
        assert session(first)==204
        assert session(first,"POST",False)==403
        assert session(first,"POST")==204 and session(first)==401 and session(second)==204
        realm_checks(login(email,password), email, password)
        third=login(name,password)
        assert session(second,"DELETE")==204 and session(third)==session(second)==401
        fourth=login(email,password)
        expire(name,"last_used=now()-interval '31 minutes'")
        assert session(fourth)==401
        fifth=login(name,password)
        expire(name,"expires_at=now()")
        assert session(fifth)==401
        remembered(name,password)
    # The ticket, session and recovery journeys together exceed the 30 POST
    # source window. Give recovery its own service lifetime and retain the DB.
    with ExitStack() as stack:
        start(stack)
        assert session(fifth)==401
        before=login(name,password)
        other=login(email,password)
        assert post("forgot-password",email=identity()[1])==post("forgot-password",email=email.lower())==204
        old=mail_code(email,subject="Reset your password")
        assert re.fullmatch("Test[0-9a-f]{12}", name)
        subprocess.run(["docker","exec","-i",os.environ["TERMYRA_TEST_DB"],"psql","-U","game","-d",
                        "termyra_accounts","-v","ON_ERROR_STOP=1"],check=True,text=True,
                       input=f"""UPDATE credentials SET reset_expires=now()
                       WHERE account_id=(SELECT id FROM accounts WHERE username='{name}');""")
        assert post("reset-password",code=old,email=email,password=secrets.token_hex(12))==401
        assert post("forgot-password",email=email)==204
        old=mail_code(email,old,"Reset your password")
        assert post("forgot-password",email=email)==204
        code=mail_code(email,old,"Reset your password")
        updated=secrets.token_hex(12)
        fields=dict(email=email,password=updated)
        assert post("reset-password",code=old,**fields)==401
        assert session(before)==session(other)==204
        with ThreadPoolExecutor(2) as workers:
            def reset(_):
                return post("reset-password",code=code,**fields)
            assert sorted(workers.map(reset,range(2)))==[204,401]
            assert reset(None)==401
        assert session(before)==session(other)==401
        assert post("login",identifier=name,password=password)==401
        assert session(login(email,updated))==204
        assert 429 in [post("register",username="Admin",email=email,password=password) for _ in range(32)]
    print("SMTP failure, retry, restart, login, expiry, CSRF, revocation, recovery and throttle passed")



def remembered(name,password):
    def send(old=None):
        headers={"Content-Type":"application/json","X-Remember":"1","X-Account-Request":"1"}
        if old:
            headers["Cookie"]=old
        action="refresh" if old else "login"
        request=Request(ORIGIN+"/api/v1/auth/"+action,
                        b"" if old else json.dumps(dict(identifier=name,password=password)).encode(),headers)
        with urlopen(request,context=TLS,timeout=20) as response:
            cookies=response.headers.get_all("Set-Cookie")
            assert len(cookies)==2 and "Max-Age=" in cookies[1]
            return [c.split(";")[0] for c in cookies]
    original,old=send()
    current,new=send(old)
    assert old!=new and session(current)==204 and session(original)==401
    for stale in [old,new]:
        try:
            send(stale)
        except HTTPError as error:
            assert error.code==401
        else:
            raise AssertionError("Replay accepted")
    assert session(current)==401
    _,expired=send()
    expire(name,"remember_until=CASE WHEN remember_digest IS NOT NULL THEN now() END")
    try:
        send(expired)
    except HTTPError as error:
        assert error.code==401
    else:
        raise AssertionError("Expired remember credential accepted")
def realm_checks(cookie, email, password):
    from websockets.sync.client import connect
    contracts = json.loads(subprocess.check_output([
        "node", "--input-type=module", "-e",
        'import {protocols} from "./scripts/lib/versions.mjs"; console.log(JSON.stringify(protocols()))',
    ]))
    entry, character, roster = (contracts[k] for k in ("entry", "character", "roster"))
    with urlopen(Request(ORIGIN+"/api/v1/realms",headers={"Cookie":cookie}),context=TLS,timeout=8) as response:
        directory=sorted(json.load(response),key=lambda item:item["name"])
        assert [entry["id"] for entry in directory]==["local-normal","local-hardcore"]
        assert all(entry["available"] for entry in directory)
        assert directory[0]["endpoint"]==os.environ["NORMAL_PUBLIC_URL"]
        assert directory[1]["endpoint"]=="wss://"+ORIGIN[8:]+"/realms/hardcore/ws"
    def ticket(access=cookie):
        request=Request(ORIGIN+"/api/v1/realms/local-normal/ticket",data=b"",
                        headers={"Cookie":access,"X-Account-Request":"1"})
        with urlopen(request,context=TLS,timeout=5) as response:
            return response.read().decode()
    def connection(realm):
        return connect(f"wss://{ORIGIN[8:]}/realms/{realm}/ws", ssl=TLS, origin=ORIGIN, open_timeout=5)

    def redeem(ws, secret, version=entry):
        ws.send(json.dumps({"version": version, "ticket": secret}))
        return json.loads(ws.recv(timeout=6))["type"]

    def enter(realm, secret, version=entry):
        with connection(realm) as ws:
            return redeem(ws, secret, version)

    token = ticket()
    assert enter("normal", token, 1) == "incompatible"
    assert enter("hardcore", token) == "rejected"
    # Race redemption on established sockets so TLS setup cannot stagger the requests.
    with connection("normal") as first, connection("normal") as second:
        with ThreadPoolExecutor(2) as workers:
            results = workers.map(redeem, (first, second), (token, token))
            assert sorted(results) == ["entered", "rejected"]
    token=ticket()
    digest=hashlib.sha256(token.encode()).hexdigest()
    subprocess.run(["docker","exec","-i",os.environ["TERMYRA_TEST_DB"],"psql","-U","game","-d","termyra_accounts","-v","ON_ERROR_STOP=1"],
                   check=True,text=True,input=f"UPDATE realm_grants SET expires_at=now() WHERE digest=decode('{digest}','hex');")
    assert enter("normal",token)=="rejected"
    # Disconnect after entry. A fresh ticket is required even after an unclean close.
    interrupted=ticket()
    with connect(directory[0]["endpoint"],ssl=TLS,origin=ORIGIN,open_timeout=5) as ws:
        ws.send(json.dumps({"version":entry,"ticket":interrupted}))
        assert json.loads(ws.recv(timeout=6))["type"]=="entered"
        # Leave an unconfirmed draft behind. Its token must die with the socket.
        for index,cmd in enumerate([{"type":"recommend","race":0,"class":0},
                                    {"type":"review","name":"Winter Rain","pronouns":None}],1):
            ws.send(json.dumps(dict(version=character,request=index,command=cmd)))
            draft=json.loads(ws.recv(timeout=6))
            if index==1:
                assert draft["build"]["details"]["training"]
            else:
                assert draft["type"]=="prepared"
        ws.socket.shutdown(socket.SHUT_RDWR)
    assert enter("normal",interrupted)=="rejected"
    token=ticket()
    with connection("normal") as ws:
        ws.send(json.dumps({"version":entry,"ticket":token}))
        assert json.loads(ws.recv(timeout=6))["type"]=="entered"
        for version,after,error in [(1,"","incompatible"),(roster,"-1","invalid"),(roster,"",None)]:
            ws.send(json.dumps(dict(version=version,request=42,command=dict(type="list",archive=False,after=after))))
            result=json.loads(ws.recv(timeout=5))
            if error:
                assert result==dict(type="failed",request=42,code=error)
            else:
                assert result==dict(type="roster",request=42,page=dict(slots=5,used=0,archive=False,rows=[],more=False))
        def command(connection,kind,**fields):
            connection.send(json.dumps(dict(version=roster if kind=="list" else character,request=43,command=dict(type=kind,**fields))))
            reply=json.loads(connection.recv(timeout=6))
            assert reply["request"]==43
            return reply
        assert command(ws,"confirm",token=draft["token"])["code"]=="stale"
        preview=command(ws,"recommend",race=0,**{"class":0})
        assert preview["type"]=="preview" and preview["build"]["details"]["training"]
        assert command(ws,"review",name="12",pronouns=None)["code"]=="invalid_name"
        name="Tor"+"".join(chr(97+int(c,16)) for c in secrets.token_hex(6))
        review=command(ws,"review",name=name,pronouns=None)
        assert command(ws,"confirm",token="0"*32)["code"]=="stale"
        saved=command(ws,"confirm",token=review["token"])
        assert saved["type"]=="saved"
        assert command(ws,"confirm",token=review["token"])==saved
        assert command(ws,"list",archive=False,after="")["page"]["used"]==1
        key=saved["id"]
        with connect(directory[0]["endpoint"],ssl=TLS,origin=ORIGIN,open_timeout=5) as other:
            other.send(json.dumps(dict(version=entry,ticket=ticket())))
            assert json.loads(other.recv(timeout=6))["type"]=="entered"
            assert command(other,"confirm",token=review["token"])["code"]=="stale"
            pending=command(ws,"prepare",id=key,change="delete")
            assert command(other,"inspect",id=key,select=True)["selected"]
            assert command(ws,"confirm",token=pending["token"])["code"]=="stale"
            assert command(ws,"inspect",id=key,select=True)["selected"]
            assert command(other,"list",archive=False,after="")["page"]["rows"][0]["name"]==name
        assert session(cookie,"POST")==204
        assert json.loads(ws.recv(timeout=31))["type"]=="rejected"
    print("Directory, realm scope, expiry, race, replay and active revocation passed")
    lease_checks(email, password, key, contracts, connection, redeem, ticket)


def lease_checks(email, password, key, contracts, connection, redeem, ticket):
    """Cross the actual renewal boundary with shortened remaining lifetimes."""
    from .private import sql

    def send(ws, version, **command):
        ws.send(json.dumps(dict(version=contracts[version], request=1, command=command)))

    def response(ws):
        while True:
            reply = json.loads(ws.recv(timeout=6))
            if reply.get("social") not in ("presence", "preferences"):
                return reply

    def select(ws):
        send(ws, "character", type="inspect", id=key, select=True)
        assert response(ws)["selected"]
        send(ws, "gameplay", type="play", id=key)
        return response(ws)["scene"]["revision"]

    # Lose the answer to an accepted action. Resume through a fresh grant and
    # retry the same prior revision. Exactly one committed turn must survive.
    active = login(email, password)
    move = dict(type="play", id=key, revision="0", action="arrive")
    with connection("normal") as ws:
        assert redeem(ws, ticket(active)) == "entered"
        assert select(ws) == "0"
        send(ws, "gameplay", **move)
        for _ in range(50):
            if sql(f"SELECT revision FROM play_states WHERE character_id={int(key)}", normal=True) == "1":
                break
            time.sleep(.1)
        else:
            raise AssertionError("Gameplay command did not commit")
        ws.socket.shutdown(socket.SHUT_RDWR)

    def selector(access):
        digest = hashlib.sha256(access.split("=")[1].encode()).hexdigest()
        return f"digest=decode('{digest}','hex')"

    with ExitStack() as stack:
        idle, absolute, lost, expired = [login(email, password) for _ in range(4)]

        def join(access, assignment):
            ws = stack.enter_context(connection("normal"))
            secret = ticket(access)
            assert sql(f"UPDATE sessions SET {assignment} WHERE {selector(access)} RETURNING 1") == "1"
            assert redeem(ws, secret) == "entered"
            return ws

        near_idle = "last_used=now()-interval '1783 seconds'"
        playing = join(active, near_idle)
        assert select(playing) == "1"
        send(playing, "gameplay", **move)
        assert response(playing)["scene"]["revision"] == "1"
        quiet = join(idle, near_idle)
        quiet.ping()
        send(quiet, "roster", type="list", archive=False, after="-1")
        assert response(quiet)["code"] == "invalid"
        ending = join(absolute, "expires_at=now()+interval '17 seconds'")
        dropped = join(lost, near_idle)
        stale = join(expired, near_idle)
        for ws in (ending, dropped, stale):
            send(ws, "roster", type="list", archive=False, after="")
            assert response(ws)["type"] == "roster"
        assert sql(f"""UPDATE sessions SET last_used=now()-interval '31 minutes'
            WHERE {selector(expired)} RETURNING 1""") == "1"
        assert sql(f"""UPDATE realm_grants SET expires_at=now()
            WHERE session_id=(SELECT id FROM sessions WHERE {selector(lost)}) RETURNING 1""") == "1"
        for ws in (dropped, stale):
            assert json.loads(ws.recv(timeout=20))["type"] == "rejected"
        assert session(expired) == 401
        assert sql(f"""SELECT last_used < now()-interval '29 minutes'
            FROM sessions WHERE {selector(lost)}""") == "t"
        assert session(lost) == 204
        for ws in (quiet, ending):
            assert json.loads(ws.recv(timeout=20))["type"] == "rejected"
        time.sleep(2)  # Account deadlines include the fraction rounded down on the wire.
        assert session(idle) == session(absolute) == 401
        send(playing, "gameplay", type="play", id=key)
        assert response(playing)["scene"]["revision"] == "1"
        assert session(active) == 204
    print("Pending action recovery, active play, idle, absolute and lost lease boundaries passed")

def additional_realms(cookie,name,password):
    from . import private
    """Offline permanent bindings span two authenticated directory pages."""
    last="The western islands of "+"A"*25
    bindings=[("west","normal_v1"),("east","hardcore_v1")]
    bindings.extend((f"island{i}","normal_v1") for i in range(5))
    try:
        for service,rule in bindings:
            label=last if service=="island4" else ("Northwest" if service=="west" else service.title())
            private.sql(f"""INSERT INTO realm_registry(id,slug,display_name,ruleset,slots,capacity,status,service_dns,fingerprint,public_url)
                VALUES('isles-{service}','{service}','{label}','{rule}',5,64,'enabled','realm-{service}',decode('{secrets.token_hex(32)}','hex'),'wss://{service}.example.test/play');""")
        with ExitStack() as stack:
            start(stack,GAME_TITLE="The Broken Crown")
            for _ in range(45):
                if private.sql("SELECT count(*) FROM realm_directory WHERE availability='online'")=="2":break
                time.sleep(1)
            else:raise AssertionError("Expected two registered realms")
            with urlopen(ORIGIN+"/api/v1/title",context=TLS,timeout=5) as reply:
                assert reply.read()==b"The Broken Crown"
            listing=[]
            for more in ("1",None):
                headers={"Cookie":cookie}
                if listing:headers["X-After-Realm"]=listing[-1]["id"]
                with urlopen(Request(ORIGIN+"/api/v1/realms",headers=headers),context=TLS,timeout=8) as reply:
                    assert reply.headers.get("X-More-Realms")==more
                    listing.extend(json.load(reply))
            assert len(listing)==9 and all(not r["available"] for r in listing[:7])
            for entry in listing[:7]:
                slug=entry["id"].removeprefix("isles-")
                assert entry["ruleset"]==dict(bindings)[slug]
                assert entry["endpoint"]=="wss://"+slug+".example.test/play"
            assert all(r["available"] for r in listing[7:])
            from .secure import inspect_directory
            inspect_directory(name,password,last)
    finally:
        private.sql("DELETE FROM realm_registry WHERE id LIKE 'isles-%'")
