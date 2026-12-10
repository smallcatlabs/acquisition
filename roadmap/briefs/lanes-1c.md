# lanes-1c — A live run stops at its first 429 or block

Builds #524: the driver half of ruling 7 of `lanes-design.md` ("a live
run's driver stops at the first 429 or block"), its journal field
ruled in #523 ("add the field"), and its form ruled on #524 by the
owner, 2026-12-09: "Yes, go ahead with B." C218 (the driver's stop).

This brief replaces the one at `21754882c`, whose watcher (a background
reader of the journal that signalled the daemon while a command ran)
was built at `3cfb8a82c` and reviewed three times. Each review found
another ordering of the watcher, the terminal's Ctrl-C and the
daemon's exit; the owner took the stop into the daemon instead.

## Threat model

The drivers are the owner's tools, run by him from a terminal (C189).
GGG's safety is the daemon's: the closures (C216), the ceiling, the
gate. A driver's fault under a rare interleaving, or an argument the
owner mistyped, is answered by an error message, never by more
machinery. Weigh each finding by how likely it is there.

## Goal

Under a send ceiling, a daemon sends nothing after its first 429 or
block. A driver reads each daemon's journal lines once it is gone and
starts no daemon after a line that stops the run. First contact is by
hand again, under the ceiling alone.

## Decisions

1. **The daemon.** `Rails::record`: with `max_sends` set, an answer
   whose verdict is a block, or whose status is 429, meets the ceiling
   at once, its words naming the answer and the send; no ceiling, no
   halt (C25's halt, the ceiling's). The journal's `block` field
   (#523) stays as built.
2. **The drivers.** `tools/preflight.sh` keeps `first_stop` (the rule,
   read once the daemon is gone, so a torn last line or an unreadable
   journal stops), `ceiling_ok` and `refuse_queue`. `launch_daemon`
   refuses a bad ceiling, a stopped run and a lifetime not ended;
   `end_lifetime` waits for the pid, reads its lines and writes
   `stop.txt` on a stop; `stop_daemon` asks `acq daemon stop`, SIGTERM
   only to a daemon still running after it. No watcher, no
   `run_watched`. A halt whose words do not begin `ceiling:` is no
   planned halt in either driver.
3. **First contact** is `ACQ_MAX_SENDS=3 acq <command>` by hand;
   `tools/first-contact.sh` goes.
4. **The skill** says the ceiling stops at the first 429 or block, how
   a driver reads the stop, and first contact's command.

## Done when

- C218 says the above and pins
  `daemon/tests/rails.rs::c218_a_429_or_a_block_meets_the_ceiling` and
  `tools/preflight-breakers.sh`; `rails.rs` has a unit table of which
  answers meet a ceiling.
- `tools/preflight-breakers.sh` stages each form of the rule, the
  launcher's refusals, a 429 in a lifetime and in a drain, a daemon
  killed, a torn last line, a deaf daemon, and the queue.
- `git grep -nE 'first-contact\.sh|run_watched|WATCH_PID|watch_daemon' -- tools .claude`
  prints nothing.
- `tools/tracer-rung.sh --mock` and `tools/tracer-rung-breakers.sh`
  pass on the step's tree; the gate is green.

## Not in scope

`bucket-probe.py`'s own stop; persist's mock run (#287); records.
