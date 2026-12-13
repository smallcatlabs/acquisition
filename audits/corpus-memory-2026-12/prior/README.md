# What was read before the measurement

Five reads taken on 2026-12-12 while the brief
(`roadmap/briefs/corpus-bytes.md`) was written, four of them by
subagents. None is a record. Each is a claim the measurement confirms
or corrects over the owner's items, and the session that launched
them rechecked only what it says it did.

## The generator reaches a million

`python3 -I tools/ask-times.py 1000000 --runs 3` at `2821b3760`, on
the owner's Mac (10 cores, 32 GB), whole in `ask-times-1m.txt`. It was
taken while a live refresh ran on the same machine, which C185 (a
measurement runs alone) forbids a record, so it says only that the
generator and the tool run at that size, and roughly what they find:
the world was written and ingested in about four minutes, an ask's
peak was 6.2 GB, a one-shot ask 1.1 to 1.6 s, a holder's load 1.1 s
and one landed tab 114 ms. Against the recorded 113,000-item block,
memory and time each stay near in proportion to the items.

## The vocabulary over the trade bodies

`git cat-file blob 7c874229bc00ddf72f94f5247c6704337493e083 | python3 -I vocab-trade.py`,
its output `vocab-trade.txt`. Templates are approximated by putting
`#` for each number, which is not the deriver's rule.

- 2,178 templates over 33,560 lines: 93.5% of lines repeat one. Bases,
  typelines and property names repeat at 82 to 99%.
- A line's text as shown does not close (8,179 distinct, half seen
  once), and a rare's name does not (3,618 of 4,551).
- The 8,028 bodies are 6,477 distinct.
- The bodies carry no `icon` and no `id`. `tools/ask-times.py` gives
  each item one of its own, so a synthetic world's icons never repeat
  where a stash's repeat by base.

## The game's own vocabulary

`python3 -I vocab-game.py`, which reads the sibling clones at the pins
of `tools/sources.py` (`poe1` at export 3.30.0.2.2, `PathOfBuilding`)
and writes two files beside itself; its counts are `vocab-game.tsv`.
About 39,000 strings and 2.0 MB in all, 15,260 of them mod templates.
Not bounded by it: ids, notes, tab names, a rare's composed name (no
clone holds the word lists), the numbers in a line, 26 templates that
take a word where a number would go, the exact icon addresses, and
text newer than the export. Of the 6,928 templates the repository's
own census observed (`search/item-facts/data/mod-templates.csv`, which
mixes realms), 5,167 are in it.

## What the evaluation reads

`read-surface.md`: each field of a held item marked as read by the
evaluation, the renderers or the load, with an example of each.

One sentence of the subagent's report was wrong and is not in the
table's favour: it said no matching reads a line's shown text. A
pattern over all text does, through `Item::displayed` and
`Line::shown_rows` (`derive.rs`), called from `eval.rs`. Rechecked by
the launching session in the code. Its counts of direct reads (about
240 sites over eight files) are by pattern and approximate.

## How #463's second count is taken

Not in a file here: it is a comment on #463. An untranslated mod is an
item's line that displays as no stat of the trade stats table, and the
function that decides it is `trade::translate::displayed_as`. Nothing
counts it over a store today.
