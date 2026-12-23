# Glossary

The project's working nouns, one plain line each, as the tree uses
them. Read on demand: when a document, a ruling or a commit message
uses one of these words in a sense that ordinary English does not give
it. A word with two live senses has a line for each. A new working
noun gets a line here when a second document starts to use it.

## Door

"Door" is ambiguous: each of its senses has its own word, and a text
that says "door" says which it means.

- **connect policy** (the most common sense of "door"): how a frontend
  reaches the daemon. *Use* may start or replace a daemon, as its
  options allow: *interactive* for a person's intent, *autonomous* for
  an agent, which never replaces one (`ConnectOptions`). *Observe*
  never starts or replaces one (`crates/acquisition-client/src/client.rs`).
- **a frontend as a test drives it** ("the doors" of
  `TESTING-NOTES.md`): the CLI and the MCP server, the two surfaces the
  journey is held at. Its "five-call door" is the daemon's own driving
  surface for tests ("What a rewrite keeps").
- **shared opener**: a call that opens a store, picks an account,
  compiles a plan or connects. Only the verbs crate makes these calls;
  `tools/arch-check.sh` refuses a frontend that does (C46, every
  frontend a Rust adapter).
- **admission**: the daemon judging a client's job kind and parameters
  before the job exists; a refused kind is "refused at admission".
- **accessor**: a general, raw-path reach into an item's stored body.
  The search offers none: a missing reach becomes a named field (C101,
  fields not accessors).
- **the write gate** and **the read-only open**: the store's two ways
  in for intent, the one where an annotation is typed and refused, and
  the one that never migrates.
- **the facts' writing door** (C193, a frontend reads the facts through
  a type that cannot write them): the one module through which a
  frontend's writes of the facts go, a file made, migrated or rebuilt
  (`crates/acquisition-verbs/src/facts_door.rs`). It refuses a rebuild
  where anyone holds the world, and a file to be made or migrated where
  the holder is not known to be this build's daemon. A refusal says what
  the world's lock shows of its holder, a daemon or another command that
  writes the store, and both ways on: a daemon is stopped, another
  command is let finish. It starts no daemon.
- **the seat's logger** (the seat skill's "door"): the script a seat's
  blind agent issues every command through, which logs it and prints
  only the head of a long output.
- **path**, in the idiom "two doors to one task": two code paths to
  one task, which is one too many.

## The rest

- **basis** (of a search answer): the label every search answer
  carries, naming the store, the account, the snapshot, the intent
  revision and the build it was derived from.
- **basis** (of a quote): what a daemon quote names as its ground, the
  work it prices echoed back, with its observation time, provider and
  account.
- **breaker**: a deliberately broken copy of a document or a tool,
  run to prove a check refuses it by name; the breaker scripts under
  `tools/` hold them.
- **brief**: the committed document a worker or a seat reads for one
  step or one run: its goal, what to read, what done means.
