# frontends-585 — A clause that names what to type is its surface's to give

Issue #585, whole: its close closes it. Builder: Opus.

## Goal

A person at the desktop window reads what happened in words they can
act on where they are. Two sentences change there: a refresh that ends
on the daemon's halt no longer says "and `jobs` reads it", and a click
on Update in a league the sync policy does not cover no longer says
"name one with --league". Each says what happened and stops. An agent
at the MCP reads what it read before, and the terminal prints what it
printed, byte for byte. The other sentences #585 lists are counted
below and left, each for a reason the code gives, and what they wait
on is filed.

The owner's framing, which every decision here holds: simplicity by
design, and the agent as a reader. A word means one thing at the
terminal, at the MCP and in the window. A sentence says what happened
and what to do in words its reader can act on where they are. No new
vocabulary, no second wording of a fault, and where the window has
nothing true to add, it adds nothing.

## Inputs

- C232 (a click in the window is a command typed at the terminal; a
  fault the window shows in a command is fixed in the verbs, for every
  frontend). C233 (a window reaches a daemon as `acq` does, at a click).
- C143 (a shared text names no frontend's flag; a way on is a value
  each surface spells; a person's own act stays a command, marked as a
  person's). C116 (no id in user-facing text).
- C153 (one golden per wording; a literal elsewhere asserts only what
  no golden holds). C122 (pinned once, at the lowest crate that holds
  it; a frontend's tests pin what its adapter adds).
- C10 (an observer never starts or replaces a daemon), C13 (the MCP
  never replaces one and logs no one in), C25 (a halt leaves jobs
  waiting for the next daemon).
- `roadmap/briefs/desktop-578-texts.md`, decision 2: a command a
  sentence names is an argument its caller spells, and with none the
  clause is left out. This step uses that rule and adds none.
- The two mechanisms, to read before anything is changed:
  `crates/acquisition-verbs/src/ways.rs` (`Spelling`, `fault_words`,
  `said`, `remedy_rows`) with its three spellers
  (`crates/acquisition-cli/src/terminal.rs`,
  `crates/acquisition-mcp/src/told.rs`,
  `crates/acquisition-desktop/src/main.rs`, each `Spelled` or
  `Spoken`); and `crates/acquisition-verbs/src/words.rs`, whose module
  doc states the argument rule.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

### The count

Every sentence #585 and its two comments name, read against the tree
at `18f92d0c4`. "Find first" has the commands that reproduce it.

| Sentence | Where it is made | Who is shown it | After this step |
| --- | --- | --- | --- |
| the halt's "and `jobs` reads it" | verbs, `jobs.rs`, `halted`; called by `wait` and by `Round::reading` (`refresh.rs`) | the terminal (`wait` is called by the CLI's `wait_for_job` and by `Opened::landed`, which the CLI's `apply_plan` calls) and the window; never the MCP, which waits on no job | terminal: the same bytes. Window: the sentence ends "job N waits on disk for it" |
| a league the policy does not cover: "name one with --league" | verbs, `ways.rs`, `fault_words`, the `Fault::NotCovered` arms, with each surface's `Spelling::field` | each surface in its own spelling: `--league` in backticks at the terminal, `league` at the MCP, `--league` in the window | terminal and MCP: the same bytes. Window: the cause alone, which names the leagues covered |
| the stall's "stop it by hand (`kill N`) and run the command again" | client, `client.rs`, `Display for Stalled`; it reaches the verbs as `Fault::Transport` and is passed whole | all three | unchanged here: decision 5 |
| a daemon stopped mid-round: "a daemon resumes it (a person starts one from a terminal: `… acq auth check` …)" | verbs: `Fault::Unfinished` from `Frontend::result_on_disk`, its line from `Frontend::act`, joined by the window's `Spelled::act` | the window; the terminal and the MCP say it their own way | unchanged: decision 4. The doubled space the issue reports is gone since `d22014553` |
| another daemon running: "a person stops it from a terminal: `acq daemon stop`" | verbs: `Fault::AnotherDaemon` from `Frontend::observe`, its line from `Frontend::act` | the window, at a reading or a Stop; the terminal and the MCP say it their own way | unchanged: decision 4 |
| "run `acq auth`" | the daemon crate (`no_session`, `not_live`, `daemon/refresh.rs`): a refusal's message, passed whole, and a failed child's row in a job's report | all three | unchanged: the daemon is out of scope, and #581 gives the window its sign-in |
| "declare one first with `acq policy set`" | the window's own `Spelled::verb` | the window | unchanged: true until #302 |

## Decisions

1. **One rule, and the two mechanisms the tree already has.** A clause
   that tells its reader what to type is the surface's to give; a
   surface with nothing to type leaves the clause out and the rest of
   the sentence stands. In a fault's words the surface gives it through
   `Spelling`; in a sentence made anywhere else its caller passes it as
   an argument. *Why:* both are built and tested, and a third way to
   leave a clause out would be a second meaning of "left out". It rules
   out a new `Way`, a new cause in `Fault`, a new `Act`, and any
   sentence worded for the window alone.

2. **The halt's command is its caller's argument.** `jobs::halted`
   takes `jobs: Option<&str>` and says ", and `<jobs>` reads it" only
   where one is given. `jobs::wait` and `Opened::landed`, which calls
   it, take the same argument and hand it on; the CLI's two callers
   (`wait_for_job`, `apply_plan`) pass `Some("jobs")`; `Round::reading`
   passes `None`, as every other text of a round is made with no
   command. Three signatures for one clause is the cost of keeping the
   word out of the shared text: a `"jobs"` written inside `wait` would
   be said by the next surface that waits. *Why not a way every surface
   spells:* the refusal is the daemon's `upstream` kind carried as
   `Fault::Daemon` (C25), so a spelled clause needs a cause of its own,
   a `Way` each surface must answer and an offer in the terminal's
   `--json`, all for a clause one surface says. The MCP is not a reader
   of this sentence: it waits on no job.

3. **A field a surface has no word for is left out, as a way is.**
   `Spelling::field` returns `Option<String>`, and `fault_words` joins
   it with `said`, the helper that already leaves out a way no surface
   spells. The three frames that ask a field are the ambiguous
   account's "; name one with …", the uncovered league's ": name one
   with …" (both arms), and the unreadable policy's " — … writes a
   whole policy over it deliberately". The terminal and the MCP return
   what they return today, in `Some`. The window returns `None` for
   the league and for the write at a revision, and keeps `--account`.
   *Why none for the league, though `acq-desktop` has `--league`:* the
   refusal comes at a click (`Account::round` compiles the plan), never
   at the program's start, and at a click there is nothing to retype.
   *Why not "choose one in the window":* the chooser lists the leagues
   the store holds (`Store::leagues_held`), so a league the policy
   covers and the store has never fetched is not in it, and the
   sentence would promise what the window may not offer. The cause
   already names the leagues covered. *Why `--account` stays:* that
   refusal is printed once, at the start, on the terminal that
   launched the program, where `--account` is its own flag. The
   window's sentence for the write at a revision is ungrammatical
   today ("… — a write, which this window never makes writes a whole
   policy …") and is reached by no click; `None` makes it the cause
   alone.

4. **A person's act at a terminal stands where the window has no way
   of its own, and the window does not pretend to one.** Three of the
   issue's sentences are of this kind: a daemon to start, another
   daemon to stop, a login. Each is already in C143's form, "a person
   … from a terminal: `…`", and each is true. The issue says the
   window's way on from a stopped daemon is Update. The code says
   otherwise: while a round is open the page's one button reads Stop
   (`update.js`), a click on Update with a round open answers that
   round and starts nothing (`update` in the desktop's `main.rs`), and
   a reading only observes, which never starts or replaces a daemon
   (C10). A round whose daemon is gone or replaced stays open and reads
   again every few seconds, so the terminal's line is the only way on,
   and it works: the next reading finds what the person did. Rewording
   it would say less than is true. Change one thing: the doc comment on
   the window's `Spelled` says which acts stand as a terminal's and
   what each waits on (#581 for a login, #302 for the policy, the issue
   this step files for a daemon). If you find a click that opens the
   use door while a round is open, stop on this decision and say so.

5. **Sentences made below the verbs are a step of their own.** The
   stall's "and run the command again" is one of a class: the client,
   the store and the daemon each word a remedy that names a command
   (the count is the last "Find first" command). This step leaves all
   of them. *Why:* (a) the terminal prints the client's sentence on
   paths that hold no `Fault` (the CLI asks the client directly for a
   login's status and the dashboard), so a clause moved out of the
   client must be given back on each of them or the terminal's bytes
   move; (b) the window needs two answers for one clause: at a click
   that met the client's Keychain sentence (macOS, "answer it and run
   the command again"), "click Update again"; at a reading that met the
   stall, nothing, since the round reads again by itself; (c) the
   same clause stands in the store's and the daemon's sentences, and
   this step may not touch the daemon. One rule for all three crates
   is a design; patching the stall alone would make a second way to
   word a remedy below the verbs. Its direction, for the issue: a
   crate below the verbs says the cause and a person's act, and the
   verbs add what to type through `Spelling`; never a second wording
   of the same fault in the verbs.

6. **Tests, each at the lowest crate that holds the behaviour.**
   - Verbs, the unit test that holds the halt's literal today
     (`a_round_ends_on_a_halt_read_twice_a_poll_apart_and_never_closer`):
     with a command, today's sentence whole, which no golden holds (the
     CLI's test asserts two phrases of it); with none, the sentence
     ends at "for it".
   - Verbs, `tests/fixtures/round.txt`, regenerated by the command its
     test's doc gives: the diff is the halt's one line.
   - Verbs, `ways.rs`'s test module: over `remedy_rows()`, with a
     spelling that spells no way and no field, the words of each row
     that asks a field (the ambiguous account's, the uncovered league's
     where a league is covered, the unreadable policy's) are the
     fault's own `Display`. It pins the frames: no "name one with" left
     dangling.
   - Desktop, joined to `every_faults_words_are_spaced_as_one_sentence`
     (the test that runs every remedy through `Spelled`): for each
     uncovered-league row that covers a league, the window's words are
     the fault's own `Display`. It pins what the adapter adds.
   - The terminal's and the MCP's bytes are held by what holds them
     today, and none of it moves.

## Find first

Each lists candidates; the report says which are in scope.

- Every speller, every frame that asks a field, and the trait:
  `git grep -n -e 'Spelling for' -e 'spelling.field' -e 'fn field(&self, field' -- crates`
- The halt's maker and every caller on the way to it (the hits in
  `web/mod.rs` are another `landed`):
  `git grep -n -E '(^|[^_a-z.])wait\(|halted\(|\.landed\(' -- crates/acquisition-verbs crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`
- What holds the three wordings; the CLI's and the MCP's must not move:
  `git grep -l -E 'waits on disk for it|name one with|writes a whole policy over' -- crates`
- That a round is the window's alone, and what a click does with one
  open (decision 4):
  `git grep -n -E '\bRound\b|\.round\(|drawn\.open' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`
- The class decision 5 leaves, for the issue's count:
  `git grep -n -E 'run the command again|run .acq auth.|acq daemon stop|by hand \(.' -- crates/acquisition-client/src crates/acquisition-store/src crates/acquisition-daemon/src ':!crates/acquisition-daemon/src/daemon/tests'`
- The paths on which the terminal prints a client's sentence with no
  `Fault` (decision 5, a):
  `git grep -n '\.request(&' -- crates/acquisition-cli/src`

## Done when

- `git grep -n 'reads it"' -- crates/acquisition-verbs/tests/fixtures`
  prints nothing, and `git show --numstat` of the commit that
  regenerates `round.txt` reads `1 1` for it.
- `git grep -n -e '"--league"' -e 'which this window never makes' -- crates/acquisition-desktop/src`
  prints nothing.
- `git show --stat` of each commit names no file under
  `crates/acquisition-cli/tests` or `crates/acquisition-mcp/tests`, no
  `Cargo.toml`, neither reference (`CLI-REFERENCE.md`,
  `MCP-REFERENCE.md`), and no file under `crates/acquisition-client`,
  `-protocol`, `-daemon`, `-store`, `-plan`, `-search`, `-window` or
  `-loopback`. So no golden of the CLI moves.
- The tests of decision 6 are in the tree, each in the commit of the
  change it pins.
- Two issues are filed, labelled `area:frontends` and `trigger:step`,
  and the last commit's message names both by number: "A refresh whose
  daemon stopped or was replaced has no way on in the window" (the
  round stays open, Stop does nothing and Update is not offered; say
  what decision 4 found), and "Sentences made below the verbs name a
  command" (the class of decision 5, with the count its command gives
  and the three reasons).
- `tools/gate.sh` exits 0 on the last tree.

The step's close is the session's. It closes #585, naming the two
issues as where the stall's sentence and the two about a daemon
mid-round went.

## Not in scope

- The window's sign-in (#581) and its policy editing (#302): "run
  `acq auth`" and "`acq policy set`" stay.
- The retry after a league change fails (#586).
- What a round does when its daemon stops: ending it, or a button that
  starts one. It is behaviour, and the first issue above holds it.
- Any sentence made in the client, the store or the daemon, the
  stall's included; any request or answer on the wire; any crate edge.
  Stop and say so if one is needed.
- A new `Way`, cause or `Act`, and any new sentence for the window.
- The terminal's own words, bare `jobs` among them, and `acq web`.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.
- Regenerate one fixture, `round.txt`, and read its diff before the
  commit.

## Report

`TEMPLATE.md`.
