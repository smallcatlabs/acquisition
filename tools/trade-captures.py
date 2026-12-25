#!/usr/bin/env python3
"""The owner's captures as scrubbed extracts: search/pseudo-stats/data/captures.json
and search/pseudo-stats/data/bodies.json.

Reads search/pseudo-stats/raw/searches/<search>-search.json and <search>-fetch.json, with any
further page of the same search as <search>-fetch-2.json, -3 and so on (local
only: a fetch carries seller accounts and tokens; MANIFEST.md) and writes,
per search: its league (its row's), the query as the site returned it (the
id, decoded), whether it is the sheet's query, the response's counts, and
for each fetched item only what the evidence reads — its names, rarity, properties, the site's computed
`extended` figures, and every line with its domain, hash, flags and mods.
No item id, icon, seller, price, stash position or token leaves raw/.

Beside it, bodies.json holds each fetched item as the site sent it, for the
trade oracle, which enters it through the store's ingest: every key but
NOT_A_BODY's, and no icon. The extract above reshapes a selection, and an
item rebuilt from it loses what the search reads (`descrText`, `ilvl`,
`sockets`, `corrupted`). It holds the captures' searches by name, in fetch
order, and under `census` the owner's eight searches of 2026-09-13
(search/trade-query/raw/searches, MANIFEST.md there), whose committed census
reshapes its items as the extract does. One item to a line.

    tools/trade-captures.py             # write search/pseudo-stats/data/captures.json
    tools/trade-captures.py --check     # say what is in raw/ and write nothing

This script is raw/'s one reader; every other script reads the two files it
writes in one run, so the extract carries what they need: each item's
`item_class`, the clipboard's `Item Class:` line and nothing else of it, and
under `census` the eight searches' items. Each file names the raw it was made
from, `_raw`, the sha256 of the two inventories, by which
`trade_query.fetched` refuses two files written apart: a write that fails on
the second leaves a new item beside an old body.

Nothing is written unless both raw directories hold what their inventories
record (`sources.require`). A capture whose returned query is not its own
row's is left out of the extract and named with the row it does answer: a
mislabelled capture is no evidence for its name. How a capture and a query's
shape are read is `trade_query.py`'s.
"""

import base64
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import CAPTURES as RAW, CENSUS as CENSUS_RAW, INVENTORIES, digest, require  # noqa: E402
from trade_query import asking, bare, capture, decode, sheet  # noqa: E402

TRACK = Path(__file__).resolve().parents[1] / "search" / "pseudo-stats"
OUT = TRACK / "data" / "captures.json"
BODIES = TRACK / "data" / "bodies.json"
CENSUS = ["q1", "q2", "q2b", "q3", "q3b", "q4", "q5", "q6"]
# What leaves a body: what may not leave raw/, and what the site alone computes;
# an icon at any depth (a crucible tree's nodes carry their own)
NOT_A_BODY = ("id", "icon", "note", "extended", "pseudoMods")

ARRAYS = [
    "enchantMods", "implicitMods", "fracturedMods", "explicitMods", "craftedMods",
    "scourgeMods", "crucibleMods", "utilityMods", "veiledMods", "mutatedMods",
    "pseudoMods",
]
# Value patterns, never a bare word (search/README.md, "Traps"): a beast named
# Meatwhisper trips the bare word and is no seller's data.
SCRUBBED = ('"whisper": "', '"hideout_token": "', '"account": {', '"icon": "', '"stash": {', '"price": {')


def line(entry):
    if not isinstance(entry, dict):
        return {"description": entry}
    return {
        "description": entry["description"],
        "domain": entry.get("domain"),
        "hash": entry.get("hash"),
        "flags": entry.get("flags"),
        "mods": [
            {k: m.get(k) for k in ("name", "tier", "level", "magnitudes")}
            for m in entry.get("mods") or []
        ],
    }


def item_class(raw):
    """The clipboard's `Item Class:` line, its first (CRLF), or None."""
    text = (raw.get("extended") or {}).get("text")
    first = base64.b64decode(text).decode("utf-8", "replace").split("\n")[0].rstrip("\r") if text else ""
    return first[len("Item Class: "):] if first.startswith("Item Class: ") else None


