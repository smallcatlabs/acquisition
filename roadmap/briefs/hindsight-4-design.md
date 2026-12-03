# hindsight-4-design — Sending with no daemon

The design of stage 4 of `roadmap/briefs/hindsight.md`: the locks, the
ledger of sends, the wanted set and the lease. Written by the lead
from two blind designs, one by Opus and one by Fable, neither of which
saw the other. It is here to be attacked from outside; stages 3 to 5
are built only if it stands, and it is no brief: each step built from
it gets one.

**It is not built.** It was attacked from outside twice and stood
neither time: each attack found ways it would send GGG what the
daemon does not. Stages 3 to 5 stop here, and the last section says
why. What follows is its second form, as the second attack read it;
the first is at `6b85dd1d`.

## The property that carries it

**Every step that takes a request from wanted to answered and recorded
happens inside one hold of one OS lock.** A process that holds the
lock and finds anything half done therefore knows its owner is dead.
No pid is trusted, no heartbeat kept, no timeout judged, and a wait
holds nothing.

## 1. The locks

- **Primitive.** `std::fs::File::try_lock`, as `world::Lock` uses it:
  `flock` on Linux and macOS, `LockFileEx` over the whole file on
  Windows. The system releases it when its holder's handle closes,
  which any death is. Windows documents no time for that, so a waiter
  polls and no test asserts a time (C137).
- **The send lock, on today's files.** The mock's is the world's
  `daemon.lock` (C83); the real provider's is `ggg.lock` in the OS
  user's private directory (C132), since GGG counts by account and by
  address and two worlds must not be two gates. A daemon of any build
  holds the same file for its life, so the two backends never send at
  once. In stage 4 a world is one backend's or the other's, never
  both in turn; what carries a world across is stage 5's (section 6).
- **One send in flight** for an OS user, stricter than the gate's two
  (C21), and meaning what C21 means: one request held by a live local
  sender. No lock says GGG has finished with a dead sender's request,
  and the daemon gives no such promise either.
- **Taken** before every send of any kind: an API GET, a HEAD probe,
  the code exchange, a refresh. The choke point's send takes a value
  only the acquisition makes, so no send compiles without it.
- **Held across**, in order: read the marks and sweep what a dead
  owner left; choose the row, check it against the facts (section 3)
  and ask the limiter; commit the reservation; the send and its body,
  cut at the deadline of C161; commit the answer's headers and marks;
  record the body in the store; conclude the row.
- **Never under it:** a rate-limit wait, keyring I/O, a browser, a
  prompt, a write to stdout or stderr.
- **A credential lock an account**, beside the send lock, taken first
  where both are: every change to an account's keyring entry and
  lease (a refresh's keyring work, a login, a logout) runs under it,
  so a save that stalls cannot land after a logout, and a keychain
  prompt stops that account's renewal and nothing else (C148).
- **Waiting.** The store crate offers a synchronous try (C15); an
  async caller polls it through its clock, so a waiter can be
  cancelled and can speak. The holder leaves a note beside the lock
  (pid, program, since). A waiter is silent for two seconds, then
  names who is sending.
- **Fairness** is the wanted set's: whoever holds the lock sends the
  highest-priority row that the limiter admits now, whoever asked.

## 2. The ledger of sends

- **Where.** A database beside the send lock, in the store crate
  (C48), synced at every commit, made under the lock (the first
  switch to WAL is a race). It is the stored form of stage 3's
  `Limiter`: under the lock a process loads it, asks, sends, observes
  and writes back, by the arithmetic the spec tables hold (C33). It
  carries a version: a build that meets a newer one refuses to send.
- **What.** Each policy's rules and last reported state (C18, C211);
  its hits; each route's standing (established, policyless, degraded
  until); the 429 holds; C190's closures; C129's block; the tripwire;
  and the reservation.
- **The reservation** is committed before anything leaves: the
  method, the route, the hit, and the row or the refresh it serves. A
  commit that fails sends nothing.
- **Clock.** A stamp is the wall clock and a boot clock
  (`CLOCK_BOOTTIME`, `mach_continuous_time`, `QueryInterruptTime`),
  and a hit's age is the lesser of the two, so a stepped wall clock
  and a reboot both wait longer, never shorter. A hit is restamped
  when its answer lands, as the daemon charges a send at observation.
  A boot the ledger has not seen is a first contact: every route owes
  its probe.
- **Headers.** One writer at a time, so answers fold in the order
  they were sent, the reported count compared over the padded span.
