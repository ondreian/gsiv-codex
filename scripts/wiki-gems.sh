#!/usr/bin/env bash
# Fetch where each gem is found from gswiki into data/vocabulary/088_gem_regions.tsv.
#
# Same terms as scripts/wiki-weapon-nouns.sh: a wiki has no commit to pin, so
# `vendor/wiki_gems.source` records the fetch, and the TSV is committed so a
# build never needs the network and a change arrives as a reviewable diff.
set -euo pipefail
cd "$(dirname "$0")/.."

raw=$(mktemp)
trap 'rm -f "$raw"' EXIT
curl -fsSL --max-time 120 \
  "https://gswiki.play.net/index.php?title=List_of_gems&action=raw" -o "$raw"

python3 -I - "$raw" <<'PY'
import datetime
import re
import sys

rows, named, patterns = set(), set(), []
for line in open(sys.argv[1], encoding="utf-8"):
    if "Gem table entry" not in line:
        continue
    body = line.split("Gem table entry", 1)[1].strip().rstrip("}")
    body = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]|]*)\]\]", r"\1", body)
    cells = [re.sub(r"<[^>]+>", "", c).strip() for c in body.split("|")[1:]]
    cells = [c for c in cells if not c.startswith("shaded=")]
    # Kind, name, value, place. One entry leaves the kind out.
    name = next((c for c in cells if re.match(r"(an?|some) ", c)), None)
    # One gem has only its kind: baystone.
    name = name or next((c for c in cells if c), None)
    if name is None:
        sys.exit(f"no gem name in: {line.strip()}")
    gem = re.sub(r"^(an?|some) ", "", name)
    gem = re.sub(r"\s*''.*?''", "", gem).strip()  # "(jarrable)", a note
    if "(" in gem:  # "(size) black pearl" stands for several, and names none
        patterns.append(gem)
        continue
    named.add(gem)
    place = cells[-1] if len(cells) > cells.index(name) + 2 else ""
    # "Trap" is a gem out of a trapped box, not a place.
    places = [p.strip() for p in place.split(",")]
    places = ["Any" if p == "All" else p for p in places if p not in ("", "Trap")]
    rows.update((gem, p) for p in places)

unplaced = len(named - {gem for gem, _ in rows})
if len(rows) < 400:
    sys.exit(f"only {len(rows)} rows parsed; the page shape probably changed")

with open("data/vocabulary/088_gem_regions.tsv", "w", encoding="utf-8") as f:
    f.writelines(f"{gem}\t{region}\n" for gem, region in sorted(rows))
with open("vendor/wiki_gems.source", "w", encoding="utf-8") as f:
    f.write(
        "# Where each gem is found. Players keep this page; it has no commit to pin,\n"
        "# so this records the fetch. Re-run scripts/wiki-gems.sh for a new one.\n"
        "url=https://gswiki.play.net/List_of_gems\n"
        f"fetched={datetime.date.today()}\nrows={len(rows)}\nno_place_given={unplaced}\n"
        f"# Not one gem each, so left out: {'; '.join(patterns)}\n"
    )
print(f"{len(rows)} rows, {unplaced} gems with no place given")
PY
