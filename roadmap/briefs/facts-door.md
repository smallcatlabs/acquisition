# facts-door — a frontend reads the facts through a type that cannot write them (#212)

## Goal

A frontend holds the facts as a reader with no write method, and its
three writes of them (making the file, migrating it, rebuilding it) go
through one door in the verbs crate that refuses where a daemon could
be hurt by them. Today a frontend's facts handle is the daemon's own
writing handle: a rebuild can fail an ingest whose request was already
sent, and a read from a newer build migrates under an older daemon
that keeps writing.

## Inputs

- Issue #212, whole, with the owner's ruling in its comments
  (`gh issue view 212 --json body,comments`): his five points bind.
- C193 (a frontend reads the facts through a type that cannot write
  them; `decisions/store.md`) and C124 (a read never migrates), as
  recorded. C34 (facts have one mutation path, the ingest) is unchanged.
- `crates/acquisition-store/src/lib.rs`: `Store::open`, `init`,
  `open_read_only`, `read_only_connection`, `record`, `rebuild`.
- `crates/acquisition-store/src/world.rs`, `Lock`: what its file holds
  and who reads it.
- `crates/acquisition-verbs/src/backup.rs`, `restore`: the door's one
  built part. It holds the world lock for its length and refuses where
  a daemon holds it; its words are the pattern for a rebuild's refusal.
- `crates/acquisition-verbs/src/frontend.rs`, `Account`: the frontends'
  door, as steps frontends-410 and frontends-472 left it.
- `tools/arch-check.sh`, the door grep (`doors=`).
- The last push's CI: run both commands of `TEMPLATE.md` and report
  each run's id and conclusion. A red run is filed, not fixed here.

## Decisions

1. **The reader keeps the name `Store`, and the writer is a new type
   that derefs to it.** `Store` loses `open`, `open_memory`, `record`
   and `rebuild`, and is made only by `Store::open_read_only`, always on
   a read-only connection. The writer (name it for what it is, the
   facts' writer) takes those four and `Deref<Target = Store>`, so the
   daemon, the tests and the examples that write hold it and pass it
   where a reader is wanted. *Why this way round:* every reading
   signature in the plan, the search, the verbs and the frontends stays
   as it is, and the diff outside the store is constructors. It rules
   out renaming the reader.
2. **`Account::facts()` reads, and hands a file it cannot read to the
   door first.** It opens read-only. Where that open refuses a file for
   being absent, or for a version the writer migrates, it calls the
   door's make-current, then opens read-only again. Every other refusal
   is today's. `Account::open()` goes through it. `facts_read()` and
   `open_read_only()` never call the door, as now. So a frontend's
   answers do not change where no daemon of another build is live, and
   the common read takes no lock.
3. **The door is one module of the verbs crate with two entries now:
   make-current and rebuild.** Prune (#43) will be the third; build no
   stub for it. Both take the world's lock (`World::observe_at` on the
   account's root, then the lock at `lock_path()`, as `restore` does)
   and hold it while they write through the writer.
   - Rebuild refuses where the lock is held by anyone: a daemon runs,
     stop it, then rebuild again, nothing was rebuilt.
   - Make-current, where the lock is held, goes on only if the holder is
     of this build's contract revision (Decision 4): such a daemon's own
     open would make or migrate the file the same way, and SQLite
     serializes the two. Any other holder, or one that names no
     revision, is refused: a daemon of another build runs on this store,
     stop it, then run the command again, and the file is left as found.
4. **The lock's file names its holder's contract revision beside its
   pid.** The store links no workspace crate, so the holder passes the
   word in: the daemon's start, the restore, the offline tripwire reset
   and the door each give `acquisition_protocol::CONTRACT_REVISION`, and
   a refused contender reads it back with the pid (on Windows from the
   file beside the lock, as the pid is). A holder from a build before
   this one writes a pid alone, which reads as no revision, so it is
   refused: right, since such a build is another contract. *Why not the
   handshake:* it is asynchronous and every facts open is not; an
   observation over the socket would make each read verb async. It
   rules out a runtime started in the verbs crate (C15, each program
   starts its own).
5. **The refusals are `Fault`s with a `next`, as the door's others
   are.** The person's act is `Act::StopDaemon`, spelled by the frontend
   that met it; an agent's door says it in words. No path leads the
   sentence, no ruling id is in it (C116), and each says what was left
   untouched.
6. **The door grep gains the writer's name and loses nothing.** A
   frontend links the store, so no type stops it naming the writer's
   constructor; the grep does. No method name (`record`, `rebuild`) is
   added: the type holds those. The issue's line 5 expected a
   retirement; say in the commit that none was found, or name one with
   its `retired X; held by Y` line if you find it.
7. **C193's entry and C124's `Pinned` follow the build** in the commit
   that builds it: `Unbuilt: issue #212` goes, the tests are named,
   prune stays named as unbuilt with #43. Mechanism sentences go on the
   code under the id, not in the entry (C192). Run
   `python3 -I tools/bothy.py check`.

## Find first

- `git grep -n -E 'Store::open(_memory)?\(' -- crates` : every
  constructor that becomes the writer's.
- `git grep -n -E '\.rebuild\(|\.record\(' -- 'crates/*/src/*'` : the
  production writers; read which `record` is the store's.
- `git grep -n -E '\.facts(_read)?\(\)|\.open\(\)|open_read_only\(\)' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-verbs/src` :
  the door's callers.
- `git grep -n 'Lock::acquire\|Lock::holder' -- crates` : every holder
  and reader of the lock's file.
- `git grep -rn 'newer than this build\|older than the released\|never migrates' -- crates '*.md'` :
  the words a version refusal has today, and the goldens that hold them.

## Done when

- A frontend's source cannot call `record` or `rebuild` on what
  `Account` hands it: the reader type has neither, and
  `tools/arch-check.sh` refuses the writer's name in a frontend (its
  breaker case in `tools/arch-check-breakers.sh`, run before the commit).
- Tests at the verbs' boundary, each citing C193, in the file that
  holds `c193_a_restore_under_a_held_world_lock_refuses_and_writes_nothing`:
  a rebuild under a held lock refuses and the file's bytes are
  unchanged; make-current under a holder of another revision, and under
  one naming none, refuses and the file is unchanged; under a holder of
  this revision, and under no holder, an older file is migrated and an
  absent one made.
- `acq store rebuild` runs through the door, and its refusal is one
  golden.
- No golden under `tests/goldens/` and neither reference changes
  except for a new refusal; `git diff --stat` over them is in the
  commit message with the reason for each changed file.
- The comment above `record` no longer names `import`.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Prune (#43). The world's writes (the offline reset's `RailsState`
  and `remove_file` in `crates/acquisition-cli/src/run.rs`): name what
  you see in the report.
- Making any verb async. Renaming read signatures. Splitting the store
  crate.
- `Account`'s fields (#472, done before this) and the release (#471).
- The step's close and the road: the launching session writes them.

## Rules

`TEMPLATE.md`. What differs: commit to `main` in two or more commits if
the type split and the door separate cleanly (the split first, behaviour
unchanged, then the door); do not push.

## Report

`TEMPLATE.md`.
