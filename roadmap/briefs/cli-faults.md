# cli-faults — eight small faults met at the terminal

## Goal
Eight issues close: #681, #682, #688, #689, #690, #665, #695 and #701.
Each is a small fault in what `acq` prints or how long it takes, found
by reading and confirmed against the tree on 2026-12-25. Two of them
(#688, #689) are the last commands the CLI spells by hand, so fixing
them finishes that class. Nothing here changes what crosses the wire
between the daemon and a client, or what is sent to GGG.

## Inputs
- The eight issues. Each states its fault, where it is and its
  done-when: `gh issue view <n>`.
- Rulings to hold: C116 (no ruling id and no store name in user-facing
  text), C122 (a behaviour is pinned once, at the lowest crate that
  holds it), C153 (a finding joins an existing test or table before it
  becomes a file, and one golden holds a wording), C156 (a printed
  command is quoted for the shell it is pasted into), C238 (a next
  step an answer names is an offer made in the verbs crate), C27 (a
  client that goes leaves its jobs running).
- CI at the brief: for fc6bcba52, the last push (two commits of
  documents), Gate (Linux) 51876692922 and Gate (Windows) 51876692939
  in progress; for 367748f23 before it, Gate (Linux) 51846086918,
  Gate (Windows) 51846086759 and Breakers 51846086780, all success.
  None is red.

## Decisions
- **#681, a closed stdout, is answered in one place.** `print!` and
  `println!` are defined by `macro_rules!` in the CLI's `main.rs`,
  above its `mod` lines, so every module's calls take them and no call
  site changes. They write to stdout; on `ErrorKind::BrokenPipe` the
  process ends quietly, with the status a shell reports for a tool
  whose reader left (141 on Unix, 1 elsewhere), and any other error
  panics as it does today. Never status 0: a command cut off at a
  pipe may have been a refusal, or a refresh that had printed its
  plan and applied nothing, and a script must not take either for
  done. Not SIGPIPE's default for the process: that would
  also end `acq` in silence when a daemon hangs up its socket, which
  the client answers in words. Not a panic hook that matches a
  message's text. A write to stdout that goes round the two macros
  takes the same rule through one function. If the verbs crate writes
  to stdout, stop on this decision and say so: it covers the CLI.
- **#682.** One constant holds the sentence for the keyring word
  `restoring`, where `auth status` has it. `daemon status`, and so
  `diagnose`, says it for that word and keeps its warning for the
  others.
- **#689.** Every option `printed.rs` spells goes through
  `option_words`, by one local helper: all of them, since this is the
  last file that spells an option by hand.
- **#688, with #690 beside it.** #688 prints the offer the document
  already carries, and the template's row in `tests/offered.rs` goes.
  #690 is its own commit in the same file: the account is opened once,
  as `shop_cmd.rs` does. #690 takes no test: it removes a second read,
  and a test would need an index that answers differently each time.
- **#665.** As the issue offers: the first re-read after 25 ms, each
  later pause twice the last, up to `POLL`; `Watch` in place of
  `Strand` in `wait`, so two readings that judge a job stranded stay
  `POLL` apart. The issue's patch is against an older tree and is
  applied by hand. The pauses are held by a test of what makes them,
  with no clock: a test that a quick job's wait ends within some time
  is one a slow machine can miss (C137, a deadline's contract). A
  least time, as the stranded rule's spacing is, may be asserted.
- **#695.** The realm is taken from the URL named, then from the row,
  as `set` itself does.
- **#701, five of its seven parts.** "is" or "are" by the count; the
  429 sentence counts the refusals the job met; `desc` is bound only
  where a sort is named, as `next` does; the docstring of
  `coverage-trial.py` says it is the trial of v1; the `defences-v1`
  row of `tools/game-diff.py` names its other inputs. Not taken: a
  policy name holding `@` (no policy GGG has sent holds one, and the
  pacing would still be right), and the generator refusing a map off
  the pin (it would fail the gate until the map is regenerated, so it
  goes with the next game export).

## Find first
- `git grep -n 'print!\|println!\|stdout()' -- crates/acquisition-cli/src crates/acquisition-verbs/src | grep -v eprint`:
  every write to stdout, for #681.
- `git grep -n 'option_words' -- crates` and
  `git grep -n -- '"--' crates/acquisition-cli/src/printed.rs`: what
  spells an option, for #689.
- `git grep -n 'restoring' -- crates/acquisition-cli/src crates/acquisition-daemon/src`:
  the keyring word and its two sentences, for #682.
- `git grep -n 'limit N\|c238_' -- crates/acquisition-cli`: the
  hand-written command and the test that classes it, for #688.
- `git grep -n 'POLL\|Strand\|Watch' -- crates/acquisition-verbs/src crates/acquisition-cli/src`:
  the waits, for #665.
- `git grep -n 'MAX_429_RETRIES\|giving up' -- crates/acquisition-daemon/src`:
  the 429 sentence and its test row, for #701.
- For each wording a fix changes, `git grep -n` a phrase of the old
  wording over `crates` and the two references: the goldens and
  generated texts that hold it.

## Done when
- #681, #682, #688, #689, #665 and #695 each meet their issue's own
  done-when, each held by a test that fails with its fix taken out,
  in the commit of the fix, as a case in an existing test file (C153).
- #681's test starts `acq` with stdout piped and its reader closed,
  for text and for `--json`, and asserts an empty stderr and that
  status, and a refusal cut off the same way is not status 0.
- `status` in `price_cmd.rs` selects its account once (#690).
- #701's five fixes are in, the 429 one held by its existing test row
  strengthened, the `desc` one by an assertion; the message of the
  last says the two parts not taken and why.
- One commit for each issue (#701 may be several), its subject naming
  the issue as `(#<n>)` and never with the word "closes": the lead
  closes the issues after the review.
- `git diff --stat <the step's first commit>^..HEAD -- crates/acquisition-protocol`
  prints nothing.
- The gate green on the step's tree.

## Not in scope
- #686 (what `diagnose` leaves in): it goes with #519's step.
- #657 (a tab's name in a job's line), #631 and #687.
- A general escape for stored names; `acq-mcp`'s and `acq-desktop`'s
  stdout.
- #701's two parts named above.

## Rules
`TEMPLATE.md`. This step adds: commit and do not push; the lead pushes
after the review.

## Report
`TEMPLATE.md`.
