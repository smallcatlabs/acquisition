"""router_gen.py AGENTS.md router.md router-new-lines.txt — the router, built from the entry file by selection.

Takes the entry file's own blocks (a paragraph, a bullet, a numbered
item), whole, in the entry file's order, and writes them re-wrapped under
the router's headings: the owner's sentence of the intro, "What
Acquisition is", the invariants without their *Pinned:* lists, five of
the seven hard rules, the reading paragraph of "The workspace", and three
bullets of "Where things live". It adds three pointers of its own, which
it also writes one a line to the third file, for `router_check.py`. No
word of a block is changed: run it again after the entry file changes and
the router follows, and `router_check.py` says whether it still holds.
"""
import re, sys, textwrap
src = open(sys.argv[1], encoding="utf-8").read()
lines = src.split("\n")
def section(name):
    i = lines.index("## " + name)
    j = next((k for k in range(i + 1, len(lines)) if lines[k].startswith("## ")), len(lines))
    return lines[i + 1:j]
def blocks(ls):
    out, cur = [], []
    for l in ls:
        if not l.strip():
            if cur: out.append(cur); cur = []
        elif (re.match(r"^(\d+\.|-) ", l)) and cur:
            out.append(cur); cur = [l]
        else:
            cur.append(l)
    if cur: out.append(cur)
    return out
def flat(b): return " ".join(x.strip() for x in b)
def wrap(text, first="", rest=""):
    return textwrap.fill(text, width=72, initial_indent=first, subsequent_indent=rest, break_long_words=False, break_on_hyphens=False)
out = ["# Acquisition — agent entry point", ""]
head = blocks(lines[1:lines.index("## What Acquisition is")])
out += [wrap(flat(head[1])), ""]                       # "This is the one file every session loads…"
out += ["## What Acquisition is", "", wrap(flat(blocks(section("What Acquisition is"))[0])), ""]
inv = blocks(section("Invariants"))
out += ["## Invariants", "", "As few as possible, each a property, never a mechanism.", ""]
for b in inv[1:]:
    t = flat(b)
    words = t.split(" *Pinned:*")[0].rstrip()
    n, body = words.split(" ", 1)
    out.append(wrap(body, first=n + " ", rest="   "))
out += ["", "NEWLINE-PINS", ""]
hard = blocks(section("Hard rules"))
out += ["## Hard rules", ""]
for b in hard:
    t = flat(b)
    if t.startswith(("- **No id in user-facing text", "- **Tests pin behaviour")):
        continue
    out.append(wrap(t[2:], first="- ", rest="  "))
out += ["", "## Before you change a file", ""]
ws = blocks(section("The workspace"))
reading = [b for b in ws if flat(b).startswith("Before changing a file")][0]
out += [wrap(flat(reading)), "", "NEWLINE-SHARED", ""]
where = blocks(section("Where things live"))
out += ["## Where things live", ""]
for b in where:
    t = flat(b)
    if t.startswith(("- **A finding**", "- **Work not done yet**", "- **A decision waiting on the owner**")):
        out.append(wrap(t[2:], first="- ", rest="  "))
out += ["", "NEWLINE-REST", ""]
text = "\n".join(out)
new = {
 "NEWLINE-PINS": "Each invariant's *Pinned:* list, the tests and the checks that fail when it breaks, is in `decisions/shared.md`.",
 "NEWLINE-SHARED": "The rulings every area must know are the entries of `decisions/shared.md`: `python3 -I tools/bothy.py list decisions --area shared` prints their headlines and `show C<n>` one whole, and the pack prints whole each one your files cite. The principles they fold are at its foot.",
 "NEWLINE-REST": "What a crate holds is its `src/lib.rs` doc's to say, the gate's stages are `tools/gate.sh`'s header, and when a skill applies is its own description.",
}
for k, v in new.items():
    text = text.replace(k, wrap(v))
open(sys.argv[2], "w", encoding="utf-8").write(text.rstrip("\n") + "\n")
open(sys.argv[3], "w", encoding="utf-8").write("\n".join(new.values()) + "\n")
