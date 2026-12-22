"""shared_file.py AGENTS.md > decisions/shared.md — where conditions B and C keep what the router drops.

Cuts three sections of the entry file whole, by their headings, and writes
them as one file of the registry's shape, so `tools/bothy.py` reads the
cross-cutting rulings as the entries of an area named `shared` (`list
decisions --area shared`, `show C<n>`, and whole in a pack for each one a
file cites) with no change to the tool. The invariants (with their
*Pinned:* lists) and the principles follow as text: no entry starts with
`- **C`, so the tool reads past them. Not a word is changed.
"""
import sys

lines = open(sys.argv[1], encoding="utf-8").read().split("\n")


def section(name):
    i = lines.index("## " + name)
    j = next((k for k in range(i + 1, len(lines)) if lines[k].startswith("## ")), len(lines))
    return "\n".join(lines[i + 1:j]).strip("\n")


print("# Decisions — Shared: what every area must know\n")
print("Part of the decision registry: the rulings that bind every area, then the invariants with the tests and checks "
      "that pin each, then the principles the rulings fold, each cut whole from `AGENTS.md` as it stood.\n")
print("## Cross-cutting rulings\n\n" + section("Cross-cutting rulings") + "\n")
print("## The invariants and what pins each\n\n" + section("Invariants") + "\n")
print("## Principles\n\n" + section("Principles"))
