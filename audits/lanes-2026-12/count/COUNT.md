# The count: today's sending rules beside the lanes design

Counted at `fb71c8a0` (HEAD), the daemon's production code under
`crates/acquisition-daemon/src/`, against `roadmap/briefs/lanes-design.md`
as it is in the working tree. The counter did not write the design.
Paths below are under `crates/acquisition-daemon/src/`. A redesign item
cites its rule (R1 to R7) or the owner's ruling (r1 to r10) in the brief.

## Totals

| Kind | Today | Lanes | Added by lanes |
| --- | --- | --- | --- |
| Kinds of stop | 17 | 12 | spacing; the 60 s wait widened to every lane; the outcome-row wait |
| Places a job is parked | 5 | 1, and 1 the brief leaves open | none |
| Paths that need an undo | 17 | 9 | a send out; the every-lane closure's trial |
| Files and marks on disk | 10 | 8 | the run on disk; the send out on disk |
| Duties several paths keep | 13 | 4 | the send written out and taken out on every send kind |
| Rules a reader must hold | 41 | 31, and 1 the brief leaves open | 7 |

## How I counted

- **One granularity on both sides.** An item is one statement that
  changes when a send may start or what an answer does. Where today
  enforces one rule in two places (the dispatcher's key and the gate's
  policy key), it is one stop and one duty, not two stops.
- **Held rulings count on both sides.** The dead grant, the ceiling, the
  exit, a failed queue write, the bearer's origin, a redirect and what
  a block is appear in both columns. They cancel.
- **Time alone is no undo.** A hold that ends when its time passes needs
  no step. A closure that ends on its trial's answer does, on both
  sides.
- **A skipped job is not a place.** A waiting job the dispatcher passes
  over is under a stop. It is a place only where its life differs from
  plain waiting: it holds a task, a permit or a running row, or it no
  longer keeps the daemon up.
- **What the brief leaves unsaid** is listed apart, never counted as
  absent.
- The journal (`sends.jsonl`) is evidence, read by no rule, and is in
  neither count.

## 1. Kinds of stop

| Today | Where | Lanes |
| --- | --- | --- |
| block mark: every send of every daemon, until the reset verb | `rails.rs:229`, `:687` | every-lane closure, ended by its trial (R4 table) |
| unreachable origin: every send, rest of the lifetime | `rails.rs:232`, `:693` | gone: a 5xx joins its lane's run (r5) |
| tripwire trip, persisted, dormant without the switch | `rails.rs:221`, `:699` | gone (r7) |
| send ceiling | `rails.rs:586`, `:744` | kept, in memory (r7) |
| the exit | `rails.rs:578`; `daemon/dispatch.rs:120` | kept (R5, "a stop") |
| a failed queue write: nothing picked | `daemon/dispatch.rs:132`; `daemon/queue.rs:311` | kept (record, cost table) |
| route closure after five invalid answers | `rails.rs:623` | lane closure, one ladder (R4) |
| degraded endpoint: a failed probe closes the route and its jobs fail | `ratelimit/limiter.rs:86`; `daemon/dispatch.rs:220` | gone: any answer but a block or a 401 opens the route (R2) |
| a 429's hold on its route | `ratelimit/limiter.rs:683` | lane closure (R4 table) |
| the token route's 60 s hold after a headerless 2xx | `ratelimit/limiter.rs:571` | widened: every lane no report reached waits 60 s (R1) |
| pacing: a full window, a restriction | `ratelimit/limiter.rs:1001` | the lane's count (R1); restriction unsaid |
| one send live per policy (dispatcher key and gate key) | `gate.rs:247`; `daemon/dispatch.rs:166` | one send unanswered per lane, **and the last outcome row written** (R1) |
| at most two sends live | `gate.rs:36` | replaced by the spacing |
| a HEAD waits for every live send and holds all others | `gate.rs:104` | gone |
| a route's probe job pending: its jobs wait | `daemon/dispatch.rs:157` | the route unopened: its HEAD first (R2) |
| dead grant: no refresh | `rails.rs:241`; `daemon/refresh.rs:427` | kept (held, out of scope) |
| a bearer off the API origin refused | `ratelimit/choke.rs:327` | kept (held) |
| — | — | **added**: 200 ms between any two sends (R3) |

