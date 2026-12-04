# The hand-over under kills

A prototype and its trial for the third doubt of
`roadmap/briefs/hindsight-4-design.md`: sending with no daemon, each
process taking one OS file lock a send and passing the limiter's state to
the next in a hand-over file. Outside the workspace; it links nothing of it.

- `src/main.rs`: one binary that does `n` GETs on one route. A hold, a
  lifetime's rule, CLOCK_BOOTTIME, the drain on SIGINT and SIGTERM, and
  three deliberate defects for control arms (`--control trust-held`,
  `no-lock`, `no-pad`), as the module doc says. Plumbing from `../nolimit`.
- `mock_handover.py`: `../mock_ggg.py` copied and changed only as the
  trial needs (its doc lists how); the old trial still runs the old mock.
- `trial_handover.py`: the trial. Its doc says the three scenarios.

## Running it

```sh
cargo build --release --offline --manifest-path audits/hindsight-2026-12/poc/handover/Cargo.toml \
  && python3 -I audits/hindsight-2026-12/poc/handover/trial_handover.py
```

About three minutes; one seed's four arms run at once, each its own world
(a temp dir) and its own mock on a loopback port the OS picks. It prints
the seed and the line that reruns it; `--runs`, `--edge-runs`, `--keep`.
Exit 1 if a check of the design's arm fails; a failing world is kept and
its path printed.

## What it measured, 2026-12-03

Linux 7.3 (Fedora), loopback, seed 137916, the default three runs an arm
(three edge runs):

| Arm | Runs | Processes | Kills landed | Interrupts landed | Lifetimes | HEADs | GETs | Violations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| main, the design | 3 | 36 | 6 | 6 | 9 | 9 | 231 | 0 |
| main, trust-held | 3 | 36 | 6 | 6 | 3 | 3 | 220 | 0, 0, 0 |
| main, no-lock | 3 | 32 | 5 (6 planned) | 6 | 302 | 302 | 202 | 0, 0, 0 |
| main, no-pad | 3 | 35 | 6 | 6 | 9 | 9 | 214 | 2, 2, 1 |
| edge, the design | 3 | 12 | 3 | 0 | 6 | 6 | 150 | 0 |
| edge, trust-held | 3 | 12 | 3 | 0 | 3 | 3 | 150 | 1, 1, 1 |
| foreign | 1 | 2 | 0 | 0 | 2 | 2 | 11 | 0 |

"Landed" is proved from both logs: the mock had the process's GET counted
and unanswered at the signal's instant, and the process's own log has the
GET sent and never done (a kill) or done, drained and handed over with no
GET after (an interrupt). In the design's arm every check passed in every
run: no violation; lifetimes = 1 + kills (reasons: one `no-handover`, every
other `held`, each the next sender's first act after a kill); no lifetime
and no probe after an interrupt or a normal exit; HEADs at the mock =
lifetimes = probes logged. Its throughput was 1.62 to 1.78 GETs a second
over the run, with 30 of 30 in the worst true long window (a padded client
sustains 1.66 after its first burst of 30). The foreign holder's pid
started a lifetime (`pid-mismatch`) whose probe saw its five GETs. The
mock saw two GETs in flight at once in the design's arm: a killed sender's
GET it was still serving while the next sender's left, as GGG would.

One choice the design leaves open: the `held` write carries the state as
it stood before the send, not the hit about to leave. It matters only to
trust-held, which inherits that state.

What the controls show:

- **no-pad** fails as `../nolimit`'s control did: 5 violations in 3 runs.
- **trust-held**: not shown by the random schedule here (0 in 3); an
  earlier full run (seed 915630) had 1 in 3. A kill leaves the next sender
  short one hit, and the first answer it folds corrects that, so it
  matters only when the killed GET was the one that filled a window. The
  **edge** scenario is that schedule, designed from this reading before it
  was run: the GET that fills the long window is held and its sender
  killed. trust-held then violated in every run (3 of 3) and the design's
  arm in none: the probe after a kill is shown to matter there.
- **no-lock** gave no violation in this run or the earlier one (0 in 6),
  though up to 5 GETs were in flight at once. Skipping the lock leaves the
  pid check, and a race makes the pid in the lock's file disagree with the
  hand-over's writer, or leaves `held`: 302 lifetimes and 302 probes for
  202 GETs, each probe reseeding the state from the server. So this control
  shows the lifetime rule catching races at the cost of a probe each, not
  that the lock alone keeps the limits. A no-lock arm that also skipped the
  pid and word checks, or more senders at a window's edge, would be the one
  to show it; neither was built.

Two things building it taught. Folding a GET's answer counting local hits
as of the answer's arrival, as `../nolimit` does, added phantom hits for the wire's
latency under the short rule, which then counted in the long rule: the
limiter stopped at 29 of 30. It folds as of the send now. And a probe's
seeding treats every hit the server reports as happening at the probe,
which is safe and costs up to a window after each kill.

## What it does not show

- Linux only: `flock`, `/proc/sys/kernel/random/boot_id`, CLOCK_BOOTTIME.
  macOS and Windows are the first doubt's spike.
- One route, so "HEADs = lifetimes" holds; with several, a new lifetime owes
  a probe on each route it uses.
- A boot is not exercised by the trial. By hand, once: a hand-over whose
  boot line was edited started a lifetime (`other-boot`), and so did one
  replaced by garbage (`unknown-form`) and one with an unknown word
  (`unparsable`).
- Only the limiter crosses the hand-over. The rails, the block, the
  anonymous session, tokens and the jobs table are not modelled, nor a
  body's ingest under the lock (the second doubt).
- A mock, loopback, time divided by 20, and kills at moments the trial
  chose: no live run, and no claim about kills landing elsewhere than
  mid-send (a kill between taking the lock and writing `held` starts a
  lifetime as `pid-mismatch`, by reading; not run).
