# hindsight-4-design — Sending with no daemon

The design of stage 4 of `roadmap/briefs/hindsight.md`: the lock, the
limiter's history, the wanted set and the lease. Written by the lead
from two blind designs, one by Opus and one by Fable, neither of which
saw the other. It is here to be attacked from outside; stages 3 to 5
are built only if it stands, and it is no brief: each step built from
it gets one.

## The property that carries it

**Every step that takes a request from wanted to answered and recorded
happens inside one hold of one OS lock.** A process that holds the
lock and finds anything half done therefore knows its owner is dead.
No pid is trusted, no heartbeat kept, no timeout judged, and a wait
holds nothing.

## 1. The lock

- **Primitive.** `std::fs::File::try_lock`, as `world::Lock` uses it:
  `flock` on Linux and macOS, `LockFileEx` over the whole file on
  Windows. The system releases it when its holder's handle closes,
  which any death is. Windows documents no time for that, so a waiter
  polls and no test asserts a time (C137).
- **One lock, on today's files.** The mock's is the world's
  `daemon.lock` (C83); the real provider's is `ggg.lock` in the OS
  user's private directory (C132), since GGG counts by account and by
  address and two worlds must not be two gates. A daemon of any build
  holds the same file for its life, so the two backends cannot send at
  once and nothing more is needed for them to coexist.
- **One send in flight** for an OS user, stricter than the gate's two
  (C21). No lock per policy: GGG paces in seconds a request.
- **Taken** before every send of any kind: an API GET, a HEAD probe,
  the code exchange, a refresh. The choke point's send takes a value
  only the acquisition makes, so no send compiles without it.
- **Held across**, in order: read the marks and sweep what a dead
  owner left; choose the row and ask the limiter; write the hit, and
  the row as running, to disk; the send and its body, cut at the
  deadline of C161; fold the answer's headers into the history; record
  the body in the store; conclude the row.
- **Never under it:** a rate-limit wait, keyring I/O, a browser, a
  prompt, a write to stdout or stderr.
- **Waiting.** The store crate offers a synchronous try (C15); an
  async caller polls it through its clock, so a waiter can be
  cancelled and can speak. The holder leaves a note beside the lock
  (pid, program, since). A waiter is silent for two seconds, then
  names who is sending.
- **Fairness** is the wanted set's: whoever holds the lock sends the
  highest-priority row that the limiter admits now, whoever asked.

## 2. The limiter's history

- **Where.** One document beside the lock, the stored form of stage
  3's `Limiter`: read and rewritten whole, only under the lock, by a
  temporary file, a sync and a rename (`RailsState::write`'s idiom). A
  reader outside the lock sees the old or the new. It carries a format
  number: a build that meets a newer one refuses to send and never
  rewrites it.
- **What.** Each policy's rules and last reported state (C18, C211);
  its hits; each route's standing (established, policyless, degraded
  until); the 429 holds; C190's closures; C129's block; the tripwire;
  the one send in flight.
- **Clock.** Wall-clock milliseconds. A stamp later than now is read
  as now, which waits longer. A clock stepped forward under-counts
  until the next answer's headers correct it (invariant 2).
- **Headers.** One writer at a time, so answers fold in the order
  they were sent, by the arithmetic the spec tables hold (C33), the
  reported count compared over the padded span.
- **A send that left and was never recorded.** Its hit was written
  before it left. The next holder finds the send in flight under a
  free lock, keeps the hit as counted (C19) and clears the mark.
- **Probes.** A route owes a HEAD when it has had no answer within
  its longest window and bucket: a lifetime's first send, restated for
  processes that come and go. A probe is the limiter's act and no row.
- **The block** is read under the lock before every send by every
  process, and only `reset-tripwire` clears it.

## 3. The wanted set

- **Where and what.** `<world>/<provider>/wanted.db`, in the store
  crate, in place of `daemon.db`: today's job columns and a `key`, the
  request's identity (account id, kind, canonical target), unique over
  open rows.
- **Apply adds** in one transaction, without the lock: a group row and
  a child for each unspent action. An action whose key is open is not
  added and is reported spent, naming its holder: C111's check becomes
  an index, and two applies racing no longer both send.
- **A row killed in flight** is found running under a free lock and
  concluded failed, `interrupted`. Nothing is sent a second time but
  by a new ask. So a body that breaks the process is sent once
  whatever killed it, with no mark kept for it.
- **A group's state** is computed by its reader from its children; no
  process has to finish a parent.
- **Who drains.** No process exists to drain. A CLI verb that waits
  drains in the foreground; `acq-mcp`, the window and `acq web` drain
  while they live; any drainer sends any row of its world by priority.
  `submit` adds and returns. Each drainer holds a shared presence
  lock, so a listing can say "12 waiting, no process is sending them".
- **The job surface.** Kept: the word, ids, the five states, priority,
  parents and children, result, cancel, paging, the ETA (any reader
  computes it from the history). Dropped: the socket and its subscribe
  channel (a watcher polls the file's data version), probe rows, the
  daemon's own submitter, and C27's promise that work goes on with
  nobody attached.

## 4. The lease

- **On disk:** a file an account beside the lock, private to the OS
  user, written only under the lock: the access token, its expiry, a
  generation, and the grant's standing (held, in flight, lost, dead).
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
- **Spending the refresh token once.** Read the keyring outside the
  lock. Under the lock: if the lease was renewed meanwhile, use it; if
  its grant is in flight, its owner died mid-spend, so mark it lost;
  else mark it in flight, send, and write the new access token and
  generation. Outside the lock, save the new refresh token. A kill
  anywhere costs at most a login, and no spent token is sent again.

## 5. The mock as a file, and the kill trial

The mock's state is a file under a lock of its own, never the send
lock, so a send lock that fails to exclude is seen. It counts hits at
arrival in GGG's hidden buckets and records a violation itself;
rotates refresh tokens and counts a spent one presented again; issues
short access tokens; and stands in for the keyring with a file outside
every world. The trial: many processes, kills mid-send and mid-refresh
that it proves landed, no violation, no token reused, never two sends
in flight, nothing sent after a scripted block. Its control arms, the
lock off and the bucket's pad off, must fail.

## Not built

A process that only drains; lock stealing; per-policy locks; a queue
of waiters; a boot clock; one transaction across the two files (the
order of writes makes each gap safe); automatic replay of a cut send;
renewal by a headless process; an encrypted token file; a persisted
anonymous session (C205 becomes a session a sending process).

## Least sure, and what would settle each

1. **One lock held through the body and the ingest.** The spike on
   three platforms: kill the holder many times, and record the time to
   acquire after a kill and the longest hold at 113,000 items.
2. **A bearer in a private file, renewed only by a person's process.**
   Whether macOS's keychain asks again for each program and each
   build decides how much the file buys: a probe on the owner's Mac.
3. **No process that only drains.** How much of the frontends' test
   corpus relies on work advancing with no client attached: a sweep,
   before any build.
4. **A rename over a file a reader holds open, on Windows:** the same
   spike.

## What the owner would feel

- An access token, good for at most ten hours, in a file private to
  his OS user. The refresh token stays in the keyring alone.
- An agent's session sends for at most ten hours after he last used
  `acq` himself, and at least five.
- `acq submit` alone sends nothing; what waits is sent by whoever
  next waits on it.
