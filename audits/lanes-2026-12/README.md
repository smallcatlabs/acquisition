# lanes-0 — the record

Step 0 (`roadmap/briefs/lanes-0.md`) is open. This file holds so far
what `roadmap/briefs/lanes-design.md` points at: what each event costs
under ruling 9, the guards shown needed, each constant's reason, and
what was restated as the work went. The six questions' answers stay in
the instruments' own records until the step closes:

- `tla/README.md`: questions 2 to 4 and the closures' share of 5, the
  checked model, two rounds.
- `rust/README.md`: questions 1, 5 and 6, the search, and the replay
  of the owner's journals, four rounds.
- `attack/`: the outside read of the first model.
- `fit-check.txt`, `bucket-probe-2026-12-09.txt`: how GGG counts a
  hit (ground truth N62), from the journals and from a timed run.
- `PREDICTIONS.md`: the designer's, to stand beside what was found
  when the step closes.

## What each event costs

The design's safety is ruling 9's: each named event costs a stated
number of requests, and none repeats without a new event of its kind.

| Event | Cost | Shown in |
| --- | --- | --- |
| another client on the account | one hit over, each time its hits are not yet in a report | `rust/README.md`, "Q1 for B and B2" (`UnseenForeign`) |
| a route not yet known to share its counter | one hit over, until a report names its policy | the same (`Unshared`); `tla/README.md`, F5 |
| a restart, on a route with no HEAD or after a HEAD that failed | the lifetime's first GET is blind to the last lifetime's hits: one over | `rust/README.md`, F4 |
| a closing answer no lifetime read (a crash, a deadline), a trial's too | one send on each lane it would have closed, until one is answered and read | `tla/README.md`, section 11 and R-F1, R-F3, R-F5 |
| a closure file that cannot be read (ruling 6) | one send a lane with waiting work | `tla/README.md`, F8 and section 9, A2 |
| a crash with a send on the wire | its job fails and is not sent again; one a lane once a lane's next send waits for the last job's outcome row, which is not yet checked | `tla/README.md`, section 12 and R-F9 |
| a clock set forward while the daemon is down | its closures end early by the jump | `tla/README.md`, R-F4 |
| GGG keeping a hit for longer than its period (N62 no longer true) | one hit over before each 429: two to nine in two hours on stash, more on the faster policies, until the probe is run and the rule changed | `rust/README.md`, "Rounding up: the cost" |

The last row is the price of ruling 10. A fall back to the padding
after a 429 nobody predicted would cut it to one a lane a lifetime; it
is not built, since the run that would call for it is the one N62's
run refuted, a 429 is in the journal, and `tools/bucket-probe.py` asks
GGG again.

## The guards shown needed

Each by the sequence that breaks without it.

| Guard | Shown in |
| --- | --- |
| one send unanswered a lane | `rust/README.md`, "Q5 for B"; `tla/README.md`, section 9, A2 |
| the 60 s wait of a lane no report has reached | `rust/README.md`, "Q5 for B": 60 s holds, 59.999 s breaks |
| the single trial; only the trial's answer changes a closure; every closure over a send; the closure on disk | `tla/README.md`, section 4 |
| the mark before a trial | `tla/README.md`, section 13 (`rev_known_crash_noR2`) |
| the check, the row and the send as one step | `tla/README.md`, F3 (`ev3_nocheck`) |
| a row found running fails and is not sent again | `tla/README.md`, section 12 (`rev_q4_crash_noR1`) |

Guarding no limit: the 200 ms spacing (ruling 4, a courtesy to the
origin) and the padding's one-second buffer, which goes with the
padding.

## The constants

- **100 ms** over the period in rule 1. One millisecond is needed,
  against a window that still counts a hit at the instant its period
  ends (`rust/README.md`, "Q5 for B"); the rest covers the distance
  between a hit's arrival and its report's. Every time in the rule is
  the daemon's own clock, so GGG's clock does not enter.
- **60 s** for a lane no report has reached: the slowest window seen
  allows one hit a minute (character-list, 5 per 300 s), and the
  search holds at 60 s and breaks at 59.999 s on a window of one per
  60 s (`rust/README.md`, "Q5 for B").
- **60 s** over `Retry-After`, the doubling and the **hour's** cap:
  the owner's (ruling 2).

## Restated as the work went

`lanes-0.md` lets a question, a guard or an assumption be restated at
a checkpoint, its reason recorded.

- **The padding**, which the brief took as it was. The journals and
  then a timed run showed the reading it guards does not occur (N62),
  and the owner ruled the pacing by one period from a full report
  (ruling 10, 2026-12-09).
- **Rule 1's count** takes in a send not yet answered when the held
  report's request started (`rust/README.md`, F2).
- **"No send under a closure"** is asked of what the daemon has
  recorded, on disk or in memory, since no rule can honour an answer
  nobody read; what such an answer costs is counted instead
  (`tla/README.md`, sections 10 and 11).
- **Not yet checked**: the crash as an answer of nothing, the run of
  failed answers kept on disk, the mark before an opening HEAD, and a
  lane's next send waiting for the last job's outcome row. The
  model's third round takes them.
