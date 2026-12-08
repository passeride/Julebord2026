"""Server-side client for the internal Mealie service."""
import json
import os
import re
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import HTTPRedirectHandler, Request, build_opener

API = "http://mealie:9000/api"
PUBLIC = "https://oppskrifter.xn--langy-yua.com"


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def segment(value):
    if not isinstance(value, str) or not re.fullmatch(r"[\w-]+", value):
        raise ValueError("Ugyldig oppskrifts-ID eller gruppenavn.")
    return value


class MealieError(RuntimeError):
    def __init__(self, message, status=None):
        super().__init__(message)
        self.status = status


def request(path, *, data=None, query=None):
    token = os.environ.get("MEALIE_API_TOKEN")
    if not token:
        raise MealieError("Mealie API-token mangler.")
    url = API + path
    if query:
        url += "?" + urlencode(query)
    headers = {"Authorization": f"Bearer {token}", "Accept": "application/json"}
    if data is not None:
        headers["Content-Type"] = "application/json"
    req = Request(url, data=json.dumps(data).encode() if data is not None else None, headers=headers)
    try:
        with build_opener(NoRedirect()).open(req, timeout=45) as response:
            return json.load(response)
    except HTTPError as error:
        raise MealieError(f"Mealie svarte med HTTP {error.code}.", error.code) from None
    except (URLError, TimeoutError, ValueError):
        raise MealieError("Mealie svarte ikke med gyldig JSON.") from None
