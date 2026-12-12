# lanes-2d — The wire says only what the lanes hold, and the probe kind goes

Builds the last part of #528: what 2a to 2c left on the wire with
nothing behind it (`git show -s 3119af47a`). No code on a send's path
changes. Threat model: `lanes-2a.md`'s.

## Goal

A status, a dashboard, a quote and a saved plan carry no field the
daemon cannot fill, no kind names a job no daemon runs, and an earlier
build's `probe` row is handled by a rule the queue already has, so
production code holds no word for it.

## Inputs

- `lanes-design.md`, "What goes"; C219 (a lane's count); C223 (a
  route's opening); C47 (bad stored input is a structured error); C134
  (a fault marker); C127 (the kind table); C38 (a plan is binding);
  C84 (the contract revision, derived from the protocol's sources).
- `audits/lanes-2026-12/step-2-readers.md`, M2 to M4 and M10, an
  audit of the tree at `ad3bc0d13`: check each row against this one.
- The owner's approval of 2026-12-11 for this build, on the three
  shapes below (decisions 1, 3 and 4).
- CI: `gh run list --commit "$(git rev-parse cdfe15042)"`.

## Decisions

1. **Four fields go, one is renamed.** `max_in_flight` leaves
   `DaemonStatus` and `Dashboard`; `degraded_endpoints` and
   `DegradedEndpoint` leave the dashboard; `bucket_secs` leaves
   `WindowStatus`. `PolicyStatus.history_len` becomes `sends_since`:
   it carries the sends since the lane's last report (C219), which the
   limiter's tests read, so the fact stays under its own name.
   `in_flight` stays.
2. **Nothing reads the old shape.** No `serde(default)`, alias or
   second parser is added for a removed field; a client and a daemon
   of different builds already refuse each other by the contract
   revision (C84).
3. **The plan schema steps to 8.** `WindowStatus` rides in a quote a
   plan may embed, and the plan's prerequisite says "a HEAD on first
   contact with each route this daemon lifetime". A plan an earlier
   build saved is refused by the schema check that exists, with its
   words; no reader of schema 7 is built. The doc on `wire_estimate`
   that says "schema-1" is corrected.
4. **An earlier build's `probe` row is a row this daemon cannot
   read.** The restore's C47 class (a state word it does not know, an
   outcome that no longer reads, a parent loop) takes one more arm: a
   kind that is no row of `KINDS`. Such a row is said in the log, left
   on disk as written, never an entry, and it taints its tree, as the
   class does today. Everything built for `probe` alone goes:
   `delete_kind` (the store's), the restore's delete and its counter,
   the entry skipped by kind, the fault marker's probe arm (a marker
   naming a row that is no entry is treated as one naming no job is
   today), the protocol's `"probe"` summary arm, and `execute`'s arm
   for a kind outside the table, which no entry can now reach (C47: a
   broken invariant, not an input). Every row `load_open` selects
   is judged, a finished child of an open parent too. A finished row
   with no open parent is never loaded: it stays until retention
   prunes it, and a lookup by id answers what the row holds, its kind
   by name with no description.
5. **A reader with no daemon shows a kind it does not name by its
   name alone.** That is the fallback every unknown kind has; the test
   that pins it uses a made-up kind, never `probe`.
6. **One word for the opening.** `NO_PROBE_ROUTES` becomes
   `NO_HEAD_ROUTES` and `probe_exempt` becomes `head_exempt`, with
   every copy check 11 of `tools/arch-check.sh` holds, its breakers,
   C32's and C159's text and the live-run skill. Its own commit, moved
   by one command the commit message gives. Comments and docs that
   describe the probe job, a degraded route or a cooldown as present
   are reworded to C223's words; a comment that only retells a removed
   mechanism is deleted.
7. **A kind or a variant nothing produces goes with its field.** Any
   `FailureKind`, error kind, note or status word whose only producer
   was the probe job or a degraded route is removed in the same
   contract change; the report names each, or says none was found.
8. **The registry, in the build's first commit.** C134 loses its
   sentence on a `probe` row's marker. The "Not doing" line at
   `decisions/daemon.md` that names the restore's `probe` delete says
   the prune alone. C32 and C159 take decision 6's names. No new id:
   decision 4 is C47's mechanism, a doc comment at the restore (C192,
   a property in the registry, its mechanism at the code).

