"""Import catalogue sources and retain one Mealie slug and share link per dish."""
from datetime import datetime, timedelta, timezone
from pathlib import Path
from uuid import UUID
import fcntl
import json
import os
import sys

from client import PUBLIC, MealieError, request, segment

DATA = Path("/catalogue")
STATE = DATA / "mealie-links.json"


def save(state):
    temporary = STATE.with_suffix(".tmp")
    temporary.write_text(json.dumps(state, ensure_ascii=False, indent=2) + "\n")
    temporary.replace(STATE)


def sync(dish, state, group):
    entry = state.get(dish["id"], {})
    if entry.get("source") != dish["recipe"]:
        entry = {"source": dish["recipe"]}
    slug = entry.get("slug")
    if slug:
        try:
            recipe = request("/recipes/" + segment(slug))
        except MealieError as error:
            if error.status != 404:
                raise
            entry = {"source": dish["recipe"]}
            slug = None
    if not slug:
        slug = segment(request("/recipes/create/url", data={"url": dish["recipe"]}))
        entry["slug"] = slug
        state[dish["id"]] = entry
        save(state)
        recipe = request("/recipes/" + slug)

    now = datetime.now(timezone.utc)
    if (entry.get("group") != group
        or not entry.get("url")
        or entry.get("expires_at", 0) < (now + timedelta(days=30)).timestamp()):
        expires = now + timedelta(days=365)
        share = request("/shared/recipes", data={"recipeId": str(UUID(recipe["id"])),
                                                 "expiresAt": expires.isoformat()})
        token = UUID(share["id"])
        entry.update(group=group, url=f"{PUBLIC}/g/{group}/shared/r/{token}", expires_at=int(expires.timestamp()))
        state[dish["id"]] = entry
        save(state)


def main():
    group = segment(os.environ.get("MEALIE_GROUP", "home"))
    request("/recipes", query={"perPage": 1})
    dishes = json.loads((DATA / "dishes.json").read_text())
    with (DATA / ".mealie-sync.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit("En Mealie-synkronisering kjører allerede.")
        state = json.loads(STATE.read_text()) if STATE.exists() else {}
        failed = 0
        for dish in dishes:
            try:
                sync(dish, state, group)
                print(f"OK {dish['name']}", flush=True)
            except (MealieError, ValueError, KeyError) as error:
                failed += 1
                print(f"Hoppet over {dish['name']}: {error}", file=sys.stderr, flush=True)
        print(f"{len(dishes) - failed} av {len(dishes)} synkronisert.")
        return int(failed > 0)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (MealieError, OSError, ValueError) as error:
        sys.exit(str(error))
