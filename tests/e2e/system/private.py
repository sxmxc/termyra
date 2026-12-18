"""TLS identities and operator SQL for the owned isolated Compose project."""

import hashlib
import os
from pathlib import Path
import ssl
import subprocess
import time

ROOT = Path(os.environ["INTERNAL_CA"]).parents[2]


def identity(service):
    return dict(SERVICE_DNS=service, SERVICE_TLS_DIR=str(ROOT / "services" / service))


def fingerprint(service):
    cert = (ROOT / "services" / service / "tls.crt").read_text()
    return hashlib.sha256(ssl.PEM_cert_to_DER_cert(cert)).hexdigest()


def sql(query):
    return subprocess.run(
        [
            "docker",
            "exec",
            "-i",
            os.environ["SUD_TEST_DB"],
            "psql",
            "-XqAt",
            "-U",
            "game",
            "-d",
            "termyra_accounts",
            "-v",
            "ON_ERROR_STOP=1",
        ],
        text=True,
        input=query,
        capture_output=True,
        check=True,
    ).stdout.strip()


def wait_ready(child, addr):
    for _ in range(120):
        assert child.poll() is None
        if (
            subprocess.run(
                ["target/debug/server", "healthcheck"],
                env=dict(os.environ, LISTEN_ADDR=addr, SERVICE_DNS=child.service),
                stderr=subprocess.DEVNULL,
            ).returncode
            == 0
        ):
            return
        time.sleep(0.1)
    raise AssertionError("Realm unavailable")