- **A reservation found under a free lock** is a dead owner's. Its
  hit stays counted (C19). A GET's row is concluded failed,
  `interrupted`, and never sent again but by a new ask. A probe's
  route is closed for the cooldown and the work that would recreate
  it concluded (C134's rule, with no marker file). A refresh's grant
  is lost (section 4).
- **What a kill can still cost**, as it can today: a block's verdict
  received and not yet committed is unknown to the next process,
  which sends once more and meets the block itself. A daemon killed
  at that instant does the same.
- **Probes.** A route owes a HEAD when it has had no answer within
  its longest window and bucket, or since this boot. A probe is the
  limiter's act and no row.
- **The block** is read under the lock before every send by every
  process, and only `reset-tripwire` clears it.
- **The anonymous session** GGG issues (N61) is kept in a file beside
  the lock and sent back by every process, so a process that sends
  once starts no session of its own (C205, amended: on disk, since no
  lifetime holds it).

## 3. The wanted set

- **Where and what.** `<world>/<provider>/wanted.db`, in the store
  crate, in place of `daemon.db`: today's job columns, a `key` (the
  request's identity: account id, kind, canonical target) unique over
  open rows, and the response the row's plan was read under.
- **Apply adds** in one transaction, without the lock: a group row and
  a child for each unspent action, all or none. An action whose key
  is open is not added and is reported spent, naming its holder.
- **A row is checked against the facts under the lock, before it is
  sent**: one whose target was fetched after its plan's snapshot is
  concluded spent and not sent (C111, moved to where it cannot race).
  With the key this closes two applies racing.
- **A group's state** is computed by its reader from its children; no
  process has to finish a parent, and none can leave one half made.
- **Who drains.** No process exists to drain. A CLI verb that waits
  drains in the foreground; `acq-mcp`, the window and `acq web` drain
  while they live; any drainer sends any row of its world by priority.
  `submit` adds and returns. Each drainer holds a shared presence
  lock, so a listing can say "12 waiting, no process is sending them".
- **The job surface.** Kept: the word, ids, the five states, priority,
  parents and children, result, cancel, paging, the ETA (any reader
  computes it from the ledger). Dropped: the socket and its subscribe
  channel (a watcher polls the file's data version), probe rows, the
  daemon's own submitter, and C27's promise that work goes on with
  nobody attached.

## 4. The lease

- **On disk:** a file an account beside the send lock, private to the
  OS user, written only under the send lock: the access token, its
  expiry, a generation, and the grant's standing (held, lost, dead).
- **Only in the keyring:** the refresh token and its generation.
  Invariant 5 holds to the letter: the refresh token is in no file.
  The access token moves from the keyring to the lease (C135 amended).
- **What it permits.** Any process of the OS user sends that account's
  requests until the access token expires, ten hours from a grant. The
  lapse is the token's own; there is no second timer.
- **Who renews.** A process a person drives: the CLI with a terminal
  (C88's test) and the desktop window. Each renews a lease past half
  its life, so five hours remain after anything a person does. A
  headless process (`acq-mcp`, a CLI with no terminal) never opens the
  keyring, never refreshes and never logs in; past the lapse its rows
  wait and it says who renews and how.
- **Spending the refresh token once.** Under the credential lock:
  read the keyring's token and generation. Under the send lock: if
  the lease was renewed meanwhile, use it; unless the lease's
  generation is exactly the keyring's, mark the grant lost; else
  commit the reservation, send, and write the new access token and
  the next generation. Then save the new refresh token under the
  credential lock still, and say so if the save fails. Lost and dead
  end only at a login. A kill anywhere costs at most a login, and no
  spent token is sent again.

## 5. The mock as a file, and the kill trial

The mock's state is a file under a lock of its own, never the send
lock, so a send lock that fails to exclude is seen. It decides each
answer at arrival, counts hits in GGG's hidden buckets and records a
violation itself; rotates refresh tokens and counts a spent one
presented again; issues short access tokens; and stands in for the
keyring with a file outside every world. The trial: many processes,
and kills that it proves landed at each cut (before the send, after
the answer and before its commit, mid-probe, mid-refresh, between the
lease and the keyring), a clock stepped both ways, a scripted block.
No violation, no token reused, never two live senders, nothing sent
after a committed block and one send at most after a block lost to a
kill. Its control arms, the lock off and the bucket's pad off, must
fail.

## 6. What stage 5 must carry

The two backends share a lock and not their holds: a daemon writes a
block in the world's `rails.json`, the new sender in the ledger. The
flip is one way a world: every hold the daemon left (block, tripwire,
closures, dead grants) and its credentials are carried into the
ledger and the lease under the lock, and the world is then left so
that a daemon of an earlier build refuses to start on it. That is
stage 5's brief to draw; stage 4 needs none of it.

## Not built

A process that only drains; lock stealing; per-policy locks; a queue
of waiters; one transaction across the two databases (the order of
commits makes each gap safe); automatic replay of a cut send; renewal
by a headless process; an encrypted token file.

## Least sure, and what would settle each

1. **One lock held through the body and the ingest.** The spike on
   three platforms: kill the holder many times, and record the time to
   acquire after a kill and the longest hold at 113,000 items.
2. **A bearer in a private file, renewed only by a person's process.**
   Whether macOS's keychain asks again for each program and each
   build decides how much the file buys: a probe on the owner's Mac.
3. **The three boot clocks**, and that each keeps counting through a
   suspend: the same spike.

Settled by a sweep of the four frontends' tests, read and not run
(a Sonnet agent, 2026-12-03): of 515 tests, 59 make a job. Seven
submit and then poll without blocking, all through `acq-mcp` or
`acq web`, which live through the test and so drain. Ten rest on the
daemon working with nobody waiting; most are of the daemon's own
lifecycle, which goes with it, or hold a row waiting, which the
wanted set does better. No process that only drains is owed to the
corpus.

## What the owner feels

- An access token, good for at most ten hours, in a file private to
  his OS user. The refresh token stays in the keyring alone. *His
  word is still wanted.*
- An agent's session sends for at most ten hours after he last used
  `acq` himself, and at least five. *Accepted, 2026-12-03.*
- `acq submit` alone sends nothing; what waits is sent by whoever
  next waits on it. *Accepted, 2026-12-03.*
- GGG's anonymous session cookie in a file beside the lock. It names
  no account and opens nothing.
- At the flip, a world goes over once and an earlier build's daemon
  no longer starts on it.

## What the first attack changed

Codex, read-only, at `6b85dd1d`, asked to break it, found nine things
and would have kept the daemon. The lead checked each against the
tree.

- **Cut by the lead from a blind design, and restored:** the boot
  clock beside the wall clock (a clock stepped forward by a short
  window's length let that window be spent twice); the generation
  check before a refresh, and the credential lock (a stalled save
  could land after a logout); a killed probe closing its route (it
  was sent again by each process); a synced database in place of a
  document renamed into place (the idiom syncs no directory).
- **No worse than the daemon, and now said:** a block's verdict lost
  to a kill; GGG still serving a dead sender's request.
- **An overclaim, now closed:** the key over open rows only narrowed
  two applies racing; the check under the lock closes it.
- **Of the trade:** the two backends not sharing their holds (section
  6); unattended work and an agent's long session, which the owner
  accepts; a session at GGG for each process that sends once (N61),
  now a file.

What the design buys is the code a separate process costs, about
10,000 production lines and 12,000 of tests
(`audits/hindsight-2026-12/README.md`), less what this adds; no ask
and no send gets faster by it. What it costs is the one owner of
traffic that makes invariant 1 a matter of structure (C2). The lead
read the first attack as ending the stage, and then weighed the
owner's word on the two costs he accepts: the design is repaired and
attacked once more, and stages 3 to 5 stop there if that attack finds
a new way to wrong GGG.

## What the second attack found, and where this ends

Codex, read-only, at `1cd24d25`, with the first attack's findings
beside it, was asked whether a way to wrong GGG remained that the
daemon does not also have. It said yes. The lead checked its three
decisive claims against the tree, and each holds:

- **A dead sender's hit ages from its reservation, and no probe is
  owed on a route answered lately** (section 2). A sender that pauses
  between its reservation and its send, and dies after it, leaves a
  hit that looks older than it is; two such deaths put three GETs in
  a `2:10` window. A daemon that replaces a dead one sends a HEAD on
  the route first (C159) and reads the count GGG holds.
- **Cloudflare's 5xx stops every send for a daemon's lifetime (C129),
  and the design has no lifetime.** One process meets a 522 and
  returns; another, already draining, takes the lock and sends.
- **"Every route owes its probe" after a boot orders a HEAD on
  `/account/leagues`, where a HEAD counts (N39), and on the token
  endpoint.** The daemon exempts both (C32, C159).

Five more are gaps in the protocol: the sweep of a dead refresh needs
the credential lock in the wrong order; nothing says when a
reservation is retired, so a full disk at the ingest sends a GET
twice; a fence a world does not stop an earlier build's daemon
started on a new world of the same OS user; a deep stash finds its
children in its answer, so a parent's own failure is lost to a reader
of children; and one send at most after a lost block was never the
design's to promise.

Each of the eight has a small fix, as each of the first nine had, and
that is the finding. The second attack read a design already repaired
for the first, and found other instants at which a process may die
and other things a daemon's lifetime holds that no ruling says in so
many words: the probe at a first contact, the halt after a 5xx, the
order of a save and a logout, the session cookie, a parent's own
outcome. One process holds them by living. A protocol among processes
must name every one, two rounds show the lead cannot yet name them
all, and one left unnamed is found by GGG.

So it ends here. Stages 3, 4 and 5 are not built, and neither is
stage 3 alone: the limiter in a crate of its own would have one
consumer. The daemon stays the only sender (C1, C2), both tokens stay
in the keyring (C135), and #456, which asked the owner about a token
file, is closed unasked. What the attacks said of the daemon itself
is an issue: a block is recorded a world while the real lock is an OS
user's (#457). What would reopen this is in `decisions/daemon.md`,
"Not doing".
