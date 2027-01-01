---
name: live-run
description: Run the Rust daemon against the real GGG API to answer a question about the wire — a first contact on a new endpoint, the refresh loop under the rails after a change to the path a send takes, a first start on a platform. A session runs the refresh loop's driver itself under a stated bound (C228); a first contact waits for the owner's go-ahead, and he runs it. Use before any run against the real provider; his own use of the tool is no live run (C189).
---

# Live run

A build of the tree talks to GGG only when a run names the real
provider: it defaults to the mock and a world in its tree (C88). That
naming is a live run. Who runs it is C228 (a session's live run):

- **A session runs the refresh loop's driver itself**, after a change to
  the path a send takes, on routes already contacted: "The refresh
  loop" below, the session's form. It tells the owner before and after
  and writes the row, and asks nothing.
- **The owner's go-ahead comes first, and he runs it from a terminal,**
  for a first contact on an endpoint or a platform and for the bucket
  probe, which asks for a terminal.
- **The login is his** (`acq auth`, every credential), and so is
  whatever follows a stop ("If a run stops").
- **No session runs one while he uses the account**, which he sees to:
  counters are per account (N24), a driver refuses to start beside a
  running daemon, and the verifier fails a run whose first probe
  reports hits the run did not send.

A daemon spawned from cron would have no keychain and no session. An
installed release is a user's tool, and using it as a user does is no
live run (C189). The invariants in `AGENTS.md` apply.

A live run answers a question about the wire (C189): a first contact
on an endpoint, a change to the path a send takes, a first start on a
platform. The owner refreshing his own store is use, with the verbs a
user has (`acq refresh`, the desktop window's Update): no driver, no ceiling unless he
sets one, and no row unless the use halts a daemon or teaches a fact
about GGG, which takes its row after. Never hand him a driver for a
refresh. Every live
run is one row in `RUN-LEDGER.md`, its evidence under gitignored
`runs/`; a fact learned live is a numbered claim in
`docs/design/network-ground-truth.md`.

## The standing rule: first contact

- **The first live call on a new endpoint runs under a ceiling,**
  `ACQ_MAX_SENDS=3`, from a terminal, on a fresh daemon (`acq daemon
  stop` first); the ceiling also halts the daemon at its first 429 or
  block (C218). Three, not one: a fresh daemon may send a token POST,
  then the route's first HEAD, then the GET, and the ceiling counts every method
  (`rails.rs`, `the_ceiling_counts_every_method_and_halts_at_its_number`).
  Three whether or not the access token is still valid: a ceiling is a
  bound, and the send it leaves spare costs nothing.
- **Read the journal before anything else.** The HEAD line must report
  0 hits on its policy; hits > 0 means something else is using this
  account (the C++ app, another CLI, another machine; counters are per
  account, N24): stop and find it. The HEAD learns the policy before
  the first counted send; one that returns no rules (N20) opens its
  route all the same, and the first GET teaches it (C223).
- **Record the observed policy** (name, windows, the state after the
  GET) as one `RUN-LEDGER.md` row and as a ground-truth claim; that row
  is what `acquisition-daemon/src/ratelimit/tests/spec.rs`'s test table cites. The row carries where the
  evidence is and where each lesson landed, never the lesson's text.
- **A stop ends the run, and is evidence to read, never a retry
  prompt.** Under its ceiling a daemon sends nothing after its first
  429 or block, and a driver starts no daemon after one (C218); "If a
  run stops" below.
- **A failed HEAD leaves only headers.** A HEAD has no body, so its
  non-2xx is classified from its response headers, which the journal
  carries. Routes known not to accept HEAD are sent none
  (`NO_HEAD_ROUTES` in `daemon/routes.rs`) and are taught by their
  first GET (C32).
- **A soak derives its ceiling from cadence times intended duration**
  (200 sends at one per 10 min is 33 h), and from the run's own
  listing, never another run's count.

Every job kind has had first contact (`RUN-LEDGER.md`); a new kind gets
the same treatment under this rule. What the samples found that headers
could not teach is declared route knowledge (C32; N38, N39).

## A new league on a contacted route

A new league is a new string on routes already contacted, so it is no
first contact (C59, an unobserved URL shape is never sent: the shape
is observed): a daemon that has already contacted a route sends it
no HEAD for the new league, while a fresh daemon sends the stash
and character routes a HEAD on their first use, and its ceiling
counts those HEADs. The league and profile routes are sent none
(`NO_HEAD_ROUTES` in `daemon/routes.rs`), so `acq leagues` costs one
GET, and a token refresh if the access token has expired, and no HEAD.
Run it first, under a ceiling of that count, and check the name it
lists before any refresh names it: a refresh naming a league the list
does not hold is noted, never refused, and an apply over a typo sends
a stash list for a league that does not exist (N27, the
invalid-request budget). Then give that name as `--league` to the
refresh loop's driver, which takes each cycle's ceiling from its plan.
After, the ledger row, and two claims nothing records yet: the real
`/account/leagues` answer's fields, and what GGG answers a stash list
for a league that does not exist, recorded if a run ever meets it and
never provoked.

## The rails: the ceiling and the stop

Knobs and defaults are the README's "Knobs" table; `acq daemon status`
prints their state; the ceiling's mechanism is `rails.rs`'s doc. The
drivers set two things on every daemon they start:

- **The send ceiling** (`ACQ_MAX_SENDS=<n>`): a halt after n sends this
  lifetime, not persisted; queued jobs wait on disk (C25). A driver
  refuses a ceiling that is not a positive whole number, which the
  daemon would read as none.
- **The stop** (C218): under its ceiling, a daemon's first 429 or
  block (`"block": true` in the journal, C129) meets the ceiling at
  once, so it sends nothing more; a send already admitted lands.
  `acq daemon status` names the answer as the halt, and a command
  waiting on work the halt leaves (an apply's children) ends, naming
  it. A driver reads each
  lifetime's journal lines once its daemon is gone
  (`tools/preflight.sh`): a 429, a block or a line it cannot judge
  writes the line and why to the bundle's `stop.txt`, and the driver
  starts no daemon after it. Its breakers are
  `tools/preflight-breakers.sh`.

On every daemon, whatever the knobs say: the dead-grant stop (C24); the
closures (C216: a block closes every lane, a 429 of GGG's own or a
reported restriction its lane, and five failed answers in a row on a
lane close it too, C190; each ends by itself, reopens by one trial, and
outlives the daemon, C217); the send's deadline (60 s from dispatch
over its answer and body, C161; a send lost in transport is paced as
counted, C19); the send journal (`ACQ_JOURNAL` moves it; the contract
surface, `TESTING-NOTES.md`); the mock-only kinds refused in real mode;
and a keyring save failure surfaced in `daemon status` as a stop
condition. `ACQ_IDLE_SHUTDOWN=<secs>` is set per run. The ceiling has
deterministic tests against the mock (`daemon/tests/rails.rs`).

## Before

1. `left=$(python3 -I tools/mock_world.py leftovers) && { [ -z "$left" ] || unset $(echo $left); }`
   (every `ACQ_*` this shell holds but the ones a live run is meant to
   have; an error means nothing was unset, so stop there):
   the shell you were launched from may still export a previous run's
   ceiling, a mock session's isolation or a journal turned off, and a
   leftover `ACQ_GGG` is refused by every binary (C88).
2. `acq daemon stop`, until it says "daemon is not running". Never
   rebuild under a live daemon.
3. `git status --porcelain` must print nothing (the drivers check the
   rung's own files, `tools/preflight.sh`'s list), then `cargo build
   --workspace` (`acq` and `acqd` beside it, C82), then
   `./target/debug/acq version`. The binaries carry no commit: two
   values say which code ran (C84), the shared-contract revision (a
   digest over the protocol and store crates' manifests and `src`
   trees, the root manifest and the lock, `build.rs`; `acq version
   --json` prints it as `contract`) and the SHA-256 of the `acqd` file,
   which the daemon reports in `hello`, its startup line and the
   journal header. A driver writes both into `provenance.json` before
   any wire phase and holds every journal header to the `acqd` hash; by
   hand, a clean tree, the build, then the run, and the ledger row
   names HEAD. After the build (the session-close skill, "Why build
   order matters"), `tools/sign-acqd.sh` (the daemon's code
   identity, from `ACQ_CODESIGN_IDENTITY` in this clone's untracked
   `.envrc`, which direnv loads; unset, the script skips signing and
   exits 0;
   without it macOS Keychain asks twice per login after every rebuild;
   sign after the build, since one that re-links `acqd` writes a fresh
   unsigned one). The drivers do all of this themselves and start
   `acqd` directly.
4. `ls -t runs/ | grep '^20' | head` against `RUN-LEDGER.md`: a live
   run's bundle is named by its date, and one newer than the last row
   is a run that happened off the record. The other names under
   `runs/` are mutation and census evidence, not runs.

## The refresh loop (request → plan → apply → replan)

```sh
tools/tracer-rung.sh --account <SEL> --older-than D [--realm R] [--league L] [--cycles K] [-- <words>]
```

The driver asks one refresh request, cycle by cycle, until its plan is
empty, and reads and writes no stored intent. After `--` come the
request's words as `acq refresh` takes them, none meaning the league
whole; an age, a budget, a place and how it is planned are the driver's
own, and it refuses them there. `--older-than` is the age the run closes
under: what a cycle lands the next leaves out, so it must outlast a
cycle, and the driver refuses one that does not. The league whole may
ask for hours, so read its plan first. Where the run's question wants
less, the words narrow it: `tabs ID... --pages`, a handful of tabs, one
of them a map or unique tab, takes the stash routes, and `characters
ID` the character routes; a listing is fetched only where it too is
older than D. The league whole takes them all, but fetches no page of a
map or unique tab. The driver logs nobody in: `acq auth` comes first if the session has
lapsed. It derives each cycle's ceiling from the plan exactly, reads
each daemon's journal lines for the stop once it is gone, shows the plan as `acq` renders it, asks once
per cycle, leaves the apply's own progress line on the terminal,
verifies the journal (`tools/tracer-verify.py`) and writes the
evidence to `runs/<date>-tracer/`; its header lists the bundle's
files. A cycle that skipped a fetch the stored listing no longer names
ends under its ceiling with no halt, its line naming what it skipped,
and one send unaccounted for, more or fewer, stops the run.
It refuses working-tree changes to its own files, leftover
env, a running daemon, a queue left on disk and a run that stopped. Rehearse first with
`--mock` (a scratch world under `runs/mock/`). Expect holds: none while a cycle stays under 15 stash
GETs, about 15 s before the 16th, about 343 s at most above 30: the
limiter working, not a hang. macOS has no `timeout`.

The session's form (C228): the session's shell is no terminal, so the
driver asks nothing and takes the run's bound instead.

```sh
acq refresh [<words>] --older-than D --plan --realm R --league L   # read first, in the owner's world and with no daemon: "A first contact" below has the exports
tools/tracer-rung.sh --account <SEL> --older-than D --at-most N [--realm R] [--league L] [--cycles K] [-- <words>]
```

N is the most the run's cycles may send together, chosen from the plan
just read: its requests, a probe per route, a token refresh, and what
its later cycles are expected to add (what a first listing names, and
under `--pages` a tab's pages, a cycle after the tab). A cycle whose
ceiling would pass N stops the run before
that cycle's daemon starts, and that stop is read like any other, never
answered with a larger N on the spot: a plan larger than expected is
the finding. The session narrows the run by the request's words, as
above, says in one line before the run what it will send and why, and after it what the verdict was. A run that
stopped, or a daemon that could not restore the session from the
keyring, goes to the owner as it stands. A Ctrl-C at a driver
reaches its `acqd`: it drains (sends in flight have 15 s to land, then
it exits), and a second Ctrl-C exits at once (C133).

## A first contact on a new endpoint

A fresh daemon under a ceiling of 3, after "Before", with the binary
just built at every step (an `acq` on the PATH may be another build: it
spawns its own `acqd`, or refuses to speak to this one). First the queue on disk, with no daemon up: a job an
earlier daemon left resumes first and spends the ceiling, so work
listed there, or a queue that cannot be read, ends the procedure for
the owner ("If a run stops"):

```sh
export ACQ_PROVIDER=ggg ACQ_STORE_DIR="$(. tools/preflight.sh; users_store)"   # the tree's build defaults to the mock and its own world (C88): every command of this procedure, its queue read and its stop among them, names the real provider and the owner's store; unset both after, since a driver refuses a store left set
./target/debug/acq jobs --all                    # no daemon up: the queue on disk
ACQ_MAX_SENDS=3 ./target/debug/acq <command>
./target/debug/acq daemon status                 # the journal's path, and a halt if one stands
./target/debug/acq daemon stop
```

Read the journal before anything else (the status names its path: the
world's `sends.jsonl` under the log directory): the HEAD line must
report 0 hits on its policy. A halt the status names as a 429 or a
block is the stop ("If a run stops").

## The bucket probe (how long GGG counts a hit)

```sh
tools/bucket-probe.py run --tab <id> --character <name> [--league L]
```

Run it again when GGG may have changed how its windows count: a game
update, a 429 the limiter did not predict, a policy header that names
other windows. It sends 29 GETs over the five account policies in six
minutes, timed against the UTC grid so that each window's reports can
come from one reading alone (N62), and no window passes its limit
under any of them. `plan` prints the schedule and the fullest each
window gets, character-list's nearest at 4 of 5; `selftest` holds the reader and the driver; `read
<sends.jsonl>` reads any journal, the owner's own included.

Before: nothing else on the account for six minutes (the C++ app
closed, no other `acq`), and `acq daemon stop`, since a login leaves a
daemon up and the tool refuses to start beside one. The tab's id and
the character's name come from stored reads, `acq tabs --type
PremiumStash` and `acq store characters`; a request to find them would
count, and the tool stops at a first report that holds more than its
own hits. It sets the rails, runs the shared preflight, starts and
stops its own daemon, and judges every journal line as it is written;
a stop says why and sends nothing more. Rehearse with `run --mock`,
which is the same path in a scratch world and names the mock's sliding
windows.

It prints one line per window naming the readings that explain every
report, and writes `reading.txt`, `driver.tsv`, `sends.jsonl` and
`provenance.json` under `runs/<date>-bucket-probe-<time>/`. The answer
on 2026-12-09 was the bucket's start on every window. Another answer
is a change to N62 and to whatever pacing rule rests on it, which is
the owner's before any code.

## After

- The row in `RUN-LEDGER.md`, written by the session from the driver's
  bundle (`summary.txt`, `cycles.tsv`, the `apply-cN.txt` reports,
  `store-status.txt`), or by hand for a first contact: date, tip, result, sends as POST/HEAD/GET,
  violations, the observed policy, the run directory, and where each
  lesson landed, never the lesson's text.
- A new fact about GGG is a numbered ground-truth claim, authored here;
  `acquisition-qt` takes copies, never the reverse.
- The owner's verdict is recorded verbatim from the conversation,
  marked as such.
- `acq daemon stop`. Evidence stays in `runs/` (gitignored); the ledger
  cites the directory.

## If a run stops

A stop is evidence to read, never a retry prompt. Read what the tool
left of it, then the journal around it: a driver's (`tracer-rung.sh`)
is the bundle's `stop.txt`, the line and why; by
hand, the halt `acq daemon status` names; the bucket probe writes none, and its stop is the `***`
lines it prints and its run directory's `sends.jsonl`. A 429's or a
block's closure waits in the world, and no verb or person ends it
(C216): a later daemon on this world waits it out and then sends one
trial. A line the driver could not judge leaves
unknown what the daemon made of that answer, a closure included: it is
a fault in the journal or the driver, and it goes to the session as one,
and the world is treated as if a closure stood. Either way, write the
cause in the ledger row.

A stop, a ceiling's halt and an interrupted driver all leave the queue
on disk, and the next daemon on this world resumes every job in it,
an interrupted driver's `apply` parent and its children included.
`acq jobs --all` reads it with no daemon (C45). Unwanted work left
there ends the procedure, for the owner: `acq cancel` needs a daemon,
and a daemon restores the queue.

Known costs, not stops: a lifetime restores the access token from the
keyring and sends a token POST only once it has lapsed (C135), so a
by-hand ceiling of 3 leaves room for it, and the drivers read the token
from a running daemon before they fix one; a
lifetime's first HEAD queues a few seconds behind such a POST; an unsigned `acqd` is asked twice per login after every
rebuild. A signed one is asked once per keychain item on its first
start under the identity (one prompt per persisted account, "Always
Allow") and never again; the release archive's Developer ID `acqd` is
another identity, asked once per item too. That first start waits at
the prompts past the client's 5 s handshake deadline (C86) and the
command is lost; the report says to answer Keychain before it names
the pid. Do not kill it: answer the prompts, then run the command
again.

Sleep and wakes (soaks): a closed laptop on AC dark-wakes every 15 to
60 min (Power Nap) and cron runs during the wakes; on battery it sleeps
for hours; `pmset -g log` is the evidence for any sleep claim. The
first request after a wake can fail in transport before the network is
up; it is paced as counted (C19), and a consumer sees one
failed job.