Today 17, lanes 12. The lanes' every-lane closure also stops every lane
while its one trial is out (R4, "nothing else of its scope"); I count
that inside the closure, as I count today's trial inside its closure.

## 2. Places a job is parked

| Today | Where | Lanes |
| --- | --- | --- |
| picked, holding its key, still waiting, sleeping in the dispatcher's pacing loop | `daemon/dispatch.rs:240` | gone: the lane waits, not the job (R5) |
| written running, then waiting in the choke point's admission loop | `daemon/dispatch.rs:292`; `ratelimit/choke.rs:488`, `:532` | gone: running only as its send starts (R5) |
| running, in the gate's waiter queue | `gate.rs:51`, `:136` | gone |
| running, waiting on another job's token refresh | `daemon/refresh.rs:457`, `:716` | **unsaid**: R5 reads the token after the lane takes the job, R6 refreshes first; the brief does not say whether the lane holds the job or returns it meanwhile |
| waiting under a halt: never picked, keeps no daemon up, outlives a restart under a persisted halt | `daemon/dispatch.rs:154`; `daemon/server.rs:1093` | waiting under a closure at the cap: keeps no daemon up (R4) |

Today 5, lanes 1 and one open question. This is the largest change of
kind: today a job can be "running" for minutes before GGG sees it.

## 3. Paths that need an undo

| Today | Undone by | Where | Lanes |
| --- | --- | --- | --- |
| block mark | the reset verb | `rails.rs:801`; `daemon/server.rs:538` | every-lane closure, its trial (R4) |
| tripwire trip | the reset verb | `rails.rs:824` | gone |
| unreachable halt | the reset verb or a restart | `rails.rs:827` | gone |
| ceiling | a restart | `rails.rs:586` | kept |
| route closure | its trial's 2xx, or the reset verb | `rails.rs:629`, `:822` | lane closure, its trial (R4) |
| a route's run | a 2xx | `rails.rs:628` | a lane's run, another answer of GGG's (R4) |
| degraded endpoint | its cooldown, or a login | `ratelimit/limiter.rs:504`; `daemon/login.rs:402` | gone |
| dead grant | a login or a logout | `rails.rs:859` | kept |
| a running job a halt turned away: row back to waiting | the park | `daemon/dispatch.rs:354`; `daemon/entry.rs:146` | gone |
| a running write that failed | revert to waiting | `daemon/dispatch.rs:294`; `daemon/entry.rs:132` | kept, I assume (the brief keeps a failed write as today) |
| a 429: running back to waiting | the re-queue | `daemon/dispatch.rs:319` | kept (C26) |
| a running row at a start | re-queued to send again | `daemon/queue.rs:720` | gone: it fails (R5) |
| the fault marker | removed at the restore | `daemon/queue.rs:752` | gone |
| probe rows | deleted at the restore | `daemon/queue.rs:541` | gone |
| a rejected access token | cleared, then the refresh | `daemon/refresh.rs:249`, `:280` | kept (R6) |
| the stale bearer | permit given back, refresh, admission again | `daemon/kinds.rs:888`, `:1026` | gone |
| a pick or a permit given back before its send (outranked, halted, exiting, cancelled, re-keyed, re-checked) | the give-back | `daemon/dispatch.rs:203`, `:246`; `ratelimit/choke.rs:508`, `:516` | gone: one step (R4, R5) |
| — | | | **added**: each lane's send out, taken out by its answer's write or read as an answer of nothing at a start, which re-stands the closure it trialled (R4, R5) |

Today 17, lanes 9. The brief's goal, "no stop needs an undo or a
person", is true of persons: no verb and no person clears a sending
stop. It is not true of undo by a later step: each closure is undone by
its trial, each run by an answer, each send out by a write.

## 4. Files and marks on disk

