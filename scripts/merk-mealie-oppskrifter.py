#!/usr/bin/env python3
"""Update exported Mealie recipes in place. Preview is the default."""
import argparse
from getpass import getpass
import json
import re
import sys
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


PLAN = [
    {
        "id": "3970e428-895e-4dce-b43e-9c29053ffe42",
        "slug": "joulutortun-monet-muodot-valio",
        "source": "https://www.valio.fi/ruokasesongit/joulu/joulutortut/",
        "type": "Dessert",
        "country": "Land: FI"
    },
    {
        "id": "088979a2-6559-4ca0-8067-8103f6feb771",
        "slug": "recipes-christmas-pavlova-dole-new-zealand",
        "source": "https://www.dolenz.co.nz/recipes/christmas-pavlova",
        "type": "Dessert",
        "country": "Land: NZ"
    },
    {
        "id": "70aa9279-c6e2-406a-865b-e7b7b996f785",
        "slug": "kerststol-dutch-christmas-bread-with-almond-paste",
        "source": "https://inlovewithnetherlands.com/5604/kerststol-recipe-the-dutch-christmas-bread/",
        "type": "Dessert",
        "country": "Land: NL"
    },
    {
        "id": "ca2feb76-1206-49bc-be98-24b458d89a01",
        "slug": "makowiec-polish-poppy-seed-roll",
        "source": "https://polishhousewife.com/makowiec-polish-poppy-seed-roll/",
        "type": "Dessert",
        "country": "Land: PL"
    },
    {
        "id": "9d593b99-45ae-490b-a9b4-b8b266f79614",
        "slug": "vanocka-houska-czech-braided-sweet-bread",
        "source": "https://www.cooklikeczechs.com/vanocka-recipe/",
        "type": "Dessert",
        "country": "Land: CZ"
    },
    {
        "id": "11eaba96-8a79-4ab2-985e-84c5e6443164",
        "slug": "turron-de-jijona-asi-es-su-historia-y-elaboracion",
        "source": "https://www.comunitatvalenciana.com/es/mediterraneo-en-accion/turron-de-jijona",
        "type": "Dessert",
        "country": "Land: ES"
    },
    {
        "id": "3f2d0430-bcf1-4466-b720-aad3ea6cf8d2",
        "slug": "portuguese-french-toast-easy-christmas-rabanadas-recipe",
        "source": "https://www.portugal.com/recipes/portuguese-french-toast-easy-christmas-rabanadas-recipe/",
        "type": "Dessert",
        "country": "Land: PT"
    },
    {
        "id": "90199442-25ff-41d4-9139-ede7b14a8669",
        "slug": "how-to-make-lithuanias-christmas-eve-specialty-kuciukai",
        "source": "https://www.lrt.lt/en/news-in-english/19/1570916/how-to-make-lithuania-s-christmas-eve-specialty-kuciukai",
        "type": "Dessert",
        "country": "Land: LT"
    },
    {
        "id": "4c4d6f34-8453-4b43-b291-a1374f9f51d2",
        "slug": "classic-roast-turkey",
        "source": "https://www.bbcgoodfood.com/recipes/classic-roast-turkey",
        "type": "Hovedrett",
        "country": "Land: GB"
    },
    {
        "id": "464a2165-8ee6-4b63-b556-98997a2d0db6",
        "slug": "fishermans-soup",
        "source": "https://bakukitchen.com/fisherman-s-soup/",
        "type": "Hovedrett",
        "country": "Land: HU"
    },
    {
        "id": "28819978-94a4-4d6e-bf01-90d05efd6760",
        "slug": "hangikjot-med-uppstuf-smoked-lamb-with-white-sauce",
        "source": "https://icelandmat.no/post/hangikjot-uppstuf",
        "type": "Hovedrett",
        "country": "Land: IS"
    },
    {
        "id": "c16b4092-6332-44f8-bf15-be6f6502b68b",
        "slug": "pavo-al-horno-receta-peruana-video",
        "source": "https://buenazo.pe/recetas/platos-de-fondo/pavo-navideno-peruano-receta-207",
        "type": "Hovedrett",
        "country": "Land: PE"
    },
    {
        "id": "4a6fd628-deb3-4238-a9a9-04adc7e897d4",
        "slug": "making-oyster-stew-for-christmas-blind-pig-and-the-acorn",
        "source": "https://blindpigandtheacorn.com/making-oyster-stew-for-christmas/",
        "type": "Smårett",
        "country": "Land: US"
    },
    {
        "id": "b6d9e3d7-9c8d-44ae-b480-2ad7d6507f9f",
        "slug": "flavors-of-the-season-recipe-for-jamaican-christmas-gungo-rice-and-peas",
        "source": "https://www.jamaicaexperiences.com/blogs/details/article/flavors-of-the-season-recipe-for-jamaican-christmas-gungo-rice-and-peas",
        "type": "Smårett",
        "country": "Land: JM"
    },
    {
        "id": "1f3a5627-534a-46d4-863a-565ca0a80b54",
        "slug": "vitel-tone",
        "source": "https://www.turecetatradicional.com/recetas/vitel-tone/",
        "type": "Smårett",
        "country": "Land: AR"
    },
    {
        "id": "48b0d795-2dca-47f9-b652-eee66ea474ce",
        "slug": "pan-de-jamon",
        "source": "https://www.turecetatradicional.com/recetas/pan-de-jamon/",
        "type": "Smårett",
        "country": "Land: VE"
    },
    {
        "id": "45aa7c2f-43e2-421f-b661-c1b93ad4fdc1",
        "slug": "farofa-de-natal",
        "source": "https://receitas.globo.com/datas-comemorativas/natal/farofa-de-natal-558f0fb04d388512e8000046.ghtml",
        "type": "Smårett",
        "country": "Land: BR"
    },
    {
        "id": "1de282a0-f736-4bd8-990b-097d60c6c9a8",
        "slug": "silke-su-grybais-lithuanian-herring-with-mushrooms",
        "source": "https://pantryhand.com/recipes/lithuanian-herring-mushrooms/",
        "type": "Smårett",
        "country": "Land: LT"
    },
    {
        "id": "c1907382-d2c6-45d9-ba8a-fa0c8f25f28e",
        "slug": "a-finnish-christmas-cookbook",
        "source": "https://finland.fi/christmas/christmas-cookbook/",
        "type": "Smårett",
        "country": "Land: FI"
    },
    {
        "id": "bc5afcf7-6ff8-4945-ae03-f26dc4ab548e",
        "slug": "risalamande-danish-rice-dessert-for-christmas",
        "source": "https://nordicfoodliving.com/risalamande-Danish-Rice-Dessert/",
        "type": "Dessert",
        "country": "Land: DK"
    },
    {
        "id": "8af8c302-ab14-4bb0-847a-f352409eade6",
        "slug": "unbelievably-easy-mince-pies",
        "source": "https://www.bbcgoodfood.com/recipes/unbelievably-easy-mince-pies",
        "type": "Dessert",
        "country": "Land: GB"
    },
    {
        "id": "39dccb22-0e46-4a09-be48-a3e2f18f84c7",
        "slug": "christmas-stollen",
        "source": "https://www.kingarthurbaking.com/recipes/christmas-stollen-recipe",
        "type": "Dessert",
        "country": "Land: DE"
    },
    {
        "id": "18c02af7-54f7-4fca-91b0-a125a171807d",
        "slug": "fried-carp-with-potato-salad-visitczechia",
        "source": "https://www.visitczechia.com/en-us/things-to-do/places/gastronomic-tourism/recipes/g-fried-carp-with-potato-salad",
        "type": "Hovedrett",
        "country": "Land: CZ"
    },
    {
        "id": "76ac23b2-66e4-40bc-b615-9b65f2a48bc2",
        "slug": "bacalhau-cozido-com-todos",
        "source": "https://outsider.pt/bacalhau-cozido-com-todos/",
        "type": "Hovedrett",
        "country": "Land: PT"
    },
    {
        "id": "82bf1f41-83e0-4480-bcff-319738cbcff0",
        "slug": "pinnekjott",
        "source": "https://www.matprat.no/oppskrifter/tradisjon/pinnekjott-med-rotmos/",
        "type": "Hovedrett",
        "country": "Land: NO"
    },
    {
        "id": "3b85f80e-d110-4188-9aa2-4f6ac3ed0482",
        "slug": "ribbe",
        "source": "https://www.matprat.no/oppskrifter/tradisjon/ribbe/",
        "type": "Hovedrett",
        "country": "Land: NO"
    },
    {
        "id": "4bbb19f5-36f7-4ea0-8f1d-4be9cdffa450",
        "slug": "smoked-salmon-easy-blinis",
        "source": "https://www.bbcgoodfood.com/recipes/smoked-salmon-easy-blinis",
        "type": "Smårett",
        "country": "Land: GB"
    },
    {
        "id": "2d8c6377-b8f1-4f89-9b02-3aa7748600e4",
        "slug": "ensalada-de-nochebuena",
        "source": "https://www.gob.mx/agricultura/articulos/ensalada-de-nochebuena",
        "type": "Smårett",
        "country": "Land: MX"
    },
    {
        "id": "c3a0d1b7-e5f9-4e54-8b4c-77b6c0ae1b87",
        "slug": "polish-christmas-eve-borscht-recipe-barszcz-wigilijny",
        "source": "https://polishhousewife.com/polish-christmas-eve-borscht-recipe-barszcz-wigilijny/",
        "type": "Smårett",
        "country": "Land: PL"
    },
    {
        "id": "bf81ad2a-a108-40cc-ae2b-a05f5d593dea",
        "slug": "natilla-tradicional-colombiana-recipe-colombian-christmas-sweet-custard",
        "source": "https://www.mycolombianrecipes.com/natilla-tradicional-colombiana-colombian-christmas-sweet-custard/",
        "type": "Dessert",
        "country": "Land: CO"
    },
    {
        "id": "3c71a0a5-92c8-4225-bd04-ea3bca26109d",
        "slug": "hallacas",
        "source": "https://www.bonappetit.com/recipe/hallacas",
        "type": "Smårett",
        "country": "Land: VE"
    },
    {
        "id": "acb7362b-b1d1-49c1-b3d9-2744fee5e23a",
        "slug": "red-pork-tamales",
        "source": "https://recetasmexas.com/en-us/recipe/red-pork-tamales",
        "type": "Smårett",
        "country": "Land: MX"
    },
    {
        "id": "d7123a07-543e-47b8-aaf4-0148d3fd3ecd",
        "slug": "bibingka",
        "source": "https://www.kawalingpinoy.com/bibingka/",
        "type": "Dessert",
        "country": "Land: PH"
    },
    {
        "id": "75eaf84a-b08a-43cf-9577-032eb1ad18fd",
        "slug": "danish-roast-pork-with-crackling",
        "source": "https://nordicfoodliving.com/danish-roast-pork-with-crackling-flaeskesteg/",
        "type": "Hovedrett",
        "country": "Land: DK"
    },
    {
        "id": "c0e3bfb9-558a-489c-86c1-68f0e9762374",
        "slug": "potica-a-truly-sweet-ambassador-of-slovenia",
        "source": "https://www.slovenia.info/en/press-centre/news-of-the-tourism-press-agency/6435-potica-a-truly-sweet-ambassador-of-slovenia",
        "type": "Dessert",
        "country": "Land: SI"
    },
    {
        "id": "0978aa1a-f2a2-4248-85df-6eae07a68ab4",
        "slug": "yule-log",
        "source": "https://www.bbcgoodfood.com/recipes/yule-chocolate-log",
        "type": "Dessert",
        "country": "Land: FR"
    },
    {
        "id": "1e2cdb1c-bace-408e-b582-a9e3933abb13",
        "slug": "karaage-japanese-fried-chicken",
        "source": "https://www.justonecookbook.com/karaage/",
        "type": "Hovedrett",
        "country": "Land: JP"
    },
    {
        "id": "5836a770-be9a-4428-95a8-db15483d9a41",
        "slug": "panettone",
        "source": "https://www.bbcgoodfood.com/recipes/panettone-2",
        "type": "Dessert",
        "country": "Land: IT"
    },
    {
        "id": "a88eb5ba-7f05-4e9f-b07a-b224d4a4acb0",
        "slug": "joulukinkku-finnish-christmas-ham-recipe",
        "source": "https://laplandchristmas.com/recipes/joulukinkku/",
        "type": "Hovedrett",
        "country": "Land: FI"
    },
    {
        "id": "341a3d01-ff07-45b5-bc1d-0051eb1ca971",
        "slug": "julskinka-swedish-christmas-ham",
        "source": "https://www.matguiden.no/en/recipes/sweden-julskinka",
        "type": "Hovedrett",
        "country": "Land: SE"
    }
]


