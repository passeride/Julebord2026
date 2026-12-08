"""Read-only Streamable HTTP MCP tools for Einart."""
import hmac
import os

import uvicorn
from mcp.server.fastmcp import FastMCP
from mcp.server.transport_security import TransportSecuritySettings
from starlette.responses import PlainTextResponse

from client import request, segment

mcp = FastMCP(
    "Mealie oppskrifter",
    stateless_http=True,
    json_response=True,
    transport_security=TransportSecuritySettings(
        enable_dns_rebinding_protection=True,
        allowed_hosts=["127.0.0.1:*", "localhost:*", "mealie-mcp:*"],
        allowed_origins=[],
    ),
)


@mcp.tool()
def search_recipes(query: str, limit: int = 10) -> list[dict]:
    """Søk i Mealie etter oppskrifter. Bruk slug fra treffet for å hente hele oppskriften."""
    result = request("/recipes", query={"search": query[:200], "perPage": max(1, min(limit, 30))})
    return [{key: item.get(key) for key in ("name", "slug", "description", "orgURL")} for item in result["items"]]


@mcp.tool()
def get_recipe(slug: str) -> dict:
    """Hent ingredienser, porsjoner og fremgangsmåte fra en oppskrift."""
    recipe = request("/recipes/" + segment(slug))
    return {key: recipe.get(key) for key in ("name", "slug", "description", "orgURL",
                                             "recipeServings", "recipeIngredient", "recipeInstructions")}


def main():
    key = os.environ.get("MEALIE_MCP_KEY", "")
    if len(key) < 32 or not key.isascii():
        raise SystemExit("Sett MEALIE_MCP_KEY til minst 32 ASCII-tegn.")
    expected = ("Bearer " + key).encode()
    app = mcp.streamable_http_app()

    async def authenticated(scope, receive, send):
        if scope["type"] == "http":
            authorization = dict(scope["headers"]).get(b"authorization", b"")
            if not hmac.compare_digest(authorization, expected):
                response = PlainTextResponse("Unauthorized", status_code=401, headers={"WWW-Authenticate": "Bearer"})
                await response(scope, receive, send)
                return
        await app(scope, receive, send)

    uvicorn.run(authenticated, host="0.0.0.0", port=8000)


if __name__ == "__main__":
    main()
