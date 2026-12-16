# frontends-585 — A clause that names what to type is its surface's to give

Issue #585, whole: its close closes it. Builder: Opus.

## Goal

A person at the desktop window reads what happened in words they can
act on there. Two sentences change in the window: a refresh ended by
the daemon's halt no longer says "and `jobs` reads it", and Update in a
league the policy does not cover no longer says "name one with
--league". The MCP's texts and the terminal's bytes do not move. The
issue's other sentences are counted, left for reasons the code gives,
and filed. The owner's framing holds throughout: one meaning per word
on every surface, no new vocabulary, no second wording of a fault, and
where the window has nothing true to add it adds nothing.

## Inputs

- C232 (a click in the window is a command typed at the terminal; its
  faults are fixed in the verbs). C143 (a shared text names no
  frontend's flag; a way on is spelled per surface; a person's act
  stays a command, marked as a person's). C153 (one golden per
  wording). C122 (pinned once, at the lowest crate). C10 (an observer
  never starts or replaces a daemon). C25 (a halt leaves jobs waiting).
- `roadmap/briefs/desktop-578-texts.md`, decision 2: a command a
  sentence names is its caller's argument, left out with none.
- Read first: `crates/acquisition-verbs/src/ways.rs` (`Spelling`,
  `fault_words`, `said`, `remedy_rows`), its spellers in the CLI's
  `terminal.rs`, the MCP's `told.rs` and the desktop's `main.rs`, and
  the module doc of `words.rs`.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

The design read's count, at `18f92d0c4`. The report confirms or
corrects it; "Find first" lists candidates, never the count.

| Sentence | Made in | After |
| --- | --- | --- |
| halt: "and `jobs` reads it" | verbs `jobs::halted`; the terminal and the window show it, never the MCP | window: ends "waits on disk for it" |
| league: "name one with --league" | verbs `fault_words`, each `Spelling::field` | window: the cause alone |

