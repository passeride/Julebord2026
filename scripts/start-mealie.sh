#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data
archive=data/mealie-legacy.json
if [[ ! -e "$archive" ]]; then
    temp=$(mktemp data/.mealie-legacy.XXXXXX)
    trap 'rm -f "$temp"' EXIT
    if ! git show 46deb3bf88f063d6534c02e48683499ebe2c4531:data/dishes.json > "$temp"; then
        echo "Hent den gamle katalogen fra Git eller legg en sikkerhetskopi i $archive." >&2
        exit 1
    fi
    chmod 0644 "$temp"
    mv "$temp" "$archive"
fi
export MEALIE_SYNC_UID="$(id -u)" MEALIE_SYNC_GID="$(id -g)"
docker compose -f compose.yaml -f compose.mealie.yaml up -d --build web mealie mealie-catalogue
