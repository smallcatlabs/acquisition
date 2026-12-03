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

## Stage 1's start, after `main` was merged: 2026-12-03

The 180 commits of `main` merged at `b5241c3c` changed none of the 24
answers: every mark is the block's above. They cost memory, 494 MB
against 467 at 44,000 items, and up to a tenth more time on an ask.
Stage 1 is held to this block. The stage's two designers were reading
the tree while it ran.

`tools/ask-times.py` at `ff151df7`, 24 cores, 8 runs an ask; times in ms, memory in MB.

| Items | Tabs | Ingest, s | Facts file | First ask | Warm medians | Peak memory | A holder's load | One landed tab |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22,600 | 226 | 0.9 | 41 | 543 | 518–555 | 264 | 443 | 405 |
| 44,000 | 440 | 1.9 | 80 | 1,020 | 1,001–1,059 | 495 | 849 | 814 |
| 113,000 | 1,130 | 5.5 | 208 | 2,616 | 2,608–2,882 | 1,231 | 2,342 | 2,326 |

| Items | Ask | `acq --json search --realm pc --limit 10` and | Matched | Median | Range | Peak memory | Answer |
| ---: | --- | --- | ---: | ---: | ---: | ---: | --- |
| 22,600 | the empty query |  | 22,600 | 521 | 517–536 | 264 | `92c00e2913bc` |
| 22,600 | a line's number | `'"# to maximum Life">=90'` | 687 | 528 | 520–537 | 263 | `827d02f52150` |
| 22,600 | a computed total | `'pseudo.total_ele_res>=80'` | 328 | 555 | 544–558 | 264 | `2765349a15c0` |
| 22,600 | facts alone | `'rarity=rare ilvl>=84'` | 1,345 | 529 | 518–554 | 264 | `04ce7cce3474` |
| 22,600 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 559 | 541 | 527–545 | 264 | `fb88a50777e0` |
| 22,600 | counted by class | `--count class` | 22,600 | 527 | 518–538 | 264 | `f881705ffc9e` |
| 22,600 | priced | `has:priced` | 2,825 | 518 | 511–527 | 264 | `3e1a596a368a` |
| 22,600 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 687 | 533 | 527–538 | 264 | `733fb62f2760` |
| 44,000 | the empty query |  | 44,000 | 1,009 | 1,004–1,014 | 494 | `a3ccd480f645` |
| 44,000 | a line's number | `'"# to maximum Life">=90'` | 1,338 | 1,014 | 1,005–1,018 | 494 | `1a9c9e435a33` |
| 44,000 | a computed total | `'pseudo.total_ele_res>=80'` | 692 | 1,059 | 1,050–1,066 | 494 | `8c72868071ea` |
| 44,000 | facts alone | `'rarity=rare ilvl>=84'` | 2,690 | 1,005 | 997–1,020 | 494 | `9385b5f161eb` |
| 44,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 1,052 | 1,031 | 1,027–1,044 | 495 | `57cec4f5ad94` |
| 44,000 | counted by class | `--count class` | 44,000 | 1,020 | 1,013–1,027 | 494 | `72c9326f5afb` |
| 44,000 | priced | `has:priced` | 5,500 | 1,001 | 981–1,012 | 494 | `844aff3529d3` |
| 44,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 1,338 | 1,014 | 1,005–1,026 | 494 | `c3463c2ad1ec` |
| 113,000 | the empty query |  | 113,000 | 2,608 | 2,600–2,628 | 1,231 | `23e534987ab1` |
| 113,000 | a line's number | `'"# to maximum Life">=90'` | 3,436 | 2,670 | 2,618–2,759 | 1,231 | `48b1797e0c76` |
| 113,000 | a computed total | `'pseudo.total_ele_res>=80'` | 1,836 | 2,882 | 2,722–2,903 | 1,231 | `3fb36dc4a24b` |
| 113,000 | facts alone | `'rarity=rare ilvl>=84'` | 7,035 | 2,773 | 2,641–2,906 | 1,231 | `6c4a87f4cfc5` |
| 113,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 2,635 | 2,822 | 2,804–2,844 | 1,231 | `b7ef6d2e203e` |
| 113,000 | counted by class | `--count class` | 113,000 | 2,634 | 2,598–2,813 | 1,231 | `569fd2e99256` |
| 113,000 | priced | `has:priced` | 14,125 | 2,608 | 2,569–2,819 | 1,231 | `6ce47beae1c3` |
| 113,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 3,436 | 2,687 | 2,636–2,757 | 1,231 | `bfdaccf95372` |

