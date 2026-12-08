#!/usr/bin/env bash
# Kjøres i et eget Compose-prosjekt i CI med tomme volumer.
set -euo pipefail
export PUBLIC_URL=https://julebord.example.test
domain=${PUBLIC_URL#https://}
compose=(docker compose -f compose.yaml -f compose.https.yaml)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
"${compose[@]}" up -d nginx
"${compose[@]}" run --rm --no-deps --entrypoint sh certbot -ec '
    mkdir -p /var/www/acme/.well-known/acme-challenge
    echo challenge-ok > /var/www/acme/.well-known/acme-challenge/probe'
test "$(curl -fsS http://127.0.0.1/.well-known/acme-challenge/probe)" = challenge-ok
test "$(curl -s -o /dev/null -w '%{http_code} %{redirect_url}' http://127.0.0.1/admin)" = "308 $PUBLIC_URL/admin"
for serial in 1 2; do
    openssl req -x509 -newkey rsa:2048 -nodes -days 1 -set_serial "$serial" \
        -subj "/CN=$domain" -addext "subjectAltName=DNS:$domain" \
        -keyout "$tmp/privkey.pem" -out "$tmp/fullchain.pem" 2>/dev/null
    tar -C "$tmp" -cf - privkey.pem fullchain.pem | "${compose[@]}" run --rm -T --no-deps \
        --entrypoint sh certbot -ec 'mkdir -p "$1" && tar -xf - -C "$1"' sh "/etc/letsencrypt/live/$domain"
    curl --noproxy '*' --resolve "$domain:443:127.0.0.1" --cacert "$tmp/fullchain.pem" \
        --retry 25 --retry-delay 1 --retry-all-errors -fsS "$PUBLIC_URL/stil.css" > "$tmp/style.css"
    cmp assets/style.css "$tmp/style.css"
done
