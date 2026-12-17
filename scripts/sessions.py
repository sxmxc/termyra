"""Exercise account restarts with Caddy running and the local account port free."""
from concurrent.futures import ThreadPoolExecutor
import json
import re
import secrets
import socket
import subprocess
import time
from contextlib import ExitStack
from pathlib import Path
from urllib.request import Request, urlopen
from urllib.error import HTTPError

from lifecycle import process
from registration import ORIGIN, TLS, identity, mail_code, post


def start(stack, port="1025"):
    db = Path(".env.accounts").read_text().strip().split("=",1)[1]
    assert db.endswith("@127.0.0.1:55432/sud_accounts")
    child = stack.enter_context(process(
        ["target/debug/account-service"], ACCOUNT_DATABASE_URL=db,
        ACCOUNT_ORIGIN=ORIGIN, SMTP_MODE="local", SMTP_HOST="127.0.0.1",
        SMTP_FROM="game@example.test", SMTP_PORT=port))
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
    subprocess.run(["docker","compose","exec","-T","db","psql","-U","game","-d",
                    "sud_accounts","-v","ON_ERROR_STOP=1"],check=True,text=True,
                   input=f"""UPDATE sessions SET {assignment}
                   WHERE account_id=(SELECT id FROM accounts WHERE username='{name}');""")


def exercise():
    with socket.socket() as probe:
        assert probe.connect_ex(("127.0.0.1",8090)) != 0, "Stop local account service first"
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
    with ExitStack() as stack:
        start(stack)
        assert session(first)==204
        assert session(first,"POST",False)==403
        assert session(first,"POST")==204 and session(first)==401 and session(second)==204
        third=login(name,password)
        assert session(second,"DELETE")==204 and session(third)==session(second)==401
        fourth=login(email,password)
        expire(name,"last_used=now()-interval '31 minutes'")
        assert session(fourth)==401
        fifth=login(name,password)
        expire(name,"expires_at=now()")
        assert session(fifth)==401
        before=login(name,password)
        other=login(email,password)
        assert post("forgot-password",email=identity()[1])==post("forgot-password",email=email.lower())==204
        old=mail_code(email,subject="Reset your password")
        assert re.fullmatch("Test[0-9a-f]{12}", name)
        subprocess.run(["docker","compose","exec","-T","db","psql","-U","game","-d",
                        "sud_accounts","-v","ON_ERROR_STOP=1"],check=True,text=True,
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


if __name__ == "__main__":
    exercise()
