# counts: the numbers, each beside its script

Taken 2026-12-23, about 06:20 UTC, `origin/main` at `926c75fcf`. Run
from the worktree `.`
with `K=runs/overnight-2026-12-22/secondlook/counts`:

    python3 -I $K/ledger.py      python3 -I $K/journals.py    python3 -I $K/tonight.py
    python3 -I $K/sizes.py       python3 -I $K/flow.py        python3 -I $K/issues.py
    bash $K/releases.sh

No argument is needed. `flow.py` and `releases.sh` take a date, `sizes.py` a
commit, `issues.py` an instant. Each script's output tonight is beside it (`*.out`).
`churn.py` is the study's file, copied; `sizes.py` and `flow.py` import it.
`sizes.py`, `flow.py` and `releases.sh` read the local `origin/main`: fetch first.

## 1. Requests to the real API

| Figure | Ledger's words | Journals I parsed | Both, each send once |
| --- | ---: | ---: | ---: |
| Sends | 6,936 | 6,399 | about 7,556 |
| 429 | 0 | 0 | 0 |
| Recognised as a Cloudflare block | 0 | 0 | 0 |
| 401 | 3 | 3 | 3 |
| 400 | 93 (90 stash, 3 token) | 93 (90 stash, 3 token) | 94 (90 stash, 4 token) |
| 404 | 6 | 0 | 6 |
| 403 (on a HEAD) | 2 | 0 | 2 |
| 503 | 1 | 1 | 1 |
| No answer (lost in transport) | 2 | 2 | 2 |
| First | 2026-08-22 (local) | 2026-08-23T00:06Z | |
| Last | 2026-12-13 | 2026-12-23T06:07Z | |

- **Ledger.** `ledger.py` sums the Sends cells of 69 rows, 64 of which sent
  something: POST 83, HEAD 131, GET 6,719 = 6,933, plus 3 written beside a
  triple. The bad answers are my reading of the rows it lists (lines 43, 46,
  52, 55, 73, 85, 88, 92, 94, and 50 and 76 for lost sends). The Violations
  column holds only the 401s, the 503 and the 403s; the 400s and 404s stand
  in other cells.
- **Journals.** 43 files. Copies overlap, so a send is keyed by instant, pid,
  method and path. Mock journals and the C++ app's captures are left out.
- **Both.** For each cluster of days, journal sends above the ledger's count
  are added to the ledger: 620, of which 402 are tonight's, 209 fall on 11-17
  to 11-20, 6 on 10-13, 2 on 11-08, 1 on 08-22 to 08-27. The ledger takes no
  row for the owner's own use unless it halts a daemon or teaches a fact
  (C189), so it is not meant to be a total.
- **The rows for non-2xx in "both"** are a hand merge: the token 400s are
  09-09 (ledger only), 10-25 (journal only), 11-03 and 11-17 (both).
- **The note's "about 6,900 real sends, no 429, no block"**: re-derived as the
  ledger's 6,933 (`readers/safety/ledger.py` on its branch gives the same sum).
  It leaves out the 620. No 429 and no block hold in both sources.
- **What rests on words alone**: about 1,157 sends have no journal here (7,556
  less 6,399), among them all 550 of 12-12 and 12-13, whose cited
  `runs/2026-12-12-*` and `runs/2026-12-13-*` are not under the main checkout.
- **Block**: every bad answer the journals give a verdict (93, the 400s) is
  `unclassified`. The 503 carried none; its row calls it GGG's origin and "not a
  Cloudflare 1015/403 shape". 93 rows name Cloudflare because its headers sit
  on the 400s.
- **Tonight's ledger row**: none at `origin/main` and none on `main`
  (`git show main:RUN-LEDGER.md | grep -c '^| 2026-12-2[23]'` prints 0).
- **Not opened**: `~/.local/state/acq/log/3d0af5521370/ggg/sends.jsonl`, 2,233
  bytes, last written 2026-12-08, a real-provider journal of this workstation
  outside the folders I was given. Its few sends are not in any total unless a
  journal here copies them.
- **Wrong if**: a journal cluster exceeds its ledger rows and no own use
  explains it; or a cluster hides unledgered sends because another run's
  journal is missing (08-30 to 09-04 and 09-07 to 09-12 could).

Tonight's journal (`tonight.py`):

| Route | GET/POST 200 | HEAD 204 |
| --- | ---: | ---: |
| stash | 336 | 1 |
| character | 45 | 1 |
| character/poe2 | 8 | 1 |
| stash-list | 2 | 1 |
| character-list | 1 | 1 |
| character-list/poe2 | 1 | 1 |
| league | 1 | |
| profile | 1 | |
| oauth-token (POST) | 1 | |

402 sends: 396 answered 200, 6 answered 204, nothing else. First start
05:05:18Z, last answer 06:07:42Z, span 1 h 02 min 24 s. Two daemons: the login's
2 sends, then the download's 400 over 58 min 56 s (the "400" in
`DEPARTMENTS.md`). Longest gap between two starts 300.3 s; longest wait the
daemon recorded 300.1 s; shortest gap 0.200 s. `target/dev-logs/` holds the same
402 sends.

