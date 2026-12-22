"""router_check.py AGENTS.md [AGENTS.md ...] — the router and the floor are the entry file's own words.

Every paragraph, bullet and numbered item of `router.md` and `floor.md`
must occur whole in each AGENTS.md named, white space aside, unless it is
a heading or one of the lines `router-new-lines.txt` lists (the pointers
the router adds). An invariant is compared up to its *Pinned:* list, which
the router leaves out. Prints each block that fails and exits 1, or one
line a file and exits 0. Run it against today's AGENTS.md and against the
one in the commit the worlds are cut at.
"""
import os, re, sys

here = os.path.dirname(os.path.abspath(__file__))


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


def blocks(text):
    out, cur = [], []
    for line in text.split("\n"):
        if not line.strip():
            if cur:
                out.append(cur)
                cur = []
        elif re.match(r"^(\d+\.|-) ", line) and cur:
            out.append(cur)
            cur = [line]
        else:
            cur.append(line)
    if cur:
        out.append(cur)
    return [norm(" ".join(b)) for b in out]


new = {norm(l) for l in open(os.path.join(here, "router-new-lines.txt"), encoding="utf-8") if l.strip()}
bad = 0
for target in sys.argv[1:]:
    whole = norm(open(target, encoding="utf-8").read())
    for name in ("router.md", "floor.md"):
        text = open(os.path.join(here, name), encoding="utf-8").read()
        kept = added = 0
        for b in blocks(text):
            if b.startswith("#"):
                continue
            if b in new:
                added += 1
            elif b in whole:
                kept += 1
            else:
                bad += 1
                print(f"{name}: not in {target}: {b[:120]}")
        print(f"{name} against {target}: {kept} blocks are the file's own words, {added} are the router's pointers, "
              f"{len(text.encode())} bytes of {len(open(target, 'rb').read())}")
sys.exit(1 if bad else 0)
