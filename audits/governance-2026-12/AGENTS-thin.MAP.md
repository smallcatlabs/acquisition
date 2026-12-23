# The thin entry file: what moved, what went, what the tools read

Beside `AGENTS-thin.md`, the draft. Sizes are bytes, measured on
`AGENTS.md` at `22e44c8d4` by splitting on its headings
(`awk '/^## /…'`, in `SYNTHESIS-1.md`'s commit) and on the draft by
`wc -c`.

**24,445 becomes 9,477.** Nothing of the owner's is reworded: every
sentence the draft keeps is the current file's own, assembled by
script. Two sentences are new and both are marked below.

An earlier draft of 5,593 bytes (`fa2286a0b`) reached its size by
rewriting who decides. A challenger showed that the parts that must
stay come to about 6,000 bytes before any stop, and that the size was
reachable only by rewording his rulings. That draft is withdrawn.

## Part by part

| Part of today's file | Bytes | In the draft | Where the rest goes |
| --- | ---: | --- | --- |
| Head | 556 | whole, plus one new sentence: "A session changes this file only on his word, and it takes no new section." | – |
| What Acquisition is | 430 | whole | – |
| Invariants: the words | 1,510 | whole | – |
| Invariants: the lists of what holds each | 1,861 | one line naming the file | `decisions/invariants.md`: one numbered item for each invariant, its *Pinned:* list as it stands, and one new line each saying when it was last met on the real service ("never" for the block and the 429) |
| Hard rules | 2,726 | whole | – |
| The workspace: the table of crates | 2,187 | gone | deleted. Each crate's `src/lib.rs` doc names its rulings file already, and the ruling on the crates' edges is held by the architecture check |
| The workspace: what to read before changing a file | 839 | whole, plus one new clause naming `decisions/workspace.md` | – |
| Cross-cutting rulings | 8,553 | gone | `decisions/workspace.md`: the 18 entries moved whole, under their ids, not reworded |
| Principles | 699 | gone | deleted. The 19 places that cite a principle by id say it in words instead |
| Where things live | 3,210 | whole but two bullets (a step's working papers, which a check refuses; a working noun, which is the glossary) | – |
| Procedures | 413 | gone | deleted. The harness lists each skill with its trigger |
| Quality gate | 1,461 | 439: the gate's command, the breaker rule, the once-per-clone lines | the command list and the stage names are deleted; `tools/gate.sh` holds both |

Of the 14,968 bytes that leave the file: 8,553 move to where a session
meets them when it is about to change a file (as headlines, 1,821
bytes); 1,861 move to a file opened by lookup; about 4,700 are deleted
outright.

## Where the cross-cutting rulings live

In one file, `decisions/workspace.md`, an area like any other. One
file and not eighteen homes, because two of them did their work at
design time, before any check could fail: the ruling that shared
meaning lives in Rust caught a second evaluator in a brief, and the
ruling on the crates' edges ruled out an option put to the owner
(`challengers/cases`, attack 4). A session writing a brief or changing
a file must still meet them.

It meets them through `tools/bothy.py pack`, which every builder is
told to run before its first edit (31 of 52 did, when last counted):
`pack` prints the headlines of `decisions/workspace.md` with every
answer. Today `pack` prints "`AGENTS.md` is not repeated here", so
without that change the moved rulings would vanish from it.

The cap of 18 stays, pointed at the new file. Dropping it would end a
check, which is the owner's to say, and nothing here needs it gone.

## Where the principles live

Nowhere, as ids. No reader found a decision settled by one (`deletion`
2.3). Their sense survives in three places that do the work: the hard
rule "Rulings first, findings after", the ruling that a fault first
becomes structure, and the registry tool's own account of how an entry
retires. What would bring them back: a review that had to argue from a
principle because no ruling covered the case.

## What `tools/bothy.py` reads as its root

Still `AGENTS.md`, for less:

- "What Acquisition is" and "Invariants", for the words alone.
- The invariants' holders from `decisions/invariants.md`, checked as an
  entry's are; a number in one file with no item in the other fails.
- No "Cross-cutting rulings" section and no "Principles" section: the
  first is an area file now, the second is gone with its ids.

## What has to change with it, counted

This is the cost the first synthesis left out.

- `tools/bothy.py`: the root parse; the principles and their id check
  removed; the invariants' holders read from their file; `pack`
  printing the workspace headlines.
- `tools/bothy-breakers.sh`: the principle cases go; cases for the
  holders' file and the headlines come.
- `tools/docs-check.sh`: check 2's count reads the new file; check 8
  (the stage list equal to the gate's) goes with the copy it guards,
  and its breaker case with it.
- Fifteen mentions of "Cross-cutting" in fourteen files
  (`git grep -c 'Cross-cutting' -- ':!audits'`), among them the intro
  of every area file, which names `AGENTS.md` as the list's home.
- Nineteen citations of a principle id in nine files
  (`git grep -nE '\bP[1-6]\b' -- crates tools .github .githooks .claude decisions`,
  less the review severities).
- The earlier thin drafts went stale in four days (#538). This one is
  cut from the file at `22e44c8d4` and must be cut again from `main` on
  the day it lands.

## What would bring a cut part back

The owner's rule from #538: a review's finding that the paragraph
would have prevented.

| Cut | Comes back if |
| --- | --- |
| The table of crates | a build puts code in the wrong crate and the architecture check passes it |
| The cross-cutting list in the file itself | a brief or a build breaks one of the eighteen and its session had run `pack` |
| The principles | a decision is argued from one, for want of a ruling |
| The stage list and command list | a session runs a partial check and pushes on it |
| The procedures list | a session skips a skill its harness had listed |
| The holders under each invariant | a session weakens a holder without knowing whose it was |

## What the draft does not do

It does not change who decides. The first section of
`decisions/process.md` (6,730 bytes) is still read by every session,
unchanged. If the owner narrows his classes, that section changes by
his words and this file's hard rule on rulings changes with it.

It was not tried. The router that kept sessions filing their decisions
in the second trial was 6,696 bytes with every ruling still in the
tree; this is 9,477 with the same. No trial has separated a thin file
from the whole one, and the owner chose on 2026-12-22 to judge by real
work.