## 2. Releases

- One release, a pre-release: `v1.0.0-alpha.1`, tagged commit 2026-10-19,
  published 2026-10-22T02:49Z. The other seven tags are no releases.
- Days from publication to 2026-12-23: **62** (UTC dates).
- Commits on `origin/main` since the tag: **4,037**. 1,293 touch
  `crates/*/src`, 2,696 touch other paths only, 48 list no path (2 merges, the
  rest empty). Git's own path filter says 1,295: it follows the merges.
  Counted from the publication instant instead: 3,863
  (`git rev-list --count --since=2026-10-22T02:49:00Z v1.0.0-alpha.1..origin/main`).
  The note says 4,039; its study commit `040270a10` gives 4,038 by my command.
- `crates/*/src` holds tests, comments and the mock as well as product.
- People other than the owner who opened an issue, a pull request or a
  discussion: **0**. 608 issues, 6 pull requests and 1 discussion are the
  owner's account's; 24 pull requests are a bot's (`dependabot[bot]`).
- One other person has written one comment (#104, 2026-11-02). The count of
  openers misses this.
- Downloads: **47** over all assets, 29 of them archives (Windows 14, Linux
  x86_64 10, macOS arm 3, macOS Intel 1, Linux arm 1) and 18 of the checksum
  file. It cannot tell a person from a bot or from the project's own fetches,
  and tonight's `release` department holds two copies of the Linux archive.
- Wrong if: an issue was moved or deleted, or sessions opened issues under the
  owner's account for somebody else (the author field cannot show it).

## 3. Rules, checks and tests for each line of product

`ratios.py` counts nothing. It joins three tables that other scripts of the
study made and divides; it reads no git, so it cannot give today's figure.
Run unchanged on the study's folder, it reprints its own `ratios.txt` exactly
(`python3 -I $K/ratios.py $K/gov/audits/governance-2026-12/readers`). Its inputs:

| Figure | Source | What it counts |
| --- | --- | --- |
| product | `readers/work/sizes.py`, `churn.py` | lines of `.rs` and other non-JSON files under a crate's `src`, less test files, `#[cfg(test)]` items and `mockggg`; comments and blank lines included |
| test | same | lines of test files, `tests/`, `#[cfg(test)]` items, JSON under `src`, golden files |
| live | `readers/rules/rules.py` | `C<n>` bullets not in the "Held by" form, in `AGENTS.md` and `decisions/` |
| rulings_bytes | same | bytes of the ten `decisions/*.md` |
| agents_bytes | same | bytes of `AGENTS.md` |
| checkers | `readers/institutions/bulk.py` | bytes of `gate.sh`, `*-check.sh`, `bothy.py`, `road.py`, `.githooks/`, plus `*breakers.sh` |

`sizes.py` counts the same things for one commit:

| | `origin/main` today | The note, 12-22 |
| --- | ---: | ---: |
| Product lines | 141,333 | 141,333 |
| Test lines | 216,849 | 216,849 |
| Live rulings | 181 | 181 |
| Retired rulings | 56 | 56 |
| "Not doing" lines | 64 | 64 in the study's table |
| "Pinned" says nothing yet | 31 | 32 and 31, both in the note |
| `AGENTS.md`, bytes | 24,445 | 24,445 |
| `decisions/`, bytes | 175,336 | 174,798 |
| Checks, bytes | 221,942 | 221,942 |
| Breaker scripts, bytes | 228,671 | 228,671 |
| Rulings for each 1,000 product lines | 1.28 | 1.3 |
| Entry file and rulings, bytes a product line | 1.41 | 1.4 |
| Checks and breakers, bytes a product line | 3.19 | 3.2 |
| Test lines for each product line | 1.53 | 1.53 |
| Gate stages | 14 | |
| arch-check checks | 13 | |

- `decisions/` differs by 538 bytes: I count every file, the study leaves out
  `shape-baseline.tsv`.
- 32 against 31: the study's script takes "nothing yet" anywhere in an entry;
  mine takes it only right after "Pinned:".
- `python3 -I tools/bothy.py list` prints "181 decisions, 56 retired, 64
  not-doing lines", an independent agreement.
- arch-check numbers run from 5 to 19; 6 is absent and 13 is marked retired.
  The count is of the file's header, not of refusals: check 5 alone holds many.
- Nothing changed between the study's commit and `origin/main`. The seven
  commits on local `main` (the removal of `acq web`) are not in it.
- Left out: tools that are neither check nor breaker (the live-run driver,
  `preflight.sh`, the release scripts, the trade scripts), workflows, skills,
  the review checklist, and test code's own comments as a separate figure.
- Wrong if: `bothy.py list` disagrees, or a new test-file naming habit puts
  test lines among product (`churn.py`, `klass`).

## 4. Flow

| | Last 14 days (from 12-09) | Last 30 days (from 11-23) |
| --- | ---: | ---: |
| Rulings added | 22 | 42 |
| Rulings retired | 3 | 56 |
| "Not doing" lines added | 9 | 22 |
| "Not doing" lines removed | 4 | 6 |
| "Not doing" lines reworded | 8 | 6 |
| Issues opened | 130 | 325 |
| Issues closed | 135 | 299 |
| of them closed as not planned | 20 | 23 |
| Steps closed | 81 | 179 |
| of them with product lines changed | 56 | 121 |

- Windows start at 00:00 local and end at `origin/main` (git) or now (GitHub).
- Rulings compare the ids at the two ends. Ids are never reused and none
  vanished. An amendment is not counted.
- A "Not doing" line counts as reworded when at least 0.55 alike (difflib). The
  split between "reworded" and "removed and added" moves with that threshold.
- `git log --grep='^Step: '` alone gives the same 81 and 179.
- A step's commits are found as the study's `steps.py` finds them: those of the
  45 days before the close that name the step's id, touch its brief or review,
  or name its issue number in the subject. "Product" is section 3's class, so
  tests and the mock under `src` do not count, and comments do. A commit that
  names neither step nor issue is missed, so 56 and 121 may be low; a commit
  naming two steps counts for both, so they may be high. The 25 steps with none
  in 14 days are listed in `flow.out`; I read some commit subjects of
  eleven of them and checked none by its diff.

## 5. Issues

115 open, live (the fixed copy of 00:13 has 114). None has two trigger labels
or none.

| Label | Open | Median age, days | Oldest, days |
| --- | ---: | ---: | ---: |
| step | 53 | 16.2 | 62.1 |
| user | 33 | 21.4 | 62.1 |
| live | 10 | 52.2 | 62.1 |
| consumer | 6 | 58.9 | 62.1 |
| gui | 6 | 37.7 | 62.1 |
| ci | 4 | 17.1 | 24.3 |
| seat | 2 | 37.9 | 51.6 |
| ruling | 1 | 16.1 | 16.1 |
| all | 115 | 21.5 | 62.1 |

- **No comment and no edit for 30 days: 0.** This number cannot rise yet: every
  open issue was updated on or after 2026-12-13, and 53 of the fixed copy's 114
  have their latest comment on 2026-12-15, 12 on 12-13 and 13 on 12-16. Of the
  41 open for more than 30 days, 40 have their latest comment on 12-13 or
  later and one on 12-02. The count sees that something was written, not
  whether anyone took the issue up.
- 62.1 days is the age of the repository's first issues (2026-10-22). Work
  carried over from the earlier repository is older than its issue.
- `updatedAt` also moves for a label or a cross-reference, so it overstates care.

## The table

| Number | Script | Leaves out |
| --- | --- | --- |
| 6,936 sends by the ledger; 0 of 429, 0 blocks | `ledger.py` | the owner's own use without a row; tonight |
| 6,399 sends in journals, 0 of 429 | `journals.py` | about 1,157 sends with no journal here; the journal under `~/.local/state` |
| about 7,556 sends in all | `ledger.py`, last line | own use hidden in a cluster whose journals are missing |
| Not 2xx: 94 of 400, 6 of 404, 3 of 401, 2 of 403, 1 of 503, 2 lost | `journals.py` and the rows `ledger.py` lists, merged by hand | a bad answer no row tells and no journal keeps |
| Tonight: 402 sends, 0 bad, 1 h 02 min, longest gap 300.3 s | `tonight.py` | reads one named journal; a later run needs the path changed |
| 1 pre-release, 62 days | `releases.sh` | |
| 4,037 commits, 1,293 in `crates/*/src`, 2,696 elsewhere only | `releases.sh` | 48 with no path; `src` includes tests |
| 0 outside openers | `releases.sh` | one outside commenter |
| 47 downloads, 29 archives | `releases.sh` | who fetched |
| 141,333 product and 216,849 test lines | `sizes.py` | comments are inside both |
| 181 live, 56 retired, 64 "Not doing", 31 held by nothing | `sizes.py` | whether a named holder holds the rule |
| 24,445 / 175,336 / 221,942 / 228,671 bytes | `sizes.py` | drivers, workflows, skills, checklist |
| 14 stages, 13 arch checks | `sizes.py` | refusals inside a check |
| 14 days: +22 and -3 rulings, 130 and 135 issues, 81 steps, 56 with product | `flow.py` | amendments; commits that name no step |
| 30 days: +42 and -56 rulings, 325 and 299 issues, 179 steps, 121 with product | `flow.py` | the same |
| 115 open, median 21.5 days, oldest 62.1 | `issues.py` | age before the repository |
| 0 silent for 30 days | `issues.py` | the December sweep makes it 0 |

## How sure

Sure: sections 2, 3 and 5, tonight's journal, 0 of 429 in the journals, no
ledger row for tonight. Likely: the total of 7,556, the bad answers told only
by the ledger, the steps with product lines. The scripts for sections 4 and 5
and `releases.sh` need `gh`.

Not read: the ledger's Notes cells whole (I searched them for status codes),
daemon logs, the C++ app's captures, the journal under `~/.local/state`, the
issues' bodies, most of the governance readers' reports.
