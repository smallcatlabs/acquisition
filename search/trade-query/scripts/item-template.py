#!/usr/bin/env python3
"""trade-query, added extract: the order of GGG's item template, the panel the trade site
draws an item in, for the desktop window's card (`acquisition-search`'s `panel.rs`).

    python3 -I search/trade-query/scripts/item-template.py --bundle <main.js>           # writes the extract
    python3 -I search/trade-query/scripts/item-template.py --bundle <main.js> --check   # exits 1 where it differs

Input (read in place, never copied; `MANIFEST.md`, its row and sha256): the page bundle the owner
saved, `raw/Trade - Path of Exile_files/main.<hash>.js`, gitignored. Its sha256 must be the
manifest's for that file, or nothing is written.

Output: `data/item-template-2026-09-12.txt`, names and order alone, no markup and no text of the
bundle's:
  - the first line, `sha256 <hex>`: the bundle it was read from;
  - then, in the template's order, one line per body key the template draws inside its
    `{{#each content}}`: the guard of each top-level `{{#if …}}` (and of its `{{else if …}}`),
    and the first name of an `{{#ifCond …}}`;
  - and `---` where a separator may stand: a top-level block whose body is a separator alone.
    Its guard is a flag the page's function sets where the key after it stands and something
    drawn stands before it; where the guard names two keys instead (`{{#ifCond a '&&' b}}`), the
    line is `--- a b`, a separator that stands only where both stand.
A separator inside a key's own block (a divider among `properties`, the rule a granted support
draws before itself) is that key's drawing, and no line here.
"""

import argparse
import hashlib
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TRACK = os.path.dirname(HERE)
OUT = os.path.join(TRACK, "data", "item-template-2026-09-12.txt")
MANIFEST = os.path.join(TRACK, "MANIFEST.md")
BUNDLE_ROW = re.compile(r"^\| `raw/Trade - Path of Exile_files/(main\.[0-9a-f]+\.js)` .*`([0-9a-f]{64})` \|$")
TAG = re.compile(r"\{\{\{?\s*([#/^]?)\s*([^}]*?)\s*\}?\}\}")


def manifest_sha(name):
    with open(MANIFEST, encoding="utf-8") as f:
        for line in f:
            m = BUNDLE_ROW.match(line.rstrip("\n"))
            if m and m.group(1) == name:
                return m.group(2)
    sys.exit(f"MANIFEST.md has no row for {name}")


def template(bundle):
    """The one string literal of the bundle that holds `{{#each content}}`, unescaped."""
    at = bundle.find("{{#each content}}")
    if at < 0 or bundle.find("{{#each content}}", at + 1) >= 0:
        sys.exit("the bundle holds no one `{{#each content}}`")
    start = at
    while not (bundle[start] == "'" and bundle[start - 1] != "\\"):
        start -= 1
    end = at
    while not (bundle[end] == "'" and bundle[end - 1] != "\\"):
        end += 1
    text = bundle[start + 1:end]
    return re.sub(r"\\(.)", lambda m: {"n": "\n", "t": "\t"}.get(m.group(1), m.group(1)), text)


def guard_names(words):
    """The names a block's guard reads: `if a` -> [a]; `ifCond a '&&' b` -> [a, b]."""
    return [w for w in words[1:] if re.fullmatch(r"[A-Za-z][A-Za-z0-9.]*", w)]


def order(text):
    """The extract's lines after the first, read from the template."""
    head = text.index("{{#each content}}")
    lines = []
    depth = 0  # 1: directly inside `{{#each content}}`
    block = None  # the top-level block open: its guard, its `else if`s, its body, its tags
    for m in TAG.finditer(text, head):
        kind, words = m.group(1), m.group(2).split()
        if not words:
            continue
        if kind == "#":
            depth += 1
            if depth == 2:
                block = {"guard": words, "elses": [], "from": m.end(), "tags": 0}
            elif block:
                block["tags"] += 1
        elif kind == "/":
            depth -= 1
            if depth == 0:
                break
            if depth == 1:
                if block["tags"] == 0:
                    if "separator" not in text[block["from"]:m.start()]:
                        sys.exit(f"a block holding no tag that is no separator: {block['guard']}")
                    names = guard_names(block["guard"])
                    lines.append("---" if len(names) == 1 else "--- " + " ".join(names))
                else:
                    lines.append(guard_names(block["guard"])[0])
                    lines.extend(block["elses"])
                block = None
        elif block:
            if depth == 2 and words[:2] == ["else", "if"]:
                block["elses"].append(guard_names(words[1:])[0])
            else:
                block["tags"] += 1
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--bundle", required=True, help="the saved main.<hash>.js, read in place")
    parser.add_argument("--check", action="store_true", help="exit 1 where the file on disk differs")
    args = parser.parse_args()
    with open(args.bundle, "rb") as f:
        raw = f.read()
    sha = hashlib.sha256(raw).hexdigest()
    expected = manifest_sha(os.path.basename(args.bundle))
    if sha != expected:
        sys.exit(f"the bundle's sha256 is {sha}, the manifest's {expected}: nothing written")
    lines = order(template(raw.decode("utf-8")))
    out = "".join(line + "\n" for line in [f"sha256 {sha}"] + lines)
    if args.check:
        with open(OUT, encoding="utf-8") as f:
            same = f.read() == out
        print("the extract is what the bundle gives" if same else "the extract differs from the bundle")
        sys.exit(0 if same else 1)
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"{OUT}: {len(lines)} lines after the bundle's sha256")


if __name__ == "__main__":
    main()