Left: the stall and the other sentences made below the verbs
(decision 5, #589); a daemon stopped, or another running, mid-round
(decision 4, #588); "run `acq auth`" (#581); "`acq policy set`" (#302).

## Decisions

1. **One rule, two mechanisms the tree has.** A clause that tells its
   reader what to type is the surface's to give, and a surface with
   nothing to type leaves it out. In a fault's words that is
   `Spelling`; elsewhere, the caller's argument. It rules out a new
   `Way`, cause or `Act`, and a sentence worded for the window alone.
2. **The halt's command is an argument.** `jobs::halted` takes
   `jobs: Option<&str>` and says the clause only with one.
   `jobs::wait` and `Opened::landed`, which calls it, hand it on; the
   CLI's two callers pass `Some("jobs")`; `Round::reading` passes
   `None`. A `"jobs"` written inside `wait` would be said by the next
   surface that waits. The CLI's halt assertion
   (`crates/acquisition-cli/tests/world.rs`, "waits on disk") also
   asserts "`jobs` reads it", so a caller passing `None` fails. *Why not a spelled way:* the refusal is the daemon's
   `upstream` kind as `Fault::Daemon`, so spelling it needs a new
   cause, a `Way` and a `--json` offer, for a clause one surface says.
3. **A field a surface has no word for is left out, as a way is.**
   `Spelling::field` returns `Option<String>`, joined by `said` in
   every frame that asks one. Each clause stands or falls alone, with
   its own joiner: a field's clause (`: name one with …`, `; name one
   with …`, ` — … writes a whole policy over it deliberately`) is left
   out whole with no field, and a way's clause (`; … lists them all`,
   `; … names it`) is said as today whatever the field did. The
   terminal and the MCP return today's words. The window returns `None` for the league and for the write
   at a revision, and keeps `--account`, which is said once at the
   program's start, on the terminal that launched it. *Why none,
   though `acq-desktop` has `--league`:* the refusal comes at a click.
   *Why not "choose one":* the chooser lists the leagues the store
   holds (`Store::leagues_held`), not those the policy covers.
4. **A person's act at a terminal stands where the window has no way
   of its own.** The issue says Update starts a stopped daemon. It
   does not: with a round open the one button reads Stop (`update.js`),
   Update answers the open round and starts nothing (`update` in
   `main.rs`), and a reading only observes (C10). The round stays
   open, so the terminal's line is the only way on, and it is in
   C143's form already. Change only the doc comment on the window's
   `Spelled`: which acts stand, and what each waits on. Read, and
   leave as they are: Update with a round open returns the open
   document, and Stop calls `Round::stop`, which reaches
   `Frontend::cancel` through `attach`. The buttons, cancelling and
   how a round reaches a daemon do not change here (#588).
5. **Sentences made below the verbs are a step of their own.** The
   client, the store and the daemon each word a remedy that names a
   command. The terminal prints the client's on paths with no `Fault`,
   so a clause moved out must be given back on each; the window needs
   two answers for one clause (after a click, at a reading); and this
   step may not touch the daemon. Change none: it is #589. A
   production formatter of this class the count missed (read the
   enclosing function and both arms of a matched error) is named in
   the commit message. Its
   direction: a lower crate says the cause and a person's act, and the
   verbs add what to type through `Spelling`, never a second wording.
6. **Tests.** Verbs: the unit test holding the halt's literal says it
   with a command (today's sentence, which no golden holds) and with
   none; `round.txt` regenerated, one line; in `ways.rs`, over
   `remedy_rows()` with a spelling that spells no way and no field,
   each row that asks a field says the fault's own `Display`, and
   with one that spells the way and no field, the long
   uncovered-league row is that `Display` then `; <way> lists them
   all`. Desktop,
   joined to `every_faults_words_are_spaced_as_one_sentence`: each
   uncovered-league row that covers a league says the fault's own
   `Display`.

## Find first

- Spellers and frames:
  `git grep -n -e 'Spelling for' -e 'spelling.field' -e 'fn field(&self, field' -- crates`
- The halt's callers (`web/mod.rs` has another `landed`):
  `git grep -n -E '(^|[^_a-z.])wait\(|halted\(|\.landed\(' -- crates/acquisition-verbs crates/acquisition-cli/src crates/acquisition-desktop/src`
- What holds the wordings; the CLI's and the MCP's goldens must not
  move:
  `git grep -l -E 'waits on disk|round\.txt|name one with|writes a whole policy over' -- crates`
- The class of decision 5, for its issue:
  `git grep -n -E 'command again|run .acq auth.|acq daemon stop|by hand \(.' -- crates/acquisition-client/src crates/acquisition-store/src crates/acquisition-daemon/src`

## Done when

Against the step's base, `bfccedb9e`:

- `git grep -n 'reads it"' -- crates/acquisition-verbs/tests/fixtures`
  and
  `git grep -n -e '"--league"' -e 'window never makes' -- crates/acquisition-desktop/src`
  print nothing; `git diff --numstat bfccedb9e..HEAD -- '*round.txt'`
  reads `1 1`.
- `git diff bfccedb9e..HEAD -- crates/acquisition-cli/src` shows
  `Some("jobs")` at both callers (`jobs_cmd.rs`, `plan_cmd.rs`) and
  nothing else of substance.
- `git diff --stat bfccedb9e..HEAD` names no `Cargo.toml`, no
  reference file, no fixture of the CLI or the MCP, and nothing in the
  client, protocol, daemon, store, plan, search, window or loopback
  crates; of the CLI's tests, `world.rs`'s one assertion alone.
- Decision 6's tests ride with what they pin.
- `tools/gate.sh` exits 0 on the last tree.

The close is the session's: it closes #585 and names #588 and #589.

## Not in scope

- Sign-in (#581), policy editing (#302), the retry (#586).
- What a round does when its daemon stops: #588.
- Any sentence of the client, the store or the daemon; the wire; a
  crate edge. Stop and say so if one is needed.
- The terminal's own words, and `acq web`.

## Rules

`TEMPLATE.md`, and: one heavy job at a time (`free -g` first); do not
push, write no close commit, do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`, and: the count as you found it, and for each sentence
of decision 5's class the count missed, a comment's text for #589.
No GitHub write.