def source_key(value):
    url = urlsplit(value or "")
    return url.netloc.lower().removeprefix("www."), url.path.rstrip("/")


def complete(recipe):
    ingredients = recipe.get("recipeIngredient", recipe.get("recipe_ingredient", []))
    steps = recipe.get("recipeInstructions", recipe.get("recipe_instructions", []))
    has_ingredient = any(
        item.get("food") or any(
            (item.get(key) or "").strip()
            and "could not detect" not in item[key].casefold()
            for key in ("note", "display", "originalText", "original_text")
        ) for item in ingredients
    )
    has_step = any((step.get("text") or "").strip()
                   and "could not detect" not in step["text"].casefold() for step in steps)
    return has_ingredient and has_step


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", default="https://oppskrifter.xn--langy-yua.com")
    parser.add_argument("--apply", action="store_true", help="Lagre endringene. Uten dette vises en forhåndsvisning.")
    args = parser.parse_args()
    base = urlsplit(args.url)
    if ((base.scheme != "https" and (base.scheme, base.hostname) != ("http", "127.0.0.1"))
        or not base.hostname or base.username or base.password or base.path not in ("", "/")
        or base.query or base.fragment):
        parser.error("Bruk en HTTPS-adresse eller http://127.0.0.1:8081.")
    token = getpass("Mealie API-token: ").strip()
    if not token:
        parser.error("API-token mangler.")
    opener = build_opener(NoRedirect())

    def call(path, method="GET", body=None):
        request = Request(args.url.rstrip("/") + "/api" + path,
                          data=None if body is None else json.dumps(body).encode(),
                          headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"},
                          method=method)
        with opener.open(request, timeout=20) as result:
            return json.load(result)

    known = {}
    page = 1
    while True:
        result = call(f"/organizers/tags?page={page}&perPage=100")
        known.update({tag["name"].casefold(): tag for tag in result["items"]})
        total_pages = result.get("total_pages", result.get("totalPages"))
        if total_pages is None and "next" not in result:
            raise ValueError("Mealie-svaret mangler informasjon om neste side.")
        if total_pages is not None:
            has_next_page = page < total_pages
        else:
            has_next_page = bool(result["next"])
        if not has_next_page:
            break
        page += 1

    failed = 0
    for row in PLAN:
        path = "/recipes/" + quote(row["slug"], safe="")
        try:
            recipe = call(path)
            if recipe.get("id") != row["id"] or source_key(recipe.get("orgURL")) != source_key(row["source"]):
                raise ValueError("ID eller kilde avviker fra eksporten")
            old = recipe.get("tags", [])
            existing = {tag["name"].strip().casefold(): tag for tag in old}
            actual = complete(recipe)
            names = [row["type"], row["country"], "Jul" if actual else "Mangler oppskrift"]
            managed = {"smårett", "hovedrett", "dessert", "mangler oppskrift"}
            preserved = [tag for key, tag in existing.items()
                         if key not in managed and not re.fullmatch(r"land:\s*[a-z]{2}", key)
                         and (actual or key not in {"jul", "julebord"})]
            final_names = {tag["name"].casefold() for tag in preserved} | {name.casefold() for name in names}
            if final_names == set(existing):
                print(f"{row['slug']}: har riktige tagger")
                continue
            print(f"{row['slug']}: {', '.join(names)}")
            if not args.apply:
                continue
            for name in names:
                key = name.casefold()
                if key not in known:
                    known[key] = call("/organizers/tags", "POST", {"name": name})
            updated = {tag["id"]: tag for tag in preserved}
            updated.update({known[name.casefold()]["id"]: known[name.casefold()] for name in names})
            saved = call(path, "PATCH", {"tags": list(updated.values())})
            if {tag["name"].casefold() for tag in saved["tags"]} != final_names:
                raise ValueError("Mealie returnerte andre tagger enn forventet")
        except (HTTPError, URLError, TimeoutError, ValueError, KeyError) as error:
            failed += 1
            print(f"Hoppet over {row['slug']}: {error}", file=sys.stderr)
    print(f"{'Oppdatering' if args.apply else 'Forhåndsvisning'} ferdig. {len(PLAN) - failed} kontrollert, {failed} feil.")
    return bool(failed)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (HTTPError, URLError, TimeoutError, ValueError, KeyError) as error:
        sys.exit(f"Kunne ikke lese tagger fra Mealie: {error}")
