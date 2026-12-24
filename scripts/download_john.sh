#!/usr/bin/env bash

# DON'T USE THIS.

# Perseus forbids automoated downloads here 
# https://www.perseus.tufts.edu/hopper/help/faq#reuse , contra their robots.txt.
# Instead use the Github repo https://github.com/PerseusDL/ .

# Download every chapter page of the Gospel of John from Perseus
# (Perseus:text:1999.01.0155, the Greek New Testament).
#
# Usage: ./download_john.sh [output_dir]
#
# Waits about a minute, with random jitter, between requests.
# Skips chapters that have already been downloaded, so you can rerun it after an interruption.

set -euo pipefail

OUT_DIR="${1:-john_pages}"
BASE_URL='https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.01.0155:book=John:chapter='
CHAPTERS=21
USER_AGENT='Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36'

# Delay = BASE_DELAY +/- up to JITTER seconds (so 45–75 s by default).
BASE_DELAY=60
JITTER=15

mkdir -p "$OUT_DIR"

first=1
for ch in $(seq 1 "$CHAPTERS"); do
    out="$OUT_DIR/john_$(printf '%02d' "$ch").html"

    if [[ -s "$out" ]]; then
        echo "Chapter $ch already downloaded, skipping."
        continue
    fi

    if [[ $first -eq 0 ]]; then
        delay=$(( BASE_DELAY - JITTER + RANDOM % (2 * JITTER + 1) ))
        echo "Sleeping ${delay}s..."
        sleep "$delay"
    fi
    first=0

    echo "Fetching chapter $ch -> $out"
    if curl --fail --silent --show-error --location \
            --retry 3 --retry-delay 30 \
            -A "$USER_AGENT" \
            -H 'Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8' \
            -H 'Accept-Language: en-US,en;q=0.9' \
            -o "$out.part" \
            "${BASE_URL}${ch}"; then
        mv "$out.part" "$out"
    else
        echo "Failed to fetch chapter $ch" >&2
        rm -f "$out.part"
    fi
done

echo "Done. Pages saved in $OUT_DIR/"
