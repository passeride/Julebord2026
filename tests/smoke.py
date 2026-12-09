"""Exercise the deployed service using only Python's standard library."""
import base64
import os
import re
from html.parser import HTMLParser
from http.cookies import SimpleCookie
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


def visit(path, data=None, admin=False, cookie=None):
    headers = {"Authorization": "Basic " + auth} if admin else {}
    if cookie is not None:
        headers["Cookie"] = cookie
    body = urlencode(data).encode() if data is not None else None
    with urlopen(Request(base + path, body, headers), timeout=10) as response:
        return urlsplit(response.url).path, response.read().decode()


def remember(path):
    with urlopen(base + path, timeout=10) as response:
        cookie = SimpleCookie(response.headers["Set-Cookie"])
    key, morsel = next(iter(cookie.items()))
    assert morsel["path"] == "/" and morsel["httponly"] and morsel["samesite"] == "Lax"
    assert not morsel["domain"] and int(morsel["max-age"]) == 30 * 24 * 60 * 60
    if key.startswith("__Host-"):
        assert morsel["secure"]
    return f"{key}={morsel.value}"



def denied(path, status, **kwargs):
    try:
        visit(path, **kwargs)
    except HTTPError as error:
        assert error.code == status
    else:
        raise AssertionError(path)


denied("/admin", 401)
denied("/admin/retter", 401)
_, library = visit("/admin/retter", admin=True)
assert "Rettbibliotek" in library and "Administrer oppskriftene i Mealie" in library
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
assert "personlige invitasjonslenken" in visit("/")[1]
cookie = remember(invite)
assert visit("/", cookie=cookie)[0] == invite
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
assert visit("/", cookie=cookie)[0] == invite + "/program"
denied(invite, 400, data=dict(story="1", availability="Ja"))
_, welcome = visit(invite)
choices = re.findall(
    r'data-category="([^"]+)" data-dish="([^"]+)"[^>]*>\s*<p>.*?</p>\s*<h3>([^<]+)</h3>',
    welcome, re.S,
)
denied(invite, 400, data=dict(story="1", availability="Ja", bring="ja"))
if choices:
    category, selected_id, dish = choices[0]
    fields = dict(story="1", availability="Ja", bring="ja", category=category)
    denied(invite, 409, data=dict(fields, **{f"draw_{category}": "utdatert"}))
    for _ in range(2):
        _, program = visit(invite, fields)
        assert dish in program and dish in visit(event, admin=True)[1]
    assert 'data-saved="ja"' in visit(invite)[1]
    _, page = visit(event, dict(csrf=csrf, guest="Gjest B"), True)
    invite_paths = [urlsplit(f["value"]).path for f in Inputs(page).fields if "readonly" in f]
    contender = next(path for path in invite_paths if path != invite)
    assert f'data-dish="{selected_id}"' not in visit(contender)[1]
    denied(contender, 409, data=dict(fields, **{f"draw_{category}": selected_id}))
    denied(invite, 400, data=dict(fields, custom_dish="Ovnsbakt tilbehør"))
    _, custom_program = visit(invite, dict(fields, custom_dish="Ovnsbakt tilbehør",
                                            **{f"draw_{category}": selected_id}))
    assert "Ovnsbakt tilbehør" in custom_program and "Dette tar gjestene med" in custom_program
    assert "Ovnsbakt tilbehør" in visit(event, admin=True)[1]
    assert f'data-dish="{selected_id}"' in visit(contender)[1]
    denied(contender, 409, data=dict(fields, custom_dish="OVNSBAKT TILBEHØR",
                                     **{f"draw_{category}": selected_id}))
    _, contender_program = visit(contender, dict(fields, **{f"draw_{category}": selected_id}))
    assert "Ovnsbakt tilbehør" in contender_program
    visit(contender, dict(story="1", availability="Ja", bring="nei"))
    alternative = next((choice for choice in choices if choice[0] == category and choice[1] != selected_id), None)
    if alternative:
        _, next_id, dish = alternative
        _, program = visit(invite, dict(fields, **{f"draw_{category}": next_id}))
        assert dish in program and dish in visit(event, admin=True)[1]
        assert re.search(rf'data-dish="{re.escape(next_id)}"[^>]*data-saved="ja"', visit(invite)[1])
    _, program = visit(invite, dict(story="1", availability="Ja", bring="nei"))
    assert "Tar ikke med mat" in program and dish not in program
else:
    assert "Det er ingen ledige juleretter" in welcome
    _, program = visit(invite, dict(story="1", availability="Ja", bring="nei"))
    assert "Tar ikke med mat" in program
denied("/i/ugyldig", 404)
print("Invitasjonsflyten er verifisert.")

# Use a separate event for destructive CRUD checks.
details = dict(csrf=csrf, title="CRUD-test", date="2026-12-12", address="Molde",
               program="Middag", questions="Sang?")
other, _ = visit("/admin", details, True)
_, page = visit(other, dict(csrf=csrf, guest="Anna"), True)
url = next(urlsplit(f["value"]).path for f in Inputs(page).fields if "readonly" in f)
guest_admin = other + "/gjest/" + url.rsplit("/", 1)[1]
visit(guest_admin + "/rediger", dict(csrf=csrf, guest="Anne"), True)
assert "Anne" in visit(url)[1]
visit(url, dict(availability="Ja", q0="Julenatt"))
other_cookie = remember(url + "/program")
details.update(date="2026-12-13", title="Ny tittel")
_, page = visit(other + "/rediger", details, True)
assert "gjaldt 2026-12-12" in page and "Ny tittel" in page
assert visit("/", cookie=other_cookie)[0] == url
denied(other + "/rediger", 409, data=dict(details, questions="Ny?"), admin=True)
denied(url, 409, data=dict(availability="Nei", event_date="2026-12-12"))
denied(guest_admin + "/slett", 400, data=dict(csrf=csrf), admin=True)
visit(guest_admin + "/slett", dict(csrf=csrf, confirm="ja"), True)
denied(url, 404)
with urlopen(Request(base + "/", headers={"Cookie": other_cookie}), timeout=10) as response:
    assert "Max-Age=0" in response.headers["Set-Cookie"]
    assert "personlige invitasjonslenken" in response.read().decode()
_, page = visit(other, dict(csrf=csrf, guest="Test"), True)
url = next(urlsplit(f["value"]).path for f in Inputs(page).fields if "readonly" in f)
visit(other + "/slett", dict(csrf=csrf, confirm="ja"), True)
denied(other, 404, admin=True)
denied(url, 404)
assert visit(event, admin=True)[0] == event
print("Adminoperasjonene er verifisert.")