def item(raw):
    extended = raw.get("extended", {})
    return {
        "name": raw.get("name"),
        "typeLine": raw.get("typeLine"),
        "baseType": raw.get("baseType"),
        "item_class": item_class(raw),
        "rarity": raw.get("rarity"),
        "frameType": raw.get("frameType"),
        "properties": [
            [p.get("type"), p.get("name"), [v[0] for v in p.get("values", [])]]
            for p in raw.get("properties", [])
        ],
        "extended": {k: v for k, v in extended.items() if k not in ("hashes", "text")},
        "lines": {a: [line(e) for e in raw[a]] for a in ARRAYS if a in raw},
    }


def body(raw):
    def iconless(v):
        if isinstance(v, dict):
            return {k: iconless(x) for k, x in v.items() if k != "icon"}
        if isinstance(v, list):
            return [iconless(x) for x in v]
        return v
    return {k: iconless(v) for k, v in raw.items() if k not in NOT_A_BODY}


def bodies_text(searches_bodies, census_bodies, generation):
    """The bodies file: one item to a line, so a diff names the item."""
    def group(key, searches):
        return f' "{key}": {{\n' + ",\n".join(
            f"  {json.dumps(name)}: [\n   "
            + ",\n   ".join(json.dumps(b, ensure_ascii=False) for b in items) + "\n  ]"
            for name, items in searches.items()) + "\n }"
    return ('{\n "_generated": "by tools/trade-captures.py from raw/searches (MANIFEST.md) — do not edit",\n'
            f' "_raw": "{generation}",\n'
            + group("searches", searches_bodies) + ",\n" + group("census", census_bodies) + "\n}\n")


def searches():
    return sorted(p.name[: -len("-search.json")] for p in RAW.glob("*-search.json"))


def main():
    write = sys.argv[1:] != ["--check"]
    if sys.argv[1:] not in ([], ["--check"]):
        print(__doc__)
        return 2
    require(RAW, CENSUS_RAW)
    # the raw these files are made from: what a pairing of the two checks
    generation = digest(b"".join(INVENTORIES[d].read_bytes() for d in (RAW, CENSUS_RAW)))
    rows = sheet()
    out = {
        "_generated": "by tools/trade-captures.py from raw/searches (MANIFEST.md) — do not edit",
        "_raw": generation,
        "searches": {},
    }
    bodies = {}
    for name in searches():
        read = capture(RAW, name)
        if read is None:
            print(f"{name}: not yet captured (the file is empty)")
            continue
        answer, raws, unsent = read
        returned = decode(answer["id"])
        if name in rows and bare(returned) != bare(rows[name][1]):
            # the splitter named the capture in its row's league
            others = asking(rows[name][0], returned, rows)
            print(f"{name}: LEFT OUT — the capture answers "
                  f"{'row ' + others[0] if others else 'no row of the sheet'}, not {name}")
            continue
        entry = {
            # a search is its league and its query: the league is its row's
            "league": rows[name][0] if name in rows else None,
            "returned_query": returned,
            "sheet_query": "no such row in the sheet" if name not in rows else "the same",
            "search": {k: v for k, v in answer.items() if k not in ("id", "result")},
            "ids_returned": len(answer.get("result", [])),
            "fetched": [item(r) for r in raws],
        }
        if raws:
            bodies[name] = [body(r) for r in raws]
        out["searches"][name] = entry
        print(f"{name}: sheet query {entry['sheet_query']}; total {answer.get('total')}; "
              f"{entry['ids_returned']} ids; {len(entry['fetched'])} items fetched"
              + (f", {unsent} listings the site sent no item for" if unsent else ""))
    census = {}
    out["census"] = {}
    for name in CENSUS:
        _, raws, _ = capture(CENSUS_RAW, name)
        out["census"][name] = [item(r) for r in raws]
        if raws:
            census[name] = [body(r) for r in raws]
    print(f"census: {sum(len(b) for b in census.values())} items over {len(census)} searches")
    texts = {
        OUT: json.dumps(out, indent=1, ensure_ascii=False) + "\n",
        BODIES: bodies_text(bodies, census, generation),
    }
    for path, text in texts.items():
        for bad in SCRUBBED:
            if bad in text:
                raise SystemExit(f"scrub guard: {bad!r} would leave raw/ in {path.name}")
    if not write:
        print("--check: nothing written")
        return 0
    for path, text in texts.items():
        path.write_text(text)
        print(f"wrote {path.relative_to(TRACK.parent.parent)}, {len(text.encode())} bytes; scrub guard passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
