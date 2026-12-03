# The ask times, stage by stage

What `python3 -I tools/ask-times.py` printed at each close of a stage of
branch `hindsight`, whole, from the file the agent that took it wrote:
never the builder of the stage (`roadmap/briefs/hindsight.md`, "A
builder never reports its own bar"). Newest last. A block is one machine
on one day, with nothing else running, and is read against the blocks
beside it, never as a budget. A world of one size is the same responses
at every block, so an answer's mark that differs between two blocks is
an answer that changed.

## Stage 0, the baseline: 2026-12-02

`tools/ask-times.py` at `f37c9aba`, 24 cores, 8 runs an ask; times in ms, memory in MB.

| Items | Tabs | Ingest, s | Facts file | First ask | Warm medians | Peak memory | A holder's load | One landed tab |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22,600 | 226 | 0.9 | 41 | 527 | 509–541 | 250 | 437 | 401 |
| 44,000 | 440 | 1.9 | 80 | 976 | 978–1,032 | 468 | 841 | 794 |
| 113,000 | 1,130 | 5.5 | 208 | 2,547 | 2,519–2,678 | 1,163 | 2,200 | 2,126 |

| Items | Ask | `acq --json search --realm pc --limit 10` and | Matched | Median | Range | Peak memory | Answer |
| ---: | --- | --- | ---: | ---: | ---: | ---: | --- |
| 22,600 | the empty query |  | 22,600 | 509 | 506–515 | 249 | `92c00e2913bc` |
| 22,600 | a line's number | `'"# to maximum Life">=90'` | 687 | 518 | 505–520 | 249 | `827d02f52150` |
| 22,600 | a computed total | `'pseudo.total_ele_res>=80'` | 328 | 541 | 531–546 | 250 | `2765349a15c0` |
| 22,600 | facts alone | `'rarity=rare ilvl>=84'` | 1,345 | 514 | 509–518 | 249 | `04ce7cce3474` |
| 22,600 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 559 | 524 | 520–531 | 250 | `fb88a50777e0` |
| 22,600 | counted by class | `--count class` | 22,600 | 511 | 506–519 | 249 | `f881705ffc9e` |
| 22,600 | priced | `has:priced` | 2,825 | 512 | 505–515 | 249 | `3e1a596a368a` |
| 22,600 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 687 | 519 | 503–520 | 249 | `733fb62f2760` |
| 44,000 | the empty query |  | 44,000 | 978 | 974–992 | 467 | `a3ccd480f645` |
| 44,000 | a line's number | `'"# to maximum Life">=90'` | 1,338 | 987 | 977–998 | 467 | `1a9c9e435a33` |
| 44,000 | a computed total | `'pseudo.total_ele_res>=80'` | 692 | 1,032 | 1,020–1,042 | 467 | `8c72868071ea` |
| 44,000 | facts alone | `'rarity=rare ilvl>=84'` | 2,690 | 979 | 973–1,016 | 467 | `9385b5f161eb` |
| 44,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 1,052 | 1,032 | 999–1,136 | 468 | `57cec4f5ad94` |
| 44,000 | counted by class | `--count class` | 44,000 | 1,018 | 1,007–1,024 | 467 | `72c9326f5afb` |
| 44,000 | priced | `has:priced` | 5,500 | 1,004 | 992–1,007 | 467 | `844aff3529d3` |
| 44,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 1,338 | 991 | 974–1,051 | 467 | `c3463c2ad1ec` |
| 113,000 | the empty query |  | 113,000 | 2,530 | 2,524–2,539 | 1,163 | `23e534987ab1` |
| 113,000 | a line's number | `'"# to maximum Life">=90'` | 3,436 | 2,552 | 2,543–2,559 | 1,163 | `48b1797e0c76` |
| 113,000 | a computed total | `'pseudo.total_ele_res>=80'` | 1,836 | 2,678 | 2,659–2,692 | 1,163 | `3fb36dc4a24b` |
| 113,000 | facts alone | `'rarity=rare ilvl>=84'` | 7,035 | 2,530 | 2,487–2,543 | 1,162 | `6c4a87f4cfc5` |
| 113,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 2,635 | 2,610 | 2,571–2,620 | 1,163 | `b7ef6d2e203e` |
| 113,000 | counted by class | `--count class` | 113,000 | 2,554 | 2,547–2,600 | 1,163 | `569fd2e99256` |
| 113,000 | priced | `has:priced` | 14,125 | 2,519 | 2,488–2,525 | 1,162 | `6ce47beae1c3` |
| 113,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 3,436 | 2,552 | 2,533–2,560 | 1,163 | `bfdaccf95372` |