| Today | Where | Lanes |
| --- | --- | --- |
| `rails.json` in the world | `rails.rs:13`; `daemon/start.rs:492` | "one file" (R4); whether it is this file is unsaid |
| the block mark | `rails.rs:934` | a closure of every lane |
| the tripwire trip, honoured or dormant | `rails.rs:933` | gone |
| the dead-grant mark | `rails.rs:935` | kept; where it lives is out of scope |
| a closed route: count, status, time, cooldown, end | `rails.rs:936` | a closure: scope, end, rung, the routes on its lane (R4) |
| `fault.json` | `daemon/queue.rs:67`; `daemon/start.rs:275` | gone |
| a job row "running", written before the limiter's wait, replayed at a start | `daemon/dispatch.rs:292`; `daemon/queue.rs:720` | written at the send's start, failed at a start (R5) |
| probe job rows | `daemon/queue.rs:541` | gone |
| the keyring entry's access token, cleared on a 401 | `daemon/refresh.rs:307` | kept (R6) |
| a job's retries | `daemon/entry.rs:139` | kept (C26) |
| — | | **added**: each lane's run (today in memory, `rails.rs:244`) |
| — | | **added**: each lane's send out: whether a HEAD, the closures it trials (R4) |

Today 10, lanes 8. Today the rails file is written on a rare event (a
closure, a halt, a dead grant). The lanes write it at every send's start
and at every answer, synced and ordered before the job's next row and
any later send (R4). Unsaid: how "one step" orders a write to this file
and a write to `daemon.db`, which are two files; and what the token POST
and a login's code exchange write, having no job row.

## 5. Duties several paths must each keep

| Today: the duty | The paths |
| --- | --- |
| ask the halt before each step toward a send | pick, process, its pacing loop, GET/POST admission, HEAD admission: `daemon/dispatch.rs:154`, `:207`, `:252`; `ratelimit/choke.rs:495`, `:508`, `:534`, `:546` |
| carry a halt as "turned away, no retry" through six error types | `SendError::Halted`, `ProbeError.halted`, `TokenError.halted`, `Refusal.halted`, `ApiError::Halted`, `Exec::Parked`; converted at `daemon/kinds.rs:92`, `:932`, `:1067`; `auth.rs:298`, `:339`; `daemon/refresh.rs:524`; `daemon/dispatch.rs:637` |
| honour a cancel wherever a job is parked | `daemon/dispatch.rs:261`; `ratelimit/choke.rs:498`, `:512`, `:537`, `:550`; `daemon/refresh.rs:473` |
| read the token after admission, publish a 401 under the permit | HEAD `ratelimit/choke.rs:664`, `:819`; GET `:1157`, `:1174` |
| ask the limiter again once the permit is held | `ratelimit/choke.rs:516`, `:554` |
| report every exchange to the rails under the permit | HEAD `ratelimit/choke.rs:787`; GET/POST `:983` |
| drain the rails' news after a send or a change | `daemon/kinds.rs:904`, `:1082`; `daemon/refresh.rs:476`, `:501`; `daemon/login.rs:73`, `:399`, `:558`; `daemon/server.rs:548` |
| degrade the route on each way a probe cannot go, with its failure kind | `daemon/kinds.rs:853`, `:895`, `:962`, `:965`; `ratelimit/choke.rs:648`; `ratelimit/limiter.rs:407`, `:459`, `:471`; `daemon/queue.rs:494` |
| install the 429 hold on every landed 429 | GET/POST `ratelimit/limiter.rs:556`; HEAD `:439`; blocked HEAD `:490` |
| assume a hit for a send with no usable report | headerless `ratelimit/limiter.rs:634`; lost `:733`; token floor `:562` |
| write the rails file after each persisted change | `rails.rs:630`, `:679`, `:690`, `:741`, `:803`, `:846`, `:862` |
| keep the dispatcher's key and the gate's key in step as a route learns its policy | `daemon/routes.rs:123`; `ratelimit/choke.rs:467`, `:506`, `:516`, `:896` |
| turn a Cloudflare verdict into the halt's words | `daemon/kinds.rs:1091`, `:1304`; `auth.rs:309`, `:324`; `ratelimit/choke.rs:801` |

