#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
    echo "Bruk: ./scripts/setup-proxy.sh julebord.dittdomene.no epost@dittdomene.no"
}
if [[ ${1:-} == --help ]]; then usage; exit 0; fi
if [[ $# != 2 ]]; then usage >&2; exit 2; fi
domain=${1,,}
email=$2
label='[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?'
if [[ ! $domain =~ ^($label\.)+$label$ || ${#domain} -gt 253 || ! $email =~ ^[^[:space:]@]+@[^[:space:]@]+\.[^[:space:]@]+$ ]]; then
    usage >&2; exit 2
fi

docker compose version >/dev/null
command -v curl >/dev/null
[[ -f .env ]] || { echo "Kopier .env.example til .env og sett ADMIN_PASSWORD først." >&2; exit 1; }
# Compose skal bruke det samme passordet nå og etter neste omstart.
unset ADMIN_PASSWORD
export PUBLIC_URL="https://$domain"
compose=(docker compose -f compose.yaml -f compose.https.yaml)
"${compose[@]}" config -q

echo "Starter web og Nginx for $domain …"
"${compose[@]}" up -d --build web nginx
curl --noproxy '*' --retry 15 --retry-connrefused --retry-delay 1 --fail --silent --show-error \
    http://127.0.0.1:8080/stil.css -o /dev/null
curl --noproxy '*' --retry 15 --retry-connrefused --retry-delay 1 --silent --show-error \
    -H "Host: $domain" http://127.0.0.1/ -o /dev/null

echo "Henter eller gjenbruker sertifikatet …"
"${compose[@]}" run --rm --no-deps --entrypoint certbot certbot certonly \
    --non-interactive --agree-tos --email "$email" --webroot -w /var/www/acme \
    --cert-name "$domain" -d "$domain" --keep-until-expiring
"${compose[@]}" up -d certbot

# Verifiser kjeden, domenenavnet og Rust-appen gjennom den lokale proxyen.
curl --noproxy '*' --resolve "$domain:443:127.0.0.1" --retry 20 --retry-all-errors \
    --retry-delay 1 --fail --silent --show-error "$PUBLIC_URL/stil.css" -o /dev/null

umask 077
tmp=$(mktemp .env.proxy.XXXXXX)
trap 'rm -f "$tmp"' EXIT
awk '!/^[[:space:]]*(export[[:space:]]+)?PUBLIC_URL[[:space:]]*=/' .env > "$tmp"
printf 'PUBLIC_URL=%s\n' "$PUBLIC_URL" >> "$tmp"
mv "$tmp" .env
echo "Klart. Åpne $PUBLIC_URL/admin"