## Stage 1's close: 2026-12-03

Stage 1 keeps what each location's rows derive to beside the facts, a
holder makes its next corpus from the one it holds, the decode and the
evaluation run on workers, and `acq` allocates through mimalloc. All
24 answers are the ones of the block above, by their marks. At 44,000
items the eight asks are 50.5 to 66.6 ms against 1,001 to 1,059, one
landed tab 5.6 ms against 814, and the peak 319 to 350 MB against 495:
the stage's bars, 100 ms and 10 ms, are met there. At 113,000 they are
not: 105 to 135 ms and 12.8 ms. The first ask of a world, which
derives every location, is 613 ms against 1,020. The ingest is half
again as long, 2.9 s against 1.9, since it now digests each location's
items, and the kept file stood at 49 MB beside the facts' 82 after the
run. The holder's two columns are the example's, on the system's
allocator.

`tools/ask-times.py` at `0f30933c`, 24 cores, 8 runs an ask; times in ms, memory in MB.

| Items | Tabs | Ingest, s | Facts file | First ask | Warm medians | Peak memory | A holder's load | One landed tab |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22,600 | 226 | 1.4 | 42 | 357 | 31.5–41.5 | 211 | 46.7 | 4.0 |
| 44,000 | 440 | 2.9 | 82 | 613 | 50.5–66.6 | 350 | 79.7 | 5.6 |
| 113,000 | 1,130 | 8.3 | 212 | 1,514 | 105–135 | 772 | 181 | 12.8 |

| Items | Ask | `acq --json search --realm pc --limit 10` and | Matched | Median | Range | Peak memory | Answer |
| ---: | --- | --- | ---: | ---: | ---: | ---: | --- |
| 22,600 | the empty query |  | 22,600 | 36.3 | 35.2–37.4 | 210 | `92c00e2913bc` |
| 22,600 | a line's number | `'"# to maximum Life">=90'` | 687 | 32.7 | 31.9–33.8 | 194 | `827d02f52150` |
| 22,600 | a computed total | `'pseudo.total_ele_res>=80'` | 328 | 40.9 | 40.5–41.8 | 211 | `2765349a15c0` |
| 22,600 | facts alone | `'rarity=rare ilvl>=84'` | 1,345 | 31.5 | 26.3–32.7 | 193 | `04ce7cce3474` |
| 22,600 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 559 | 37.1 | 36.1–37.9 | 200 | `fb88a50777e0` |
| 22,600 | counted by class | `--count class` | 22,600 | 41.5 | 40.3–43.6 | 210 | `f881705ffc9e` |
| 22,600 | priced | `has:priced` | 2,825 | 33.4 | 31.6–34.0 | 198 | `3e1a596a368a` |
| 22,600 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 687 | 34.3 | 33.7–34.6 | 195 | `733fb62f2760` |
| 44,000 | the empty query |  | 44,000 | 59.1 | 50.7–60.3 | 350 | `a3ccd480f645` |
| 44,000 | a line's number | `'"# to maximum Life">=90'` | 1,338 | 50.5 | 48.1–57.1 | 321 | `1a9c9e435a33` |
| 44,000 | a computed total | `'pseudo.total_ele_res>=80'` | 692 | 61.7 | 53.7–67.3 | 337 | `8c72868071ea` |
| 44,000 | facts alone | `'rarity=rare ilvl>=84'` | 2,690 | 54.5 | 50.5–58.2 | 320 | `9385b5f161eb` |
| 44,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 1,052 | 60.9 | 58.4–65.3 | 326 | `57cec4f5ad94` |
| 44,000 | counted by class | `--count class` | 44,000 | 66.6 | 61.2–69.8 | 350 | `72c9326f5afb` |
| 44,000 | priced | `has:priced` | 5,500 | 52.1 | 51.0–56.6 | 322 | `844aff3529d3` |
| 44,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 1,338 | 55.6 | 49.9–58.0 | 319 | `c3463c2ad1ec` |
| 113,000 | the empty query |  | 113,000 | 121 | 114–124 | 772 | `23e534987ab1` |
| 113,000 | a line's number | `'"# to maximum Life">=90'` | 3,436 | 105 | 104–109 | 748 | `48b1797e0c76` |
| 113,000 | a computed total | `'pseudo.total_ele_res>=80'` | 1,836 | 132 | 118–145 | 752 | `3fb36dc4a24b` |
| 113,000 | facts alone | `'rarity=rare ilvl>=84'` | 7,035 | 108 | 97.5–115 | 748 | `6c4a87f4cfc5` |
| 113,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 2,635 | 121 | 110–127 | 748 | `b7ef6d2e203e` |
| 113,000 | counted by class | `--count class` | 113,000 | 135 | 124–143 | 769 | `569fd2e99256` |
| 113,000 | priced | `has:priced` | 14,125 | 109 | 97.5–115 | 745 | `6ce47beae1c3` |
| 113,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 3,436 | 107 | 106–119 | 739 | `bfdaccf95372` |

