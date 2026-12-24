#!/usr/bin/env bash
# Download the Liddell-Scott-Jones lexicon (TEI XML) from the PerseusDL/lexica
# repository on GitHub.
#
# Usage: scripts/download_lsj.sh [output_dir]    (default: data/lsj in the repo)
#
# The file list and sizes come from the GitHub API, so new or renamed files
# are picked up. A file already present with the expected size is skipped, so
# the script can be rerun to resume or to check an existing download.
#
# Source: https://github.com/PerseusDL/lexica/tree/master/CTS_XML_TEI/perseus/pdllex/grc/lsj
# License: CC BY-SA 4.0; see data/README.md for the requested citation.

set -euo pipefail

REPO='PerseusDL/lexica'
BRANCH='master'
DIR='CTS_XML_TEI/perseus/pdllex/grc/lsj'
API_URL="https://api.github.com/repos/$REPO/contents/$DIR?ref=$BRANCH"
RAW_URL="https://raw.githubusercontent.com/$REPO/$BRANCH/$DIR"
DELAY=2

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT_DIR="${1:-$script_dir/../data/lsj}"
mkdir -p "$OUT_DIR"

# Lines of "<size> <name>" for every file in the directory.
listing="$(curl -fsSL "$API_URL" | python3 -I -c '
import json, sys
for f in json.load(sys.stdin):
    if f["type"] == "file":
        print(f["size"], f["name"])
')"

if [[ -z "$listing" ]]; then
    echo "No files listed at $API_URL" >&2
    exit 1
fi

file_size() { stat -f %z "$1" 2>/dev/null || stat -c %s "$1"; }

fetched=0 skipped=0 failed=0
while read -r size name; do
    out="$OUT_DIR/$name"
    if [[ -f "$out" && "$(file_size "$out")" == "$size" ]]; then
        skipped=$((skipped + 1))
        continue
    fi

    [[ $fetched -gt 0 || $failed -gt 0 ]] && sleep "$DELAY"
    echo "Fetching $name ($size bytes)"
    if curl -fsSL --retry 3 --retry-delay 10 -o "$out.part" "$RAW_URL/$name" \
            && [[ "$(file_size "$out.part")" == "$size" ]]; then
        mv "$out.part" "$out"
        fetched=$((fetched + 1))
    else
        echo "  failed (download error or size mismatch): $name" >&2
        rm -f "$out.part"
        failed=$((failed + 1))
    fi
done <<< "$listing"

echo "Done: $fetched fetched, $skipped already present, $failed failed. Files in $OUT_DIR"
[[ $failed -eq 0 ]]
