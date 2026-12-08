"""Refresh the Julebord draw pool from tagged Mealie recipes."""
from datetime import datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import urlsplit
from uuid import UUID
import json
import os
import re
import sys
import time

from client import PUBLIC, request, segment, MealieError

DATA = Path("/catalogue")
OUTPUT = DATA / "mealie-catalogue.json"
COUNTRIES = json.loads(Path(__file__).with_name("countries.json").read_text())
CATEGORIES = {"smårett": "small", "hovedrett": "main", "dessert": "dessert"}


def read(path, default):
    return json.loads(path.read_text()) if path.exists() else default


def recipes():
    page = 1
    while True:
        result = request("/recipes", query={"page": page, "perPage": 100})
        yield from result["items"]
        total_pages = result.get("total_pages", result.get("totalPages"))
        if total_pages is None and "next" not in result:
            raise ValueError("Mealie-svaret mangler informasjon om neste side.")
        if total_pages is not None:
            has_next_page = page < total_pages
        else:
            has_next_page = bool(result["next"])
        if not has_next_page:
            return
        page += 1


def metadata(recipe):
    tags = {tag["name"].strip().casefold() for tag in recipe.get("tags", [])}
    types = tags | {cat["name"].strip().casefold() for cat in recipe.get("recipeCategory", [])}
    categories = types.intersection(CATEGORIES)
    countries = {m[1].upper() for tag in tags if (m := re.fullmatch(r"land:\s*([a-z]{2})", tag))}
    if not tags.intersection({"jul", "julebord"}) or len(categories) != 1 or len(countries) != 1:
        return None
    country = countries.pop()
    if country not in COUNTRIES:
        return None
    return CATEGORIES[categories.pop()], country


def share_url(recipe_id, previous, group, now):
    prefix = f"{PUBLIC}/g/{group}/shared/r/"
    old_url = previous.get("mealie_url") or ""
    if old_url.startswith(prefix) and previous.get("expires_at", 0) > now.timestamp() + 30 * 86400:
        return previous["mealie_url"], previous["expires_at"]
    expires = now + timedelta(days=365)
    response = request("/shared/recipes", data={"recipeId": recipe_id, "expiresAt": expires.isoformat()})
    return prefix + str(UUID(response["id"])), int(expires.timestamp())


def refresh():
    group = segment(os.environ.get("MEALIE_GROUP", "home"))
    now = datetime.now(timezone.utc)
    archive = {dish["id"]: dict(dish, active=False) for dish in read(DATA / "mealie-legacy.json", [])}
    archive.update({dish["id"]: dict(dish, active=False) for dish in read(OUTPUT, [])})
    known_links = read(DATA / "mealie-links.json", {})
    for legacy_id, link in known_links.items():
        if legacy_id in archive and link.get("source") == archive[legacy_id]["recipe"]:
            archive[legacy_id].update(mealie_url=link.get("url"), expires_at=link.get("expires_at"))
    count = 0
    for recipe in recipes():
        match = metadata(recipe)
        if not match:
            continue
        category, country = match
        country_name, lat, lon = COUNTRIES[country]
        recipe_id = str(UUID(recipe["id"]))
        dish_id = "mealie-" + recipe_id
        slug = segment(recipe["slug"])
        source = recipe.get("orgURL") or ""
        source_url = urlsplit(source)
        if source_url.scheme not in {"https", "http"} or not source_url.hostname:
            source = ""
        previous = archive.get(dish_id, {})
        try:
            link, expiry = share_url(recipe_id, previous, group, now)
        except (MealieError, KeyError, ValueError) as error:
            print(f"Delingslenke for {recipe['name']}: {error}", file=sys.stderr, flush=True)
            if previous.get("mealie_url") and (previous.get("expires_at") or 0) > now.timestamp():
                link, expiry = previous["mealie_url"], previous["expires_at"]
            elif source:
                link, expiry = None, None
            else:
                continue
        archive[dish_id] = dict(
            id=dish_id, slug=slug, name=recipe["name"], description=recipe.get("description") or "",
            recipe=source, category=category, country=country_name, country_code=country,
            flag="".join(chr(ord(letter) + 127397) for letter in country), lat=lat, lon=lon,
            mealie_url=link, expires_at=expiry, active=True,
        )
        count += 1

    temporary = OUTPUT.with_suffix(".tmp")
    temporary.write_text(json.dumps(sorted(archive.values(), key=lambda dish: dish["id"]), ensure_ascii=False) + "\n")
    temporary.replace(OUTPUT)
    return count


def main():
    previous = None
    while True:
        try:
            count = refresh()
            if count != previous:
                print(f"Mealie-katalog: {count} aktive juleretter.", flush=True)
                previous = count
        except (MealieError, OSError, KeyError, TypeError, ValueError) as error:
            print(f"Katalogen ble ikke oppdatert: {error}", file=sys.stderr, flush=True)
        time.sleep(60)


if __name__ == "__main__":
    main()