## Accepted, not built

- **An open `probe` row an earlier daemon was stopped on** is said in
  the log at each start and stays on disk, as any row of the class.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-protocol/src/protocol.rs crates/acquisition-protocol/src/status.rs crates/acquisition-protocol/src/job.rs crates/acquisition-protocol/tests/wire.rs crates/acquisition-daemon/src/daemon/queue.rs crates/acquisition-daemon/src/daemon/tests/queue.rs crates/acquisition-store/src/jobs.rs crates/acquisition-plan/src/lib.rs`.
- The fields: `git grep -nE 'degraded_endpoints|DegradedEndpoint|bucket_secs|history_len|max_in_flight' -- ':!audits' ':!roadmap' ':!HISTORY.md'`.
- The kind and its rows: `git grep -nE '"probe"|delete_kind|probes dropped' -- crates tools`.
- The words: `git grep -niE 'probe|degrad|cooldown' -- crates decisions README.md TESTING-NOTES.md GLOSSARY.md CLI-REFERENCE.md MCP-REFERENCE.md .claude/skills ':!crates/acquisition-search'`.
  A hit that means something else (a life probe, a socket probe, the
  bucket probe, `ACQ_MOCK_DEGRADED_HEAD`, a keyring that degrades)
  stays; the report lists the classes left and why.
- The unreadable class: `git grep -nE 'cannot read|unreadable' -- crates/acquisition-daemon/src/daemon`,
  for every place a request meets a row that is no entry (`status`,
  `cancel`, `result`, `ended_elsewhere`).
- Producers for decision 7: for each variant of `FailureKind` and
  `ErrorKind`, `git grep -n '<Variant>' -- crates`, the hits sorted
  into producers and readers.
- Goldens and fixtures: regenerate all under `ACQ_UPDATE_FIXTURES=1`
  and read each diff.
- `grep -nE 'probe|NO_PROBE|degrad' .cargo/mutants.toml tools/arch-check.sh tools/arch-check-breakers.sh tools/*.py`.

## Done when

- The fields' grep prints nothing outside `sends_since`'s own uses,
  and `git grep -nE '"probe"|NO_PROBE_ROUTES|probe_exempt|delete_kind'
  -- crates tools decisions .claude ':!crates/acquisition-search'`
  prints only test fixtures that seed an earlier build's row.
- The commit message gives the word sweep's hits by class, and none
  describes a probe job or a degraded route as present.
- `REFRESH_PLAN_SCHEMA` is 8; a test hands the parser a schema-7 plan
  and reads the refusal's kind and both numbers.
- At the restore, in `daemon/tests/queue.rs`: an open `probe` row and
  an open row of a made-up kind are each logged with their kind, left
  on disk byte for byte, absent from the list, and answered as an
  unreadable row is by `status`, `cancel` and `result`; an open parent
  whose child is one fails as a tainted tree does; a finished `probe`
  row dated now survives the restore and answers by id; a fault marker
  naming an open `probe` row is removed and fails no job; the next id
  is the sequence's, as `next_id_never_reuses_a_pruned_id` holds it.
- With no daemon, a ledger row of a made-up kind lists and opens by
  its kind alone, in the test that holds that read.
- Each retired test or check has its C154 line (`retired X; held by
  Y`) in the commit that removes it.
- Each regenerated golden's diff is read; the commit says which
  changed and what changed in each.
- The gate is green; `tools/arch-check-breakers.sh` and
  `tools/docs-check-breakers.sh` pass.

## Not in scope

- The live-run drivers' own words (`tools/tracer-verify.py`,
  `tools/persist-verify.py`, `tools/tracer-rung.sh`): they read the
  journal, which does not change, and change with the live run.
- The mock's knobs and windows (#505); the daemon's news (#535).
- Deleting or repairing an unreadable row; rules 5 and 6 (step 3).

## Rules

`TEMPLATE.md`. No daemon is started outside the tests. Before
building, say whether decision 4's rule has a fault.

## Report

`TEMPLATE.md`.
