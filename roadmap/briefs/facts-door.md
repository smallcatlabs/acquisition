# facts-door — a frontend reads the facts through a type that cannot write them (#212)

## Goal

A frontend holds the facts as a reader that cannot alter the file, and
its writes of them (making the file, migrating it, rebuilding it) go
through one door in the verbs crate that refuses where a daemon could
be hurt. Today a frontend holds the daemon's writing handle: a rebuild
can fail an ingest already sent for, and a read from a newer build
migrates under an older daemon that keeps writing.

## Inputs

- C193 (a frontend reads the facts through a type that cannot write
  them) and C124 (a read never migrates), `decisions/store.md`: the
  owner ruled C193's words as drafted. His reasons are issue #212's
  comments (`gh issue view 212 --json body,comments`).
- `crates/acquisition-store/src/lib.rs` (`Store::open`, `init`,
  `open_read_only`, `read_only_connection`) and `src/world.rs`
  (`World`, `Lock`).
- `crates/acquisition-verbs/src/backup.rs`, `restore`: the door's one
  built part.
- `crates/acquisition-verbs/src/frontend.rs`, `Account`.
- `crates/acquisition-daemon/src/daemon/start.rs`, `take_locks`.
  `tools/arch-check.sh`, the door grep (`doors=`).
- The last push's CI (`TEMPLATE.md`): a red run is filed, not fixed.

## Decisions

1. **The split is by what can alter the facts file.** `Store` keeps its
   name and every method that only reads, with the backup's export and
   what readers keep beside the facts (C212), which write other files.
   A new type, the facts' writer, takes `open`, `open_memory`, `init`,
   `record`, `rebuild` and `checkpoint`. It holds one `Store` over its
   own writing connection, privately, and derefs to it. `Store`
   promises a reading API; `open_read_only` also gives it a read-only
   connection. Signatures that bear a writer change with it.
   *Why this way round:* no reading signature changes.
2. **The store says what a file is, once.** One function of the store
   reads the file at a path by its existing stamp, table and floor rules
   and answers: current; one the writer would make or migrate (absent,
   empty and unstamped, or from the floor up); or one the writer
   refuses, with that refusal. `init` and `read_only_connection` are
   written over it, and the door asks it and judges no file itself.
3. **`Account::facts()` reads, and hands a file the writer would make
   or migrate to the door first.** A current file is opened read-only
   with no lock taken. One the writer would make or migrate goes to the
   door's make-current, then is opened read-only. One the writer refuses
   is refused in the writer's words, as today. `Account::open()` goes
   through it; `facts_read()` and `open_read_only()` never do.
4. **A daemon holds a second lock named for its build, and only a
   daemon does.** After the world's lock, a starting daemon takes,
   exclusively, a lock file in the world named by
   `acquisition_protocol::CONTRACT_REVISION` (a path the `World` gives
   for a word; the store links no workspace crate). It waits a bounded
   instant for it and goes on without it, logged, where it cannot be
   had. A reader asks whether it is held by a shared try, so two
   readers never meet each other's look. `Lock::acquire`, the pid it
   records, the real-mode lock and a backup's format do not change.
   Holding the world, the daemon removes other builds' such files,
   errors ignored. *Why a lock and not a word in the lock's file:* the
   kernel says who holds it now, and a word can outlive its writer.
   *Why not the handshake:* it is asynchronous and a facts open is not
   (C15, the verbs start no runtime).
5. **The door is one module of the verbs crate: make-current and
   rebuild.** Prune (#43) will be the third; build no stub. Each takes
   the world's lock (`World::observe_at` on the account's root, as
   `restore` does) before it opens anything, and holds it while it
   writes.
   - Rebuild refuses where the world's lock is held by anyone: stop the
     daemon, then rebuild again; nothing was rebuilt.
   - Make-current, where the world's lock is held, asks whether this
     build's lock is. Held: this build's daemon is live, whose own open would make
     or migrate the file the same way under SQLite's lock, so it goes
     on. Free: the holder is another build's daemon, or a restore, a
     rebuild or a reset, and it is refused with the file left as found,
     saying both: stop the daemon, or let the other finish, then run
     the command again.
   - Not closed, and said in the door's doc: a holder that changes
     between the look and the write, which takes a second
     installation's daemon (C82, one installation a world).
6. **The refusals are `Fault`s with a `next`** (`Act::StopDaemon`,
   spelled by the frontend that met it). No path leads, no ruling id
   (C116), each says what was left untouched, and the door starts no
   daemon.
7. **Retired, each by its `retired X; held by Y` line (C154):** the
   assertions that SQLite refuses a `record` through a read-only
   handle, in the store's
   `c124_a_read_only_open_reads_a_current_file_and_writes_nothing` and
   the verbs' `c124_the_read_only_door_reads_and_writes_makes_and_migrates_nothing`,
   held by the reader type; the rest of each stays. The door grep gains
   the writer's name.
8. **C193's entry follows the build** in its commit: `Unbuilt: issue
   #212` goes, the tests are named, prune stays unbuilt with #43.

## Find first

- `git grep -n -E 'Store::(open|open_memory|init)\(|\.checkpoint\(\)|\.rebuild\(' -- crates`
- `git grep -n -E '(&mut |-> |: )Store\b' -- crates` : read which
  signatures bear a writer.
- `git grep -n -E '\.record\(' -- crates` : read which are the store's.
- `git grep -n -E '\.facts(_read)?\(|\.open\(\)|open_read_only\(\)' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-verbs/src`
- `git grep -n -E 'Lock::(acquire|holder|pid_path)|lock_path\(\)' -- crates`
- `git grep -n -E 'newer than this build|older than the released|carries no schema version|never migrates' -- crates`
- `git grep -n 'import' -- crates/acquisition-store/src/lib.rs` : the
  comment in `record` naming a removed verb.

## Done when

- No frontend's source can alter the facts through what `Account`
  hands it: the reader has no such method, and `tools/arch-check.sh`
  refuses the writer's name in a frontend, with its case in
  `tools/arch-check-breakers.sh`, run before the commit.
- A table in the verbs' tests, citing C193, run through
  `Account::facts()`: for each state Decision 2 names (absent, empty
  and unstamped, unstamped with tables, below the floor, migratable,
  current, newer) under each holder (none; this build's daemon; the
  world's lock held alone), what is answered and whether the file's
  bytes changed. A current file reads under every holder, a refusal
  leaves an absent file absent, and no row leaves a daemon running.
  The same states through `open_read_only()` answer as now.
- A rebuild of a migratable file under a held world lock refuses and
  leaves its bytes; `acq store rebuild` runs through the door, its
  refusal one golden.
- The store's tests of the look, and a daemon's: started, it holds
  this build's lock, and another build's lock file is gone.
- No golden and neither reference changes but for a new refusal;
  the commit message has `git diff --stat` over them, each file's
  reason beside it.
- The comment the last find command shows no longer names `import`.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Prune (#43). A frontend's writes of the world (the offline reset in
  `crates/acquisition-cli/src/run.rs`): report what you see.
- Making any verb async, renaming a read signature, splitting the
  store crate, the release (#471), the step's close and the road.

## Rules

`TEMPLATE.md`. What differs: two or more commits where they separate
(the split with no behaviour changed, then the lock and the door); do
not push.

## Report

`TEMPLATE.md`.
