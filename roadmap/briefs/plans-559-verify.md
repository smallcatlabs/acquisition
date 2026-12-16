# plans-559-verify — one arithmetic for a cycle's sends, in the verifier

Issue #559, the first of its last three steps: `plans-559-states`
and `plans-559-driver` follow, and the last closes the issue. Builder:
Opus. It answers findings 1, 2 and 8 of
`roadmap/reviews/plans-559-driver-brief-c6ad8dc51.md`.

## Goal

`tools/tracer-verify.py` judges a cycle's journal against its row by
one function, which holds C234's arithmetic: every send accounted for,
a skipped fetch being a request that sent nothing. It reads a row that
says how many fetches were skipped and how many stash fetches were
planned. The driver is not touched: it writes the rows it writes
today, which the function judges as today, and it still stops at a
skip. The last step has the driver ask this function at each cycle's
end, so the driver and a saved bundle's `verify.sh` cannot disagree.

## Inputs

- C234 (a cycle passes where every request and every send is
  accounted for; the stash route's opening HEAD is the one send beyond
  the skipped fetches' own that may be absent), `decisions/network.md`.
- C231 (a moot job ends skipped), built at `ab81825ee`; C227 (the
  listing is asked before a send), where the skip is made; C223 (a
  route's first send is one HEAD).
- `tools/tracer-verify.py` whole; `tools/tracer-rung.sh` for the row
  it writes and the offsets it passes. No gate stage and no workflow
  runs the verifier's self-test or the driver's breakers.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **One function judges a cycle's sends.** It takes a row and one
   lifetime's journal lines, and nothing else of the run. With R
   requests, P probes, K planned POSTs, the ceiling C, S skipped and T
   planned stash fetches (tabs and substashes), it passes only where
   all of these hold: C equals K + P + R; the POSTs equal K; the GETs
   equal R − S; the GETs on the stash route equal T − S; the HEADs
   equal P − h; and each route's first send is its HEAD, as now. h is
   1 only where S is above 0, S equals T and the journal holds no
   HEAD on the stash route, and is 0 otherwise. So the sends equal
   C − S − h, and with nothing skipped this is today's check to the
   letter. `verify()` calls it for each cycle in place of its own
   comparison. *Why one function:* the first draft gave the driver an
   equality and the verifier a bound, and a row whose ceiling was one
   too high passed one and stopped the other. *Why T:* the deduction
   is allowed for the stash route's HEAD alone, and a count of GETs
   over all routes cannot tell a skipped fetch that was sent from
   another route's fetch that was not. *Why h:* `take` returns
   `Task::Judge` for an unjudged stash job before `prepare_send` and
   before `lanes.get`, where a token refresh, a route's opening HEAD
   or a GET would start, so where every stash fetch is skipped that
   HEAD goes only if one of them reached its send before the landing
   that dropped it. Only stash jobs are judged (`Entry::waiting`), and
   `judge_listed_job` is the state's one producer.
2. **A planned token POST that did not go stops the run.** Where every
   request of a cycle is a stash fetch and each is skipped at its
   first judgment, nothing of the cycle sends: no GET, no HEAD and,
   where the driver planned one, no POST. C234 names the HEAD and
   nothing else, so the function holds the POSTs equal to K, and that
   cycle fails. It is not a case GGG's facts make in a driver's run:
   the plan is compiled from the store the judgment reads, nothing
   lands between the two, and a listing in the cycle reaches
   `prepare_send` itself and sends the POST first. An edited plan or a
   store written from outside the run can make it. No pass is
   designed for it: a pass is the owner's to rule.
3. **The row.** A new row of `cycles.tsv` has nine fields: the seven
   of today with S and T before the quote, which stays last.
   `read_cycles` reads a seven-field row as today with S and T zero,
   and a six-field row as today (one POST) with S and T zero. No
   bundle is rewritten: a bundle verifies through its own copy of the
   verifier. The cycle line, the closing paragraph and the draft
   ledger row say the skipped where there were any, and say "exactly"
   of the plan less the skipped.
4. **The self-test pins the function**, each case named in its output:
   - one stash fetch of several skipped, its GET absent: passes;
   - the same row with that GET present, a skipped fetch that was
     sent: fails;
   - nothing skipped and one GET short: fails;
   - every stash fetch skipped, no stash HEAD, another route sending:
     passes;
   - every stash fetch skipped, the stash HEAD present: passes;
   - some stash fetches skipped, not all, and no stash HEAD: fails;
   - every stash fetch skipped, the stash HEAD present and the other
     route's HEAD absent: fails;
   - a passing skipped cycle under a row whose ceiling is one too
     high: fails;
   - every request skipped and the planned POST unsent (decision 2):
     fails;
   - a six-field row reads one POST and nothing skipped.
   The cases it has stay, each with the verdict it has.

## Find first

Each command with the claim it establishes; the report gives the hits.

- The verifier's relation, its two older row formats and its prose of
  exactness (decisions 1, 3):
  `git grep -n -e 'def read_cycles' -e 'len(fields)' -e 'ok = gets' -e 'plan exactly' -e 'sends == its plan' -e 'def self_test' -- tools/tracer-verify.py`
- Every reader of the row and caller of the verifier:
  `git grep -n -F -e 'cycles.tsv' -e 'tracer-verify.py' -- tools .claude/skills`
- A stash job is judged before its token is read and before its
  lane's step (decisions 1, 2):
  `git grep -n -e 'unjudged()' -e 'Task::Judge' -e 'prepare_send(' -e 'lanes.get(' -- crates/acquisition-daemon/src/daemon/dispatch.rs`
- Only stash jobs are judged, and the state has one producer:
  `git grep -n -e 'unjudged: ' -e 'Outcome::Skipped' -- crates/acquisition-daemon/src/daemon/entry.rs crates/acquisition-daemon/src/daemon/kinds.rs`
- When the driver plans a POST, and that nothing sends between a
  cycle's plan and its apply (decision 2):
  `git grep -n -e 'posts=' -e 'sent something' -- tools/tracer-rung.sh`

## Done when

With `P` the step's parent and `S` its last commit:

- `git diff --stat P S` names `tools/tracer-verify.py` and no other
  file.
- `python3 -I tools/tracer-verify.py --self-test` ends green with each
  of decision 4's cases among its lines, and the cases it had.
- `verify()` holds no comparison of a cycle's sends with its plan but
  its call of the function.
- `tools/tracer-rung-breakers.sh`, unchanged, ends "all held": the
  driver as it is still verifies. The commit message says it ran on
  `S`'s tree and that no live run was made.
- `tools/gate.sh` exits 0 on `S`'s tree.

## Not in scope

- The driver, its breakers and the live-run skill: the next steps. A
  driver that passes a skip before its breakers stage one is what the
  cut prevents.
- An entry that judges one cycle from a command line: the last step's,
  with its one caller.
- A pass for decision 2's cycle: the owner's.
- Rewriting a saved bundle or its `cycles.tsv`; `RUN-LEDGER.md`'s rows.
- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it.
- Any crate, `tools/preflight.sh`, `tools/persist-verify.py`.

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. The breakers build
through the preflight and start mock daemons: no daemon up, the
`ACQ_*` knobs unset, never while the gate runs. Do not push, write no
close commit, and do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