| Lanes: the duty | The paths |
| --- | --- |
| write the send out in the one step with the closure check, the running row and the start (R4, R5) | a job's GET, the opening HEAD, the token POST, a login's code exchange |
| take the send out in the one synced write with the answer's changes, before the next row and any later send (R4) | an answer, no answer by the deadline, a start reading a send left out (R5) |
| feed each answer to its lane's count, its run and the table (R1, R4) | GET, HEAD (a HEAD counts toward a run), POST |
| a 401 clears the token it was sent with, never a newer one (R6) | GET, HEAD |

Today 13, lanes 4. The first two lanes duties are new and fall on every
send kind; they are the price of the crash rule. Unsaid in the brief:
whether closures and reopenings are still announced in the log (today's
seventh duty).

## 6. Rules a reader must hold

### Today (41)

| # | Rule | Where |
| --- | --- | --- |
| 1 | limiter state keyed by policy name, per account when every rule is per account | C18; `ratelimit/limiter.rs:117` |
| 2 | a window the last report shows below its max is open | invariant 2; `ratelimit/limiter.rs:980` |
| 3 | a full window frees at its oldest in-window hit plus period, bucket and a second; hits not in the history are taken as at the report | `ratelimit/limiter.rs:913` |
| 4 | the bucket: 5 s first window, 60 s later ones, 60 s for the token policy | `ratelimit/limiter.rs:27` |
| 5 | a restriction holds to the report plus restriction, bucket and a second | `ratelimit/limiter.rs:1011` |
| 6 | a policy that changes shape forgets its history | `ratelimit/limiter.rs:668` |
| 7 | a counted send with no usable report, or lost, adds one assumed hit in every window | C19 |
| 8 | a 429 holds its route for Retry-After (clamped, zero if unusable) plus 60 s and a second | C19 |
| 9 | an acceptable 429 re-queues its job in place, at most twice | C26 |
| 10 | a headerless token 2xx on a new route holds it 60 s; its tokens are installed | C131 |
| 11 | a declared policyless route; declared routes sent with no HEAD | C32 |
| 12 | a route's first send waits behind a probe job, top priority, one probe at a time | C20; `daemon/routes.rs:123` |
| 13 | a failed probe degrades its route 60 s (or a 429's longer wait); its jobs fail; a login ends it | C20 |
| 14 | a HEAD 429 establishes only with a full policy and an acceptable Retry-After | `ratelimit/limiter.rs:443` |
| 15 | a HEAD waits for every live send and holds all others | C21; `gate.rs:104` |
| 16 | at most two sends live | C21 |
| 17 | one send live per policy; one dispatcher task per key | C21 |
| 18 | a route that learns its policy moves its permits and waiters; a moved waiter queues again | #373 |
| 19 | a block stops every daemon until the reset verb, persisted | C129 |
| 20 | a Cloudflare 5xx stops the lifetime | C129 |
| 21 | with the tripwire, a 429, 401, 403 or 503 stops everything, persisted; dormant without it | `rails.rs:9` |
| 22 | the ceiling, which the reset does not lift | `rails.rs:586` |
| 23 | a halt leaves jobs waiting, no retry spent; the next daemon holds them only under a persisted halt | C25 |
| 24 | five invalid answers in a row close a route; a 2xx ends the run; a HEAD counts nothing | C190 |
| 25 | a closure lasts 60 s; jobs wait | C190 |
| 26 | the first send after it is the trial; answers while closed count nothing more | C190; `rails.rs:648` |
| 27 | a failed trial doubles, to an hour; a 2xx reopens | C190 |
| 28 | a closure outlives the daemon | C190 |
| 29 | the reset verb lifts the block, the trip, the unreachable halt and closures, not the ceiling or a dead grant | `rails.rs:790` |
| 30 | a rejected token is not sent again; a stale waiter refreshes and tries once more; the job that met the 401 fails | C87 |
| 31 | a dead grant sends no refresh until a login | C24 |
| 32 | a 403 or 503 is never retried | C26 |
| 33 | at a start, a running job replays on a probed route and fails on a no-probe route | `daemon/queue.rs:705` |
| 34 | a panic's job fails at the next start; a probe's panic degrades its route | C134 |
| 35 | a bearer goes only to the API origin; a refused probe degrades its route | C128 |
| 36 | an unreadable rails file stops the start until the reset verb | `rails.rs:176` |
| 37 | a failed queue write stops new picks | C6 |
| 38 | a redirect is not followed and fails its job | C130 |
| 39 | the exit admits nothing and turns parked jobs back to waiting | C133 |
| 40 | what a block and an unreachable origin are | `rails.rs:355` |
| 41 | a job is written running before the limiter's wait; a cancel is honoured at each check until its send | C25; `daemon/dispatch.rs:292` |

### Lanes (31)

| # | Rule | In the brief |
| --- | --- | --- |
| 1 | a lane is one policy counter; a route has a lane of its own until a report names its policy; routes not yet known to share may overlap | R1 |
| 2 | a lane starts a send only with none unanswered and the last outcome row written | R1 (**added**: the row) |
| 3 | a window's count is the last report's plus the sends started after its request or unanswered when they started | R1 (**added**) |
| 4 | a full window is full until one period and 100 ms after its report; then only unanswered sends count | R1, r10 |
| 5 | a send with no usable report stays in the sum and moves the report's time to its end | R1 |
| 6 | a report from an older request than the held one's is dropped | R1 (**added**) |
| 7 | a lane no report reached waits 60 s after a GET or POST that brought none | R1 (**added**: every lane) |
| 8 | a route's first send is a HEAD on its lane unless flagged; a report opens it, a 429's too; after a block or a 401 it stays unopened; anything else opens it | R2, r3 |
| 9 | no two sends start within 200 ms | R3, r4 (**added**) |
| 10 | a closure has a scope, an end and a rung; a send needs every closure over it open | R4 |
| 11 | its first length is Retry-After (zero if unusable) plus 60 s | R4, r2 |
| 12 | at its end, one trial, nothing else of its scope until answered; only the trial changes it | R4 |
| 13 | the same answer again: the longer of its first length and twice the last, to an hour; the table's answer ends it; anything else re-closes at its rung | R4 |
| 14 | the table: a block closes every lane, ended by any answer of GGG's; a 429 its lane, ended by a 2xx; a run of five its lane, ended by a 2xx | R4 (**added**: the every-lane trial) |
| 15 | a run counts a 5xx, a 4xx of GGG's but 401 and 429, or no answer, a HEAD's too; another answer of GGG's ends it; a block does not | R4, r5, Decisions |
| 16 | a block's job fails for good; a 429's is re-sent; each job of a run fails | R4 |
| 17 | at the cap, its work keeps no daemon up | R4 |
| 18 | check, send out, running row and start are one step; the answer and the send taken out are one synced write, before the next row and send; ends are wall-clock, at most the cap ahead | R4 (**added**) |
| 19 | a lane takes its highest-priority job; a cancel before the running write cancels it; a stop or closure leaves it waiting, nothing spent | R5 |
| 20 | at a start, a running row fails; each send out is an answer of nothing on its run, and the closure it trialled stands again | R5 (**added**) |
| 21 | a token with no more life than a send's deadline is refreshed first; a 401 clears the token it was sent with and fails its job | R6 |
| 22 | a 2xx with unusable headers keeps its body and stays counted | R7 |
| 23 | an unreadable closure file is logged and read as empty | r6 |
| 24 | the ceiling, in memory | r7 |
| 25 | a dead grant sends no refresh until a login | held |
| 26 | an acceptable 429 re-sends at most twice | held |
| 27 | a declared policyless route; the route table's flags | held |
| 28 | a bearer goes only to the API origin | held |
| 29 | a redirect is not followed | held |
| 30 | what a block is | held |
| 31 | a failed queue write: no send until a restart | record, cost table |

Open: whether a restriction (`restricted-for`) still holds a lane. The
brief puts "the header grammar" out of scope and says nothing of it.

The count falls by a quarter, less than any other kind. The lanes'
rules are fewer but denser: rules 3, 13, 15, 18 and 20 above each carry
several clauses, and four of them are new to a reader (the request
order, the outcome-row wait, the send out, the crash as an answer of
nothing).

## Where the lanes are no simpler, or say too little

1. **Persistence becomes per send.** Two synced writes per send, ordered
   against the job's row in another file, where today writes come on a
   rare event. This adds two marks, the two widest duties and the
   subtlest rule (a crash's sends out climbing runs and re-standing
   closures). The model holds it; a reader still has to.
2. **A lane that joins another.** A route sends on its own lane until a
   report names a shared policy (R1). The brief does not say what
   becomes of that lane's closure, run and send out when it joins. The
   problem today's re-keyed waiters solve (#373) moves; it does not go.
3. **The every-lane trial.** One send for all lanes after a block, with
   every other lane stopped until it is answered. The brief does not say
   whose job it is.
4. **The job waiting for its token** (section 2): unsaid.
5. **A quote's ETA.** Today's forward simulation reads the history of
   own hits, which goes (`ratelimit/limiter.rs:279`). The brief does not
   say what the quote and the list estimate from.
6. **The announcements.** Today each close, reopen and halt reaches the
   daemon log. The brief is silent.
7. **Outside the daemon.** The reset verb's removal also touches the
   CLI (`acquisition-cli/src/cli.rs:1057`, `run.rs:690`, `:918`), the
   protocol (`Request::ResetTripwire`, the rails status), the store's
   offline reset (`acquisition-store/src/world.rs:1195`) and the
   diagnosis (`acquisition-verbs/src/diagnose.rs:417`). None is in the
   line count.

## Lines

`python3 -I audits/simpler-daemon-2026-12/lines.py ranges fb71c8a02 sweep.tsv`,
the sweep beside this file. Production lines of the daemon crate at
that commit: 18,015.

| Class | What goes | Rows | Lines |
| --- | --- | --- | --- |
| 1 | the gate | 7 | 293 |
| 2 | the probe as a job, and its degrade | 23 | 342 |
| 3 | the patches for a send with no report (and the token route's hold) | 7 | 88 |
| 4 | the block's mark, the halts, the tripwire, a halted job's park | 60 | 443 |
| 5 | the stale bearer's second send | 11 | 60 |
| 6 | the keyed waiters | 4 | 44 |
| 7 | the reset verb | 3 | 64 |
| 8 | the padding and its history of own hits | 9 | 255 |
| | **"What goes", total** | 124 | **1,589** |
| 9 | the crash rule's removals (the brief's Decisions: the fault marker, the restore's replay) | 11 | 164 |
| | all that goes | 135 | 1,753 |
| 10 | reshaped, kept in some form (may-stay, in no total) | 11 | 507 |

Classed by the behaviour that goes. A range that mixes a going and a
staying behaviour is cut at the line, and a line that only serves both
is left out. Class 9 is apart because the brief's "What goes" paragraph
does not name it.

**This is a ceiling.** Several ranges need a smaller replacement: a
refused probe off the API origin still needs a closure of some kind
(class 2); the quote needs an estimate without the history (class 8);
the ceiling and the exit still refuse a token POST (class 4); a HEAD
still needs an error type (classes 2, 4, 5); a running row at a start
still fails, in a line or two (class 9).

**What the lanes add, estimated, 900 to 1,600 lines.** It rests on
step 0's own Rust model of rules 1, 3 and 4 (`audits/lanes-2026-12/rust/src`:
about 250 lines of code for the chosen count, the ladder and the one
function, with no file, no words and no logging), and on this crate's
production files carrying about seven lines of code in ten. By piece:

| Piece | Lines |
| --- | --- |
| the count, the ladder, the one function, with words | 350 to 500 |
| the one file: sends out, runs, closures, synced writes, the start's reading | 200 to 350 |
| the lane's task in place of the dispatcher's pacing loop and the gate | 150 to 300 |
| the opening step in the HEAD, the route table's flag | 50 to 100 |
| an estimate for the quote and the list | 50 to 100 |
| status and log words for lanes and closures | 50 to 150 |
| the crash rule, the token at send, the 401 by token | 40 to 90 |

Net, the daemon crate's production code would shrink by between about
nothing and about 700 lines from "What goes", and by about 130 more from
the crash rule. The concept counts above move further and with more
certainty than the lines do.
