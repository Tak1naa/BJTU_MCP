"""Read the memu archive with the site's normal passphrase and authenticated format."""

import base64
import getpass
import hashlib
import json
import os
import pathlib
import unicodedata

from cryptography.hazmat.primitives.ciphers.aead import AESGCM

root = (
    pathlib.Path(os.getenv("XDG_DATA_HOME", os.environ["LOCALAPPDATA"] if os.name == "nt" else pathlib.Path.home() / ".local/share"))
    / "campus-portal/memu"
)


def open_archive():
    meta = json.loads((root / "events.enc.json").read_bytes())
    salt = base64.b64decode(meta["salt"])
    phrase = unicodedata.normalize("NFC", getpass.getpass()).strip()
    cipher = AESGCM(
        hashlib.pbkdf2_hmac("sha256", phrase.encode(), salt, meta["iterations"], 32)
    )

    def read(item):
        return json.loads(
            cipher.decrypt(
                base64.b64decode(item["iv"]), base64.b64decode(item["ciphertext"]), None
            )
        )

    return read(meta), salt.hex(), read


def rebuild():
    import concurrent.futures
    import subprocess
    import sys
    import time

    if not sys.stdin.isatty():
        raise SystemExit("Run interactively to enter the site passphrase")

    def get(path):
        return subprocess.check_output(
            [
                "curl",
                "--fail",
                "--silent",
                "--show-error",
                "--max-time",
                "60",
                "--retry",
                "2",
                "https://memu.bjtu.top/data/vault/" + path,
            ]
        )

    (root / "events.enc.json").write_bytes(get("events.enc.json"))
    data, salt, read = open_archive()
    ids = sorted(
        {i for e in data["events"] for h in e["history"] for i in h["emailIds"]}
    )

    def mail(i):
        time.sleep(0.4)
        name = hashlib.sha256(f"{salt}:{i}".encode()).hexdigest()[:16]
        result = read(json.loads(get("emails/" + name + ".enc.json")))
        if str(result["id"]) != str(i):
            raise ValueError("mail ID mismatch")
        return result

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        messages = list(pool.map(mail, ids))
    subprocess.run(
        [root / (".venv/Scripts/python.exe" if os.name == "nt" else ".venv/bin/python"), "-X", "utf8", "-I", root / "index.py", "build"],
        input=json.dumps(messages).encode(),
        check=True,
    )


if __name__ == "__main__":
    rebuild()
