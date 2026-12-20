"""Local-only integration checks. Creates random synthetic identities in termyra_accounts."""
import json
import os
import re
import secrets
import ssl
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from urllib.request import Request, urlopen
from urllib.error import HTTPError

ORIGIN = os.environ["ACCOUNT_ORIGIN"]
MAIL = "http://127.0.0.1:"+os.environ["MAIL_UI_PORT"]+"/api/v1/"
TLS = ssl.create_default_context(cafile=os.environ["ACCOUNT_CA"])


def identity():
    name = "Test" + secrets.token_hex(6)
    return name, name + "@example.test", secrets.token_hex(12)


def mail_code(email, previous=None, subject=None):
    for _ in range(40):
        with urlopen(MAIL + "messages", timeout=3) as response:
            messages = json.load(response)["messages"]
        for message in messages:
            if message["To"][0]["Address"] == email and (subject is None or message["Subject"] == subject):
                with urlopen(MAIL + "message/" + message["ID"], timeout=3) as response:
                    code = re.search(r"\b[0-9a-f]{32}\b", json.load(response)["Text"])
                    if code and previous != code[0]:
                        return code[0]
                    # Mailpit returns newest first. Wait for a replacement instead
                    # of treating an even older message as the new code.
                    break
        time.sleep(.1)
    raise AssertionError("Mailpit code not found")


def post(action, **fields):
    request = Request(ORIGIN + "/api/v1/auth/" + action, json.dumps(fields).encode(),
                      {"Content-Type": "application/json", "Origin": ORIGIN})
    try:
        with urlopen(request, timeout=20, context=TLS) as response:
            return response.status
    except HTTPError as error:
        return error.code


def exercise():
    name, email, password = identity()
    account = dict(email=email, password=password)
    assert post("register", username="Moderator", **account) == 422
    assert post("register", username=name, **account, extra=True) == 400
    assert post("register", username="a"*5000, **account) == 413
    with ThreadPoolExecutor(2) as workers:
        def register(_):
            return post("register", username=name, **account)
        assert sorted(workers.map(register, range(2))) == [204,409]
        old = mail_code(email)
        assert post("register", username=name.lower(), email="x"+email, password=password) == 409
        assert post("register", username="X"+name, email=email.lower(), password=password) == 409
        assert post("resend-verification", email=email, password=secrets.token_hex(10)) == 401
        assert post("resend-verification", **account) == 204
        code = mail_code(email, old)
        assert post("verify-email", code=old, **account) == 401
        # Expire only this run's synthetic record in the dedicated Compose database.
        assert re.fullmatch("Test[0-9a-f]{12}", name)
        subprocess.run(["docker","exec","-i",os.environ["TERMYRA_TEST_DB"],"psql","-U","game","-d",
                        "termyra_accounts","-v","ON_ERROR_STOP=1"], check=True, text=True,
                       input=f"""UPDATE credentials SET verification_expires=now()
                       WHERE account_id=(SELECT id FROM accounts WHERE username='{name}');""")
        assert post("verify-email", code=code, **account) == 401
        assert post("resend-verification", **account) == 204
        newest = mail_code(email, code)
        def redeem(_):
            return post("verify-email", code=newest, **account)
        assert sorted(workers.map(redeem, range(2))) == [204,401]
        assert redeem(None) == 401
    print("Registration races, collisions, replacement, expiration and replay passed")


if __name__ == "__main__":
    exercise()


def private_registration(issue, revoke, expire, taken):
    """Run under invite mode on the caller's isolated installation."""
    def register(secret=None, username=None):
        name, email, password = identity()
        fields = {} if secret is None else {"invitation": secret}
        return post("register", username=username or name, email=email, password=password, **fields)

    assert register() == 422
    assert register(secrets.token_hex(16)) == 422
    number, secret = issue()
    expire(number)
    assert register(secret) == 422
    number, secret = issue()
    revoke(number)
    assert register(secret) == 422
    _, secret = issue()
    assert register(secret, "Moderator") == 422
    assert register(secret, taken) == 409
    with ThreadPoolExecutor(2) as workers:
        assert sorted(workers.map(register, [secret, secret])) == [204, 422]
    assert register(secret) == 422
    print("Invitation expiry, revocation, rollback, race and replay passed")