## Stage 1 on a Mac: 2026-12-03

The owner's run on his own machine, a 32 GB MacBook Air with Apple's
M4 (four performance cores and six efficiency cores), the first block
taken on macOS and the first not on the machine of the blocks above.
The tree is stage 1's close but for documents. Every mark at both
sizes is the mark of the block above, so the two systems give one
answer to each ask. At 44,000 items the eight asks are 54.4 to 69.7
ms and one landed tab 5.0 ms, inside the stage's bars as on Linux; the
first ask of a world is 976 ms against 613 on the 24 cores there.

He ran the tool at two more commits the same day, `607f3f99` and its
child `5e5e9fcc`, which differ by `acq`'s allocator alone (C213). At
44,000 items the eight asks' medians were 63.1 to 127 ms on the
system's allocator and 56.4 to 117 ms through mimalloc, each ask at
0.85 to 0.92 of its time, the peak 302 MB and 291 MB, the first ask
1,126 ms and 985 ms, and every mark the same. On Linux with glibc the
same pair gave 0.47 to 0.62.

`tools/ask-times.py` at `7dd0e628`, 10 cores, 8 runs an ask; times in ms, memory in MB.

| Items | Tabs | Ingest, s | Facts file | First ask | Warm medians | Peak memory | A holder's load | One landed tab |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 44,000 | 440 | 3.3 | 82 | 976 | 54.4–69.7 | 295 | 69.6 | 5.0 |
| 113,000 | 1,130 | 9.1 | 212 | 1,916 | 122–160 | 715 | 121 | 10.5 |

| Items | Ask | `acq --json search --realm pc --limit 10` and | Matched | Median | Range | Peak memory | Answer |
| ---: | --- | --- | ---: | ---: | ---: | ---: | --- |
| 44,000 | the empty query |  | 44,000 | 58.7 | 58.3–61.2 | 295 | `a3ccd480f645` |
| 44,000 | a line's number | `'"# to maximum Life">=90'` | 1,338 | 56.7 | 56.0–57.0 | 290 | `1a9c9e435a33` |
| 44,000 | a computed total | `'pseudo.total_ele_res>=80'` | 692 | 68.3 | 67.2–68.7 | 295 | `8c72868071ea` |
| 44,000 | facts alone | `'rarity=rare ilvl>=84'` | 2,690 | 54.7 | 53.8–55.3 | 289 | `9385b5f161eb` |
| 44,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 1,052 | 61.9 | 61.6–63.7 | 290 | `57cec4f5ad94` |
| 44,000 | counted by class | `--count class` | 44,000 | 69.7 | 69.4–70.1 | 293 | `72c9326f5afb` |
| 44,000 | priced | `has:priced` | 5,500 | 54.4 | 54.0–54.7 | 289 | `844aff3529d3` |
| 44,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 1,338 | 57.9 | 57.3–59.0 | 289 | `c3463c2ad1ec` |
| 113,000 | the empty query |  | 113,000 | 133 | 132–134 | 715 | `23e534987ab1` |
| 113,000 | a line's number | `'"# to maximum Life">=90'` | 3,436 | 128 | 127–129 | 703 | `48b1797e0c76` |
| 113,000 | a computed total | `'pseudo.total_ele_res>=80'` | 1,836 | 153 | 151–154 | 708 | `3fb36dc4a24b` |
| 113,000 | facts alone | `'rarity=rare ilvl>=84'` | 7,035 | 124 | 123–127 | 703 | `6c4a87f4cfc5` |
| 113,000 | a pattern over all text | `'text~"explo(de\|sion)s?"'` | 2,635 | 143 | 139–145 | 703 | `b7ef6d2e203e` |
| 113,000 | counted by class | `--count class` | 113,000 | 160 | 159–170 | 714 | `569fd2e99256` |
| 113,000 | priced | `has:priced` | 14,125 | 122 | 121–125 | 702 | `6ce47beae1c3` |
| 113,000 | sorted by a line's number | `'"# to maximum Life">=90' --sort 'line("# to maximum Life").arg1' --desc` | 3,436 | 130 | 128–130 | 704 | `bfdaccf95372` |
