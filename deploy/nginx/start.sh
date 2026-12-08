#!/bin/sh
set -eu
domain=${PUBLIC_URL#https://}
case "$domain" in ''|*[!a-z0-9.-]*) echo "Ugyldig PUBLIC_URL" >&2; exit 1;; esac
certificate="/etc/letsencrypt/live/$domain/fullchain.pem"
tls=/etc/nginx/conf.d/tls.conf
render_tls() { sed "s/DOMAIN/$domain/g" /proxy/https.conf > "$tls"; }

sed "s/DOMAIN/$domain/g" /proxy/http.conf > /etc/nginx/conf.d/default.conf
rm -f "$tls"
loaded=''
if [ -s "$certificate" ]; then
    loaded=$(sha256sum "$certificate")
    render_tls
fi
nginx -t
(
    while sleep 10; do
        [ -s "$certificate" ] || continue
        current=$(sha256sum "$certificate") || continue
        if [ "$loaded" != "$current" ]; then
            render_tls
            if nginx -t && nginx -s reload; then loaded=$current; fi
        fi
    done
) &
exec nginx -g 'daemon off;'