- **close** (a step's): the commit that checks the brief's done-when
  against the tree, answers what the builder raised, carries the
  `Step:` trailer and takes the step's issues off the road
  (`decisions/process.md`, C178).
- **close** (a phase's): the commit that adds the phase's `HISTORY.md`
  line and retires the process text that something now holds.
- **cold review**: a review by a model that is given the commit or the
  brief and no account of it from its author.
- **facet**: one of the two things a league's sync policy covers, its
  tabs or its characters; in the counts view, one field counted on its
  own rather than crossed with another.
- **fixture** (in the daemon's tests): a test's stand-in for GGG,
  answering what a transport carries to it.
- **fold**: what a phase close does to its steps' close commits
  (many into one `HISTORY.md` line).
- **gate** (the quality gate): `tools/gate.sh` and its stages, whose
  exit status decides a push.
- **gate** (C14's single gate): the daemon itself, the one sender
  every client's work passes through. The store's write gate is under
  "Door".
- **golden**: a recorded wording a frontend test compares against,
  regenerated under `ACQ_UPDATE_FIXTURES=1`, and naming the facts a
  reader must find (C122, one harness for every test).
- **group**: steps run under one design and one name, such as the
  test-shape group (t1 to t7), whose close is one `HISTORY.md` line.
- **home**: the one place a kind of record belongs: a ruling in its
  area file, a finding in its test or commit, a refresh token in the
  keyring (`AGENTS.md`, "Where things live").
- **journal**: the daemon's one JSON line per real send to GGG (method,
  route, status, rate-limit headers, never a token or a body); the
  surface tests read for what was sent.
- **knob**: an environment variable a user may set, such as
  `ACQ_STORE_DIR`; each has a row in the README's knob table.
- **lane**: one rate-limit counter, a policy's (per account where its
  rules are all `Account`'s) or a route's own until a report names its
  policy. A send starts on it only when none of its sends is unanswered,
  each held from its start until its answer is heard, and no two starts
  are within 200 ms (C222, a send's start; invariant 1).
- **ledger**: a table of dated rows read from its newest end:
  `RUN-LEDGER.md` for live runs, `SEAT-LEDGER.md` for seats;
  `roadmap/LEDGER.md` for the steps closed before a close became its
  commit (C178, the close commit); `search/LEDGER.md`, the search
  slice's closed record, is looked up by its row instead.
- **ledger** (the job ledger): the daemon's persisted job queue on
  disk, which a frontend reads when no daemon answers.
- **mirror**: the jobs table in the world's database, written at every
  job state change so the in-memory queue survives a restart.
- **oracle**: a test assertion written from the rules rather than from
  the code, run over every test daemon's journal at teardown.
- **park**: a "Not doing" line at the foot of an area's rulings file,
  declined until a named trigger.
- **parked** (a job): one left waiting before its send by a halt or an
  exit.
- **phase**: one of the project's numbered stages, such as phase 4,
  the GUI; its close adds one `HISTORY.md` line.
- **pin** (a test): to hold a behaviour or a ruling with a test; every
  ruling names what pins it, or says nothing does yet.
- **pin** (an input): a fixed version of an outside source, such as a
  sibling clone at a commit, moved only on purpose.
- **place**: where an item sits (league, tab, character, container),
  read from the store's facts rather than the item's body, and printed
  with how old the fetch is.
- **rail**: a safety mechanism in the daemon that can only refuse or
  record a send, never add one: the send ceiling, armed for a live
  run, and the journal, the dead grant's mark and the rest, on every
  daemon (`rails.rs`). A closure is no rail: it is the ladder's
  (`ladder.rs`).
- **realm**: the level above the league (pc, xbox, sony, poe2); the
  search takes it as its scope rather than as a term.
- **round**: one review and its fixes over a step; in a sitting, one
  batch of site searches.
- **route** (in search): the runnable command that reaches the items
  behind a count.
- **route** (in the daemon): the endpoint key a send is paced and
  journaled under.
- **route** (as a verb): to move a text to its home.
- **row** (of the search's tests): one `case` of
  `acquisition-search/tests/cases/`: a world, what is asked of it and
  what the answer must say (C239, a question is a row).
- **rung**: one live run on the ladder that proved the rate limiter,
  rehearsed first against the mock; in the principles, a layer of the
  tree, knowledge sitting at the lowest one that holds it.
- **scope** (in search): the realm a query runs over, stated apart
  from the query's terms.
- **scope** (in an annotation): the first part of its address, saying
  what kind of thing its key names, an item or a tab.
- **seat**: a run in which a blind agent, reading only a brief and the
  tool's own words, drives the released tool through the seat's
  logger and reports where the tool stopped it.
- **sitting**: a session in which the owner opens prepared trade-site
  searches in a browser and the recorder captures what the site
  answers.
- **sitting** (at the instructions): a seat whose tool is the
  instructions themselves, a blind agent reading them read-only for
  set tasks (`audits/governance-2026-11/seat/`).
- **sitting** (at the desktop window): the owner using a
  GUI step as its user and noting what misbehaves.
- **slice**: a closed body of work (the refresh, pricing, search and
  honesty slices) with one `HISTORY.md` line.
- **step**: one issue or brief, build, gate, commits, review and close
  (`decisions/process.md`, C173), recorded by its close commit; inside a slice's record, a numbered
  stage of its build.
- **tail** (of a ledger): its newest rows, the ones read first.
- **transport**: what carries a prepared request to the provider, or
  to a fixture under a test, and answers; the choke point prepares the
  request and classifies the answer (C161, one transport seam).
- **world**: one store directory, which one daemon locks and serves and
  whose socket is derived from it; a mock world is one made under
  scratch for an agent's session.
- **world** (in a test): what a test's store holds before it asks
  anything, written as a file of `acquisition-client/tests/worlds/`.
