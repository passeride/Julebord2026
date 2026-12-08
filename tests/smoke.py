"""Exercise the deployed service using only Python's standard library."""
import base64
import os
import re
from html.parser import HTMLParser
from urllib.error import HTTPError
from urllib.parse import urlencode, urlsplit
from urllib.request import Request, urlopen

base = "http://localhost:8080"
auth = base64.b64encode(("admin:" + os.environ["ADMIN_PASSWORD"]).encode()).decode()


class Inputs(HTMLParser):
    def __init__(self, html):
        super().__init__()
        self.fields = []
        self.feed(html)

    def handle_starttag(self, tag, attrs):
        if tag == "input":
            self.fields.append(dict(attrs))

    def value(self, key, value):
        return next(f["value"] for f in self.fields if f.get(key) == value)


def visit(path, data=None, admin=False):
    headers = {"Authorization": "Basic " + auth} if admin else {}
    body = urlencode(data).encode() if data is not None else None
    with urlopen(Request(base + path, body, headers), timeout=10) as response:
        return urlsplit(response.url).path, response.read().decode()


def denied(path, status, **kwargs):
    try:
        visit(path, **kwargs)
    except HTTPError as error:
        assert error.code == status
    else:
        raise AssertionError(path)


denied("/admin", 401)
_, page = visit("/admin", admin=True)
csrf = Inputs(page).value("name", "csrf")
event, _ = visit("/admin", dict(csrf=csrf, title="Testfest", date="2026-12-18",
    address="Strandgata 1, Molde", program="Middag klokka sju", questions="Ønskelåt?"), True)
assert re.fullmatch(r"/admin/arrangement/\d+", event)
denied(event, 403, data=dict(csrf="feil", guest="Test"), admin=True)
_, page = visit(event, dict(csrf=csrf, guest="Testgjest"), True)
invite = next(
    urlsplit(f["value"]).path for f in Inputs(page).fields if "readonly" in f)
assert re.fullmatch(r"/i/[0-9a-f]{32}", invite)
assert visit(invite + "/program")[0] == invite
_, welcome = visit(invite)
assert all(word in welcome for word in ["Ønskelåt?", "Strandgata 1, Molde", "fredag 18. desember 2026"])
headers = re.findall(r'<th scope="col">([^<]+)</th>', welcome)
assert headers == ["Ma", "Ti", "On", "To", "Fr", "Lø", "Sø"]
week = next(row for row in re.findall(r"<tr>(.*?)</tr>", welcome, re.S) if 'class="event-day"' in row)
assert '>18</strong>' in re.findall(r"<td>(.*?)</td>", week)[4]
denied(event + "/adresse", 403, data=dict(csrf="feil", address="Feil"), admin=True)
visit(event + "/adresse", dict(csrf=csrf, address="Storgata 2, Molde"), admin=True)
assert "Storgata 2, Molde" in visit(invite)[1]
for choice in ("Ja", "Nei"):
    path, page = visit(invite, dict(availability=choice, food="Glutenfritt", q0="Romjulsdrøm"))
    assert path == invite + "/program" and "Middag klokka sju" in page and "Storgata 2, Molde" in page
    _, page = visit(event, admin=True)
    assert all(word in page for word in [choice, "Glutenfritt", "Romjulsdrøm"])
denied("/i/ugyldig", 404)
print("Invitasjonsflyten er verifisert.")
