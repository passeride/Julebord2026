"""Keep Mealie's native signing files backed up outside its data volume."""

import fcntl
import hmac
import os
import secrets
import tempfile
from pathlib import Path

DATA = Path("/app/data")
BACKUP = Path("/run/mealie-keys")
KEY_NAMES = (".secret", ".session_secret")


def read_key(path):
    try:
        return path.read_bytes().strip()
    except FileNotFoundError:
        return b""


def save_key(path, key):
    fd, temporary = tempfile.mkstemp(dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as file:
            file.write(key + b"\n")
            file.flush()
            os.fsync(file.fileno())
        os.replace(temporary, path)
    finally:
        Path(temporary).unlink(missing_ok=True)


def persist_keys(data, backup):
    backup.chmod(0o700)
    data.mkdir(parents=True, exist_ok=True)

    with (backup / ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        for name in KEY_NAMES:
            original, copy = data / name, backup / name
            current, stored = read_key(original), read_key(copy)
            if current and stored and not hmac.compare_digest(current, stored):
                raise RuntimeError(
                    f"Mealie {name}: datavolumet og .mealie-secrets har ulike nøkler."
                )
            key = current or stored or secrets.token_hex(32).encode("ascii")
            if not stored:
                save_key(copy, key)
            if not current:
                save_key(original, key)


if __name__ == "__main__":
    try:
        persist_keys(DATA, BACKUP)
    except (OSError, RuntimeError) as error:
        raise SystemExit(str(error)) from None
    os.execv("/app/run.sh", ["/app/run.sh"])
